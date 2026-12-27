//! `daBgmInterlockingDummyBlock_c`: 14 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaBgmInterlockingDummyBlock};
use crate::game::layouts::{Unk808283E8};
use crate::game::layouts::{FBase};


/// Runs the `daBgmInterlockingDummyBlock_c` animation attach / clip poll.
///
/// While the state word `+0x360` is `1` the body waits for the player's two
/// "holding" bytes (`+0x3F8`/`+0x3F9`), then binds the player's animation into
/// the handle selected by the hand byte (`+0x3F4` in sub-state `0`, `+0x3F5`
/// in sub-state `1`): `+0x584` when the byte is clear, `+0x5BC` when it is set.
/// Each arm copies the matching player speed into `+0x5FC` and posts one of the
/// two BSS messages through vtable slot `+0xD4`. While `+0x360` is `2` it only
/// polls the selected handle's clip-finished predicate.
///
/// # Original
/// - Ghidra: `FUN_8064f0a0` at `0x8064F0A0` (708 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_WaitForNormal()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064f0a0_FUN_8064f0a0.c`
///
/// # Arguments
/// * `this` - dummy-block actor; state `+0x360`, model `+0x544`, handles
///   `+0x584`/`+0x5BC`, animation ids `+0x5F4`/`+0x5F8`, copied speed `+0x5FC`,
///   sub-state `+0x600`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds an animation, writes `+0x5FC` and posts `0x808282F8` or `0x80828338`.
///
/// # Safety
/// `this` must be a live block actor; state `1` requires `0x808283E8` to hold
/// the player object. State `2` dereferences `0x808283E8` without a null test,
/// exactly as the binary does.
///
/// # Confidence
/// high - the dispatch, both hand bytes, the two handles, the two weight
/// sources (`+0x3E4`/`+0x3E8`) and both BSS messages are literal. `observed:`
/// the sub-state-0 arms are keyed on `+0x3F4` **clear** for the `+0x584`
/// handle, the reverse of the wave-149 prose.
pub unsafe fn execute_state_wait_for_normal(this: usize) {
    let player = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        if player == 0 {
            return;
        }
        if Unk808283E8::at(player).unk_3f8() == 0 || Unk808283E8::at(player).unk_3f9() == 0 {
            return;
        }
        let sub = DaBgmInterlockingDummyBlock::at(this).mode();
        if sub == 0 {
            if player == 0 {
                return;
            }
            if Unk808283E8::at(player).unk_3f4() == 0 {
                bind_block_animation(
                    this,
                    0x584,
                    DaBgmInterlockingDummyBlock::at(this).ltor_clip(),
                    Unk808283E8::at(player).unk_3e4(),
                    Unk808283E8::at(player).unk_3ec(),
                    crate::platform::rel(0x8082_82F8),
                );
            } else {
                bind_block_animation(
                    this,
                    0x5BC,
                    DaBgmInterlockingDummyBlock::at(this).rtol_clip(),
                    Unk808283E8::at(player).unk_3e4(),
                    Unk808283E8::at(player).unk_3ec(),
                    crate::platform::rel(0x8082_8338),
                );
            }
        } else if sub == 1 && player != 0 {
            if Unk808283E8::at(player).unk_3f5() == 0 {
                bind_block_animation(
                    this,
                    0x584,
                    DaBgmInterlockingDummyBlock::at(this).ltor_clip(),
                    Unk808283E8::at(player).unk_3e8(),
                    Unk808283E8::at(player).unk_3f0(),
                    crate::platform::rel(0x8082_82F8),
                );
            } else {
                bind_block_animation(
                    this,
                    0x5BC,
                    DaBgmInterlockingDummyBlock::at(this).rtol_clip(),
                    Unk808283E8::at(player).unk_3e8(),
                    Unk808283E8::at(player).unk_3f0(),
                    crate::platform::rel(0x8082_8338),
                );
            }
        }
    } else if state == 2 {
        let sub = DaBgmInterlockingDummyBlock::at(this).mode();
        if sub == 0 {
            let handle = if Unk808283E8::at(player).unk_3f4() == 0 {
                this + 0x584
            } else {
                this + 0x5BC
            };
            // observed: the clip-finished result is discarded.
            abi_call1!(0x8016_9020, handle);
        } else if sub == 1 {
            let handle = if Unk808283E8::at(player).unk_3f5() == 0 {
                this + 0x584
            } else {
                this + 0x5BC
            };
            abi_call1!(0x8016_9020, handle);
        }
    }
}

