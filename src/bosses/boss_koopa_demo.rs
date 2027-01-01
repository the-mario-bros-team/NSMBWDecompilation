//! `daBossKoopaDemo_c`: 32 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8065bf50Element, Rec8065c370NodePointer, Rec8065c740NodePointer, Rec8065da00Gate, Rec806627f0Current, RecDaBossKoopaDemoExecuteStateFallBest, RecDaBossKoopaDemoExecuteStateFallObject, RecResultOf80162d50BossKoopaDemo, RecResultOf80162db0BossKoopaDemo, RecResultOf80164b70BossKoopaDemo};
use crate::game::layouts::{DaPlBase, FBase};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActorState, DBaseActor, DaBossKoopaDemo};
use crate::game::bases::*;


/// Runs the four-state "airship departure" sequence of the world-map camera.
///
/// State `0` waits for the intro timer, frees the four players and either
/// spawns the `Witchcraft` lift (`0x8065DCA0`) or skips to state `2`. State `1`
/// lines the active players up on the `-17.6/17.6/-36/36` rails, state `2`
/// emits `Wm_ob_witchcraftup`, stages the camera and moves the `0x101` actor,
/// and state `6` drains the camera track before handing control back.
///
/// # Original
/// - Ghidra: `FUN_8065f910` at `0x8065F910` (2,204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065f910_FUN_8065f910.c`
///
/// # Arguments
/// * `this` - sequence actor; `+0x3D0` timer, `+0x3E0` state, `+0x9C20`
///   camera, `+0x9C2C..+0x9C48` staged camera fields, `+0x9AF8` emitter,
///   `+0xAC..+0xB4` position, `+0x9CC4` fade value.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four-player masks (`+0x120`, `+0x380`), the `0x101` actor's
/// position and rectangle `+0x758..+0x768`, the camera fields, and the effect
/// and sound managers (`0x8042A008`, `0x80429D60`).
///
/// # Safety
/// `this` must be a live sequence object and the player slots returned by
/// `0x80162D50` must be live for the whole call.
///
/// # Confidence
/// medium - every state, timer, constant and call shape is taken from the raw
/// instructions; the timer values differ from the wave-140 prose (`+0x3D0` is
/// compared with `5`/`165`, `330` and `850`), `0x8065DCA0`/`0x806601B0` are
/// unclaimed siblings and `0x80C6xxxx` are action ids.
pub unsafe fn da_boss_koopa_demo_execute_state_magic(this: usize) {
    let players = platform::read_u8(0x8042_9CA8);
    let camera = platform::read_u32(0x8042_9C94) as usize;
    let input = platform::read_u32(0x8042_A4A8) as usize;
    let effects = platform::read_u32(0x8042_A008) as usize;
    let sound = platform::read_u32(0x8042_9D60) as usize;
    let skip = platform::read_u8(crate::platform::rel(0x807E_7364)) != 0;
    let state = DaBossKoopaDemo::at(this).unk_3e0();

    platform::call1(crate::platform::rel(0x8065_C100), this as u32);
    abi_call1!(crate::platform::rel(0x8065_C260), this);
    match state {
        0 => {
            let mut active = 0u32;
            for slot in 0..4u32 {
                if players & (1u8 << slot) != 0 {
                    active += 1;
                }
            }
            let target = if active > 1 { 165 } else { 5 };
            if DaBossKoopaDemo::at(this).unk_3d0() == target {
                if platform::read_u8(crate::platform::rel(0x807E_72F1)) != 0 {
                    for slot in 0..4u32 {
                        if players & (1u8 << slot) != 0 {
                            let p = abi_call1!(0x8005_F900, slot);
                            abi_call2!(0x8005_6CB0, p, 0x24);
                        }
                    }
                }
                abi_call2!(0x8005_CE50, camera, 2);
            }
            if DaBossKoopaDemo::at(this).unk_3d0() >= 330 || skip {
                abi_call2!(0x8006_A730, 0x1A, 0);
                let p102 = abi_call2!(0x8016_2D50, 0x102, 0) as usize;
                DBaseActor::at(p102).set_flags_120(DBaseActor::at(p102).flags_120() | 8);
                DActor::at(p102).set_unk_380(3);
                if abi_call1!(crate::platform::rel(0x8065_DCA0), this) == 0 {
                    DaBossKoopaDemo::at(this).set_unk_3d0(-1);
                    DaBossKoopaDemo::at(this).set_unk_3e0(1);
                } else {
                    let f = actor_method(p102, 0xD4);
                    abi_call2!(f, p102, crate::platform::rel(0x80C6_F11Cu32));
                    DaBossKoopaDemo::at(this).set_unk_3d0(-1);
                    DaBossKoopaDemo::at(this).set_unk_3e0(2);
                }
            }
        }
        1 => {
            let p102 = abi_call2!(0x8016_2D50, 0x102, 0) as usize;
            let mut aligned = true;
            let mut offset_index = 0usize;
            if platform::read_u8(crate::platform::rel(0x807E_7300)) != 0 {
                for slot in 0..4usize {
                    if players & (1u8 << slot) != 0 {
                        let p = abi_call1!(0x8005_F900, slot as u32) as usize;
                        let offset = platform::read_f32(crate::platform::rel(0x807E_7304) + offset_index * 4);
                        let x = crate::platform::GuestLocal::at_frame(0xc, offset + DBaseActor::at(p102).pos().x());
                        if DBaseActor::at(p).pos().x() == *x {
                            // observed: the facing bit follows the sign of the
                            // rail offset, not of the final position.
                            // observed: the facing (`li r4,0`/`li r4,1`) is
                            // left in r4, which 0x80051F30 stores at `+0x348`.
                            let facing = if offset < 0.0f32 { 0u32 } else { 1u32 };
                            if facing != DActor::at(p).facing() as u32 {
                                abi_call2!(0x8005_1F30, p, facing);
                            }
                        } else {
                            let scale = crate::platform::GuestLocal::at_frame(0x14, platform::read_f32(crate::platform::rel(0x807E_7314)));
                            abi_call3!(
                                0x8005_2080,
                                p,
                                ((x.as_ptr() as *const f32)) as u32,
                                ((scale.as_ptr() as *const f32)) as u32
                            );
                            aligned = false;
                        }
                        offset_index += 1;
                    }
                }
            }
            if aligned && DaBossKoopaDemo::at(this).unk_3d0() >= 60 {
                let f = actor_method(p102, 0xD4);
                abi_call2!(f, p102, crate::platform::rel(0x80C6_F11Cu32));
                abi_call2!(0x8019_C250, input, 5);
                DaBossKoopaDemo::at(this).set_unk_3d0(-1);
                DaBossKoopaDemo::at(this).set_unk_3e0(2);
            }
        }
        2 => {
            let p102 = abi_call2!(0x8016_2D50, 0x102, 0) as usize;
            let p101 = abi_call2!(0x8016_2D50, 0x101, 0) as usize;

            if DBaseActor::at(p102).unk_778() > 0.0 {
                let emitter = this + DaBossKoopaDemo::OFFSET_UNK_9AF8;
                let pos = crate::platform::GuestLocal::at_frame(0x54, [
                    platform::read_f32(crate::platform::rel(0x807E_7324)) + DBaseActor::at(this as usize).pos().x(),
                    platform::read_f32(crate::platform::rel(0x807E_7328)) + DBaseActor::at(this as usize).pos().y(),
                    platform::read_f32(crate::platform::rel(0x807C_8B0C)),
                ]);
                let emit = ptr_at(ptr_at(emitter) + 0xA0);
                abi_call6!(
                    emit,
                    emitter,
                    crate::platform::rel(0x807E_6E4Cu32),
                    0,
                    pos.as_ptr() as u32,
                    0,
                    0
                );
                let rot = crate::platform::GuestLocal::at_frame(0x48, [
                    platform::read_f32(crate::platform::rel(0x807E_7338)),
                    platform::read_f32(crate::platform::rel(0x807E_733C)),
                    platform::read_f32(crate::platform::rel(0x807E_7340)),
                ]);
                let orient = ptr_at(ptr_at(emitter) + 0x74);
                abi_call4!(orient, emitter, rot.as_ptr() as u32, 0, 3);
                let apply = ptr_at(ptr_at(emitter) + 0x2C);
                call_f32_u32x2(
                    apply,
                    platform::read_f32(crate::platform::rel(0x807E_7344)),
                    emitter as u32,
                    3,
                );
            }

            if DaBossKoopaDemo::at(this).unk_3d0()
                == platform::read_f32(crate::platform::rel(0x807E_7320)) as i32
            {
                abi_call4!(0x800D_8960, effects, 5, 1, 0);
                let v = crate::platform::GuestLocal::at_frame(0x20, [call_f32_0(0x800B_30C0), call_f32_0(0x800B_30E0)]);
                let mut buf = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u8; 8]);
                abi_call2!(0x8006_A3F0, buf.as_mut_ptr() as u32, v.as_ptr() as u32);
                abi_call4!(0x8019_8C30, sound, 0x5D4, buf.as_ptr() as u32, 0);
            }

            let controller =
                abi_call1!(ptr_at((DBaseActor::at(p102).unk_394() as usize) + 0x28), p102 + DBaseActor::OFFSET_UNK_394) as usize;
            let action = abi_call2!(ptr_at(ptr_at(controller) + 0x14), controller, crate::platform::rel(0x80C6_F11Cu32));
            let done = action != 0 && DBaseActor::at(p102).unk_540() == 0xE;

            if done || skip {
                abi_call2!(0x8019_BC50, input, 1);
                DaBossKoopaDemo::at(this).set_unk_9cc4(0.0);
                DBaseActor::at(p102).set_flags_120(DBaseActor::at(p102).flags_120() & !8);
                DBaseActor::at(p101).pos().set_x(DBaseActor::at(this as usize).pos().x() + platform::read_f32(crate::platform::rel(0x807E_732C)));
                DBaseActor::at(p101).pos().set_y(DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807E_7330)));
                DBaseActor::at(p101).pos().set_z(DBaseActor::at(this as usize).pos().z() + platform::read_f32(crate::platform::rel(0x807E_7334)));
                // observed: the five `0x101` rectangle words, x then y.
                DBaseActor::at(p101).set_unk_758(platform::read_f32(crate::platform::rel(0x807E_7378)) + DBaseActor::at(this as usize).pos().x());
                DBaseActor::at(p101).set_unk_75c(platform::read_f32(crate::platform::rel(0x807E_7384)) + DBaseActor::at(this as usize).pos().x());
                DBaseActor::at(p101).set_unk_760(platform::read_f32(crate::platform::rel(0x807E_7380)) + DBaseActor::at(this as usize).pos().x());
                DBaseActor::at(p101).set_unk_764(platform::read_f32(crate::platform::rel(0x807E_7330)) + DBaseActor::at(this as usize).pos().y());
                DBaseActor::at(p101).set_unk_768(platform::read_f32(crate::platform::rel(0x807E_737C)) + DBaseActor::at(this as usize).pos().y());

                let f = actor_method(p101, 0xD4);
                abi_call2!(f, p101, crate::platform::rel(0x80C6_EE4Cu32));
                DBaseActor::at(p101).set_flags_120(DBaseActor::at(p101).flags_120() | 8);
                DActor::at(p101).set_unk_380(2);

                let viewport = this + DaBossKoopaDemo::OFFSET_DISP_9C20;
                DaBossKoopaDemo::at(this).set_unk_9c2c(call_f32_1(0x800E_7E20, viewport as u32));
                DaBossKoopaDemo::at(this).set_disp_9c30(platform::read_f32(crate::platform::rel(0x807C_8B20)));
                DaBossKoopaDemo::at(this).set_unk_9c34(call_f32_1(0x800E_7EE0, viewport as u32));
                DaBossKoopaDemo::at(this).set_disp_9c38(call_f32_1(0x800E_7EE0, viewport as u32)
                        + call_f32_1(0x800E_7E30, viewport as u32)
                        - platform::read_f32(crate::platform::rel(0x807C_8B24))
                            * DaBossKoopaDemo::at(this).disp_9c30());
                DaBossKoopaDemo::at(this).set_unk_9c44(call_f32_1(0x800E_80D0, viewport as u32));
                DaBossKoopaDemo::at(this).set_disp_9c48(DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807E_7350)));

                abi_call2!(0x8005_B5D0, camera, 1);
                platform::write_u8(platform::read_u32(0x8042_A070) as usize + 0xC, 0);
                DaBossKoopaDemo::at(this).set_unk_3d0(-1);
                DaBossKoopaDemo::at(this).set_unk_3e0(6);
            }
        }
        6 => {
            if DaBossKoopaDemo::at(this).unk_3d0() == 4 {
                let p102 = abi_call2!(0x8016_2D50, 0x102, 0) as usize;
                let f = actor_method(p102, 0xD4);
                abi_call2!(f, p102, crate::platform::rel(0x80C6_F15Cu32));
            }
            if DaBossKoopaDemo::at(this).unk_3d0() == 6 {
                // observed 0x8065FFF0: `r3` still holds the spawn result when
                // `0x80162510` runs, so the actor is released directly.
                let spawned = abi_call2!(0x8016_2D50, 0x21, 0);
                platform::call1(0x8016_2510, spawned);
            }

            let mut timer_in = crate::platform::GuestLocal::at_frame(8, DaBossKoopaDemo::at(this).unk_3d0());
            let mut cap = crate::platform::GuestLocal::<i32>::at_frame(0x10, 0x3C);
            let frac = call_u32x3_f32(
                crate::platform::rel(0x8066_01B0),
                ((timer_in.as_mut_ptr() as *mut i32)) as u32,
                crate::platform::rel(0x807E_6E48),
                ((cap.as_mut_ptr() as *mut i32)) as u32,
            );

            // observed: `0x8065C210` returns the blend of its two inputs in `f1`,
            // which the next call takes; neither input is written.
            let blend = crate::platform::guest_fn!(crate::platform::rel(0x8065_C210u32), fn(f32, u32, u32) -> f32);
            let value = blend(frac, (this + DaBossKoopaDemo::OFFSET_UNK_9C2C) as u32, (this + DaBossKoopaDemo::OFFSET_DISP_9C30) as u32);
            call_f32_u32(0x800E_7DE0, value, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
            let value = blend(frac, (this + DaBossKoopaDemo::OFFSET_UNK_9C34) as u32, (this + DaBossKoopaDemo::OFFSET_DISP_9C38) as u32);
            call_f32_u32(0x800E_7ED0, value, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
            let value = blend(frac, (this + DaBossKoopaDemo::OFFSET_UNK_9C44) as u32, (this + DaBossKoopaDemo::OFFSET_DISP_9C48) as u32);
            call_f32_u32(0x800E_80C0, value, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);

            let p101 = abi_call2!(0x8016_2D50, 0x101, 0) as usize;
            let below = DaBossKoopaDemo::at(this).unk_3d0() < *cap;
            let mut active_low = false;
            if !below {
                let controller =
                    abi_call1!(ptr_at((DBaseActor::at(p101).unk_394() as usize) + 0x28), p101 + DBaseActor::OFFSET_UNK_394) as usize;
                let action =
                    abi_call2!(ptr_at(ptr_at(controller) + 0x14), controller, crate::platform::rel(0x80C6_EE4Cu32));
                active_low = action != 0 && (DBaseActor::at(p101).unk_778().to_bits() as i32) < 1;
            }
            // observed: `hold` keeps the state alive; the trailing byte forces
            // the teardown, which is the `skip` arm of both paths.
            let end_early = if below { !skip } else { active_low && !skip };
            if end_early {
                return;
            }

            abi_call1!(0x800D_8A80, effects);
            call_f32_u32(0x800E_7DE0, DaBossKoopaDemo::at(this).disp_9c30(), (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
            call_f32_u32(0x800E_7ED0, DaBossKoopaDemo::at(this).disp_9c38(), (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
            call_f32_u32(0x800E_80C0, DaBossKoopaDemo::at(this).disp_9c48(), (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
            if skip {
                // observed 0x80660160: same `r3` hand-off from `0x80162D50`.
                let spawned = abi_call2!(0x8016_2D50, 0x102, 0);
                platform::call1(0x8016_2510, spawned);
            }
            let finish = ptr_at(ptr_at(this + DActorState::OFFSET_STATE_MGR) + 0x18);
            abi_call2!(finish, this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8082_8E5Cu32));
        }
        _ => {}
    }
}

/// Swaps the two words at `*a` and `*b`.
///
/// # Original
/// - Ghidra: `FUN_8065e440` at `0x8065E440` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065e440_FUN_8065e440.c`
///
/// # Arguments
/// * `a` - first word location.
/// * `b` - second word location.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two loads and two stores that exchange the words.
///
/// # Safety
/// Both pointers must be valid, aligned and distinct or identical.
///
/// # Confidence
/// high - the four memory operations and `blr` are literal.
pub unsafe fn swap_words_8065e440(a: usize, b: usize) {
    let left = platform::read_u32(a);
    let right = platform::read_u32(b);
    platform::write_u32(a, right);
    platform::write_u32(b, left);
}

/// Clamps `t` to `[0.0, 1.0]` and maps it onto the fixed-point pair.
///
/// # Original
/// - Ghidra: `FUN_8065e460` at `0x8065E460` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065e460_FUN_8065e460.c`
///
/// # Arguments
/// * `t` - position in the window, compared as a double.
/// * `low` - address of the `s16` lower bound.
/// * `high` - address of the `s16` upper bound.
///
/// # Returns
/// `*low` when `t < 0.0`, `*high` when `t > 1.0`, otherwise
/// `(*low + (i32)((f32)t * (f32)(*high - *low)))` truncated to `s16` and
/// sign-extended, matching the `fctiwz`/`extsh` ladder.
///
/// # Side effects
/// None; pure reads.
///
/// # Safety
/// `low` and `high` must be readable halfwords.
///
/// # Confidence
/// high - the `0.0`/`1.0` bounds (`0x807C8AE8`/`0x807C8AF4`), the
/// `xoris 0x8000` signed-int ladder against `2^52 + 2^31` at `0x807C8AF8`,
/// the single-precision multiply and the final `extsh` are literal.
pub unsafe fn map_clamped_t_to_fixed_8065e460(t: f64, low: usize, high: usize) -> i32 {
    if t < platform::read_f32(crate::platform::rel(0x807C_8AE8)) as f64 {
        return platform::read_u16(low) as i16 as i32;
    }
    if t > platform::read_f32(crate::platform::rel(0x807C_8AF4)) as f64 {
        return platform::read_u16(high) as i16 as i32;
    }

    let from = platform::read_u16(low) as i16 as i32;
    let to = platform::read_u16(high) as i16 as i32;
    // observed: the `fmuls` rounds the double argument to single precision, so
    // the product is the f32 one even though Ghidra keeps `t` as a double.
    let span = (to - from) as f32;
    (from + (t as f32 * span) as i32) as i16 as i32
}

/// Normalises a sample inside a window: the inverse of [`clamp_and_lerp_floats_8065c210`].
///
/// # Original
/// - Ghidra: `FUN_8065e4e0` at `0x8065E4E0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065e4e0_FUN_8065e4e0.c`
///
/// # Arguments
/// * `value` - pointer to the sample to place in the window.
/// * `from` - pointer to the window start.
/// * `to` - pointer to the window end.
///
/// # Returns
/// `0.0` when the sample is at or before `from`, `1.0` when it is at or past
/// `to`, and `(value - from) / (to - from)` inside. The two `beq`-style `cror`
/// folds make the window inclusive at both ends; the same arithmetic serves the
/// inverted window (`from > to`), whose ladder returns the same three values.
///
/// # Side effects
/// None; all three pointers are only read.
///
/// # Safety
/// `value`, `from` and `to` must point to readable `f32` values.
///
/// # Confidence
/// high - the `fcmpu cr1` equality guard, both `fcmpo` + `cror` window tests and
/// the `fsubs`/`fdivs` pair are literal, and the `0x807C8AE8`/`0x807C8AF4`
/// constants are `0.0`/`1.0`. Ghidra's `double` return is the unprototyped-callee
/// guess; every return loads `f1` with an `f32`.
pub unsafe fn normalise_sample_in_window_8065e4e0(value: usize, from: usize, to: usize) -> f32 {
    let low = platform::read_f32(from);
    let high = platform::read_f32(to);

    if low == high {
        return platform::read_f32(crate::platform::rel(0x807C_8AE8));
    }

    let sample = platform::read_f32(value);
    if low < high {
        if sample <= low {
            return platform::read_f32(crate::platform::rel(0x807C_8AE8));
        }
        if sample >= high {
            return platform::read_f32(crate::platform::rel(0x807C_8AF4));
        }
        return (sample - low) / (high - low);
    }

    // observed: the `from > to` half repeats the same ladder with the two
    // comparisons swapped.
    if low <= sample {
        return platform::read_f32(crate::platform::rel(0x807C_8AE8));
    }
    if sample <= high {
        return platform::read_f32(crate::platform::rel(0x807C_8AF4));
    }
    (sample - low) / (high - low)
}

/// Snaps a target value onto the `[centre - radius, centre + radius]` window.
///
/// # Original
/// - Ghidra: `FUN_80660e00` at `0x80660E00` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80660e00_FUN_80660e00.c`
///
/// # Arguments
/// * `radius` - window half-width; its sign is discarded.
/// * `from` - pointer to the window centre.
/// * `to` - pointer to the target value.
///
/// # Returns
/// `*to` when it already lies inside the window (or when both values are equal),
/// otherwise the nearer window edge `*from + radius` / `*from - radius`.
///
/// # Side effects
/// None; both pointers are only read.
///
/// # Safety
/// `from` and `to` must point to readable `f32` values.
///
/// # Confidence
/// medium - the equality guard, the `fneg` absolute value, the two
/// `fcmpo`+`cror` edge tests and the selected edge are literal, but the export
/// mixes a `double` absolute-value/compare with `fadds`/`fsubs` arithmetic; the
/// body follows Ghidra's `(float)(...)` rounding for the two computed edges.
pub unsafe fn snap_to_window_80660e00(radius: f64, from: usize, to: usize) -> f32 {
    let centre = platform::read_f32(from);
    let target = platform::read_f32(to);

    if centre == target {
        return target;
    }

    // observed: `fcmpo` against 0x807C8AE8 followed by `fneg` is `fabs`.
    let radius = if radius < platform::read_f32(crate::platform::rel(0x807C_8AE8)) as f64 {
        -radius
    } else {
        radius
    };

    if centre < target {
        let high = (centre as f64 + radius) as f32;
        if target <= high {
            return target;
        }
        return high;
    }

    let low = (centre as f64 - radius) as f32;
    if low <= target {
        return target;
    }
    low
}

/// Returns where `*position` sits inside the integer window `[*low, *high]`.
///
/// Both directions are handled with the same shape: `0.0` when the window is
/// degenerate, when `position` is outside it, and - literally - when
/// `position == *high`; `1.0` when it overshoots the far end; otherwise the
/// signed ratio `(position - *low) / (*high - *low)` in single precision.
///
/// # Original
/// - Ghidra: `FUN_806601b0` at `0x806601B0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806601b0_FUN_806601b0.c`
///
/// # Arguments
/// * `position` - address of the `i32` being mapped.
/// * `low` - address of the window's `i32` lower bound.
/// * `high` - address of the window's `i32` upper bound.
///
/// # Returns
/// The clamped ratio as `f32` (in `f1`). Every other translated body reaches
/// this routine through `call_u32x3_f32(0x8066_01B0, position, low, high)`.
///
/// # Side effects
/// None; pure reads.
///
/// # Safety
/// All three addresses must point at readable `i32` values.
///
/// # Confidence
/// high - the four-way branch, the `0.0`/`1.0` constants at `0x807C8AE8`/
/// `0x807C8AF4` and the `xoris 0x8000` / `2^52 + 2^31` signed conversion are
/// literal. The export's `double` return is Ghidra's promotion; the raw result
/// is produced by `fdivs` into `f1`, and the `p == high` guard really does
/// return `0.0` rather than `1.0`.
pub unsafe fn window_ratio_806601b0(position: usize, low: usize, high: usize) -> f32 {
    let point = platform::read_i32(position);
    let from = platform::read_i32(low);
    let to = platform::read_i32(high);

    if from == to {
        return platform::read_f32(crate::platform::rel(0x807C_8AE8)); // 0.0
    }

    if from < to {
        if from < point {
            // observed 0x80660200 `bc 12,0`: `point == to` falls through to 1.0.
            if point < to {
                return (point - from) as f32 / (to - from) as f32;
            }
            return platform::read_f32(crate::platform::rel(0x807C_8AF4)); // 1.0
        }
        return 0.0;
    }

    if point < from {
        if to < point {
            return (point - from) as f32 / (to - from) as f32;
        }
        return platform::read_f32(crate::platform::rel(0x807C_8AF4)); // 1.0
    }
    0.0
}

/// Runs one frame of the `Wm_ob_*` rising-base controller while its state is
/// `0`, and latches state `1` when a player has fallen below the platform.
///
/// The body submits the moving anchor through `0x800E7E50` (twice via the
/// embedded `+0x9C20` sub-object), converts the anchor sample into a `0..1`
/// ratio with [`normalise_sample_in_window_8065e4e0`], maps that ratio onto the `s16` pair at
/// `0x807E6E42`/`0x807E6E44` (`127`, `0`) with [`map_clamped_t_to_fixed_8065e460`] and posts the
/// result to the `0x8042A4A8` audio object as message `795`. In state `0` it
/// scans the four player slots: if any active player's `+0xAC` is above
/// `+0xAC + 800.0` it raises the platform through the `+0x3E0`/`+0x3D0`
/// handshake; when the flag byte at `0x807E72B4` is non-zero it first pulls
/// every player toward `(height + 800) - 0.25 * r`. Latching state `1` sorts
/// the active player indices at `+0x9CD4` (descending by `+0xAC`), seeds the
/// moving anchor (`+0x9C34`, `+0x9C38`, `+0x9C44`, `+0x9C48`), and raises the
/// `0x80429F10 + 0x15C` message cell. State `1` walks the `0x80162DB0(2, ...)`
/// list twice-deep and starts actors tagged `0x69`/`0x68`, then fans the stored
/// players back out along the `+0x9C38`/`+0x9C48` windows.
///
/// # Original
/// - Ghidra: `FUN_8065dd50` at `0x8065DD50` (1,772 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065dd50_FUN_8065dd50.c`
///
/// # Arguments
/// * `this` - controller: height `+0xAC`, width `+0xB0`, state `+0x3E0`,
///   timer `+0x3D0`, moving sub-object `+0x9C20`, ratio `+0x9CC4`, sorted
///   player list `+0x9CD0`/`+0x9CD4`, interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Numerous engine calls, one audio message, up to four per-player height
/// writes, the sorted index list, and the state transition.
///
/// # Safety
/// `this` must be the live controller; `this+0x9C20` must be a live
/// sub-object; `[0x80429D64]` must hold a message manager with a callable
/// `+0x2C` slot; `this+0x394` must hold the interface vtable.
///
/// # Confidence
/// medium - every constant (`800.0`/`-1520.0`/`0.5`/`1.0`/`0.25`/`0.75`/
/// `1088.0`/`240.0`/`96.0`/`960.0`/`2.0`/`2.5`/`5.0`/`0.1`) and every call
/// target is read out of the raw words, and the `fcmpo`/`bc` polarities were
/// re-derived from the bit fields (`fA` = bits 16-20, `fB` = bits 11-15,
/// `bc 4,n` branches when CR bit `n` is clear). The `0x800E7E2x`/`0x800E7E4x`/
/// `0x800E7E5x`/`0x800E7Exx` accessor contracts are not described by this REL,
/// so their roles stay `// unknown:`. The `0x802DCD58`/`0x802DCDA4` prologue and
/// epilogue are the `_savegpr`/`_restgpr` compiler helpers and are not emitted.
pub unsafe fn da_boss_koopa_demo_execute_state_ready(this: usize) {
    let moving = this + DaBossKoopaDemo::OFFSET_DISP_9C20;
    // observed: entry `lbz 0x3F4(r28)` + `neg`/`or`/`rlwinm` at 0x8065DD94
    let flag = platform::read_u8(crate::platform::rel(0x807E_72B4)) != 0;

    platform::in_frame(crate::platform::rel(0x8065_C100u32), || submit_position_record_8065c100(this));

    let height = DBaseActor::at(this as usize).pos().x();
    // unknown: 0x800E7E30(moving) returns one scalar of the moving anchor
    let half_a = f32_of_obj(0x800E_7E30, moving) * 0.5; // observed: 0x807C8AEC
    let near = (800.0 + height) - half_a; // observed: 0x807E72B0
    let half_b = f32_of_obj(0x800E_7E30, moving) * 0.5;
    let far = (-1520.0 + height) + half_b; // observed: 0x807E72A4
    let sample = call0_f32(0x800B_30C0); // unknown: sampled scalar

    let mut sample_box = crate::platform::GuestLocal::new( [sample]);
    let mut far_box = crate::platform::GuestLocal::new( [far]);
    let mut near_box = crate::platform::GuestLocal::new( [near]);
    let ratio = normalise_sample_in_window_8065e4e0(
        sample_box.as_mut_ptr() as usize,
        far_box.as_mut_ptr() as usize,
        near_box.as_mut_ptr() as usize,
    );
    DaBossKoopaDemo::at(this).set_unk_9cc4(ratio);
    // observed: low bound `127` at 0x807E6E42, high bound `0` at 0x807E6E44
    let volume = map_clamped_t_to_fixed_8065e460(ratio as f64, crate::platform::rel(0x807E_6E42), crate::platform::rel(0x807E_6E44));
    abi_call2!(
        0x8019_C510,
        platform::read_u32(0x8042_A4A8),
        volume as i32 as u32
    );

    // observed: message 795 to the `0x80439D64` singleton, value truncated to
    // the low halfword (`fctiwz` + `extsh`).
    let top = abi_call2!(0x8016_2D50, 0x21, 0) as usize;
    let offset = (call0_f32(0x800B_30C0) - RecResultOf80162d50BossKoopaDemo::at(top).unk_ac()) as i32 as i16;
    let singleton = platform::read_u32(0x8042_9D64) as usize;
    let slot = object_method(singleton, 0x2C);
    abi_call4!(slot, singleton, 795, offset as i32 as u32, 0);

    let state = DaBossKoopaDemo::at(this).unk_3e0() as u32;
    if state == 0 {
        // observed: `fcmpo f0,f28` + `bc 4,1` keeps the flag only when the
        // actor height is strictly above `+0xAC + 800.0`.
        let limit = DBaseActor::at(this as usize).pos().x() + 800.0;
        let mut found = false;
        let mut index = 0u32;
        while index < 4 {
            if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                let actor = platform::call1(0x8005_F900, index) as usize;
                if limit < DBaseActor::at(actor).pos().x() {
                    found = true;
                    break;
                }
            }
            index += 1;
        }

        if flag {
            let mut slot_index = 0u32;
            while slot_index < 4 {
                if platform::read_u8(0x8042_9CA8) & ((1u64 << ((slot_index & 0xFF) & 63)) as u8) != 0 {
                    let actor = platform::call1(0x8005_F900, slot_index) as usize;
                    let target = limit - 0.25 * f32_of_obj(0x800E_7E30, moving); // observed: 0x807C8B18
                    let height = DBaseActor::at(actor).pos().x();
                    if height < target {
                        // observed: the `else` arm re-reads 0x800E7E30
                        let snap = limit - 0.25 * f32_of_obj(0x800E_7E30, moving);
                        DBaseActor::at(actor).pos().set_x(snap);
                    } else {
                        DBaseActor::at(actor).pos().set_x(height + 1.0); // observed: 0x807C8AF4
                    }
                    let lift = DBaseActor::at(actor).pos().x()
                        - 0.75 * f32_of_obj(0x800E_7E30, moving); // observed: 0x807C8B1C
                    call_f32_u32(0x800E_7ED0, lift, moving as u32);
                }
                slot_index += 1;
            }
        }

        if found {
            abi_call2!(0x8006_A730, 0x19, 0);
            abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
            platform::write_u8(platform::read_u32(0x8042_A070) as usize + 0xC, 1);
            DaBossKoopaDemo::at(this).set_unk_9cd0(0);

            let mut index = 0u32;
            while index < 4 {
                if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                    let actor = platform::call1(0x8005_F900, index) as usize;
                    abi_call2!(0x8005_6C70, actor, 0x73);
                    let count = DaBossKoopaDemo::at(this).unk_9cd0() as usize;
                    platform::write_u32(
                        this + count * 4 + 0x9CD4,
                        FBase::at(actor).params() & 0xF,
                    );
                    DaBossKoopaDemo::at(this).set_unk_9cd0((count as u32) + 1);
                }
                index += 1;
            }

            // observed: selection sort, swap when `height[j] < height[i]`
            // (`fcmpo f0,f1` with fA = outer, fB = inner, `bc 4,0`).
            let count = DaBossKoopaDemo::at(this).unk_9cd0() as i32;
            let mut outer = 0i32;
            while outer < count {
                let left = platform::call1(
                    0x8005_F900,
                    DaBossKoopaDemo::at(this).unk_9cd4_list(outer as usize),
                ) as usize;
                let left_height = DBaseActor::at(left).pos().x();
                let mut inner = outer + 1;
                while inner < count {
                    let right = platform::call1(
                        0x8005_F900,
                        DaBossKoopaDemo::at(this).unk_9cd4_list(inner as usize),
                    ) as usize;
                    if left_height < DBaseActor::at(right).pos().x() {
                        swap_words_8065e440(
                            this + outer as usize * 4 + 0x9CD4,
                            this + inner as usize * 4 + 0x9CD4,
                        );
                    }
                    inner += 1;
                }
                outer += 1;
            }

            DaBossKoopaDemo::at(this).set_unk_9c34(f32_of_obj(0x800E_7EE0, moving));
            let half = f32_of_obj(0x800E_7E30, moving) * 0.5;
            DaBossKoopaDemo::at(this).set_disp_9c38(1088.0 + (DBaseActor::at(this as usize).pos().x() - half));
            DaBossKoopaDemo::at(this).set_unk_9c44(f32_of_obj(0x800E_80D0, moving));
            DaBossKoopaDemo::at(this).set_disp_9c48(DBaseActor::at(this as usize).pos().y() + 240.0);
            platform::write_u32(platform::read_u32(0x8042_9F10) as usize + 0x15C, 1);
            DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
            DaBossKoopaDemo::at(this).set_unk_3e0(1);
        }
    } else if state == 1 {
        let mut object = abi_call2!(0x8016_2DB0, 2, 0) as usize;
        while object != 0 {
            let kind = RecResultOf80162db0BossKoopaDemo::at(object).unk_8();
            if kind == 0x69 {
                // observed: `iVar6 != -0x1ec` is the `addic. r3,r20,0x1ec` test.
                if RecResultOf80162db0BossKoopaDemo::at(object).unk_408() == 0
                    && object != 0xFFFF_FE14
                    && platform::call1(0x8007_0CB0, (object + RecResultOf80162db0BossKoopaDemo::OFFSET_UNK_1EC) as u32) != 0 // observed: r3 = r20 + 0x1EC
                {
                    abi_call1!(0x8004_0EC0, object);
                }
            } else if kind == 0x68
                && RecResultOf80162db0BossKoopaDemo::at(object).unk_3d4() == 0
                && object != 0xFFFF_FE14
                && platform::call1(0x8007_0CB0, (object + RecResultOf80162db0BossKoopaDemo::OFFSET_UNK_1EC) as u32) != 0
            {
                abi_call1!(0x8012_3A00, object);
                RecResultOf80162db0BossKoopaDemo::at(object).set_unk_3d4(1);
            }
            object = abi_call2!(0x8016_2DB0, 2, object) as usize;
        }

        // observed: `f1 = +0x9C38` with `f2 = 2.0`, then `+0x9C48` with `0.5`
        let window_a = call_f32x2_u32(
            0x800E_7E50,
            DaBossKoopaDemo::at(this).disp_9c38(),
            2.0, // observed: 0x807E72BC
            moving as u32,
        );
        let window_b = call_f32x2_u32(
            0x800E_8030,
            DaBossKoopaDemo::at(this).disp_9c48(),
            0.5, // observed: 0x807E72C4
            moving as u32,
        );

        let count = DaBossKoopaDemo::at(this).unk_9cd0() as usize;
        let step = 96.0 / (count as f32 + 1.0); // observed: 0x807E72D8
        let top = (DBaseActor::at(this as usize).pos().x() + 48.0) + 960.0; // observed: 0x807E72C8
        let mut holding = true;
        let mut index = 0usize;
        while index < count {
            let actor = platform::call1(
                0x8005_F900,
                DaBossKoopaDemo::at(this).unk_9cd4_list(index),
            ) as usize;
            if DaPlBase::at(actor).flags_10d4() & 1 != 0 {
                let target = top - step * (index as f32 + 1.0);
                // observed: the "previous actor" read is `+0x9CD0 + 4*index`,
                // i.e. the entry one slot earlier in the sorted list.
                let mut factor = 1.0f32; // observed: 0x807C8AF4
                if index > 0 {
                    let previous = platform::call1(
                        0x8005_F900,
                        DaBossKoopaDemo::at(this).unk_9cd0_list(index),
                    ) as usize;
                    let delta =
                        DBaseActor::at(previous).pos().x() - DBaseActor::at(actor).pos().x();
                    factor = 0.0; // observed: 0x807C8AE8
                    if 0.0 < delta {
                        factor = if step < delta {
                            (delta - step) / step
                        } else {
                            (step - delta) / step
                        };
                    }
                }
                let mut rate = crate::platform::GuestLocal::new( [factor * 2.5]); // observed: 0x807E72CC
                if 5.0 < rate[0] {
                    rate[0] = 5.0; // observed: 0x807E72D0
                }
                if DBaseActor::at(actor).pos().x() < target {
                    // observed: `fcmpo f1(height),f0(local_84)` + `bc 4,0`;
                    // 0.1 is 0x807E72D4, `to` is the clamped rate slot.
                    let value = clamp_and_lerp_floats_8065c210(
                        0.1,
                        actor + DBaseActor::OFFSET_SPEED,
                        rate.as_mut_ptr() as usize,
                    );
                    let mut near = crate::platform::GuestLocal::new( [target]);
                    let mut out = crate::platform::GuestLocal::new( [value]);
                    abi_call3!(
                        0x8005_2080,
                        actor,
                        near.as_mut_ptr(),
                        out.as_mut_ptr()
                    );
                    holding = false;
                }
            }
            index += 1;
        }

        if window_a != 0 && window_b != 0 && holding {
            call_f32_u32(0x800E_7ED0, DaBossKoopaDemo::at(this).disp_9c38(), moving as u32);
            call_f32_u32(0x800E_80C0, DaBossKoopaDemo::at(this).disp_9c48(), moving as u32);
            let slot = object_method(this + DActorState::OFFSET_STATE_MGR, 0x18);
            abi_call2!(slot, this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8082_8D5Cu32));
        }
    }
}

/// Runs one frame of the same rising-base controller in states `0`..`2`.
///
/// The body first normalises the four player slots (they must be alive, must
/// carry `+0x10D4 & 1` and must not carry `+0x10D8 & 2`) and marks the
/// `0x80429F10 + 0x15C` cell when every active slot answers `0x8004DB40(...,4)`.
/// State `0` then searches the `0x112` actor list for the nearest candidate
/// that answers interface `0x8082917C` and, after `30` frames without one,
/// walks the `0x101` actor's `0x80C6EDCC`/`0x80C6EE0C`/`0x80C6EF4C`/
/// `0x80C6EF8C` clips at `+0x778` to pick the entry animation before latching
/// state `1`. State `1` waits for the `+0x778 >= 4`/`>= 3`/`>= 3` clips, and
/// state `2` posts the `0x80828E1C` interface event after `90` frames when
/// `0x8005C9D0(0x80429C94)` answers non-zero.
///
/// # Original
/// - Ghidra: `FUN_8065f090` at `0x8065F090` (1,772 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065f090_FUN_8065f090.c`
///
/// # Arguments
/// * `this` - controller: state `+0x3E0`, timer `+0x3D0`, moving sub-object
///   `+0x9C20`, interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Player state calls, two `0x80162D50` lookups, between four and eight
/// interface queries, and the state transition.
///
/// # Safety
/// `this` must be live; the `0x101`/`0x112` lookups must return live actors;
/// `this+0x394` and every queried actor's `+0x394` must hold a valid vtable.
///
/// # Confidence
/// medium - all offsets, thresholds (`30`, `7`, `90`) and message ids are read
/// out of the raw words, and the two clip groups are exact complements: group
/// one tests `+0x778 < 1`/`< 4`/`< 3`/`< 3` while group two tests
/// `>= 4`/`>= 3`/`>= 3`. Ghidra drops the `r4` argument on the `+0x60`-vtable
/// slot `0xD4` calls; that argument is restored here. `0x8005C9D0`'s contract
/// and the clip ids' meanings stay `// unknown:`.
pub unsafe fn da_boss_koopa_demo_execute_state_fall(this: usize) {
    /// Runs the two-level interface query used by the state machine.
    ///
    /// # Safety
    /// `actor + 0x394` must hold a vtable whose `+0x28` entry returns a live
    /// secondary table with a callable `+0x14` entry.
    unsafe fn iface_query(actor: usize, id: u32) -> u32 {
        let slot = object_method(actor + DBaseActor::OFFSET_UNK_394, 0x28);
        let holder = abi_call1!(slot, actor + DBaseActor::OFFSET_UNK_394) as usize;
        let value_slot = object_method(holder, 0x14);
        abi_call2!(value_slot, holder, id)
    }

    /// Opens the `+0xFD8`-style actor-flag call at `+0x60` slot `0xD4`.
    ///
    /// # Safety
    /// `actor + 0x60` must hold a vtable with a callable `+0xD4` entry.
    unsafe fn set_clip(actor: usize, id: u32) {
        let slot = actor_method(actor, 0xD4);
        abi_call2!(slot, actor, id);
    }

    platform::in_frame(crate::platform::rel(0x8065_C100u32), || submit_position_record_8065c100(this));
    platform::in_frame(crate::platform::rel(0x8065_C260u32), || call_singleton_slot2c_id796_8065c260(this));

    let mut index = 0u32;
    while index < 4 {
        if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
            let actor = platform::call1(0x8005_F900, index) as usize;
            if DBaseActor::at(actor).unk_10d4() & 1 != 0
                && DBaseActor::at(actor).unk_10d8() & 2 == 0
            {
                if abi_call2!(0x8004_DB40, actor, 4) == 0 {
                    abi_call1!(0x8005_1E70, actor);
                } else {
                    if abi_call2!(0x8005_6CF0, actor, 0x5F) == 0 {
                        abi_call2!(0x8005_6C70, actor, 0x5F);
                    }
                    if abi_call2!(0x8005_6CF0, actor, 0x72) != 0 {
                        if DActor::at(actor).facing() != 1 {
                            abi_call2!(0x8005_1F30, actor, 1);
                        }
                        if abi_call2!(0x8005_2220, actor, 0x92) == 0 {
                            abi_call2!(0x8005_2170, actor, 0x92);
                        }
                    }
                }
            }
        }
        index += 1;
    }

    let mut all_alive = true;
    let mut probe = 0u32;
    while probe < 4 {
        if platform::read_u8(0x8042_9CA8) & ((1u64 << ((probe & 0xFF) & 63)) as u8) != 0 {
            let actor = platform::call1(0x8005_F900, probe) as usize;
            if abi_call2!(0x8004_DB40, actor, 4) == 0 {
                all_alive = false;
                break;
            }
        }
        probe += 1;
    }
    if all_alive {
        platform::write_u32(platform::read_u32(0x8042_9F10) as usize + 0x15C, 1);
    }

    let state = DaBossKoopaDemo::at(this).unk_3e0() as u32;
    if state == 0 {
        let mut best = 0usize;
        let mut cursor = 0u32;
        loop {
            cursor = abi_call2!(0x8016_2D50, 0x112, cursor);
            if cursor == 0 {
                break;
            }
            let object = cursor as usize;
            if iface_query(object, crate::platform::rel(0x8082_917C)) == 0
                && (best == 0
                    || RecDaBossKoopaDemoExecuteStateFallBest::at(best).unk_ac() < RecDaBossKoopaDemoExecuteStateFallObject::at(object).unk_ac())
            {
                best = object;
            }
        }

        if best == 0 {
            // observed: `DAT_807e72e8 = 30`
            if DaBossKoopaDemo::at(this).unk_3d0() >= 30 {
                let actor = abi_call2!(0x8016_2D50, 0x101, 0) as usize;
                let position = (DBaseActor::at(actor).unk_778().to_bits() as i32);
                let mut leave = iface_query(actor, crate::platform::rel(0x80C6_EDCC)) != 0 && position < 1;
                if !leave {
                    let mut branch_b = true;
                    let mut branch_c = true;
                    let mut decided = iface_query(actor, crate::platform::rel(0x80C6_EE0C)) != 0 && position < 4;
                    if !decided {
                        decided = iface_query(actor, crate::platform::rel(0x80C6_EF4C)) != 0 && position < 3;
                        if !decided {
                            branch_b = false;
                        }
                    }
                    if !branch_b {
                        decided = iface_query(actor, crate::platform::rel(0x80C6_EF8C)) != 0 && position < 3;
                        if !decided {
                            branch_c = false;
                        }
                    }
                    if !branch_c {
                        branch_c = true;
                        branch_b = true;
                        decided = iface_query(actor, crate::platform::rel(0x80C6_EE0C)) != 0 && position >= 4;
                        if !decided {
                            decided = iface_query(actor, crate::platform::rel(0x80C6_EF4C)) != 0 && position >= 3;
                            if !decided {
                                branch_b = false;
                            }
                        }
                        if !branch_b {
                            decided = iface_query(actor, crate::platform::rel(0x80C6_EF8C)) != 0 && position >= 3;
                            if !decided {
                                branch_c = false;
                            }
                        }
                        if !branch_c {
                            set_clip(actor, crate::platform::rel(0x80C6_EE0C));
                        }
                    }
                    DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                    DaBossKoopaDemo::at(this).set_unk_3e0(1);
                }
            }
        } else if DaBossKoopaDemo::at(this).unk_3d0() >= 7 {
            // observed: `DAT_807e72e4 = 7`
            let slot = object_method(best + RecDaBossKoopaDemoExecuteStateFallBest::OFFSET_UNK_394, 0x18);
            abi_call2!(slot, best + RecDaBossKoopaDemoExecuteStateFallBest::OFFSET_UNK_394, crate::platform::rel(0x8082_917Cu32));
            DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
        }
    } else if state == 1 {
        let actor = abi_call2!(0x8016_2D50, 0x101, 0) as usize;
        let position = (DBaseActor::at(actor).unk_778().to_bits() as i32);
        let mut branch_b = true;
        let mut branch_c = true;
        let mut decided = iface_query(actor, crate::platform::rel(0x80C6_EE0C)) != 0 && position >= 4;
        if !decided {
            decided = iface_query(actor, crate::platform::rel(0x80C6_EF4C)) != 0 && position >= 3;
            if !decided {
                branch_b = false;
            }
        }
        if !branch_b {
            decided = iface_query(actor, crate::platform::rel(0x80C6_EF8C)) != 0 && position >= 3;
            if !decided {
                branch_c = false;
            }
        }
        if branch_c {
            DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
            DaBossKoopaDemo::at(this).set_unk_3e0(2);
        }
    } else if state == 2 {
        // observed: `DAT_807e72ec = 90`
        if abi_call1!(0x8005_C9D0, platform::read_u32(0x8042_9C94)) != 0
            && DaBossKoopaDemo::at(this).unk_3d0() >= 90
        {
            let slot = object_method(this + DActorState::OFFSET_STATE_MGR, 0x18);
            abi_call2!(slot, this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8082_8E1Cu32));
        }
    }
}

