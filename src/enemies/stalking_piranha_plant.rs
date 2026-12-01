//! `daEnWalkPakkun_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `Attack` state entry: binds the `attack` clip, clears the heading and arms
/// the 180-frame attack timer.
///
/// When the `+0x394` helper is already in `0x80B79178` the clip is rebound
/// first. Either way the facing speed becomes `0x80B32520[side]`, the two
/// other motion words are cleared, `+0x5E0` records whether that speed is
/// negative, and `+0x360` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80b1b110` at `0x80B1B110` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b110_FUN_80b1b110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Binds one clip, requests no sound, writes five words and may write
/// `+0x5DC`.
///
/// # Safety
/// The model holder, the `+0x394` helper and the state word must be valid.
///
/// # Confidence
/// medium - every offset and constant is literal; the `0x800B2EE0(2)` result
/// is used as a random delay and its range is not established.
pub unsafe fn fn_80b1b110(this: usize) {
    let holder = this + 0x394;
    let state = call1(
        platform::read_u32(platform::read_u32(holder) as usize + 0x2C) as usize,
        holder as u32,
    ) as usize;
    if call2(
        platform::read_u32(platform::read_u32(state) as usize + 0x18) as usize,
        state as u32,
        crate::platform::rel(EN81_NAME_80B79178),
    ) != 0
    {
        let mut clip = crate::platform::GuestLocal::new( [call2(
            EN81_FN_8023A0B0,
            (this + 0x540) as u32,
            crate::platform::rel(EN81_STR_80B6ADE8),
        )]);
        call4(
            EN81_FN_801651F0,
            (this + 0x584) as u32,
            (this + 0x544) as u32,
            clip.as_mut_ptr() as u32,
            0,
        );
        call3_f64(
            EN81_FN_80169F80,
            read_f32(crate::platform::rel(EN81_DAT_80B324B4)) as f64,
            (this + 0x544) as u32,
            (this + 0x584) as u32,
        );
        call2_f64(
            EN81_FN_801680E0,
            read_f32(crate::platform::rel(EN81_DAT_80B32498)) as f64,
            (this + 0x584) as u32,
        );
        let delay = call1(EN81_FN_800B2EE0, 2) as i32;
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc(delay.wrapping_mul(0x80).wrapping_add(0x78) as u32);
    }

    let zero = platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let speed = read_f32(crate::platform::rel(EN81_DAT_80B32520) + side * 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5e0(if speed < read_f32(crate::platform::rel(EN81_DAT_80B324B4)) {
            1
        } else {
            0
        });
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// `Walk` state step: runs the base updates, watches the walk gate and either
/// counts the attack timer down or re-enters `Walk` after the turn.
///
/// # Original
/// - Ghidra: `FUN_80b1b230` at `0x80B1B230` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b230_FUN_80b1b230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances the animation, may clear `+0xEC`, decrements `+0x5DC` and switches
/// state through the class vtable.
///
/// # Safety
/// The `+0x544` holder, the `+0x1EC` controller and the class vtable must be
/// valid.
///
/// # Confidence
/// high - the three base calls, the two gate branches and both state targets
/// are literal.
pub unsafe fn fn_80b1b230(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(EN81_FN_8006CDE0, this as u32);
    call1(EN81_FN_800955F0, this as u32);

    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5e0(if crate::game::layouts::DBaseActor::at(this as usize).speed().x() < read_f32(crate::platform::rel(EN81_DAT_80B324B4)) {
            1
        } else {
            0
        });

    call2(EN81_FN_80072CB0, (this + 0x1EC) as u32, 0);
    call1(EN81_FN_80072BC0, (this + 0x1EC) as u32);
    if call1(EN81_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4))));
    }

    if fn_80b1a760(this) == 0 {
        let state = crate::game::layouts::DActor::at(this as usize).action_state();
        if state == 1 {
            let next = (crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5dc() as i32) - 1;
            crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc((next) as u32);
            if next < 1 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        } else if state == 2 {
            let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
            let start = crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5c4();
            let bound = crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x();
            let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            if x < start || start <= bound {
                if x <= start && start < bound {
                    call2(
                        platform::read_u32(class + 0xD4) as usize,
                        this as u32,
                        crate::platform::rel(EN81_NAME_80B791B8),
                    );
                }
            } else {
                call2(
                    platform::read_u32(class + 0xD4) as usize,
                    this as u32,
                    crate::platform::rel(EN81_NAME_80B791B8),
                );
            }
        }
    } else {
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN81_NAME_80B79178),
        );
    }
}