/// Runs a 0x8000-style "move towards" pass on one of the two stored anchors
/// and mirrors the byte flag in the `0x808283E8` camera record.
///
/// # Original
/// - Ghidra: `FUN_8064ed70` at `0x8064ED70` (300 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::initializeState_WaitForLeader()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064ed70_FUN_8064ed70.c`
///
/// # Arguments
/// * `this` - owner of the `+0x544` anchor, the `+0x584`/`+0x5BC` movers and
///   the `+0x600` mode selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mode `2` drives `+0x584` with `+0x5F4`; mode `3` drives `+0x5BC` with
/// `+0x5F8`. Both then call `0x8064EC70`.
///
/// # Safety
/// The selected mover and the `0x808283E8` record must be live.
///
/// # Confidence
/// high - the mode tests, the `+0x5F4`/`+0x5F8` payloads, the `0.0` easing and
/// the `+0x3F4..+0x3F7` byte shuffles are literal.
pub unsafe fn initialize_state_wait_for_leader(this: usize) {
    match DaBgmInterlockingDummyBlock::at(this).mode() {
        2 => {
            let mut payload = crate::platform::GuestLocal::new( DaBgmInterlockingDummyBlock::at(this).ltor_clip());
            abi_call4!(
                0x8016_51F0,
                (this + 0x584) as u32,
                (this + 0x544) as u32,
                (payload.as_mut_ptr() as *mut u32) as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + 0x584) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (this + 0x584) as u32);
            DaBgmInterlockingDummyBlock::at(this).set_clip_speed(0.0);
            // observed: `f1` still holds the 0.0 and reaches the virtual method.
            call_f32_u32(0x8016_80E0, 0.0, (this + 0x584) as u32);
            let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
            if camera != 0 {
                Unk808283E8::at(camera).set_unk_3f6(Unk808283E8::at(camera).unk_3f4());
                Unk808283E8::at(camera).set_unk_3f4(0);
            }
        }
        3 => {
            let mut payload = crate::platform::GuestLocal::new( DaBgmInterlockingDummyBlock::at(this).rtol_clip());
            abi_call4!(
                0x8016_51F0,
                (this + 0x5BC) as u32,
                (this + 0x544) as u32,
                (payload.as_mut_ptr() as *mut u32) as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + 0x5BC) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (this + 0x5BC) as u32);
            DaBgmInterlockingDummyBlock::at(this).set_clip_speed(0.0);
            call_f32_u32(0x8016_80E0, 0.0, (this + 0x5BC) as u32);
            let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
            if camera != 0 {
                Unk808283E8::at(camera).set_unk_3f7(Unk808283E8::at(camera).unk_3f5());
                Unk808283E8::at(camera).set_unk_3f5(1);
            }
        }
        _ => {}
    }
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
}