/// The end of the final Bowser fight, one frame of its state machine.
///
/// The dispatch table at `0x807E6E74` covers states `0`, `2`, `3`, `4`, `5`,
/// `10`, `11`, `12`, `13`, `14`, `15`, `16`, `17`; states `1` and `6`..`9` share
/// the bare epilogue. State `0` drives the anchor down to
/// `+0xAC + 6208.0`, snaps the player slots onto it, normalises them, posts the
/// two-float record `(0x800E7E40 + 0.5*0x800E7E30, 0x800E80B0 - 0.5*0x800E7E20)`
/// through `0x801995A0` as message `0x5D6`, and on the `+0x778 > 3` branch seeds
/// `+0x9C2C`..`+0x9C48` from `0x800E7E20`/`0x800E7EE0`/`0x800E80D0` and latches
/// state `2`. State `2` walks the four slots onto the `-24/24/-48/48` ladder at
/// `0x807E73F0`, lerps the three axes for `0..425` frames, and latches state `3`
/// after `660`. States `3`..`17` are short gates that start the `0x101` actor's
/// clips (`0x80C6F230`, `0x80C6F270`, `0x80C6F2B0`, `0x80C6F2F0`), tag the
/// players with `0xC0`/`0x3F`, and finish with `0x80102260(8,2,0,5)`.
///
/// # Original
/// - Ghidra: `FUN_80661070` at `0x80661070` (3,432 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80661070_FUN_80661070.c`
///
/// # Arguments
/// * `this` - controller: height `+0xAC`, width `+0xB0`, state `+0x3E0`,
///   timer `+0x3D0`, moving sub-object `+0x9C20`, anchor cells
///   `+0x9C2C`..`+0x9C48`, gate `+0x9CCC`, interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Player-actor calls, the `0x101`/`0x103` clip dispatches, one posted
/// two-float record, and the state transitions.
///
/// # Safety
/// `this` must be live, `this+0x9C20` must be a live sub-object, `[0x80429D60]`
/// must be a sound-device handle, and every queried actor must hold valid
/// `+0x394`/`+0x60` vtables.
///
/// # Confidence
/// medium - the jump table was decoded from the ELF words and fixes the real
/// case set (state `1` and `6`..`9` are absent, `0x11` falls through to the
/// epilogue); every threshold (`0`, `90`, `475`, `660`, `30`, `200`) and float
/// (`6208.0`, `-144.0`, `224.0`, `1.8225`, `24.0`, `-24/24/-48/48`, `0.5`,
/// `-0.5`, `425`) was read from the REL. Two `rlwinm`/`xor`/`subf.` parity
/// tricks inside state `2` (signed `% 2`; the decoder once misprinted `xor` as
/// `xnor`): the player count's `-0.5` bias is taken on an *even* count, and the
/// zig-zag offset is `-k` for even `k` and `k+1` for odd `k`.
/// Ghidra also drops the float argument on the three `+0x9C2C`..`+0x9C48`
/// [`clamp_and_lerp_floats_8065c210`] calls and the `r4` flag on `0x80051F30`; both are restored
/// from the register state. The accessor contracts stay `// unknown:`.
pub unsafe fn da_boss_koopa_demo_execute_state_end(this: usize) {
    /// Runs the two-level interface query used by the state gates.
    ///
    /// # Safety
    /// `actor + 0x394` must hold a vtable whose `+0x28` entry returns a live
    /// secondary table with a callable `+0x14` entry.
    unsafe fn iface_query(actor: usize, id: u32) -> u32 {
        let slot = object_method(actor + DBaseActor::OFFSET_UNK_394, 0x28);
        let holder = abi_call1!(slot, actor + DBaseActor::OFFSET_UNK_394) as usize;
        let value_slot = object_method(holder, 0x14);
        abi_call2!(value_slot, holder, id)
    }

    /// Opens the `+0x60`-vtable slot `0xD4` clip call.
    ///
    /// # Safety
    /// `actor + 0x60` must hold a vtable with a callable `+0xD4` entry.
    unsafe fn set_clip(actor: usize, id: u32) {
        let slot = actor_method(actor, 0xD4);
        abi_call2!(slot, actor, id);
    }

    /// Counts the active player slots.
    ///
    /// # Safety
    /// Reads only the global activity mask at `0x80429CA8`.
    unsafe fn active_players() -> u32 {
        let mask = platform::read_u8(0x8042_9CA8);
        let mut count = 0u32;
        for bit in 0..4 {
            if mask & (1 << bit) != 0 {
                count += 1;
            }
        }
        count
    }

    /// Whether all active players answer the `0x8004DB40(...,4)` probe.
    ///
    /// # Safety
    /// The active slots must hold live actors.
    unsafe fn all_ready() -> bool {
        let mut ready = true;
        let mut index = 0u32;
        while index < 4 {
            if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                let actor = platform::call1(0x8005_F900, index) as usize;
                if abi_call2!(0x8004_DB40, actor, 4) == 0 {
                    ready = false;
                    break;
                }
            }
            index += 1;
        }
        ready
    }

    let moving = this + DaBossKoopaDemo::OFFSET_DISP_9C20;
    let state = DaBossKoopaDemo::at(this).unk_3e0() as u32;

    match state {
        0 => {
            // observed: `f1 = 6208.0 + (+0xAC - 0x800E7E30)`, `f2 = 1.0`
            let height = DBaseActor::at(this as usize).pos().x();
            let near = 6208.0 + (height - f32_of_obj(0x800E_7E30, moving)); // observed: 0x807E73DC
            call_f32x2_u32(0x800E_7E50, near, 1.0, moving as u32);
            call_f32x2_u32(0x800E_7F90, 0.0, 1.0, moving as u32);

            let mut index = 0u32;
            while index < 4 {
                if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                    let actor = platform::call1(0x8005_F900, index) as usize;
                    if DBaseActor::at(actor).unk_10d4() & 1 != 0
                        && DBaseActor::at(actor).unk_10d8() & 2 == 0
                    {
                        if abi_call2!(0x8004_DB40, actor, 4) == 0 {
                            abi_call1!(0x8005_1E70, actor);
                        } else {
                            if abi_call2!(0x8005_6CF0, actor, 0x5F) == 0 {
                                abi_call2!(0x8005_6C70, actor, 0x5F);
                            }
                            if abi_call2!(0x8005_6CF0, actor, 0x72) != 0 {
                                if DActor::at(actor).facing() != 1 {
                                    abi_call2!(0x8005_1F30, actor, 1);
                                }
                                if abi_call2!(0x8005_2220, actor, 0x92) == 0 {
                                    abi_call2!(0x8005_2170, actor, 0x92);
                                }
                            }
                        }
                    }
                }
                index += 1;
            }

            if all_ready() {
                platform::write_u32(platform::read_u32(0x8042_9F10) as usize + 0x15C, 2);
            }

            platform::in_frame(crate::platform::rel(0x8065_C100u32), || {
                submit_position_record_8065c100(this)
            });

            let actor = abi_call2!(0x8016_2D50, 0x101, 0) as usize;
            let half_a = f32_of_obj(0x800E_7E20, moving) * 0.5;
            let along = f32_of_obj(0x800E_80B0, moving) - half_a;
            let half_b = f32_of_obj(0x800E_7E30, moving) * 0.5;
            let across = f32_of_obj(0x800E_7E40, moving) + half_b;
            let flagged = iface_query(actor, crate::platform::rel(0x80C6_EF0C)) != 0
                && (DBaseActor::at(actor).unk_778().to_bits() as i32) < 4;
            let pair = crate::platform::GuestLocal::at_frame(0x28, [across, along]);
            let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 8]);
            let sound_object = platform::read_u32(0x8042_9D60);
            let sound_actor_id = platform::read_u32(this);
            abi_call2!(0x8006_A3F0, record.as_mut_ptr(), pair.as_ptr());
            abi_call6!(
                0x8019_95A0,
                sound_object,
                0x5D6,
                sound_actor_id,
                record.as_ptr(),
                flagged as u32,
                0
            );

            let committed = iface_query(actor, crate::platform::rel(0x80C6_EF0C)) != 0
                && (DBaseActor::at(actor).unk_778().to_bits() as i32) > 3;
            if committed {
                let flags = DBaseActor::at(actor).flags_120();
                DBaseActor::at(actor).set_flags_120(flags & 0xFFFF_FFF7);
                abi_call1!(0x8016_2510, actor);
                abi_call1!(0x800D_8A80, platform::read_u32(0x8042_A008));

                let target = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
                DaBossKoopaDemo::at(this).set_unk_9c2c(f32_of_obj(0x800E_7E20, moving));
                DaBossKoopaDemo::at(this).set_disp_9c30(224.0); // observed: 0x807C8B34
                DaBossKoopaDemo::at(this).set_unk_9c34(f32_of_obj(0x800E_7EE0, moving));
                let span = DaBossKoopaDemo::at(this).disp_9c30();
                DaBossKoopaDemo::at(this).set_disp_9c38(DBaseActor::at(target).pos().x()
                        - 0.5 * (1.8225 * span));
                DaBossKoopaDemo::at(this).set_unk_9c44(f32_of_obj(0x800E_80D0, moving));
                DaBossKoopaDemo::at(this).set_disp_9c48(-144.0 + (DBaseActor::at(this as usize).pos().y() + span));

                abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
                platform::write_u32(platform::read_u32(0x8042_9F10) as usize + 0x15C, 2);
                let mut index = 0u32;
                while index < 4 {
                    if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                        let player = platform::call1(0x8005_F900, index) as usize;
                        abi_call2!(0x8005_6CB0, player, 0x5F);
                    }
                    index += 1;
                }
                abi_call2!(0x8019_C250, platform::read_u32(0x8042_A4A8), 4);
                platform::call0(0x8010_2220);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(2);
            }
        }
        2 => {
            let count = active_players();
            let mut holding = true;
            if DaBossKoopaDemo::at(this).unk_3d0()
                >= platform::read_i32(crate::platform::rel(0x807E_73B8))
            {
                // observed: parity trick at 0x80661540 (`xor`/`subf.` is the
                // signed `count % 2`, `bne` = odd): the `-0.5` bias
                // (`0x807C8B38`) is taken on an even count, `0.0` on an odd one.
                let bias = if count & 1 == 0 { -0.5f32 } else { 0.0f32 };
                let target = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
                let mut active = 0u32;
                let mut slot = 0u32;
                while slot < 4 {
                    if platform::read_u8(0x8042_9CA8) & ((1u64 << ((slot & 0xFF) & 63)) as u8) != 0 {
                        let actor = platform::call1(0x8005_F900, slot) as usize;
                        // observed: zig-zag (`xor`/`subf.` at 0x806615B8, `bne` =
                        // odd): `-k` for even `k` (`neg`), `k+1` for odd.
                        let step = if active & 1 == 0 {
                            -(active as f32)
                        } else {
                            (active + 1) as f32
                        };
                        let offset =
                            24.0 * (0.5 * step + bias); // observed: 0x807E73C4, 0x807C8AEC
                        let target_height = DBaseActor::at(target).pos().x();
                        let mut near =
                            crate::platform::GuestLocal::at_frame(0x10, [offset + target_height]);
                        let mut door = crate::platform::GuestLocal::at_frame(0x1c, [1.0f32]); // observed: 0x807E7400
                        if DBaseActor::at(actor).pos().x() == near[0] {
                            if abi_call2!(0x8005_6CF0, actor, 0x24) == 0 {
                                abi_call2!(0x8005_2170, actor, 0);
                                abi_call2!(0x8005_6C70, actor, 0x24);
                            }
                        } else {
                            abi_call3!(
                                0x8005_2080,
                                actor,
                                near.as_mut_ptr(),
                                door.as_mut_ptr()
                            );
                            holding = false;
                        }
                        active += 1;
                    }
                    slot += 1;
                }

            }
            // The branch at 0x8066153C skips player movement only.
            let mut position =
                crate::platform::GuestLocal::at_frame(0xc, [DaBossKoopaDemo::at(this).unk_3d0()]);
            let mut high = crate::platform::GuestLocal::at_frame(
                0x18,
                [platform::read_i32(crate::platform::rel(0x807E_73E4))],
            );
            let t = window_ratio_806601b0(
                position.as_mut_ptr() as usize,
                crate::platform::rel(0x807E_6E70), // observed: 0
                high.as_mut_ptr() as usize,
            );
            let x = clamp_and_lerp_floats_8065c210(
                t,
                this + DaBossKoopaDemo::OFFSET_UNK_9C2C,
                this + DaBossKoopaDemo::OFFSET_DISP_9C30,
            );
            call_f32_u32(0x800E_7DE0, x, moving as u32);
            let y = clamp_and_lerp_floats_8065c210(
                t,
                this + DaBossKoopaDemo::OFFSET_UNK_9C34,
                this + DaBossKoopaDemo::OFFSET_DISP_9C38,
            );
            call_f32_u32(0x800E_7ED0, y, moving as u32);
            let z = clamp_and_lerp_floats_8065c210(
                t,
                this + DaBossKoopaDemo::OFFSET_UNK_9C44,
                this + DaBossKoopaDemo::OFFSET_DISP_9C48,
            );
            call_f32_u32(0x800E_80C0, z, moving as u32);

            let threshold = if count > 1 {
                platform::read_i32(crate::platform::rel(0x807E_73C0)) // observed: 475
            } else {
                platform::read_i32(crate::platform::rel(0x807E_73BC)) // observed: 475
            };
            if DaBossKoopaDemo::at(this).unk_3d0() == threshold {
                abi_call2!(0x8005_CE50, platform::read_u32(0x8042_9C94), 5);
            }
            // observed: `DAT_807e73c8 = 660`
            if DaBossKoopaDemo::at(this).unk_3d0()
                >= platform::read_i32(crate::platform::rel(0x807E_73C8))
                && holding
            {
                call_f32_u32(
                    0x800E_7DE0,
                    DaBossKoopaDemo::at(this).disp_9c30(),
                    moving as u32,
                );
                call_f32_u32(
                    0x800E_7ED0,
                    DaBossKoopaDemo::at(this).disp_9c38(),
                    moving as u32,
                );
                call_f32_u32(
                    0x800E_80C0,
                    DaBossKoopaDemo::at(this).disp_9c48(),
                    moving as u32,
                );
                platform::write_u8(platform::read_u32(0x8042_9D48) as usize + 0xBCA, 1);
                platform::write_u8(platform::read_u32(0x8042_A328) as usize + 0x44C, 1);
                abi_call1!(0x8001_CDB0, this);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(3);
            }
        }
        3 => {
            if object_method(0x8042_A328, 0x444) as u32 == 0 {
                abi_call2!(0x8006_A730, 0x1B, 0);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(4);
            }
        }
        4 => {
            // observed: `DAT_807e73cc = 90`, and `0x80661854 and r5,r21,r5`
            // stores that 90 gated by the retired mask.
            if DaBossKoopaDemo::at(this).unk_3d0() >= 90 {
                let retired = abi_call2!(0x8001_CE60, this, 1);
                // observed: `neg`/`or`/`srawi 31` turns the result into a mask.
                let arm = if retired != 0 { 90u32 } else { 0 };
                DaBossKoopaDemo::at(this).set_unk_9ccc(arm as i32);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(12);
            }
        }
        5 => {
            // observed: `DAT_807e73d0 = 0`
            if DaBossKoopaDemo::at(this).unk_3d0() >= 0 {
                abi_call2!(0x8019_BC50, platform::read_u32(0x8042_A4A8), 1);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(14);
            }
        }
        10 => {
            // observed: `DAT_807e740c = 30`
            if DaBossKoopaDemo::at(this).unk_3d0() >= 30 {
                let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
                set_clip(actor, crate::platform::rel(0x80C6_F270));
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(11);
            }
        }
        11 => {
            let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
            let done = iface_query(actor, crate::platform::rel(0x80C6_F270)) != 0
                && DBaseActor::at(actor).unk_540() < 1;
            if !done {
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(5);
            }
        }
        12 => {
            if DaBossKoopaDemo::at(this).unk_9ccc() <= DaBossKoopaDemo::at(this).unk_3d0() {
                let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
                set_clip(actor, crate::platform::rel(0x80C6_F230));
                let flags = DBaseActor::at(actor).flags_120();
                DBaseActor::at(actor).set_flags_120(flags | 8);
                DActor::at(actor).set_unk_380(3);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(13);
            }
        }
        13 => {
            let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
            let anchor_height = DBaseActor::at(actor).pos().x();
            let mut holding = true;
            let mut active = 0u32;
            let mut slot = 0u32;
            while slot < 4 {
                if platform::read_u8(0x8042_9CA8) & ((1u64 << ((slot & 0xFF) & 63)) as u8) != 0 {
                    let player = platform::call1(0x8005_F900, slot) as usize;
                    // observed: the ladder at 0x807E73F0 is [-24, 24, -48, 48]
                    let offset = platform::read_f32(crate::platform::rel(0x807E_73F0) + active as usize * 4);
                    if DBaseActor::at(player).pos().x() == offset + anchor_height {
                        if abi_call2!(0x8005_6CF0, player, 0x24) != 0 {
                            abi_call2!(0x8005_6CB0, player, 0x24);
                            abi_call1!(0x8005_1FD0, player);
                        }
                        let facing = if offset >= 0.0 { 1u32 } else { 0u32 };
                        if facing != DActor::at(player).facing() as u32 {
                            abi_call2!(0x8005_1F30, player, facing);
                        }
                    } else {
                        let mut near = crate::platform::GuestLocal::at_frame(8, [offset + anchor_height]);
                        let mut door = crate::platform::GuestLocal::at_frame(0x14, [1.0f32]); // observed: 0x807E7400
                        abi_call3!(
                            0x8005_2080,
                            player,
                            near.as_mut_ptr(),
                            door.as_mut_ptr()
                        );
                        holding = false;
                    }
                    active += 1;
                }
                slot += 1;
            }
            if holding {
                let done = iface_query(actor, crate::platform::rel(0x80C6_F230)) != 0
                    && DBaseActor::at(actor).unk_540() < 1;
                if !done {
                    DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                    DaBossKoopaDemo::at(this).set_unk_3e0(10);
                }
            }
        }
        14 => {
            // observed: `DAT_807e73ec = 30`
            if DaBossKoopaDemo::at(this).unk_3d0() >= 30 {
                let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
                set_clip(actor, crate::platform::rel(0x80C6_F2B0));
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(15);
            }
        }
        15 => {
            let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
            let done = iface_query(actor, crate::platform::rel(0x80C6_F2B0)) != 0
                && DBaseActor::at(actor).unk_540() < 3;
            if !done {
                set_clip(actor, crate::platform::rel(0x80C6_F2F0));
                let flags = DBaseActor::at(actor).flags_120();
                DBaseActor::at(actor).set_flags_120(flags & 0xFFFF_FFF7);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(16);
            }
        }
        16 => {
            let actor = abi_call2!(0x8016_2D50, 0x103, 0) as usize;
            let done = iface_query(actor, crate::platform::rel(0x80C6_F2F0)) != 0
                && DBaseActor::at(actor).unk_540() < 7;
            if !done {
                let mut index = 0u32;
                while index < 4 {
                    if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                        let player = platform::call1(0x8005_F900, index) as usize;
                        abi_call2!(0x8005_6C70, player, 0xC0);
                        let slot =
                            actor_method(player, 0x434);
                        abi_call3!(slot, player, 0x3F, 0);
                    }
                    index += 1;
                }
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(17);
            }
        }
        17 => {
            let mut index = 0u32;
            while index < 4 {
                if platform::read_u8(0x8042_9CA8) & ((1u64 << ((index & 0xFF) & 63)) as u8) != 0 {
                    let player = platform::call1(0x8005_F900, index) as usize;
                    // observed: byte gate at 0x807E7408
                    if platform::read_u8(crate::platform::rel(0x807E_7408)) == 0 {
                        if call0_f32(0x800B_2EF0) < 0.5 {
                            abi_call2!(0x8005_E960, player + DaPlBase::OFFSET_UNK_EA4, 0x100);
                        }
                    } else {
                        abi_call2!(0x8005_2170, player, 0xAE);
                    }
                }
                index += 1;
            }
            // observed: `DAT_807e7404 = 200`
            if DaBossKoopaDemo::at(this).unk_3d0() >= 200 {
                abi_call4!(0x8010_2260, 8, 2, 0, 5);
                DaBossKoopaDemo::at(this).set_unk_3d0(0xFFFF_FFFFu32 as i32);
                DaBossKoopaDemo::at(this).set_unk_3e0(19);
            }
        }
        _ => {}
    }
}


