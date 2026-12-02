//! `daBgmInterlockingDummyBlock_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs the `daBgmInterlockingDummyBlock_c` animation attach / clip poll.
///
/// While the sub-state word `+0x360` is `1` the body waits for the player's two
/// "holding" bytes (`+0x3F8`/`+0x3F9`), then binds the player's animation into
/// the handle selected by the hand byte (`+0x3F4` in sub-state `0`, `+0x3F5`
/// in sub-state `1`): `+0x584` when the byte is clear, `+0x5BC` when it is set.
/// Each arm copies the matching player speed into `+0x5FC` and posts one of the
/// two BSS messages through vtable slot `+0xD4`. While `+0x360` is `2` it only
/// polls the selected handle's clip-finished predicate.
///
/// # Original
/// - Ghidra: `FUN_8064f0a0` at `0x8064F0A0` (708 bytes)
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
pub unsafe fn fn_8064f0a0(this: usize) {
    let player = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        if player == 0 {
            return;
        }
        if platform::read_u8(player + 0x3F8) == 0 || platform::read_u8(player + 0x3F9) == 0 {
            return;
        }
        let sub = platform::read_u32(this + 0x600);
        if sub == 0 {
            if player == 0 {
                return;
            }
            if platform::read_u8(player + 0x3F4) == 0 {
                bind_block_animation(
                    this,
                    0x584,
                    platform::read_u32(this + 0x5F4),
                    platform::read_f32(player + 0x3E4),
                    platform::read_f32(player + 0x3EC),
                    crate::platform::rel(0x8082_82F8),
                );
            } else {
                bind_block_animation(
                    this,
                    0x5BC,
                    platform::read_u32(this + 0x5F8),
                    platform::read_f32(player + 0x3E4),
                    platform::read_f32(player + 0x3EC),
                    crate::platform::rel(0x8082_8338),
                );
            }
        } else if sub == 1 && player != 0 {
            if platform::read_u8(player + 0x3F5) == 0 {
                bind_block_animation(
                    this,
                    0x584,
                    platform::read_u32(this + 0x5F4),
                    platform::read_f32(player + 0x3E8),
                    platform::read_f32(player + 0x3F0),
                    crate::platform::rel(0x8082_82F8),
                );
            } else {
                bind_block_animation(
                    this,
                    0x5BC,
                    platform::read_u32(this + 0x5F8),
                    platform::read_f32(player + 0x3E8),
                    platform::read_f32(player + 0x3F0),
                    crate::platform::rel(0x8082_8338),
                );
            }
        }
    } else if state == 2 {
        let sub = platform::read_u32(this + 0x600);
        if sub == 0 {
            let handle = if platform::read_u8(player + 0x3F4) == 0 {
                this + 0x584
            } else {
                this + 0x5BC
            };
            // observed: the clip-finished result is discarded.
            abi_call1!(0x8016_9020, handle);
        } else if sub == 1 {
            let handle = if platform::read_u8(player + 0x3F5) == 0 {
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
pub unsafe fn fn_8064ed70(this: usize) {
    match platform::read_u32(this + 0x600) {
        2 => {
            let mut payload = crate::platform::GuestLocal::new( platform::read_u32(this + 0x5F4));
            abi_call4!(
                0x8016_51F0,
                (this + 0x584) as u32,
                (this + 0x544) as u32,
                (payload.as_mut_ptr() as *mut u32) as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + 0x584) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (this + 0x584) as u32);
            platform::write_f32(this + 0x5FC, 0.0);
            abi_call1!(0x8016_80E0, (this + 0x584) as u32);
            let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
            if camera != 0 {
                platform::write_u8(camera + 0x3F6, platform::read_u8(camera + 0x3F4));
                platform::write_u8(camera + 0x3F4, 0);
            }
        }
        3 => {
            let mut payload = crate::platform::GuestLocal::new( platform::read_u32(this + 0x5F8));
            abi_call4!(
                0x8016_51F0,
                (this + 0x5BC) as u32,
                (this + 0x544) as u32,
                (payload.as_mut_ptr() as *mut u32) as u32,
                1
            );
            call_f32_u32x2(0x8016_9F80, 0.0, (this + 0x544) as u32, (this + 0x5BC) as u32);
            call_f32_u32(0x8016_8FE0, 0.0, (this + 0x5BC) as u32);
            platform::write_f32(this + 0x5FC, 0.0);
            abi_call1!(0x8016_80E0, (this + 0x5BC) as u32);
            let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
            if camera != 0 {
                platform::write_u8(camera + 0x3F7, platform::read_u8(camera + 0x3F5));
                platform::write_u8(camera + 0x3F5, 1);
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
pub unsafe fn fn_8064eeb0(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let mode = platform::read_u32(this + 0x600);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if mode == 2 {
        if camera == 0 || platform::read_u8(camera + 0x3DC) == 0 {
            return;
        }
        let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || fn_806505b0());
        let quotient = (platform::read_f32(this + 0x5AC) - 1.0) / span;
        platform::write_f32(this + 0x5FC, quotient);
        call_f32_u32(0x8016_80E0, quotient, (this + 0x584) as u32);
        abi_call1!(crate::platform::rel(0x8064_EC70), this);
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_8278));
        abi_call1!(crate::platform::rel(0x8064_EC70), this);
        platform::write_u8(camera + 0x3F8, 1);
        return;
    }
    if mode != 3 || camera == 0 || platform::read_u8(camera + 0x3DC) == 0 {
        return;
    }
    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || fn_806505b0());
    let quotient = (platform::read_f32(this + 0x5E4) - 1.0) / span;
    platform::write_f32(this + 0x5FC, quotient);
    call_f32_u32(0x8016_80E0, quotient, (this + 0x5BC) as u32);
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_82B8));
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    platform::write_u8(camera + 0x3F9, 1);
}