/// Ends the throw: normalises `+0x5FC`, refreshes the mover and latches the
/// `+0x3F8`/`+0x3F9` camera flags.
///
/// # Original
/// - Ghidra: `FUN_8064eeb0` at `0x8064EEB0` (332 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_WaitForLeader()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064eeb0_FUN_8064eeb0.c`
///
/// # Arguments
/// * `this` - owner of the `+0x600` mode and the `+0x584`/`+0x5BC` movers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5FC`, runs `0x801680E0`, dispatches `0x80828278`/`0x808282B8`
/// through `+0x60 + 0xD4`, and sets `+0x3F8`/`+0x3F9`.
///
/// # Safety
/// The `0x808283E8` camera record and the `0x806505B0` helper must be live.
///
/// # Confidence
/// high - the mode `2`/`3` split, the `+0x5AC`/`+0x5E4` payloads, the `1.0`
/// subtrahend and the flag bytes are literal.
pub unsafe fn execute_state_wait_for_leader(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let mode = DaBgmInterlockingDummyBlock::at(this).mode();
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if mode == 2 {
        if camera == 0 || Unk808283E8::at(camera).unk_3dc() == 0 {
            return;
        }
        let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || compute_frames_per_beat_806505b0());
        let quotient = (DaBgmInterlockingDummyBlock::at(this).ltor_clip_length() - 1.0) / span;
        DaBgmInterlockingDummyBlock::at(this).set_clip_speed(quotient);
        call_f32_u32(0x8016_80E0, quotient, (this + 0x584) as u32);
        abi_call1!(crate::platform::rel(0x8064_EC70), this);
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_8278));
        abi_call1!(crate::platform::rel(0x8064_EC70), this);
        Unk808283E8::at(camera).set_unk_3f8(1);
        return;
    }
    if mode != 3 || camera == 0 || Unk808283E8::at(camera).unk_3dc() == 0 {
        return;
    }
    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || compute_frames_per_beat_806505b0());
    let quotient = (DaBgmInterlockingDummyBlock::at(this).rtol_clip_length() - 1.0) / span;
    DaBgmInterlockingDummyBlock::at(this).set_clip_speed(quotient);
    call_f32_u32(0x8016_80E0, quotient, (this + 0x5BC) as u32);
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_82B8));
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    Unk808283E8::at(camera).set_unk_3f9(1);
}

/// Switches the `BGM_anim_dummy` actor into the `+0x5BC` direction once the
/// `+0x584` clip has finished.
///
/// # Original
/// - Ghidra: `FUN_8064f390` at `0x8064F390` (348 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_MoveRightLeader()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064f390_FUN_8064f390.c`
///
/// # Arguments
/// * `this` - `BGM_anim_dummy` owner; `+0x5AC` is the `+0x584` clip length,
///   `+0x5E4` the `+0x5BC` clip length, `+0x5F8` the `+0x5BC` clip handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the clip at `+0x5F8` into the `+0x5BC` mover, stores
/// `(+0x5E4 - 1.0) / 0x806505B0()` into `+0x5FC`, applies it through
/// `0x801680E0`, calls `0x80168FE0`, latches the `+0x3F4`/`+0x3F5` camera
/// bytes when `+0x600` is `2`/`3`, then re-runs `0x8064EC70` and dispatches
/// the `0xD4` callback with `0x808282B8`.
///
/// # Safety
/// `this` must be live, the `0x808283E8` camera record initialised and
/// `0x806505B0` callable.
///
/// # Confidence
/// high - the `(x - 1.0) - 10.0` gate, the `1.0`/`10.0`/`0.0` constants from
/// `0x807C8704`/`0x807C870C`/`0x807C8708`, the field split against
/// [`execute_state_wait_for_leader`] and the `0x808282B8` descriptor are all literal.
pub unsafe fn execute_state_move_right_leader(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera == 0 || Unk808283E8::at(camera).unk_3dc() == 0 {
        return;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_8704));
    // observed: `fsubs f2,f31,f2` then `fsubs f0,f2,f0` - two rounded
    // subtractions, not a folded `- 11.0`.
    let limit = (DaBgmInterlockingDummyBlock::at(this).ltor_clip_length() - one) - platform::read_f32(crate::platform::rel(0x807C_870C));
    // `fcmpo` + `cror eq, gt, eq; bne`: anything but `frame >= limit`
    // (including NaN) returns.
    if !(call_f32_1(0x8016_8080, (this + 0x584) as u32) >= limit) {
        return;
    }

    // The clip id is the original's `sp+0x8` slot.
    let mut clip = crate::platform::GuestLocal::at_frame(0x8, [DaBgmInterlockingDummyBlock::at(this).rtol_clip()]);
    abi_call4!(
        0x8016_51F0,
        this + 0x5BC,
        this + 0x544,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8708)),
        (this + 0x544) as u32,
        (this + 0x5BC) as u32,
    );

    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || compute_frames_per_beat_806505b0());
    let speed = (DaBgmInterlockingDummyBlock::at(this).rtol_clip_length() - one) / span;
    DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
    // observed: `f1` still holds the quotient here; the export prints no
    // argument for 0x801680E0.
    call_f32_u32(0x8016_80E0, speed, (this + 0x5BC) as u32);
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_8708)),
        (this + 0x5BC) as u32,
    );

    // observed: the global is re-loaded before this test.
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera != 0 {
        let mode = DaBgmInterlockingDummyBlock::at(this).mode();
        if mode == 2 {
            Unk808283E8::at(camera).set_unk_3f6(Unk808283E8::at(camera).unk_3f4());
            Unk808283E8::at(camera).set_unk_3f4(1);
        } else if mode == 3 {
            Unk808283E8::at(camera).set_unk_3f7(Unk808283E8::at(camera).unk_3f5());
            Unk808283E8::at(camera).set_unk_3f5(1);
        }
    }
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_82B8));
}