/// `AttackSt` state entry: binds `attack_st`, applies its two rates and derives
/// the per-tick turn step from the side angle table.
///
/// The step is `|0x80B32488[side]| / (int)+0x5AC`, stored at `+0x5D0`. The
/// three motion words are cleared before it is stored.
///
/// # Original
/// - Ghidra: `FUN_80b1b4f0` at `0x80B1B4F0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b4f0_FUN_80b1b4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose `+0x5AC` duration seeds the turn step.
///
/// # Side effects
/// Binds one clip, writes two rates, clears three motion words and stores
/// `+0x5D0`.
///
/// # Safety
/// The model holder and the side table must be valid; `+0x5AC` must be
/// non-zero or the original would trap on the division.
///
/// # Confidence
/// high - the clip name, both rates, the table read and the division are
/// literal.
pub unsafe fn fn_80b1b4f0(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        EN81_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN81_STR_80B6ADF8),
    )]);
    call4(
        EN81_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        EN81_FN_80169F80,
        read_f32(crate::platform::rel(EN81_DAT_80B324B4)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN81_FN_801680E0,
        read_f32(crate::platform::rel(EN81_DAT_80B32498)) as f64,
        (this + 0x584) as u32,
    );

    // observed: the export also materialises `(int)+0x5AC` in a dead local.
    let duration = crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5ac() as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let angle = read_i16(crate::platform::rel(EN81_DAT_80B32488) + side * 2) as i32;
    let magnitude = call1(EN81_FN_802DE514, angle as u32) as i32;

    let zero = platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d0((magnitude / duration) as u16);
}

/// `Attack` frame step: advance the clip, steer `+0x102` toward zero and fire
/// sound `0x1B2` when the turn starts, then enter `0x80B791F8` once both the
/// turn and the clip query complete.
///
/// # Original
/// - Ghidra: `FUN_80b1b5c0` at `0x80B1B5C0` (304 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b5c0_FUN_80b1b5c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, may clear `+0xEC`, updates `+0x5D2`, requests a sound
/// and switches state.
///
/// # Safety
/// The holders, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the turn call, the mirror-angle arithmetic, the rate `0x80B32528`
/// and the sound id are literal.
pub unsafe fn fn_80b1b5c0(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(EN81_FN_8006CDE0, this as u32);
    call1(EN81_FN_800955F0, this as u32);
    call1(EN81_FN_80072BC0, (this + 0x1EC) as u32);
    if call1(EN81_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4))));
    }

    let turning = call3(
        EN81_FN_8015F4F0,
        (this + 0x102) as u32,
        0,
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5d0() as u32,
    );
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let mirror = (platform::read_u8(EN81_DAT_8042C1A0 + side) as i8 as i32) * 0x3555
        - (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i32;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d2(mirror as u16);

    let blended = call2_f64(
        EN81_FN_801690E0,
        read_f32(crate::platform::rel(EN81_DAT_80B32528)) as f64,
        (this + 0x584) as u32,
    );
    if blended != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            EN81_FN_8006A4B0,
            point.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            EN81_FN_80197F00,
            platform::read_u32(EN81_DAT_80429D5C),
            0x1B2,
            point.as_ptr() as u32,
            0,
        );
    }

    if turning != 0 && call1(EN81_FN_80169020, (this + 0x584) as u32) != 0 {
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN81_NAME_80B791F8),
        );
    }
}