/// Switches the `BGM_anim_dummy` actor into the `+0x5BC` direction once the
/// `+0x584` clip has finished.
///
/// # Original
/// - Ghidra: `FUN_8064f390` at `0x8064F390` (348 bytes)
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
/// [`fn_8064eeb0`] and the `0x808282B8` descriptor are all literal.
pub unsafe fn fn_8064f390(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera == 0 || platform::read_u8(camera + 0x3DC) == 0 {
        return;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_8704));
    // observed: `fsubs f2,f31,f2` then `fsubs f0,f2,f0` - two rounded
    // subtractions, not a folded `- 11.0`.
    let limit = (platform::read_f32(this + 0x5AC) - one) - platform::read_f32(crate::platform::rel(0x807C_870C));
    if call_f32_1(0x8016_8080, (this + 0x584) as u32) < limit {
        return;
    }

    let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F8)]);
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

    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || fn_806505b0());
    let speed = (platform::read_f32(this + 0x5E4) - one) / span;
    platform::write_f32(this + 0x5FC, speed);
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
        let mode = platform::read_u32(this + 0x600);
        if mode == 2 {
            platform::write_u8(camera + 0x3F6, platform::read_u8(camera + 0x3F4));
            platform::write_u8(camera + 0x3F4, 1);
        } else if mode == 3 {
            platform::write_u8(camera + 0x3F7, platform::read_u8(camera + 0x3F5));
            platform::write_u8(camera + 0x3F5, 1);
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
/// Mirrors [`fn_8064f390`] with the two direction blocks swapped, and clears
/// the `+0x3F4`/`+0x3F5` camera bytes instead of setting them.
///
/// # Safety
/// `this` must be live, the `0x808283E8` camera record initialised and
/// `0x806505B0` callable.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`fn_8064f390`] with
/// `0x5E4 <-> 0x5AC`, `0x5BC <-> 0x584`, `0x5F4 <-> 0x5F8`,
/// `0x80828278 <-> 0x808282B8` and `li r0,0` instead of `li r0,1`; all four
/// differences were read from the raw words.
pub unsafe fn fn_8064f6a0(this: usize) {
    abi_call1!(crate::platform::rel(0x8064_EC70), this);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera == 0 || platform::read_u8(camera + 0x3DC) == 0 {
        return;
    }

    let one = platform::read_f32(crate::platform::rel(0x807C_8704));
    let limit = (platform::read_f32(this + 0x5E4) - one) - platform::read_f32(crate::platform::rel(0x807C_870C));
    if call_f32_1(0x8016_8080, (this + 0x5BC) as u32) < limit {
        return;
    }

    let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F4)]);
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

    let span = crate::platform::in_frame(crate::platform::rel(0x8065_05B0u32), || fn_806505b0());
    let speed = (platform::read_f32(this + 0x5AC) - one) / span;
    platform::write_f32(this + 0x5FC, speed);
    call_f32_u32(0x8016_80E0, speed, (this + 0x584) as u32);
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_8708)),
        (this + 0x584) as u32,
    );

    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;
    if camera != 0 {
        let mode = platform::read_u32(this + 0x600);
        if mode == 2 {
            platform::write_u8(camera + 0x3F6, platform::read_u8(camera + 0x3F4));
            platform::write_u8(camera + 0x3F4, 0);
        } else if mode == 3 {
            platform::write_u8(camera + 0x3F7, platform::read_u8(camera + 0x3F5));
            platform::write_u8(camera + 0x3F5, 0);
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
/// high - a member of the [`fn_8064f390`]/[`fn_8064f6a0`] family with the
/// length gate and `0x8064EC70` calls absent; every field offset, the two
/// guards, the `0x8082_8338` descriptor and the camera speed sources
/// `+0x3EC`/`+0x3F0` were read from the raw words.
pub unsafe fn fn_8064f510(this: usize) {
    let mode = platform::read_u32(this + 0x600);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;

    if mode == 0 {
        if camera == 0
            || platform::read_u8(camera + 0x3F6) != 0
            || platform::read_u8(camera + 0x3F4) == 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F8)]);
        abi_call4!(
            0x8016_51F0,
            this + 0x5BC,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        let speed = platform::read_f32(camera + 0x3EC);
        platform::write_f32(this + 0x5FC, speed);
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
            || platform::read_u8(camera + 0x3F7) != 0
            || platform::read_u8(camera + 0x3F5) == 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F8)]);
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
        let speed = platform::read_f32(camera + 0x3F0);
        platform::write_f32(this + 0x5FC, speed);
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
/// the pan back, switching the `+0x600` mode between `0` and `1`.
///
/// # Original
/// - Ghidra: `FUN_8064f820` at `0x8064F820` (360 bytes)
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
/// Mirrors [`fn_8064f510`] with the camera guards inverted
/// (`+0x3F6 != 0 && +0x3F4 == 0` for mode `0`, `+0x3F7 != 0 && +0x3F5 == 0`
/// for mode `1`), the `+0x584` mover/clip pair substituted for `+0x5BC`/
/// `+0x5F8`, and the `0xD4` callback dispatched with `0x808282F8`.
///
/// # Safety
/// `this` must be live; `0x808283E8` must be null or a valid camera record.
///
/// # Confidence
/// high - the same body as [`fn_8064f510`] with `0x5F4 <-> 0x5F8`,
/// `0x584 <-> 0x5BC`, `0x8082_82F8 <-> 0x8082_8338` and all four guard bytes
/// flipped; both differences were read from the raw words.
pub unsafe fn fn_8064f820(this: usize) {
    let mode = platform::read_u32(this + 0x600);
    let camera = platform::read_u32(crate::platform::rel(0x8082_83E8)) as usize;

    if mode == 0 {
        if camera == 0
            || platform::read_u8(camera + 0x3F6) == 0
            || platform::read_u8(camera + 0x3F4) != 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F4)]);
        abi_call4!(
            0x8016_51F0,
            this + 0x584,
            this + 0x544,
            clip.as_mut_ptr() as u32,
            1
        );
        let speed = platform::read_f32(camera + 0x3EC);
        platform::write_f32(this + 0x5FC, speed);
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
            || platform::read_u8(camera + 0x3F7) == 0
            || platform::read_u8(camera + 0x3F5) != 0
        {
            return;
        }

        let mut clip = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x5F4)]);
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
        let speed = platform::read_f32(camera + 0x3F0);
        platform::write_f32(this + 0x5FC, speed);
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
pub unsafe fn fn_80650020(object: usize, free: i32) -> usize {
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
pub unsafe fn fn_80650140(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_80650170(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