/// Switches the `BGM_anim_dummy` actor back into the `+0x584` direction once
/// the `+0x5BC` clip has finished.
///
/// # Original
/// - Ghidra: `FUN_8064f6a0` at `0x8064F6A0` (348 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_MoveLeftLeader()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064f6a0_FUN_8064f6a0.c`
///
/// # Arguments
/// * `this` - `BGM_anim_dummy` owner; `+0x5E4` is the `+0x5BC` clip length,
///   `+0x5AC` the `+0x584` clip length, `+0x5F4` the `+0x584` clip handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors [`execute_state_move_right_leader`] with the two direction blocks swapped, and clears
/// the `+0x3F4`/`+0x3F5` camera bytes instead of setting them.
///
/// # Safety
/// `this` must be live, the `0x808283E8` camera record initialised and
/// `0x806505B0` callable.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`execute_state_move_right_leader`] with
/// `0x5E4 <-> 0x5AC`, `0x5BC <-> 0x584`, `0x5F4 <-> 0x5F8`,
/// `0x80828278 <-> 0x808282B8` and `li r0,0` instead of `li r0,1`; all four
/// differences were read from the raw words.
pub unsafe fn execute_state_move_left_leader(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera == 0 || Unk808283E8::at(camera).unk_3dc() == 0 {
        return;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_8704));
    let limit = (DaBgmInterlockingDummyBlock::at(this).rtol_clip_length() - one) - platform::read_f32(crate::platform::rel(0x807C_870C));
    // `fcmpo` + `cror eq, gt, eq; bne`: anything but `frame >= limit`
    // (including NaN) returns.
    if !(call_f32_1(0x8016_8080, (this + 0x5BC) as u32) >= limit) {
        return;
    }

    // The clip id is the original's `sp+0x8` slot.
    let mut clip = crate::platform::GuestLocal::at_frame(0x8, [DaBgmInterlockingDummyBlock::at(this).ltor_clip()]);
    abi_call4!(
        0x8016_51F0,
        this + 0x584,
        this + 0x544,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8708)),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );

    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || compute_frames_per_beat_806505b0());
    let speed = (DaBgmInterlockingDummyBlock::at(this).ltor_clip_length() - one) / span;
    DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
    call_f32_u32(0x8016_80E0, speed, (this + 0x584) as u32);
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_8708)),
        (this + 0x584) as u32,
    );

    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera != 0 {
        let mode = DaBgmInterlockingDummyBlock::at(this).mode();
        if mode == 2 {
            Unk808283E8::at(camera).set_unk_3f6(Unk808283E8::at(camera).unk_3f4());
            Unk808283E8::at(camera).set_unk_3f4(0);
        } else if mode == 3 {
            Unk808283E8::at(camera).set_unk_3f7(Unk808283E8::at(camera).unk_3f5());
            Unk808283E8::at(camera).set_unk_3f5(0);
        }
    }
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_8278));
}