/// `Attack` entry: binds the `attack` clip at rate `0x80B324F4`, clears the
/// heading and the 180-frame timer.
///
/// # Original
/// - Ghidra: `FUN_80b1b6f0` at `0x80B1B6F0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b6f0_FUN_80b1b6f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Binds one clip, writes two rates, the timer `+0x5DC = 0xB4` and the zero
/// heading at `+0x102`.
///
/// # Safety
/// The model holder must be valid.
///
/// # Confidence
/// high - the clip name, both rates and the two constant stores are literal.
pub unsafe fn fn_80b1b6f0(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        EN81_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN81_STR_80B6AE04),
    )]);
    call4(
        EN81_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        EN81_FN_80169F80,
        read_f32(crate::platform::rel(EN81_DAT_80B324F4)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN81_FN_801680E0,
        read_f32(crate::platform::rel(EN81_DAT_80B32498)) as f64,
        (this + 0x584) as u32,
    );
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc(0xB4);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// `Attack` wait step: count `+0x5DC` down and enter `0x80B79238` when it
/// goes negative.
///
/// # Original
/// - Ghidra: `FUN_80b1b790` at `0x80B1B790` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b790_FUN_80b1b790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, may clear `+0xEC`, decrements `+0x5DC` and switches
/// state.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// high - every call and both stores are literal.
pub unsafe fn fn_80b1b790(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(EN81_FN_8006CDE0, this as u32);
    call1(EN81_FN_800955F0, this as u32);
    call1(EN81_FN_80072BC0, (this + 0x1EC) as u32);
    if call1(EN81_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4))));
    }

    let next = (crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5dc() as i32) - 1;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5dc((next) as u32);
    if next < 0 {
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN81_NAME_80B79238),
        );
    }
}

/// `AttackEd` entry: binds `attack_ed`, applies its rates and derives the turn
/// step from the side angle table.
///
/// The rates are `0x80B324BC` and `0x80B32498`; unlike
/// [`fn_80b1b4f0`] the three motion words are not cleared here.
///
/// # Original
/// - Ghidra: `FUN_80b1b830` at `0x80B1B830` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b830_FUN_80b1b830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor whose `+0x5AC` duration seeds the turn step.
///
/// # Side effects
/// Binds one clip, writes two rates and stores `+0x5D0`.
///
/// # Safety
/// The model holder must be valid; `+0x5AC` must be non-zero or the original
/// would trap on the division.
///
/// # Confidence
/// high - the clip name, both rates, the table read and the division are
/// literal.
pub unsafe fn fn_80b1b830(this: usize) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        EN81_FN_8023A0B0,
        (this + 0x540) as u32,
        crate::platform::rel(EN81_STR_80B6AE0C),
    )]);
    call4(
        EN81_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        EN81_FN_80169F80,
        read_f32(crate::platform::rel(EN81_DAT_80B324BC)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        EN81_FN_801680E0,
        read_f32(crate::platform::rel(EN81_DAT_80B32498)) as f64,
        (this + 0x584) as u32,
    );

    let duration = crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5ac() as i32;
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let angle = read_i16(crate::platform::rel(EN81_DAT_80B32488) + side * 2) as i32;
    let magnitude = call1(EN81_FN_802DE514, angle as u32) as i32;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d0((magnitude / duration) as u16);
}