/// Allocates `0x9CE8` bytes and builds the manager with its `+0x99E4` interface
/// and four inline arrays.
///
/// # Original
/// - Ghidra: `FUN_8065be80` at `0x8065BE80` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065be80_FUN_8065be80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Allocates heap memory, runs `0x80066FC0`, writes the class vtable
/// `0x807E7410` at `+0x60` and zero at `+0x3D8`, then builds four arrays:
/// `+0x99E4` (`0x114`-byte elements), `+0x9AF8` (`0x128`-byte elements),
/// `+0x9C20` (the `0x800E7BA0` block) and `+0x9C54` (four-byte elements).
///
/// # Safety
/// The allocator, the base constructor and the array builder `0x802DC9A0` must
/// be initialised.
///
/// # Confidence
/// medium - the size, vtable, array offsets, strides and counts are literal; the
/// element destructors `0x80641E50`/`teardown_object_vtable_80657200`/`0x80646C90` and the class
/// name are `// unknown:` role-wise.
pub unsafe fn da_boss_koopa_demo_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x9CE8) as usize;
    if object != 0 {
        // observed: `func_0x80066fc0()` prints no argument; the sibling
        // constructors pass the new object as `this`.
        abi_call1!(0x8006_6FC0, object);
        DaBossKoopaDemo::at(object).set_unk_3d8(0);
        platform::write_u32(object + DaBossKoopaDemo::OFFSET_VPTR, crate::platform::rel(0x807E_7410));
        // unknown: 0x802DC9A0 builds each inline array; every constructor,
        // destructor, stride and count below is literal.
        abi_call5!(
            0x802D_C9A0,
            object + DaBossKoopaDemo::OFFSET_UNK_99E4,
            crate::platform::rel(0x8064_1E10u32),
            crate::platform::rel(0x8064_1E50u32),
            0x114,
            1
        );
        abi_call5!(
            0x802D_C9A0,
            object + DaBossKoopaDemo::OFFSET_UNK_9AF8,
            crate::platform::rel(0x8065_BF50u32),
            crate::platform::rel(0x8065_7200u32),
            0x128,
            1
        );
        abi_call1!(0x800E_7BA0, object + DaBossKoopaDemo::OFFSET_DISP_9C20);
        abi_call5!(
            0x802D_C9A0,
            object + DaBossKoopaDemo::OFFSET_UNK_9C54,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            8
        );
    }
    object
}