/// Re-arms the `BGM_anim_dummy` `+0x5BC` clip when its camera pan has finished
/// and the `+0x600` mode is `0` or `1`.
///
/// # Original
/// - Ghidra: `FUN_8064f510` at `0x8064F510` (360 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_MoveRightNormal()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064f510_FUN_8064f510.c`
///
/// # Arguments
/// * `this` - `BGM_anim_dummy` owner; `+0x600` is the mode word, `+0x5F8` the
///   `+0x5BC` clip handle and `+0x5FC` the clip speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the `+0x3F6 == 0 && +0x3F4 != 0` guard (mode `0`) or the
/// `+0x3F7 == 0 && +0x3F5 != 0` guard (mode `1`) it rebinds `+0x5F8` through
/// `0x801651F0`, copies the camera speed at `0x808283E8 + 0x3EC`/`+0x3F0` into
/// `+0x5FC`, applies it with `0x801680E0`, restarts the clip with `0x80168FE0`
/// and `0x80169F80(0.0, ...)`, then dispatches the `0xD4` callback with
/// `0x80828338`.
///
/// # Safety
/// `this` must be live; `0x808283E8` must be null or a valid camera record.
///
/// # Confidence
/// high - a member of the [`execute_state_move_right_leader`]/[`execute_state_move_left_leader`] family with the
/// length gate and `0x8064EC70` calls absent; every field offset, the two
/// guards, the `0x8082_8338` descriptor and the camera speed sources
/// `+0x3EC`/`+0x3F0` were read from the raw words.
pub unsafe fn execute_state_move_right_normal(this: usize) {
    let mode = DaBgmInterlockingDummyBlock::at(this).mode();
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;

    if mode == 0 {
        if camera == 0
            || Unk808283E8::at(camera).unk_3f6() != 0
            || Unk808283E8::at(camera).unk_3f4() == 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(this).rtol_clip()]);
        abi_call4!(
            0x8016_51F0,
            this + 0x5BC,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        let speed = Unk808283E8::at(camera).unk_3ec();
        DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
        call_f32_u32(0x8016_80E0, speed, (this + 0x5BC) as u32);
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x5BC) as u32,
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x544) as u32,
            (this + 0x5BC) as u32,
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_8338));
    } else if mode == 1 {
        if camera == 0
            || Unk808283E8::at(camera).unk_3f7() != 0
            || Unk808283E8::at(camera).unk_3f5() == 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(this).rtol_clip()]);
        abi_call4!(
            0x8016_51F0,
            this + 0x5BC,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x544) as u32,
            (this + 0x5BC) as u32,
        );
        let speed = Unk808283E8::at(camera).unk_3f0();
        DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
        call_f32_u32(0x8016_80E0, speed, (this + 0x5BC) as u32);
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x5BC) as u32,
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_8338));
    }
}

