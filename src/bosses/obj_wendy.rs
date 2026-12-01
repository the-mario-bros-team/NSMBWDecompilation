//! `daObjWendy_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_8071d500(this: usize) {
    let skip = platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3;
    let state = platform::read_i32(this + 0x1A59C);
    match state {
        0 => {
            if platform::read_i32(this + 0x1A488) == 0 {
                if skip {
                    vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0000));
                } else {
                    if platform::read_u8(this + 0x1ACCC) == 0 {
                        // observed: the easing helper takes the sub-state word
                        // itself and a pointer to the integer bound 150.
                        let bound = crate::platform::GuestLocal::<u32>::new( 150);
                        let value = call_u32x3_f32(
                            crate::platform::rel(0x8066_01B0),
                            (this + 0x1A488) as u32,
                            crate::platform::rel(0x8080_95C8),
                            (bound.as_ptr() as *const u32) as u32,
                        );
                        let current = platform::read_f32(this + 0x1AC90);
                        if current < value {
                            platform::write_f32(this + 0x1AC90, value);
                        }
                    }
                    if platform::read_f32(this + 0x1AC90) >= 1.0 {
                        platform::write_i32(this + 0x1A488, -1);
                        platform::write_i32(this + 0x1A59C, 1);
                    }
                }
            }
        }
        1 => {
            if skip {
                vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0000));
            } else {
                let reference = platform::read_u32(0x8042_9E00) as usize;
                let vec = [
                    platform::read_f32(reference + 0x48),
                    platform::read_f32(reference + 0x3C),
                    -7500.0,
                ];
                worldmap_create(this + 0x1A5A0, crate::platform::rel(0x8080_95D0), &vec); // "Wm_we_watersign"
                worldmap_create(this + 0x1A6C8, crate::platform::rel(0x8080_95E0), &vec); // "Wm_we_water"
                play_worldmap_sound(this, 0x550);
                if platform::read_i32(this + 0x1A488) >= 150 {
                    // observed: the screen handle is a four-byte local the
                    // camera-pair helper receives by address.
                    let handle = abi_call2!(0x8023_A270, this + 0x1A4B8, crate::platform::rel(0x8080_9560u32));
                    let mut handle_slot = crate::platform::GuestLocal::new( handle);
                    call_f32x2_u32x5(
                        0x800E_7A80,
                        0.0,
                        1.0,
                        (this + 0x1A4C0) as u32,
                        (this + 0x1A540) as u32,
                        (handle_slot.as_mut_ptr() as *mut u32) as u32,
                        0,
                        0,
                    );
                    platform::write_u8(this + 0x1A59A, 1);
                    // observed: the base is the BSS float at 0x8082FFE4; the
                    // addend word at 0x80809628 is zero.
                    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
                    platform::write_f32(this + 0x1A498, platform::read_f32(crate::platform::rel(0x8080_9670)));
                    platform::write_f32(this + 0x1A48C, call_f32_0(0x800B_30C0));
                    platform::write_f32(
                        this + 0x1A490,
                        call_f32_0(0x800B_30E0) + 320.0 * 2.0,
                    );
                    platform::write_f32(this + 0x1A494, -7500.0);
                    platform::write_i32(this + 0x1A488, -1);
                    platform::write_i32(this + 0x1A59C, 2);
                }
            }
        }
        2 => {
            vmethod0(this + 0x1A4C0, 0x1C);
            vmethod0(this + 0x1A540, 0x14);
            let velocity = platform::read_f32(this + 0x1A498) + -0.3;
            platform::write_f32(this + 0x1A498, velocity);
            if velocity < -20.0 {
                platform::write_f32(this + 0x1A498, -20.0);
            }
            platform::write_f32(
                this + 0x1A490,
                platform::read_f32(this + 0x1A490) + platform::read_f32(this + 0x1A498),
            );
            play_worldmap_sound(this, 0x551);
            if platform::read_f32(this + 0x1A490) <= call_f32_0(0x800B_30E0) {
                platform::write_i32(this + 0x1A488, -1);
                platform::write_i32(this + 0x1A59C, 3);
                // observed: -1.0 / (120 - (2^52 + 2^31)) with the 2^52 magic.
                platform::write_f32(this + 0x1AC94, -1.0 / 120.0);
            }
        }
        3 => {
            vmethod0(this + 0x1A4C0, 0x1C);
            vmethod0(this + 0x1A540, 0x14);
            let reference = platform::read_u32(0x8042_9E00) as usize;
            let vec = [
                call_f32_0(0x800B_30C0),
                platform::read_f32(reference + 0x3C) - platform::read_f32(reference + 0x44),
                5500.0,
            ];
            worldmap_create(this + 0x1A918, crate::platform::rel(0x8080_95EC), &vec); // "Wm_we_waterupsign"
            play_worldmap_sound(this, 0x551);
            if platform::read_i32(this + 0x1A488) >= 150 || skip {
                platform::write_i32(this + 0x1A59C, 4);
            }
        }
        4 => {
            vmethod0(this + 0x1A4C0, 0x1C);
            vmethod0(this + 0x1A540, 0x14);
            platform::write_f32(
                this + 0x1A490,
                platform::read_f32(this + 0x1A490) + platform::read_f32(this + 0x1A498),
            );
            let reference = platform::read_u32(0x8042_9E00) as usize;
            let vec = [
                call_f32_0(0x800B_30C0),
                platform::read_f32(reference + 0x3C) - platform::read_f32(reference + 0x44),
                5500.0,
            ];
            worldmap_create(this + 0x1A918, crate::platform::rel(0x8080_95EC), &vec); // "Wm_we_waterupsign"
            play_worldmap_sound(this, 0x551);
            if platform::read_f32(this + 0x1A490) <= call_f32_0(0x800B_30E0) - 320.0 * 2.0 {
                platform::write_u8(this + 0x1A59A, 0);
                let mut source = crate::platform::GuestLocal::new( [call_f32_0(0x800B_30C0), call_f32_0(0x800B_30E0)]);
                let mut normalised = crate::platform::GuestLocal::new( [0.0f32; 2]);
                abi_call2!(
                    0x8006_A3F0,
                    normalised.as_mut_ptr() as u32,
                    source.as_mut_ptr() as u32
                );
                let sound = platform::read_u32(0x8042_9D60);
                abi_call4!(0x8019_8C30, sound, 0x552, normalised.as_ptr() as u32, 0);
                platform::write_i32(this + 0x1A488, -1);
                platform::write_i32(this + 0x1A59C, 5);
            }
        }
        5 => {
            if skip {
                vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0000));
            } else {
                let reference = platform::read_u32(0x8042_9E00) as usize;
                let vec = [
                    platform::read_f32(reference + 0x48),
                    platform::read_f32(reference + 0x3C) - platform::read_f32(reference + 0x44),
                    5500.0,
                ];
                worldmap_create(this + 0x1A7F0, crate::platform::rel(0x8080_9600), &vec); // "Wm_we_waterup"
                if platform::read_i32(this + 0x1A488) >= 15 {
                    vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0080));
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
/// actor's `+0xB0` height toward it with [`fn_8065c210`], and post a scene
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
pub unsafe fn fn_8071e130(this: usize) {
    let cam_y = call_f32_0(0x800B_30E0);
    let cam_x = call_f32_0(0x800B_30C0);
    let mut out = crate::platform::GuestLocal::new( [0u8; 8]);
    let mut cue = crate::platform::GuestLocal::new( [cam_x, cam_y]);
    abi_call2!(0x8006_A3F0, out.as_mut_ptr(), cue.as_mut_ptr());
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x554u32,
        platform::read_u32(this),
        out.as_mut_ptr(),
        0u32
    );

    // `800` is a stack copy of `0x8080964C` that the ratio helper reads by
    // pointer; `0x80809610`/`0x80809614`/`0x80809618` are the three curve
    // parameters, all zero in the image.
    let mut limit = crate::platform::GuestLocal::<i32>::new( 800);

    if platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3 {
        let lo = platform::read_i32(this + 0x1A488);
        let mut cur = platform::read_i32(this + 0x1AC98);
        if cur >= *limit && lo <= *limit {
            cur = lo;
            platform::write_i32(this + 0x1AC98, lo);
        }

        let mut lift = 0.0f32;
        if cur > 0 && cur < *limit {
            lift = 216.0
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + 0x1AC98) as u32,
                    (limit.as_mut_ptr() as *mut i32) as u32,
                    crate::platform::rel(0x8080_9610),
                );
        }

        let mut target = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
        let t = call_u32x3_f32(
            crate::platform::rel(0x8066_01B0),
            (this + 0x1AC98) as u32,
            (limit.as_mut_ptr() as *mut i32) as u32,
            crate::platform::rel(0x8080_9614),
        );
        let step = (100.0f32 * t) as i32;
        let next = crate::platform::GuestLocal::new( platform::read_i32(this + 0x1AC98) + step);
        if *next > 0 && platform::read_i32(this + 0x1A488) < *next {
            *target += lift
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + 0x1A488) as u32,
                    (next.as_ptr() as *const i32) as u32,
                    (this + 0x1AC98) as u32,
                );
        }

        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(fn_8065c210(
                platform::read_f32(crate::platform::rel(0x8080_9658)),
                this + 0xB0,
                (target.as_ptr() as *const f32) as usize,
            ));
        let cam = platform::read_u32(0x8042_9E00) as usize;
        let floor = platform::read_f32(cam + 0x3C) - platform::read_f32(cam + 0x44);
        if platform::read_f32(crate::platform::rel(0x8080_9634)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() < floor
            && platform::read_i32(this + 0x1A488) >= *next
        {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0000));
        }
    } else {
        let lo = platform::read_i32(this + 0x1A488);
        let mut target = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));
        if *limit > 0 && lo <= *limit {
            *target += 216.0
                * call_u32x3_f32(
                    crate::platform::rel(0x8066_01B0),
                    (this + 0x1A488) as u32,
                    (limit.as_mut_ptr() as *mut i32) as u32,
                    crate::platform::rel(0x8080_9618),
                );
        }

        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(fn_8065c210(
                platform::read_f32(crate::platform::rel(0x8080_9658)),
                this + 0xB0,
                (target.as_ptr() as *const f32) as usize,
            ));
        let cam = platform::read_u32(0x8042_9E00) as usize;
        let floor = platform::read_f32(cam + 0x3C) - platform::read_f32(cam + 0x44);
        if platform::read_f32(crate::platform::rel(0x8080_9634)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() < floor
            && lo + platform::read_i32(crate::platform::rel(0x8080_9640)) <= platform::read_i32(this + 0x1A488)
        {
            platform::write_u8(this + 0x1ACCC, 0);
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0040));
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
/// `0.1` lerp through [`fn_8065c210`] and message `0x808300C0` after `180`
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
pub unsafe fn fn_8071dcc0(this: usize) {
    let c0 = platform::read_f32(crate::platform::rel(0x8080_9628)); // 0.0
    let c216 = platform::read_f32(crate::platform::rel(0x8080_963C)); // 216.0
    let c8 = platform::read_f32(crate::platform::rel(0x8080_969C)); // 8.0
    let span = platform::read_u32(crate::platform::rel(0x8080_9644)); // 75
    let period = platform::read_u32(crate::platform::rel(0x8080_96A8)); // 15
    let limit = platform::read_u32(crate::platform::rel(0x8080_96A0)); // 180

    let phase = platform::read_u32(this + 0x1A59C);
    if phase == 0 {
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let cam_y = platform::read_f32(camera + 0x38);
        let cam_x = platform::read_f32(camera + 0x40);

        let timer = platform::read_u32(this + 0x1A488);
        if timer % period == 0 {
            let t = call_f32_0(0x800B_2EF0);
            call_f32x2_u32x2(
                0x8007_8410,
                cam_y + cam_x * t,
                crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
                platform::read_u32(0x8042_9DD0),
                0x1Cu32,
            );
        }

        let timer = platform::read_u32(this + 0x1A488);
        let mut weight = 1.0f32;
        if span > 0 {
            // observed: the signed 32-bit biased ladder, `xoris 0x8000`.
            let d = span as i32 - timer as i32;
            let num = d.wrapping_mul(d) as f32;
            let den = (span.wrapping_mul(span) as i32) as f32;
            weight = 1.0 - num / den;
        }
        let height =
            platform::read_f32(crate::platform::rel(0x8082_FFE4)) + c0 + weight * (c216 + c8);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(height);

        let y = call_f32_0(0x800B_30E0);
        let x = call_f32_0(0x800B_30C0);
        let mut out = crate::platform::GuestLocal::new( [0u8; 8]);
        let mut position = crate::platform::GuestLocal::new( [x, y]);
        abi_call2!(0x8006_A3F0, out.as_mut_ptr(), position.as_mut_ptr());
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x553u32,
            platform::read_u32(this),
            out.as_mut_ptr(),
            0u32
        );

        if platform::read_u32(this + 0x1A488) >= span {
            platform::write_u32(this + 0x1A488, 0xFFFF_FFFF);
            platform::write_u32(this + 0x1A59C, 1);
        }
    } else if phase == 1 {
        if platform::read_i32(crate::platform::rel(0x8082_FFEC)) == 3 {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_0100));
        } else {
            // observed: the hold arm reloads the curve block.
            let span = platform::read_u32(crate::platform::rel(0x8080_9644));
            let c216 = platform::read_f32(crate::platform::rel(0x8080_963C));
            let c8 = platform::read_f32(crate::platform::rel(0x8080_969C));

            let mut weight = 1.0f32;
            if span > 0 {
                let timer = platform::read_u32(this + 0x1A488);
                let num = (timer.wrapping_mul(timer) as i32) as f32;
                let den = (span.wrapping_mul(span) as i32) as f32;
                weight = 1.0 - num / den;
            }

            let scaled = weight * (c216 + c8);
            let mut target = c216;
            if c216 < scaled {
                target = scaled;
            }
            let mut dst = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x8082_FFE4))
                + platform::read_f32(crate::platform::rel(0x8080_9628))
                + target);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(fn_8065c210(
                    platform::read_f32(crate::platform::rel(0x8080_96A4)),
                    this + 0xB0,
                    (dst.as_mut_ptr() as *mut f32) as usize,
                ));

            if platform::read_u32(this + 0x1A488) >= limit {
                vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8083_00C0));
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
pub unsafe fn fn_8071dbf0(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4)) + platform::read_f32(crate::platform::rel(0x8080_9628)));

    let state = platform::read_u32(0x8042_9E00) as usize;
    let base = platform::read_f32(state + 0x38);
    let spread = platform::read_f32(state + 0x40);
    for _ in 0..5 {
        let draw = call_f32_0(0x800B_2EF0);
        call_f32x2_u32x2(
            0x8007_8410,
            base + spread * draw,
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9DD0),
            0x1C,
        );
    }

    platform::write_u32(this + 0x1A488, 0xFFFF_FFFF);
    platform::write_u32(this + 0x1A59C, 0);
}

/// Initialises the rail-height state of the Wendy-ride actor.
///
/// Sibling of the translated [`fn_8071e130`]: it publishes the full rail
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
pub unsafe fn fn_8071e060(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x8082_FFE4))
            + platform::read_f32(crate::platform::rel(0x8080_9628))
            + platform::read_f32(crate::platform::rel(0x8080_963C)));
    platform::write_u32(this + 0x1AC98, platform::read_u32(crate::platform::rel(0x8080_964C)));
    play_worldmap_sound(this, 0x554);
    platform::write_i32(this + 0x1A488, -1);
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
pub unsafe fn fn_8071eaa0(object: usize, free: i32) -> usize {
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
pub unsafe fn fn_8071ebc0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_8071ebf0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