/// Initialises one `0x128`-byte inline-array element.
///
/// # Original
/// - Ghidra: `FUN_8065bf50` at `0x8065BF50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bf50_FUN_8065bf50.c`
///
/// # Arguments
/// * `element` - writable element storage.
///
/// # Returns
/// `element`, matching the C's `return param_1`.
///
/// # Side effects
/// Runs `0x802D7AA0`, zeroes `+0x114`, `+0x118`, the two bytes at `+0x11C`,
/// `+0x120` and `+0x124`, and writes the vtable `0x80310ED8` at `+0`.
///
/// # Safety
/// `element` must be writable for `0x128` bytes.
///
/// # Confidence
/// high - every offset, the byte stores and the vtable are literal; the class
/// name is `// unknown:`.
pub unsafe fn init_inline_array_element_8065bf50(element: usize) -> usize {
    // observed: `func_0x802d7aa0()` prints no argument; the sibling element
    // constructors pass the element in `r3`.
    abi_call1!(0x802D_7AA0, element);
    Rec8065bf50Element::at(element).set_unk_114(0);
    Rec8065bf50Element::at(element).set_unk_118(0);
    Rec8065bf50Element::at(element).set_unk_11c(0);
    Rec8065bf50Element::at(element).set_unk_11d(0);
    Rec8065bf50Element::at(element).set_unk_120(0);
    Rec8065bf50Element::at(element).set_unk_124(0);
    Rec8065bf50Element::at(element).set_unk_0(0x8031_0ED8);
    element
}