/// Re-arms the `BGM_anim_dummy` `+0x584` clip once the `+0x5BC` clip has handed
/// the pan back, dispatching on the `+0x600` mode (`0` or `1`) without changing it.
///
/// # Original
/// - Ghidra: `FUN_8064f820` at `0x8064F820` (360 bytes)
/// - Symbol: `daBgmInterlockingDummyBlock_c::executeState_MoveLeftNormal()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064f820_FUN_8064f820.c`
///
/// # Arguments
/// * `this` - `BGM_anim_dummy` owner; `+0x600` is the mode word, `+0x5F4` the
///   `+0x584` clip handle and `+0x5FC` the clip speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors [`execute_state_move_right_normal`] with the camera guards inverted
/// (`+0x3F6 != 0 && +0x3F4 == 0` for mode `0`, `+0x3F7 != 0 && +0x3F5 == 0`
/// for mode `1`), the `+0x584` mover/clip pair substituted for `+0x5BC`/
/// `+0x5F8`, and the `0xD4` callback dispatched with `0x808282F8`.
///
/// # Safety
/// `this` must be live; `0x808283E8` must be null or a valid camera record.
///
/// # Confidence
/// high - the same body as [`execute_state_move_right_normal`] with `0x5F4 <-> 0x5F8`,
/// `0x584 <-> 0x5BC`, `0x8082_82F8 <-> 0x8082_8338` and all four guard bytes
/// flipped; both differences were read from the raw words.
pub unsafe fn execute_state_move_left_normal(this: usize) {
    let mode = DaBgmInterlockingDummyBlock::at(this).mode();
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;

    if mode == 0 {
        if camera == 0
            || Unk808283E8::at(camera).unk_3f6() == 0
            || Unk808283E8::at(camera).unk_3f4() != 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(this).ltor_clip()]);
        abi_call4!(
            0x8016_51F0,
            this + 0x584,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        let speed = Unk808283E8::at(camera).unk_3ec();
        DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
        call_f32_u32(0x8016_80E0, speed, (this + 0x584) as u32);
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x584) as u32,
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x544) as u32,
            (this + 0x584) as u32,
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_82F8));
    } else if mode == 1 {
        if camera == 0
            || Unk808283E8::at(camera).unk_3f7() == 0
            || Unk808283E8::at(camera).unk_3f5() != 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(this).ltor_clip()]);
        abi_call4!(
            0x8016_51F0,
            this + 0x584,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x544) as u32,
            (this + 0x584) as u32,
        );
        let speed = Unk808283E8::at(camera).unk_3f0();
        DaBgmInterlockingDummyBlock::at(this).set_clip_speed(speed);
        call_f32_u32(0x8016_80E0, speed, (this + 0x584) as u32);
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (this + 0x584) as u32,
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_82F8));
    }
}


// ---------------------------------------------------------------------------
// `0x8065` object helpers: destructor instantiations, small constructors and
// the `0x80651990..0x80654700` utility bodies (wave 68)
// ---------------------------------------------------------------------------