/// `AttackEd` frame step: steer `+0x102` back to the side angle, fire sound
/// `0x1B3` while turning and enter `0x80B79138` once both the turn and the
/// clip query complete.
///
/// # Original
/// - Ghidra: `FUN_80b1b8f0` at `0x80B1B8F0` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b8f0_FUN_80b1b8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `pakkun_walk` actor.
///
/// # Side effects
/// Advances animation, updates `+0x5D2`, may write `+0x102`, requests a sound
/// and switches state.
///
/// # Safety
/// The holders, the class vtable and the sound manager must be valid.
///
/// # Confidence
/// high - the target angle, the mirror arithmetic, the rate `0x80B3252C` and
/// the sound id are literal.
pub unsafe fn fn_80b1b8f0(this: usize) {
    let holder = this + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);

    call1(EN81_FN_8006CDE0, this as u32);
    call1(EN81_FN_800955F0, this as u32);
    call1(EN81_FN_80072BC0, (this + 0x1EC) as u32);
    if call1(EN81_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN81_DAT_80B324B4))));
    }

    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let target_angle = read_i16(crate::platform::rel(EN81_DAT_80B32488) + side * 2);
    let turning = call3(
        EN81_FN_8015F4F0,
        (this + 0x102) as u32,
        target_angle as i32 as u32,
        crate::game::layouts::DaEnWalkPakkun::at(this as usize).unk_5d0() as u32,
    );
    let mirror = (platform::read_u8(EN81_DAT_8042C1A0 + side) as i8 as i32) * 0x3555
        - (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i32;
    crate::game::layouts::DaEnWalkPakkun::at(this as usize).set_unk_5d2(mirror as u16);

    let blended = call2_f64(
        EN81_FN_801690E0,
        read_f32(crate::platform::rel(EN81_DAT_80B3252C)) as f64,
        (this + 0x584) as u32,
    );
    if blended != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(
            EN81_FN_8006A4B0,
            point.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            EN81_FN_80197F00,
            platform::read_u32(EN81_DAT_80429D5C),
            0x1B3,
            point.as_ptr() as u32,
            0,
        );
    }

    if turning != 0 && call1(EN81_FN_80169020, (this + 0x584) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((target_angle as u16) as i16);
        let class = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            this as u32,
            crate::platform::rel(EN81_NAME_80B79138),
        );
    }
}

/// Per-frame step with a fixed-point pivot target and a clamped short step.
///
/// # Original
/// - Ghidra: `FUN_80b1b3f0` at `0x80B1B3F0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1b3f0_FUN_80b1b3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x348` the side byte, `+0x5D2` the pivot angle,
///   `+0x1EC` the shared body object, `+0x544` the animation holder.
///
/// # Side effects
/// Updates the holder and both base objects, clears `+0xEC` when the body
/// reports motion, steps `+0x5D2` by `0x600` toward the side-dependent target
/// and dispatches `+0xD4` with `0x80B79138` when both gates pass.
///
/// # Safety
/// The `+0x544` holder and `+0x1EC` body object must be live.
///
/// # Confidence
/// medium - the arithmetic is exact, but the `main.dol` byte table at
/// `0x8042C1A0` is indexed by the side byte and consumed arithmetically
/// (sign-extended, times `13653`), so a byte-exact port still needs that table.
pub unsafe fn fn_80b1b3f0(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    call1(W132_FN_8006CDE0, this as u32);
    call1(W132_FN_800955F0, this as u32);

    call2(W133_FN_80072CB0, (this + 0x1EC) as u32, 0);
    call1(W132_FN_80072BC0, (this + 0x1EC) as u32);
    if call1(W133_FN_80070CB0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W133_DAT_80B324B4)));
    }

    let gate = call1(crate::platform::rel(W133_FN_80B1B0E0), this as u32);

    // observed: `lbzx` + `extsb` + `mulli 13653`, minus the `lhax` halfword.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let count = (platform::read_u8(W132_TABLE_8042C1A0 + side) as i8) as i32;
    let offset = (platform::read_u16(crate::platform::rel(W133_TABLE_80B32488) + side * 2) as i16) as i32;
    let target = ((count * 13653 - offset) as i16 as i32) as u32;

    let stepped = call3(W133_FN_8015F4F0, (this + 0x5D2) as u32, target, 0x600);
    if gate != 0 && stepped != 0 {
        w130_state_call(this, crate::platform::rel(W133_TOKEN_80B79138));
    }
}