/// Clamps a `0..1` parameter and lerps between two floats.
///
/// # Original
/// - Ghidra: `FUN_8065c210` at `0x8065C210` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c210_FUN_8065c210.c`
///
/// # Arguments
/// * `t` - interpolation parameter, compared against `0x807C8AE8` and
///   `0x807C8AF4`.
/// * `from` - pointer to the low value.
/// * `to` - pointer to the high value.
///
/// # Returns
/// `*from` when `t` is below the low bound, `*to` when above the high bound, and
/// `*from + t * (*to - *from)` otherwise.
///
/// # Side effects
/// None; both pointers are only read.
///
/// # Safety
/// `from` and `to` must point to readable `f32` values.
///
/// # Confidence
/// medium - the two bounds and the lerp are literal; the lerp is single
/// precision (`fsubs`/`fmuls`/`fadds`), and the role of the two bound
/// constants is `// inferred:` as `0`/`1`.
pub unsafe fn clamp_and_lerp_floats_8065c210(t: f32, from: usize, to: usize) -> f32 {
    if t < platform::read_f32(crate::platform::rel(0x807C_8AE8)) {
        return platform::read_f32(from);
    }
    if t > platform::read_f32(crate::platform::rel(0x807C_8AF4)) {
        return platform::read_f32(to);
    }
    // observed: `fsubs`, `fmuls`, `fadds`: each step rounds to single.
    let high = platform::read_f32(to);
    let low = platform::read_f32(from);
    low + t * (high - low)
}