/// Destroys one registered object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80650020` at `0x80650020` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650020_FUN_80650020.c`
///
/// # Arguments
/// * `object` - object pointer; may be null.
/// * `free` - when positive the storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Calls `0x8015F800` (interface teardown) and, when `free > 0`, `0x802B9280`
/// (free).
///
/// # Safety
/// `object` must be a live object or null.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn destruct_and_free_when_flagged_80650020(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80650140` at `0x80650140` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650140_FUN_80650140.c`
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
pub unsafe fn call_interface_slot_18_80650140(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80650170` at `0x80650170` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80650170_FUN_80650170.c`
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
pub unsafe fn call_interface_slot_24_80650170(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the `BGM_anim_dummy` BRRES and its two directional clips.
///
/// # Original
/// `FUN_8064E870`, `0x8064E870`, 484 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064e870_FUN_8064e870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_BGM_anim_dummy_807e4938` from
/// `s_g3d_BGM_anim_dummy_brres_807e491c`, builds the `RtoL`/`LtoR` bindings
/// at `+0x5BC`/`+0x584`, records `+0x600 = actor[+4] & 0xFF`, and starts one
/// clip when that byte is `1`/`3` (RtoL) or `0`/`2` (LtoR).
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every string, branch and call is explicit; only the meaning of
/// `+0x600` is `// inferred:` as the direction selector.
pub unsafe fn load_bgm_dummy_model_8064e870(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_4938u32),
        crate::platform::rel(0x807E_491Cu32)
    );
    DaBgmInterlockingDummyBlock::at(actor).set_brres(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaBgmInterlockingDummyBlock::OFFSET_BRRES, crate::platform::rel(0x807E_4938u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544,
        binding.as_mut_ptr() as u32,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544);

    DaBgmInterlockingDummyBlock::at(actor).set_mode(FBase::at(actor).params() & 0xFF);

    let r_to_l = abi_call2!(0x8023_A0B0, actor + DaBgmInterlockingDummyBlock::OFFSET_BRRES, crate::platform::rel(0x807E_4948u32));
    DaBgmInterlockingDummyBlock::at(actor).set_rtol_clip(r_to_l);
    let mut r_model = crate::platform::GuestLocal::new( model);
    let mut r_animation = crate::platform::GuestLocal::new( r_to_l);
    abi_call5!(
        0x8016_50D0,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_5BC,
        (r_model.as_mut_ptr() as *mut u32) as u32,
        (r_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_524,
        0
    );
    let direction = DaBgmInterlockingDummyBlock::at(actor).mode();
    if direction == 1 || direction == 3 {
        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(actor).rtol_clip()]);
        abi_call4!(
            0x8016_51F0,
            actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_5BC,
            actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544) as u32,
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_5BC) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_5BC) as u32,
        );
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_5BC) as u32,
        );
    }

    let l_to_r = abi_call2!(0x8023_A0B0, actor + DaBgmInterlockingDummyBlock::OFFSET_BRRES, crate::platform::rel(0x807E_4958u32));
    DaBgmInterlockingDummyBlock::at(actor).set_ltor_clip(l_to_r);
    let mut l_model = crate::platform::GuestLocal::new( model);
    let mut l_animation = crate::platform::GuestLocal::new( l_to_r);
    abi_call5!(
        0x8016_50D0,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_584,
        (l_model.as_mut_ptr() as *mut u32) as u32,
        (l_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_524,
        0
    );
    let direction = DaBgmInterlockingDummyBlock::at(actor).mode();
    if direction == 0 || direction == 2 {
        let mut clip = crate::platform::GuestLocal::new( [DaBgmInterlockingDummyBlock::at(actor).ltor_clip()]);
        abi_call4!(
            0x8016_51F0,
            actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_584,
            actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544,
            clip.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_544) as u32,
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_584) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_584) as u32,
        );
        call_f32_u32(
            0x8016_8FE0,
            platform::read_f32(crate::platform::rel(0x807C_8708)),
            (actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_584) as u32,
        );
    }
    abi_call1!(0x8006_90E0, actor + DaBgmInterlockingDummyBlock::OFFSET_UNK_524);
}

/// Resets the colour and angle triple of a small screen object.
///
/// # Original
/// - Ghidra: `FUN_8064e7d0` at `0x8064E7D0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064e7d0_FUN_8064e7d0.c`
///
/// # Arguments
/// * `this` - object to reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807C8704` to `+0xDC`, `+0xE0` and `+0xE4`, and zeroes the three
/// `u16` fields at `+0x100`, `+0x102` and `+0x104`.
///
/// # Safety
/// `this` must point to at least `0x106` writable bytes.
///
/// # Confidence
/// high - every store and the shared constant are literal.
pub unsafe fn reset_scale_and_angle_8064e7d0(this: usize) {
    let colour = platform::read_u32(crate::platform::rel(0x807C_8704));
    DBaseActor::at(this).scale().set_x(f32::from_bits(colour));
    DBaseActor::at(this).scale().set_y(f32::from_bits(colour));
    DBaseActor::at(this).scale().set_z(f32::from_bits(colour));
    DBaseActor::at(this).angle().set_x((0) as i16);
    DBaseActor::at(this).angle().set_y((0) as i16);
    DBaseActor::at(this).angle().set_z((0) as i16);
}

/// Rebuilds a prop's matrix and model transform from its position and rotation.
///
/// Copies `(+0xAC, +0xB0, +0xB4)` and the three `u16` angles at
/// `(+0x100, +0x102, +0x104)`, lets `0x80064AF0` adjust the pair, builds the
/// matrix at `+0x7C` through `0x801C0BD0`, applies the three rotation
/// components through `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and then hands
/// `+0x7C` and `+0xDC` to the model holder at `+0x544` through
/// `0x8016A170`/`0x8016A150`/`0x8016A1A0`.
///
/// # Original
/// - Ghidra: `FUN_8064eb50` at `0x8064EB50` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064eb50_FUN_8064eb50.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC..+0xB4`, rotation `+0x100..+0x104`,
///   matrix `+0x7C`, secondary record `+0xDC`, model holder `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and two model transforms under `+0x544`.
///
/// # Safety
/// `this` must be live and `+0x544` must hold an initialised model holder.
///
/// # Confidence
/// high - identical call shape to the already translated `kazan_rock_rebuild_model_transform_806b1970`
/// (`0x806B1970`) with the holder at `+0x544`; every offset and the literal
/// third argument `1` of `0x80064AF0` are explicit, and the C's `(double)`
/// prints come from the unprototyped callee while the loads are `lfs`.
pub unsafe fn rebuild_prop_matrix_8064eb50(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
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
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy; the
    // Y setter is `0x8016EDD0`, X is `0x8016ECB0`, Z is `0x8016EEF0`.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + 0x544, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x544, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x544, 0);
}

/// Mirrors the current camera clip's position into the shared camera record.
///
/// Reads `[0x808283E8]` and, for mode `2`, stores the X/Z of `+0x584` (or
/// `+0x5BC` when the `+0x3F4` byte is set) into `camera + 0x3E4`/`+0x3EC`.
/// For mode `3` it stores the X/Z of `+0x584`/`+0x5BC` (selected by `+0x3F5`)
/// into `camera + 0x3E8`/`+0x3F0`.
///
/// # Original
/// - Ghidra: `FUN_8064ec70` at `0x8064EC70` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8064ec70_FUN_8064ec70.c`
///
/// # Arguments
/// * `this` - `BGM_anim_dummy` owner; mode `+0x600`, clip movers `+0x584` and
///   `+0x5BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats into the `[0x808283E8]` camera record.
///
/// # Safety
/// `this` must be live. `[0x808283E8]` must be a valid camera record for mode
/// `2` (when non-zero) and is dereferenced unconditionally in mode `3`, so the
/// global must be non-zero there.
///
/// # Confidence
/// high - exact signature `pub unsafe fn publish_anim_frame_and_rate_8064ec70(this: usize)`: it takes
/// only `r3`, has no return value, and the translated `execute_state_wait_for_leader` already
/// calls it three times per branch through `abi_call1!(0x8064_EC70, this)`.
/// The mode `2`/`3` split, the `+0x3F4`/`+0x3F5` direction bytes, and the four
/// camera slots `0x3E4`/`0x3EC`/`0x3E8`/`0x3F0` are literal.
pub unsafe fn publish_anim_frame_and_rate_8064ec70(this: usize) {
    let mode = DaBgmInterlockingDummyBlock::at(this).mode();
    if mode == 2 {
        let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
        if camera != 0 {
            let mover = if Unk808283E8::at(camera).unk_3f4() == 0 {
                this + 0x584
            } else {
                this + 0x5BC
            };
            Unk808283E8::at(camera).set_unk_3e4(call_f32_1(0x8016_8080, mover as u32));
            Unk808283E8::at(camera).set_unk_3ec(call_f32_1(0x8016_80C0, mover as u32));
        }
    } else if mode == 3 {
        let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
        let mover = if Unk808283E8::at(camera).unk_3f5() == 0 {
            this + 0x584
        } else {
            this + 0x5BC
        };
        Unk808283E8::at(camera).set_unk_3e8(call_f32_1(0x8016_8080, mover as u32));
        Unk808283E8::at(camera).set_unk_3f0(call_f32_1(0x8016_80C0, mover as u32));
    }
}