/// Submits one three-float record through the object embedded at `+0x99E4`.
///
/// The y coordinate starts as `*(f32*)(this+0xAC) + 1088.0` and is raised to
/// `0x800E7E40(+0x9C20) + 0x800E7E30(+0x9C20) * 0.5` when that is larger. The
/// x coordinate is `0x8065C210(*(f32*)(this+0x9CC8), &-16.0, &0.0)` plus
/// `0x800E80B0(+0x9C20) - 0x800E7E20(+0x9C20)`. The z slot is `7100.0`.
///
/// # Original
/// - Ghidra: `FUN_8065c100` at `0x8065C100` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c100_FUN_8065c100.c`
///
/// # Arguments
/// * `this` - actor: base height `+0xAC`, moving sub-object `+0x9C20`, clamp
///   input `+0x9CC8`, embedded submit object `+0x99E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five scalar accessor calls and one virtual `+0xB0` dispatch.
///
/// # Safety
/// `this+0x9C20` must be a live sub-object and `this+0x99E4` must hold a valid
/// vtable with a callable `+0xB0` entry.
///
/// # Confidence
/// medium - every operand and all five calls are literal; the four
/// `0x800E7E2x`/`0x800E7E4x`/`0x800E80B0` contracts are not described by this
/// REL, so their roles stay `// unknown:`.
pub unsafe fn submit_position_record_8065c100(this: usize) {
    let moving = this + DaBossKoopaDemo::OFFSET_DISP_9C20;
    let base = DBaseActor::at(this).pos().x() + 1088.0; // observed: 0x807E6EEC
    // unknown: 0x800E7E30/0x800E7E40/0x800E7E20/0x800E80B0(this+0x9C20)
    let half = f32_of_obj(0x800E_7E30, moving) * 0.5; // observed: 0x807C8AEC
    let sum = f32_of_obj(0x800E_7E40, moving) + half;
    // observed: `bge` to the `fmr` keeps the base only when `sum < base`
    let y = if sum < base { base } else { sum };

    let a = f32_of_obj(0x800E_7E20, moving);
    let b = f32_of_obj(0x800E_80B0, moving);
    let x = call_f32_u32x2_f32(
        crate::platform::rel(0x8065_C210),
        DaBossKoopaDemo::at(this).unk_9cc8(),
        crate::platform::rel(0x807E_6EF0), // observed: -16.0 lerp bound
        crate::platform::rel(0x807E_6EF4), // observed: 0.0 lerp bound
    ) + (b - a);

    let record = crate::platform::GuestLocal::new( [y, x, 7100.0f32]); // observed: 7100.0 is 0x807C8AF0
    let receiver = this + DaBossKoopaDemo::OFFSET_UNK_99E4;
    let method = object_method(receiver, 0xB0);
    abi_call4!(
        method,
        receiver,
        record.as_ptr() as u32,
        0u32,
        0u32
    );
}

/// Raises message `796` while the moving sub-object is below a height ceiling.
///
/// The body returns unless `*(f32*)(this+0xAC)+1088.0 <= 0x800E7E40+0x800E7E30`
/// (the `cror 2,0,2` + `bne` pair branches when the left side is greater). It
/// then builds `(0x800E80B0 - 0x800E7E20*0.5 - (*(f32*)(this+0xB0)+96.0)) +
/// 0x800E7E20`, truncates it with `fctiwz`, sign-extends the low halfword and
/// passes it to virtual `+0x2C` of the `0x80439D64` singleton as message `796`.
///
/// # Original
/// - Ghidra: `FUN_8065c260` at `0x8065C260` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c260_FUN_8065c260.c`
///
/// # Arguments
/// * `this` - actor: height cells `+0xAC`/`+0xB0`, sub-object `+0x9C20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five accessor calls and one virtual message dispatch.
///
/// # Safety
/// `this+0x9C20` must be live and `[0x80439D64]` must hold a message manager
/// with a callable `+0x2C` slot.
///
/// # Confidence
/// medium - the gate polarities, all five float calls and the
/// `fctiwz`/`extsh` ladder are literal; the accessor contracts and message
/// `796`'s meaning are `// unknown:`.
pub unsafe fn call_singleton_slot2c_id796_8065c260(this: usize) {
    let moving = this + DaBossKoopaDemo::OFFSET_DISP_9C20;
    let base = DBaseActor::at(this).pos().x() + 1088.0; // observed: 0x807E6EEC
    let half = f32_of_obj(0x800E_7E30, moving);
    let ceiling = f32_of_obj(0x800E_7E40, moving) + half;
    // observed: `cror 2,0,2` then `bne` leaves only `base <= ceiling`
    if !(base <= ceiling) {
        return;
    }

    let height = DBaseActor::at(this).pos().y() + 96.0; // observed: 0x807E7368 (`42C00000`)
    let shrink = f32_of_obj(0x800E_7E20, moving) * 0.5; // observed: 0x807C8AEC
    let offset = f32_of_obj(0x800E_80B0, moving) - shrink;
    // observed: the second 0x800E7E20 call is live; its result is not the first
    let radius = f32_of_obj(0x800E_7E20, moving);
    let value = ((offset - height) + radius) as i32 as i16;

    let singleton = platform::read_u32(0x8042_9D64) as usize;
    let method = object_method(singleton, 0x2C);
    abi_call4!(method, singleton, 796u32, value as i32 as u32, 0u32);
}

/// Copies the slot-0 animation values into the manager's `+0x9C54` / `+0x9C74`
/// arrays and resets the `+0x9CC8` clamp input.
///
/// The resource context is fetched with `0x80164B70(0)`; the first table reads
/// five words from the track array (`R+0x0C`, 12-byte elements) at the indices
/// `{2, 3, 4, 5, 6}`, the second reads five floats through the node chain
/// `R+0x14 -> +0x8 -> [node] -> +0x44 -> [frame]` at `(3,15) (7,20) (9,25)
/// (15,30) (19,35)`.
///
/// # Original
/// - Ghidra: `FUN_8065c370` at `0x8065C370` (976 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c370_FUN_8065c370.c`
///
/// # Arguments
/// * `this` - the `0x9CE8` manager built by [`da_boss_koopa_demo_c_class_init`]; destinations
///   `+0x9C54` (five words), `+0x9C74` (five floats), `+0x9CC8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ten destination words plus `+0x9CC8`.
///
/// # Safety
/// `this` must be the live manager and `0x80164B70(0)` must return a resource
/// whose track and node arrays are initialised.
///
/// # Confidence
/// high - two counted copies over literal tables; the only callee is
/// `0x80164B70(0)`.
pub unsafe fn copy_anim_values_8065c370(this: usize) {
    let resource = abi_call1!(0x8016_4B70, 0u32) as usize;

    // observed: five track words, index array 0x807E6EFC with an 8-byte stride.
    let count = platform::read_i32(crate::platform::rel(0x807E_6EF8));
    for index in 0..count.max(0) as usize {
        // observed: the track pointer is re-read on every iteration.
        let track = RecResultOf80164b70BossKoopaDemo::at(resource).unk_c() as usize;
        let slot = platform::read_u32(crate::platform::rel(0x807E_6EFC) + index * 8) as usize;
        let word = platform::read_u32(track + slot * 12);
        platform::write_u32(this + DaBossKoopaDemo::OFFSET_UNK_9C54 + index * 4, word);
    }

    // observed: five node values, 12-byte records at 0x807E6F40.
    let count = platform::read_i32(crate::platform::rel(0x807E_6F3C));
    for index in 0..count.max(0) as usize {
        let nodes = object_method(resource + RecResultOf80164b70BossKoopaDemo::OFFSET_UNK_14, 8);
        let record = crate::platform::rel(0x807E_6F40) + index * 12;
        let node = platform::read_u16(record) as usize;
        let frame = (platform::read_u32(record + 4) & 0xFFFF) as usize;
        let node_pointer = platform::read_u32(nodes + node * 4) as usize;
        let values = Rec8065c370NodePointer::at(node_pointer).unk_44() as usize;
        platform::write_f32(
            this + DaBossKoopaDemo::OFFSET_UNK_9C74 + index * 4,
            platform::read_f32(values + frame * 4),
        );
    }

    DaBossKoopaDemo::at(this).set_unk_9cc8(platform::read_f32(crate::platform::rel(0x807C_8AE8))); // observed: 0.0
}

/// Collects every category-2 object within `radius` of `(x, y)` and dispatches it.
///
/// Walks the engine's category-2 object list with `0x80162DB0(2, node)`. For each
/// node it asks `0x8006CED0` for the world position, compares the square-rooted
/// 2D distance against `radius`, and then dispatches on the `u16` type id at `+8`:
/// type `0x200` is submitted as an effect at `z = 5500.0` and optionally copied to
/// the caller's array; type `0x19B` is poked through `0x8011EBB0` when its gate is
/// absent; type `0x33` reaches `0x800A0B30` when a named-flag lookup returns 0;
/// types `0x69` and `0x68` go to `0x80040EC0` and `0x80123A00`.
///
/// # Original
/// - Ghidra: `FUN_8065da00` at `0x8065DA00` (660 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065da00_FUN_8065da00.c`
///
/// # Arguments
/// * `x`, `y` - search centre (`f1`, `f2`).
/// * `radius` - acceptance radius (`f3`).
/// * `owner` - owner passed on to the type-`0x33` handler (`r3`).
/// * `max_out` - maximum number of 12-byte records to copy (`r4`).
/// * `out` - destination array, 12-byte stride (`r5`).
///
/// # Returns
/// The number of type-`0x200` objects accepted, not the number copied.
///
/// # Side effects
/// Runs the per-type handlers and copies up to `max_out` positions.
///
/// # Safety
/// `out` must have room for `max_out` 12-byte records; the object list must be
/// well formed.
///
/// # Confidence
/// medium - the distance test, the type ladder, the effect call and both vtable
/// chains are literal; the per-type handler contracts are named by address only.
/// `observed:` the `0x19B` gate calls `0x8011EBB0` only when `+0x60C == 0` **and**
/// the `+0x61C` chain is absent - the branch at `0x8065DBB4` skips the call when
/// the computed flag is non-zero. The wave-151 spec's Rust sketch inverts this,
/// and its prose ("a zero `+0x60C` with a zero `+0x61C+0x18` suppresses the
/// call") contradicts its own code; the raw words and the Ghidra export agree
/// with the form written here.
pub unsafe fn collect_category2_objects_8065da00(
    x: f32,
    y: f32,
    radius: f32,
    owner: usize,
    max_out: i32,
    mut out: usize,
) -> i32 {
    let z_const = platform::read_f32(crate::platform::rel(0x807C_8B0C));
    let mut count = 0i32;
    let mut node = abi_call2!(0x8016_2DB0, 2, 0) as usize;

    while node != 0 {
        let mut pos = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // unknown: 0x8006CED0 copies `node[+0xAC..+0xB4] + node[+0xD0..+0xD8]`
        // into the three-float out block.
        abi_call2!(0x8006_CED0, pos.as_mut_ptr() as usize, node);
        let dx = pos[0] - x;
        let dy = pos[1] - y;
        // unknown: 0x802E8868 is the engine square root; `frsp` narrows the
        // result before the compare.
        let d = f32_of_f32(0x802E_8868, dx * dx + dy * dy);
        // observed: `fcmpo` + `bgt` skips only when the distance is strictly
        // greater, so an unordered result falls through; `!(d > radius)` keeps
        // that behaviour.
        if !(d > radius) {
            let ty = RecResultOf80162db0BossKoopaDemo::at(node).unk_8();
            if ty == 0x200 {
                abi_call1!(0x8016_2510, node);
                // observed: (*(node+0x394) + 0x28)(node+0x394) then
                // (*(iface) + 0x14)(iface, 0x80B76630).
                let iface = vmethod0(node + RecResultOf80162db0BossKoopaDemo::OFFSET_UNK_394, 0x28) as usize;
                let hit = vmethod1(iface, 0x14, crate::platform::rel(0x80B7_6630));
                // observed: `neg`/`or`/`rlwinm ...,1,31,31` is a sign test, so a
                // zero result selects the `0x402` effect id.
                let id = if hit == 0 { 0x402u32 } else { 0x302u32 };
                let mut p = crate::platform::GuestLocal::new( [pos[0], pos[1], z_const]);
                abi_call4!(
                    0x8009_25F0,
                    platform::read_u32(0x8042_9EE8),
                    p.as_mut_ptr() as usize,
                    id,
                    0xFFFF_FFFF
                );
                if count < max_out {
                    let mut q = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call2!(0x8006_CED0, q.as_mut_ptr() as usize, node);
                    platform::write_f32(out, q[0]);
                    platform::write_f32(out + 4, q[1]);
                    platform::write_f32(out + 8, q[2]);
                }
                // observed: the cursor advances even when the copy was skipped.
                out += 12;
                count += 1;
            } else if ty == 0x19B {
                // observed: the call happens only on the "gate missing" path.
                if RecResultOf80162db0BossKoopaDemo::at(node).unk_60c() == 0 {
                    let gate = RecResultOf80162db0BossKoopaDemo::at(node).unk_61c() as usize;
                    let ok = gate != 0 && Rec8065da00Gate::at(gate).unk_18() != 0;
                    if !ok {
                        abi_call1!(0x8011_EBB0, node);
                    }
                }
            } else if ty == 0x33 {
                let iface = vmethod0(node + RecResultOf80162db0BossKoopaDemo::OFFSET_UNK_394, 0x28) as usize;
                let hit = vmethod1(iface, 0x14, 0x8035_8004);
                if hit == 0 {
                    abi_call3!(0x800A_0B30, node, owner, 0);
                }
            } else if ty == 0x69 {
                abi_call1!(0x8004_0EC0, node);
            } else if ty == 0x68 {
                abi_call1!(0x8012_3A00, node);
                RecResultOf80162db0BossKoopaDemo::at(node).set_unk_3d4(1);
            }
        }
        node = abi_call2!(0x8016_2DB0, 2, node) as usize;
    }
    count
}













/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065bfb0` at `0x8065BFB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bfb0_FUN_8065bfb0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065bfb0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065bfc0` at `0x8065BFC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bfc0_FUN_8065bfc0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065bfc0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065bfd0` at `0x8065BFD0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bfd0_FUN_8065bfd0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065bfd0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065bfe0` at `0x8065BFE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bfe0_FUN_8065bfe0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065bfe0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065bff0` at `0x8065BFF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065bff0_FUN_8065bff0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065bff0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_8065c000` at `0x8065C000` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c000_FUN_8065c000.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_8065c000() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8035_2670`.
///
/// # Original
/// - Ghidra: `FUN_80662700` at `0x80662700` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662700_FUN_80662700.c`
///
/// # Returns
/// `0x8035_2670`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80352670_80662700() -> u32 {
    0x8035_2670
}

/// Tail-calls `0x800FFF50` with the literal `7`.
///
/// # Original
/// - Ghidra: `FUN_8065dca0` at `0x8065DCA0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065dca0_FUN_8065dca0.c`
///
/// # Arguments
/// None; the body materialises `r3 = 7`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `0x800FFF50` must accept an integer id.
///
/// # Confidence
/// high - `li r3,7` and the tail `b` are literal; the callee stays
/// address-only.
pub unsafe fn forward_to_800fff50_8065dca0() -> u32 {
    abi_call1!(0x800F_FF50, 7)
}

/// Collects the objects the player just ran through and reports the total.
///
/// Runs the scene sweep `0x8065CB20` for the same six arguments, then the
/// `collect_category2_objects_8065da00` collector over the remaining capacity
/// (`max_out - taken`, `out + taken * 12`). The sum picks one of two interface
/// sounds: id `6` when the sum is five or more, and id `7` when it is negative
/// or zero. A positive sum also submits the player position through
/// `0x8006A3F0` and `0x80198C30` with event `0x5CE`.
///
/// # Original
/// - Ghidra: `FUN_8065c9a0` at `0x8065C9A0` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065c9a0_FUN_8065c9a0.c`
///
/// # Arguments
/// * `x`, `y` - sweep centre in world units (`f1`, `f2`).
/// * `radius` - acceptance radius (`f3`).
/// * `owner` - owner forwarded to both collectors (`r3`).
/// * `max_out` - record capacity (`r4`).
/// * `out` - destination array of 12-byte records (`r5`).
///
/// # Returns
/// The number of records produced by both collectors.
///
/// # Side effects
/// Plays interface sound `6` or `7` through `0x800D8C60` and may submit a 2-D
/// position event through `0x80198C30`.
///
/// # Safety
/// `out` must have room for `max_out` 12-byte records and the object list must be
/// well formed.
///
/// # Confidence
/// medium - the two collector calls, the 12-byte stride and the `5.0` split are
/// literal; `0x8065CB20` has no Rust body, so it is called by address with the
/// same register ABI it receives here (three `f32` plus `owner`/`max_out`/`out`),
/// using `call_f32x3_u32x4` with an unused trailing `r9`. `fcmpo total,5.0`
/// plus `bc 4,1` makes sound 6 the fall-through (`total > 5.0`) and sound 7 the
/// taken edge (`0 < total <= 5.0`) behind the `total > 0` check at `0x8065CA80`.
pub unsafe fn collect_objects_in_radius_8065c9a0(
    x: f32,
    y: f32,
    radius: f32,
    owner: usize,
    max_out: i32,
    out: usize,
) -> i32 {
    // unknown: 0x8065CB20 is a 3,788-byte scene sweep with no Rust body.
    let taken = call_f32x3_u32x4(
        crate::platform::rel(0x8065_CB20),
        x,
        y,
        radius,
        owner as u32,
        max_out as u32,
        out as u32,
        0,
    ) as i32;
    let copied = platform::in_frame(crate::platform::rel(0x8065_DA00u32), || collect_category2_objects_8065da00(
        x,
        y,
        radius,
        owner,
        max_out - taken,
        out + taken as usize * 0xC,
    ));
    let total = taken + copied;

    let manager = platform::read_u32(0x8042_A008);
    // observed: `fcmpo total,5.0` + `bc 4,1` at 0x8065CA5C falls through to
    // sound 6 when `total > 5.0`; the taken edge checks `total > 0` before
    // playing sound 7.
    if total as f32 > 5.0f32 {
        abi_call5!(0x800D_8C60, manager, 6, 1, 0, 0);
    } else if total > 0 {
        abi_call5!(0x800D_8C60, manager, 7, 1, 0, 0);
    }

    if total > 0 {
        let source = crate::platform::GuestLocal::new( [x, y]);
        let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
        // unknown: 0x8006A3F0 converts the two floats into the engine's 2-D
        // position record.
        // 0x8065CAB4: the sound object is loaded before the conversion.
        let sound = platform::read_u32(0x8042_9D60);
        abi_call2!(
            0x8006_A3F0,
            point.as_mut_ptr() as u32,
            source.as_ptr() as u32,
        );
        abi_call4!(
            0x8019_8C30,
            sound,
            0x5CE,
            point.as_mut_ptr() as u32,
            0,
        );
    }

    total
}

/// Destroys a callback state object and optionally frees it.
///
/// Same code as [`block_wind_tag_destroy_callback_state`]; the extra `cmpwi r3,0` pair is a compiler
/// artefact of the inlined null test, not a second guard.
///
/// # Original
/// - Ghidra: `FUN_806626a0` at `0x806626A0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806626a0_FUN_806626a0.c`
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
/// high - both call targets, the `beq` on `r3` and the `cmpwi cr7` free test
/// are literal.
pub unsafe fn destroy_callback_state_806626a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Compares the part of `name` after the first `:` with the object's own name.
///
/// `0x802E1C40` is `strchr` and `0x802E1AB4` is `strcmp` by their argument
/// shapes. The object's name comes from vtable slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_806628d0` at `0x806628D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806628d0_FUN_806628d0.c`
///
/// # Arguments
/// * `object` - object whose vtable provides the name through slot `+0x20`.
/// * `name` - NUL-terminated string to compare.
///
/// # Returns
/// `true` when both strings match after the first `:` of each.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable.
///
/// # Confidence
/// high - the words are byte-identical to the already-translated
/// [`compare_object_name_suffix_807449f0`] apart from the branch displacements, and every offset,
/// separator and comparison is literal.
pub unsafe fn compare_name_suffix_806628d0(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let own_name = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_806627f0` at `0x806627F0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806627f0_FUN_806627f0.c`
///
/// # Arguments
/// * `node` - head of a chain linked through `+0x30`.
///
/// # Returns
/// The node whose child answers the virtual query `+0xC` with a non-zero value.
/// Five probe/advance steps are unrolled; the fifth child is then handed to the
/// same function recursively and its answer is returned unchanged.
///
/// # Side effects
/// Only the virtual query calls; nothing is written.
///
/// # Safety
/// Every object on the chain must be live and expose vtable slot `+0xC`; the
/// recursion only terminates when the query answers non-zero.
///
/// # Confidence
/// medium - the five unrolled steps and the self-recursive tail are literal;
/// Ghidra drops the query's `this`, which is inferred to be the child object.
pub unsafe fn find_ancestor_with_child_806627f0(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec806627f0Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = Rec806627f0Current::at(current).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8066_27F0u32), || find_ancestor_with_child_806627f0(current))
}

/// Writes the manager's cached `+0x9C54` words and `+0x9C74` floats back into
/// the resource's track and node tables.
///
/// Gated on the byte at `0x807E7030`. For every entry of the `0x807E6EF8`-count
/// table it formats the 4-byte value of `+0x9C54 + index * 4` through
/// `0x8016AA70` (with the clamp input `+0x9CC8` and the `+0x807E6EFC` handle)
/// and stores it big-endian into the resource track record at
/// `[resource+0x0C] + handle * 12`. For every entry of the `0x807E6F3C`-count
/// table it lerps through [`clamp_and_lerp_floats_8065c210`] from `+0x9C74 + index * 4` to the
/// record's `+8` float and writes the result into
/// `[node+0x44] + frame * 4`.
///
/// # Original
/// - Ghidra: `FUN_8065c740` at `0x8065_C740` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8065c740_FUN_8065c740.c`
/// - Raw words: `bl 0x802DCD68` is `_savegpr_N`, so `r3` (`this`) survives;
///   `addis r26,r30,0x1` / `addi r26,r26,-25516` and `-25484` produce the
///   `+0x9C54` / `+0x9C74` bases while `r29`/`r30` keep `this+0x10000` for the
///   `-0x6338` (`+0x9CC8`) clamp load; `7c0321ee` is `stwbrx` (big-endian word
///   store) at `[resource+0x0C] + handle*12`; `rlwinm r0,r0,2,14,29` masks the
///   `+4` halfword of the 12-byte record as the frame index.
///
/// # Arguments
/// * `this` - the `0x9CE8` animation manager built by `da_boss_koopa_demo_c_class_init`; sources
///   `+0x9C54` (four-byte words), `+0x9C74` (floats), `+0x9CC8` (clamp input).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes into the live `0x80164B70(0)` resource tables and formats through
/// `0x8016AA70`.
///
/// # Safety
/// `this` must be the live manager, `0x807E7030` the "active" byte, and the
/// resource's track/node arrays large enough for every index.
///
/// # Confidence
/// high - the guard, both counted tables, the `0x9C54`/`0x9C74`/`0x9CC8`
/// offsets, the 12-byte record stride and the `stwbrx` big-endian word store
/// are literal and match the sibling [`copy_anim_values_8065c370`]. The role of the
/// `0x8016AA70` formatter is `// unknown:`; it is called with exactly four
/// arguments (that float plus three pointers) as the raw words show.
pub unsafe fn write_cached_anim_values_8065c740(this: usize) {
    if platform::read_u8(crate::platform::rel(0x807E_7030)) == 0 {
        return;
    }

    let resource = abi_call1!(0x8016_4B70, 0u32) as usize;

    // observed: the first table holds pairs of (destination slot, format handle).
    let count = platform::read_i32(crate::platform::rel(0x807E_6EF8));
    for index in 0..count.max(0) as usize {
        let mut packed = crate::platform::GuestLocal::at_frame(8, [0xFFFF_FFFFu32; 1]);
        call_f32_u32x3(
            0x8016_AA70,
            DaBossKoopaDemo::at(this).unk_9cc8(),
            packed.as_mut_ptr() as u32,
            (this + DaBossKoopaDemo::OFFSET_UNK_9C54 + index * 4) as u32,
            (crate::platform::rel(0x807E_6EFC) + index * 8 + 4) as u32,
        );
        let slot = platform::read_u32(crate::platform::rel(0x807E_6EFC) + index * 8) as usize;
        let track = RecResultOf80164b70BossKoopaDemo::at(resource).unk_c() as usize;
        platform::write_u32(track + slot * 12, packed[0]);
    }

    // observed: 12-byte records at 0x807E6F40: (node u16, frame in low half of word, lerp end f32).
    let count = platform::read_i32(crate::platform::rel(0x807E_6F3C));
    for index in 0..count.max(0) as usize {
        let record = crate::platform::rel(0x807E_6F40) + index * 12;
        let nodes = object_method(resource + RecResultOf80164b70BossKoopaDemo::OFFSET_UNK_14, 8);
        let node = platform::read_u16(record) as usize;
        let node_pointer = platform::read_u32(nodes + node * 4) as usize;
        let value = clamp_and_lerp_floats_8065c210(
            DaBossKoopaDemo::at(this).unk_9cc8(),
            this + DaBossKoopaDemo::OFFSET_UNK_9C74 + index * 4,
            record + 8,
        );
        let frame = (platform::read_u32(record + 4) & 0xFFFF) as usize;
        let values = Rec8065c740NodePointer::at(node_pointer).unk_44() as usize;
        platform::write_f32(values + frame * 4, value);
    }
}

/// Samples the tile grid around a point and emits nearby spawn positions.
///
/// The function works on a square `(2n+1)^2` grid where
/// `n = (int)(radius * 0.0625) + 3`. The first pass fills the grid's tile
/// words at `+0x1CE4` (layer 0) and `+0x2964` (layer 1) from the tile lookup
/// `0x800775A0`, stores the cell's world coordinates at `+0x3E4`/`+0x3E6`,
/// and maps both tile ids through the 12-byte records at `0x807E703C`
/// (43 entries) and `0x807E7240` (7 entries), keeping the animation bytes in
/// `+0x4EEC`/`+0x4EED`/`+0x4EEE` and presetting both variants to `0x296`.
///
/// When any layer-0 id survived (`!= 0`), a second pass scans the inner grid
/// for cells whose id is a tile in `0x2C0..0x300`, computes their distance to
/// `(x, y)` and, for every hit inside `radius`, hides the id words and raises
/// the neighbouring-edge bits in the eight flag arrays. Three follow-up
/// sweeps repair those edge bits with the same neighbour rules.
///
/// A third pass picks the concrete variant word for every cell: the table
/// record whose animation pair matches the cell is selected, with a
/// `0x800B2EF0` roll choosing between the cumulative `+4` delays capped at
/// `1.0`, and special cases patch the layer-1 variant for ids `0x17`/`0x19`/
/// `0x26` or from the fixed free-standing tables at `0x807E7081`/`0x807E70E1`
/// / `0x807E711D`/`0x807E71A1`/`0x807E723D`.
///
/// The final pass hands both layers to `0x80077860`, appends the world
/// position of every cell whose layer-0 variant is zero to `out` (12-byte
/// triples, `z = 0.0`), and, while the point is inside the camera rectangle
/// queried through `0x800E7E20`/`0x800E7E30`/`0x800E7E40`/`0x800E80B0` (with
/// the `64.0` margin), submits a `0x800`-flagged 3-float marker to
/// `0x800925F0`.
///
/// # Original
/// - Ghidra: `FUN_8065cb20` at `0x8065_CB20` (3788 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8065cb20_FUN_8065cb20.c`
/// - Raw words: the prologue is a `psq_st` register save (GQR0 is zero, so
///   the Ghidra dequantise block is dead); the constants were read out of the
///   REL as `0x807C8AF4=1.0`, `0x807C8B00=0.0625`, `0x807C8B04=8.0`,
///   `0x807C8B08=16.0`, `0x807C8B0C=5500.0`, `0x807E7034=64.0`,
///   `0x807E7294=0.5`, and the two `int <-> float` magics are
///   `0x807C8AF8=4503601774854144.0` / `0x807C8B10=4503599627370496.0`.
///   The emitted `z` is `0.0` (`0x807C8AE8`), the probe `z` is `5500.0`
///   (`0x807C8B0C`), and the `x`/`-y` conversions use the `0x4330` magic.
///
/// # Arguments
/// * `this` - stage grid owner; tile words `+0x1CE4`/`+0x2964`, variants
///   `+0x35E4`/`+0x4264`, coordinates `+0x3E4`/`+0x3E6`, flag arrays around
///   `+0x4EEC`, camera object `+0x9C20`.
/// * `max_out` - signed cap on how many triples may be stored.
/// * `out` - destination of `(x, y, z)` `f32` triples, stride `12`.
/// * `x`, `y` - world position being sampled.
/// * `radius` - acceptance distance for the marking pass, and (scaled by
///   `0.0625`) the grid half-size.
///
/// # Returns
/// Number of cells emitted (also counted beyond `max_out`); `0` when the
/// first pass found no layer-0 tile or the marking pass found nothing.
///
/// # Side effects
/// Fills the grid arrays, mutates the eight flag arrays, calls the tile
/// lookup `0x800775A0` (twice per cell), the random source `0x800B2EF0`, the
/// layer painter `0x80077860`, the camera queries and the marker submit
/// `0x800925F0`, and writes up to `max_out` triples.
///
/// # Safety
/// `this` must be the stage grid with all arrays live; `out` must have room
/// for `max_out` triples. `radius` is trusted (a negative/huge value makes
/// `n` non-positive, in which case the function returns `0`).
///
/// # Confidence
/// medium - every offset, loop bound, u16 truncation, `frsp`/`fctiwz`
/// truncation, table stride and constant is literal and was checked against
/// the raw words; the names of the engine calls and the exact meaning of the
/// flag bits are inferred from call shape. Two `psq` register-save blocks and
/// the Ghidra-only `ldexpf` dequantise noise are dead and omitted, and the
/// int-to-float magics were folded to `as f32` (round-to-nearest, identical
/// for the small/u16 values involved).
pub unsafe fn sample_tile_grid_8065cb20(
    this: usize,
    max_out: i32,
    out: usize,
    x: f32,
    y: f32,
    radius: f32,
) -> u32 {
    let scale = platform::read_f32(crate::platform::rel(0x807C_8B00)); // observed: 0.0625
    let half = platform::read_f32(crate::platform::rel(0x807C_8B04)); // observed: 8.0
    let step = platform::read_f32(crate::platform::rel(0x807C_8B08)); // observed: 16.0

    let base = (crate::rel_fill::fctiwz(radius * scale) as i32).wrapping_add(3);
    let n_i = base.wrapping_mul(2).wrapping_add(1);
    if n_i <= 0 {
        return 0;
    }
    let n = n_i as usize;
    let x0 = crate::rel_fill::fctiwz(x * scale) as i32;
    let y0 = crate::rel_fill::fctiwz(y * scale) as i32;

    // Pass 1: fill the grid.
    let mut found = false;
    for i in 0..n {
        let coord_row = this + i * 4;
        let cell_row = this + i * 2;
        let flag_row = this + i * 12;
        for j in 0..n {
            let coord = coord_row + j * 0xA0;
            let cell = cell_row + j * 0x50;
            let flag = flag_row + j * 0x1E0;

            // `fadds fctiwz` gives 8 + 16*(x - n) and -(16*(y - n) - 8).
            let col = x0.wrapping_add(j as i32).wrapping_sub(base);
            let row = y0.wrapping_add(i as i32).wrapping_sub(base);
            let gx = crate::rel_fill::fctiwz(half + step * col as f32);
            let gy = crate::rel_fill::fctiwz(-(step * row as f32 - half));
            platform::write_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4, gx as u16);
            platform::write_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6, gy as u16);

            let first = abi_call5!(
                0x8007_75A0,
                platform::read_u32(0x8042_9DD0),
                gx as u16 as u32,
                gy as u16 as u32,
                0,
                1
            ) as u16;
            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4, first);
            let second = abi_call5!(
                0x8007_75A0,
                platform::read_u32(0x8042_9DD0),
                platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4) as u32,
                platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6) as u32,
                1,
                1
            ) as u16;
            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964, second);

            if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4) == 0x1E {
                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4, 0);
            }
            if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4) != 0 {
                found = true;
            }

            platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC, 0);
            platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED, 0);
            for e in 0..43usize {
                let record = crate::platform::rel(0x807E_703C) + e * 12;
                if platform::read_u16(record) == platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4) {
                    platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC, platform::read_u8(record + 8));
                    platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED, platform::read_u8(record + 9));
                    break;
                }
            }
            platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE, 0);
            for e in 0..7usize {
                let record = crate::platform::rel(0x807E_7240) + e * 12;
                if platform::read_u16(record) == platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964) {
                    platform::write_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE, platform::read_u8(record + 8));
                    break;
                }
            }
            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4, 0x296);
            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, 0x296);
        }
    }
    if !found {
        return 0;
    }

    // Pass 2: mark cells close to (x, y) and propagate edge bits.
    let limit = base.wrapping_mul(2);
    let mut marked = false;
    if limit > 1 {
        for i in 1..(limit as usize) {
            for j in 1..(limit as usize) {
                let cell = this + i * 2 + j * 0x50;
                let coord = this + i * 4 + j * 0xA0;
                let flag = this + i * 12 + j * 0x1E0;
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4).wrapping_sub(0x2C0) >= 0x40 {
                    continue;
                }

                let cy = platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6) as f32;
                let cx = platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4) as f32;
                let dy = -cy - y;
                let dx = cx - x;
                let dist = call_f32_f32(0x802E_8868, dx * dx + dy * dy);
                if dist > radius {
                    continue;
                }

                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4, 0xFF);
                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4, 0);
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964) != 0 {
                    platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964, 0xFF);
                    platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, 0);
                }

                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4EF8,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EF8) | 4,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_50CC,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_50CC) | 8,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4EE0,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EE0) | 1,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4D0C,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4D0C) | 2,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4EF9,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EF9) | 6,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_50D9,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_50D9) | 0xC,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_50CD,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_50CD) | 9,
                );
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4EEE,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) | 0xA,
                );
                let roll = call_f32_0(0x800B_2EF0);
                let extra = if platform::read_f32(crate::platform::rel(0x807E_7294)) <= roll {
                    0
                } else {
                    4
                };
                platform::write_u8(
                    flag + DaBossKoopaDemo::OFFSET_UNK_4EEE,
                    platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) | extra,
                );
                marked = true;
            }
        }
    }
    if !marked {
        return 0;
    }

    // Pass 2b: repair edge bits with the four neighbour rules.
    if limit > 1 {
        for i in 1..(limit as usize) {
            for j in 1..(limit as usize) {
                let cell = this + i * 2 + j * 0x50;
                let flag = this + i * 12 + j * 0x1E0;
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4).wrapping_sub(0x2C0) >= 0x40 {
                    continue;
                }
                if platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) & 5 != 0 {
                    let a = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1D34);
                    if a == 0 || a == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 2,
                        );
                    }
                    let b = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94);
                    if b == 0 || b == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 8,
                        );
                    }
                }
                if platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) & 0xA != 0 {
                    let a = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE6);
                    if a == 0 || a == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 1,
                        );
                    }
                    let b = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE2);
                    if b == 0 || b == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 4,
                        );
                    }
                }
                if platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) & 5 != 0 {
                    let a = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1D34);
                    if a == 0 || a == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 2,
                        );
                    }
                    let b = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94);
                    if b == 0 || b == 0xFF {
                        platform::write_u8(
                            flag + DaBossKoopaDemo::OFFSET_UNK_4EEC,
                            platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) | 8,
                        );
                    }
                }
            }
        }

        for i in 1..(limit as usize) {
            for j in 1..(limit as usize) {
                let cell = this + i * 2 + j * 0x50;
                let flag = this + i * 12 + j * 0x1E0;
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4).wrapping_sub(0x2C0) >= 0x40 {
                    continue;
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE2) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE2) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EED,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED) | 6,
                    );
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C92) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C92) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EED,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED) | 0xC,
                    );
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EED,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED) | 9,
                    );
                }
            }
        }

        for i in 1..(limit as usize) {
            for j in 1..(limit as usize) {
                let cell = this + i * 2 + j * 0x50;
                let flag = this + i * 12 + j * 0x1E0;
                let id1 = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4);
                if id1 != 0 && id1 != 0xFF {
                    continue;
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964).wrapping_sub(0x280) >= 0x20
                    && platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964) != 0xFF
                {
                    continue;
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1D34) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1D34) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EEE,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) & 0xFD,
                    );
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE2) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE2) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EEE,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) & 0xFB,
                    );
                }
                if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94) == 0
                    || platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1C94) == 0xFF
                {
                    platform::write_u8(
                        flag + DaBossKoopaDemo::OFFSET_UNK_4EEE,
                        platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) & 0xF7,
                    );
                }
            }
        }
    }

    // Pass 3: choose the concrete variant words.
    let max_delay = platform::read_f32(crate::platform::rel(0x807C_8AF4)); // observed: 1.0
    for i in 0..n {
        for j in 0..n {
            let cell = this + i * 0x50 + j * 2;
            let flag = this + i * 12 + j * 0x1E0;
            let id1 = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4);

            if id1.wrapping_sub(0x2C0) >= 0x40 {
                // Layer 1 only exists for cells whose layer-0 id is empty.
                if id1 != 0 && id1 != 0xFF {
                    continue;
                }
                let id2 = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964);
                if id2.wrapping_sub(0x280) >= 0x20 && id2 != 0xFF {
                    continue;
                }
                let roll = call_f32_0(0x800B_2EF0);
                let mut best = 7usize;
                let mut acc = 0.0f32;
                for e in 0..7usize {
                    let record = crate::platform::rel(0x807E_7240) + e * 12;
                    if platform::read_u8(record + 8) != platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEE) {
                        continue;
                    }
                    if platform::read_u16(record) == id2 {
                        best = e;
                        break;
                    }
                    let prev = acc;
                    acc += platform::read_f32(record + 4);
                    if prev < roll && roll <= acc {
                        best = e;
                    }
                    if max_delay <= acc {
                        break;
                    }
                }
                if best < 7 {
                    let record = crate::platform::rel(0x807E_7240) + best * 12;
                    if platform::read_u16(record) != id2 {
                        platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, platform::read_u16(record + 2));
                    }
                } else {
                    platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, 0);
                }
            } else {
                let roll = call_f32_0(0x800B_2EF0);
                let mut best = 43usize;
                let mut acc = 0.0f32;
                for e in 0..43usize {
                    let record = crate::platform::rel(0x807E_703C) + e * 12;
                    if platform::read_u8(record + 8) != platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC) {
                        continue;
                    }
                    if platform::read_u8(record + 9) != platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED) {
                        continue;
                    }
                    if platform::read_u16(record) == id1 {
                        best = e;
                        break;
                    }
                    let prev = acc;
                    acc += platform::read_f32(record + 4);
                    if prev < roll && roll <= acc {
                        best = e;
                    }
                    if max_delay <= acc {
                        break;
                    }
                }
                if best < 43 {
                    let record = crate::platform::rel(0x807E_703C) + best * 12;
                    if platform::read_u16(record) != id1 {
                        platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4, platform::read_u16(record + 2));
                        let id2 = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964);
                        if best == 0x17 {
                            if id2.wrapping_sub(0x200) < 0x80 {
                                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, id2.wrapping_sub(0x6A));
                            }
                        } else if best == 0x19 {
                            if id2.wrapping_sub(0x200) < 0x80 {
                                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, id2.wrapping_add(0x16));
                            }
                        } else if best == 0x26 {
                            if id2.wrapping_sub(0x200) < 0x80 {
                                platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, id2.wrapping_add(0x16));
                            }
                        }
                    }
                } else {
                    let anim = platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EEC);
                    let special = anim.wrapping_sub(0x0D) < 3
                        || anim.wrapping_sub(0x0A) < 2
                        || anim == 7
                        || anim == 5;
                    if special {
                        let sub = platform::read_u8(flag + DaBossKoopaDemo::OFFSET_UNK_4EED);
                        let variant = if sub == platform::read_u8(crate::platform::rel(0x807E_7081)) {
                            platform::read_u16(crate::platform::rel(0x807E_707A))
                        } else if sub == platform::read_u8(crate::platform::rel(0x807E_70E1)) {
                            platform::read_u16(crate::platform::rel(0x807E_70DA))
                        } else if sub == platform::read_u8(crate::platform::rel(0x807E_711D)) {
                            platform::read_u16(crate::platform::rel(0x807E_7116))
                        } else if sub == platform::read_u8(crate::platform::rel(0x807E_71A1)) {
                            platform::read_u16(crate::platform::rel(0x807E_719A))
                        } else if sub == platform::read_u8(crate::platform::rel(0x807E_723D)) {
                            platform::read_u16(crate::platform::rel(0x807E_7236))
                        } else {
                            platform::read_u16(crate::platform::rel(0x807E_7086))
                        };
                        platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4, variant);
                        let id2 = platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964);
                        if id2.wrapping_sub(0x300) < 0x80 {
                            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, id2.wrapping_sub(0x26A));
                        } else if id2.wrapping_sub(0x380) < 0x80 {
                            platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, id2.wrapping_sub(0x2EA));
                        }
                    } else {
                        platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4, 0x15C);
                        platform::write_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264, 0xAD);
                    }
                }
            }
        }
    }

    // Pass 4: paint both layers and collect the spawn triples.
    let mut written: i32 = 0;
    let mut cursor = out;
    for i in 0..n {
        for j in 0..n {
            let cell = this + i * 2 + j * 0x50;
            let coord = this + i * 4 + j * 0xA0;
            let lookup = platform::read_u32(0x8042_9DD0);

            if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_1CE4) != 0
                && platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4) < 0x296
            {
                abi_call5!(
                    0x8007_7860,
                    lookup,
                    platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4) as u32,
                    platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6) as u32,
                    0,
                    platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4) as u32
                );
            }
            if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_2964) != 0
                && platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264) < 0x296
            {
                abi_call5!(
                    0x8007_7860,
                    lookup,
                    platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4) as u32,
                    platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6) as u32,
                    1,
                    platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_4264) as u32
                );
            }

            if platform::read_u16(cell + DaBossKoopaDemo::OFFSET_UNK_35E4) == 0 {
                let px = platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E4) as f32;
                let py = platform::read_u16(coord + DaBossKoopaDemo::OFFSET_UNK_3E6) as f32;
                if written < max_out {
                    platform::write_f32(cursor, px);
                    platform::write_f32(cursor + 4, -py);
                    platform::write_f32(cursor + 8, platform::read_f32(crate::platform::rel(0x807C_8AE8))); // 0.0
                }
                let probe = crate::platform::GuestLocal::at_frame(0x10, [px, -py, platform::read_f32(crate::platform::rel(0x807C_8B0C))]); // 5500.0
                cursor += 12;
                written += 1;

                let margin = platform::read_f32(crate::platform::rel(0x807E_7034)); // observed: 64.0
                if call_f32_1(0x800E_7E40, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32) - margin <= px {
                    let extra = call_f32_1(0x800E_7E30, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
                    let right = call_f32_1(0x800E_7E40, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
                    if px <= (margin + right) + extra {
                        let left = call_f32_1(0x800E_7E20, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
                        let top = call_f32_1(0x800E_80B0, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
                        if (top - margin) - left <= probe[1] {
                            let bottom = call_f32_1(0x800E_80B0, (this + DaBossKoopaDemo::OFFSET_DISP_9C20) as u32);
                            if probe[1] <= margin + bottom {
                                // observed 0x8065D854..0x8065D894: `add`, `rlwinm 30,0,1`,
                                // `rlwinm 1,31,31`, `subf`, `rlwinm 2,0,31` (a rotate),
                                // `add`, `rlwinm 0,30,31` - the whole chain is the low two
                                // bits of `i + j`.
                                let quad = (i as u32).wrapping_add(j as u32) & 3;
                                abi_call4!(
                                    0x8009_25F0,
                                    platform::read_u32(0x8042_9EE8),
                                    probe.as_ptr() as usize,
                                    0x800u32 | quad,
                                    0xFFFF_FFFFu32
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    written as u32
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80662990` at `0x80662990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662990_FUN_80662990.c`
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
/// - Ghidra: `FUN_80662990` at `0x80662990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662990_FUN_80662990.c`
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
pub unsafe fn call_interface_slot_18_80662990(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806629c0` at `0x806629C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806629c0_FUN_806629c0.c`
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
/// - Ghidra: `FUN_806629c0` at `0x806629C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806629c0_FUN_806629c0.c`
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
pub unsafe fn call_interface_slot_24_806629c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
