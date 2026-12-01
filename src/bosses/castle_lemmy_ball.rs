//! `daCastleLemmyBall_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the Lemmy-ball actor's spawn animation and effect.
///
/// Refreshes the actor vtable (`+0x370`), the `+0x840` interface (`+0x14`),
/// clamps `+0x8A0` with `0x8015F470` and runs the base update `0x806B53F0`.
/// When the clamp reports zero it binds the `lemmy_ball` resource, samples the
/// animation with `0x80168180` and spawns `Wm_ob_ballgrowbig`; finally it
/// clears the `+0xEC` flag while `0x80072BC0` reports a live child.
///
/// # Original
/// - Ghidra: `FUN_80671620` at `0x80671620` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671620_FUN_80671620.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_80670640`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Virtual calls on `+0x60` and `+0x840`, the `Wm_ob_ballgrowbig` effect and a
/// store to `+0xEC`.
///
/// # Safety
/// All vtables and the `+0x544` animation interface must be live.
///
/// # Confidence
/// medium - every call is literal; the vtable slot arguments dropped by Ghidra
/// are assumed to be `this`, and the `0x8015F470` float ABI is inferred from its
/// call sites.
pub unsafe fn fn_80671620(this: usize) {
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    abi_call1!(platform::read_u32(vtable + 0x370) as usize, this);
    vmethod0(this + 0x840, 0x14);

    let clamp = call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(this + 0x8A4),
        platform::read_f32(crate::platform::rel(0x807C_90AC)),
        (this + 0x8A0) as u32,
    );
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    abi_call1!(platform::read_u32(vtable + 0x304) as usize, this);
    fn_806b53f0(this);

    if clamp == 0 {
        let mut resource = crate::platform::GuestLocal::new( [0u32; 2]);
        resource[0] = abi_call1!(0x8016_8400, this + 0x544);
        let entry = abi_call2!(0x8023_B200, resource.as_mut_ptr() as usize, crate::platform::rel(0x807E_9EE0u32));
        let value = if entry != 0 {
            platform::read_u32(entry as usize + 0x0C)
        } else {
            0
        };
        let mut frame = crate::platform::GuestLocal::new( [0u32; 14]); // 0x38-byte animation sample
        abi_call3!(
            0x8016_8180,
            this + 0x544,
            value,
            frame.as_mut_ptr() as usize
        );
        let effect_vtable = platform::read_u32(this + 0x8B8) as usize;
        abi_call4!(
            platform::read_u32(effect_vtable + 0xA4) as usize,
            this + 0x8B8,
            crate::platform::rel(0x807E_9EECu32),
            0,
            frame.as_ptr() as usize
        );
    }

    if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_90BC))));
    }
}

/// Enters the "ball thrown" state of the Lemmy-ball actor.
///
/// Resets `+0x8A0`, binds the `throw_ball_big_ed_wait` animation, seeds both
/// clip handles, writes the `+0x89D` countdown and state id `1` at `+0x360`,
/// then plays sound `0x543`.
///
/// # Original
/// - Ghidra: `FUN_80671740` at `0x80671740` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671740_FUN_80671740.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_80670640`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two clip interfaces, `+0x89D`, `+0x360`, and queues sound `0x543`
/// through `0x80198C30`.
///
/// # Safety
/// The `+0x540`/`+0x544`/`+0x584` animation objects must be live.
///
/// # Confidence
/// high - the resource name, sound id and state stores are literal.
pub unsafe fn fn_80671740(this: usize) {
    platform::write_u32(this + 0x8A0, platform::read_u32(crate::platform::rel(0x807C_90BC)));

    let mut resource = crate::platform::GuestLocal::new( [0u32; 1]);
    resource[0] = abi_call2!(0x8023_A0B0, this + 0x540, crate::platform::rel(0x807E_9E74u32));
    abi_call4!(
        0x8016_51F0,
        this + 0x584,
        this + 0x544,
        resource.as_ptr() as usize,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9108)),
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        (this + 0x584) as u32,
    );
    platform::write_u8(this + 0x89D, 10);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x543,
        position.as_ptr() as usize,
        0
    );
}

/// Runs the two-phase "ball grows big" animation of the Lemmy-ball actor.
///
/// Phase `1` clamps `+0x8A0`, runs the base update, grows the `+0x89D` value by
/// `0x807C90D4` (capped at `0x807C9118`), spawns `Wm_ob_ballgrowbig` and
/// advances to phase `2` when the clamp reports nonzero. Phase `2` shrinks the
/// same byte by `0x807C911C`; below `10` it clears the byte and moves to phase
/// `3`. The `+0xEC` flag is cleared while `0x80072BC0` reports a live child.
///
/// # Original
/// - Ghidra: `FUN_80671810` at `0x80671810` (476 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671810_FUN_80671810.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_80670640`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Virtual calls, the `Wm_ob_ballgrowbig` effect, and stores to `+0x89D`,
/// `+0x360` and `+0xEC`.
///
/// # Safety
/// The actor vtables and the `+0x544` animation interface must be live.
///
/// # Confidence
/// medium - the control flow and constants are literal; the fixed-point
/// `CONCAT44(0x43300000, ...)` blocks are Ghidra's byte-to-float conversion, and
/// the vtable arguments are inferred.
pub unsafe fn fn_80671810(this: usize) {
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    abi_call1!(platform::read_u32(vtable + 0x370) as usize, this);
    vmethod0(this + 0x840, 0x14);

    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        let flag = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(this + 0x8A4),
            platform::read_f32(crate::platform::rel(0x807C_90AC)),
            (this + 0x8A0) as u32,
        );
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        abi_call1!(platform::read_u32(vtable + 0x304) as usize, this);
        fn_806b53f0(this);

        // observed: the CONCAT44(0x43300000, byte) sequence only widens the
        // `+0x89D` byte to a float before the multiply.
        let byte = platform::read_u8(this + 0x89D) as f32;
        let mut grown = platform::read_f32(crate::platform::rel(0x807C_90D4)) * byte;
        let cap = platform::read_f32(crate::platform::rel(0x807C_9118));
        if cap < grown {
            grown = cap;
        }
        platform::write_u8(this + 0x89D, grown as i32 as u8);

        let mut resource = crate::platform::GuestLocal::new( [0u32; 2]);
        resource[0] = abi_call1!(0x8016_8400, this + 0x544);
        let entry = abi_call2!(0x8023_B200, resource.as_mut_ptr() as usize, crate::platform::rel(0x807E_9EE0u32));
        let value = if entry != 0 {
            platform::read_u32(entry as usize + 0x0C)
        } else {
            0
        };
        let mut frame = crate::platform::GuestLocal::new( [0u32; 12]);
        abi_call3!(
            0x8016_8180,
            this + 0x544,
            value,
            frame.as_mut_ptr() as usize
        );
        let effect_vtable = platform::read_u32(this + 0x8B8) as usize;
        abi_call4!(
            platform::read_u32(effect_vtable + 0xA4) as usize,
            this + 0x8B8,
            crate::platform::rel(0x807E_9EECu32),
            0,
            frame.as_ptr() as usize
        );
        if flag != 0 {
            let step = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
            crate::game::layouts::DActor::at(this as usize).set_action_state((step + 1) as u32);
        }
    } else if state == 2 {
        let byte = platform::read_u8(this + 0x89D) as f32;
        let shrunk = (platform::read_f32(crate::platform::rel(0x807C_911C)) * byte) as u32;
        platform::write_u8(this + 0x89D, shrunk as u8);
        if (shrunk & 0xFF) < 10 {
            platform::write_u8(this + 0x89D, 0);
            crate::game::layouts::DActor::at(this as usize).set_action_state(3);
        }
    }

    if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_90BC))));
    }
}

/// Resets the Lemmy-ball actor to its idle state and plays sound `0x541`.
///
/// # Original
/// - Ghidra: `FUN_806719f0` at `0x806719f0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806719f0_FUN_806719f0.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_80670640`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0xE8`, `+0x8AC`, `+0x8B0` and the `+0x8B4` flag, then
/// queues sound `0x541` at the `+0xAC` position.
///
/// # Safety
/// `this` must be live and `0x8006A4B0`/`0x80198C30` callable.
///
/// # Confidence
/// high - every store and the sound id are literal.
pub unsafe fn fn_806719f0(this: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_90BC));
    let seed = platform::read_u32(crate::platform::rel(0x807C_90B8));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    platform::write_u32(this + 0x8AC, seed);
    platform::write_u32(this + 0x8B0, seed);
    platform::write_u8(this + 0x8B4, 0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x541,
        position.as_ptr() as usize,
        0
    );
}

/// Advances the actor's two animated scale tracks and latches the landing bit.
///
/// Rebuilds both `+0x8AC`/`+0x8B0` tracks with `0x8015F470`, applies the
/// virtual `+0x284` scale to `+0xDC`/`+0xE0`, and when the second track reports
/// nonzero and `0x80072BC0` finds a live child, calls `0x806B4F90` and sets
/// `+0x8B4`.
///
/// # Original
/// - Ghidra: `FUN_80671bd0` at `0x80671bd0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671bd0_FUN_80671bd0.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Virtual calls on `+0x544` (`+0x1C`) and `+0x60` (`+0x284`), plus stores to
/// `+0xDC`, `+0xE0`, `+0x8AC`, `+0x8B0` and `+0x8B4`.
///
/// # Safety
/// The animation object at `+0x544` and the actor vtable must be live.
///
/// # Confidence
/// medium - the calls and stores are literal; the float ABI of `0x8015F470` and
/// the dropped vtable `this` argument are inferred.
pub unsafe fn fn_80671bd0(this: usize) {
    vmethod0(this + 0x544, 0x1C);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + 0x8AC) as u32,
    );
    let landed = call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + 0x8B0) as u32,
    );

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let scale = call_f32_1(platform::read_u32(vtable + 0x284) as usize, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(platform::read_f32(this + 0x8AC) * scale);
    let scale = call_f32_1(platform::read_u32(vtable + 0x284) as usize, this as u32);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(platform::read_f32(this + 0x8B0) * scale);

    if landed != 0 && abi_call1!(0x8007_2BC0, this + 0x1EC) != 0 {
        abi_call1!(crate::platform::rel(0x806B_4F90), this);
        platform::write_u8(this + 0x8B4, 1);
    }
}

/// Enters the Lemmy-ball "throw" sub-state and plays sound `0x541`.
///
/// # Original
/// - Ghidra: `FUN_80671cd0` at `0x80671cd0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671cd0_FUN_80671cd0.c`
///
/// # Arguments
/// * `this` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0x114`, `+0xE8` and the `+0x360` state, then queues sound
/// `0x541` at the `+0xAC` position.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the negative float seed, stores and sound id are literal.
pub unsafe fn fn_80671cd0(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9090))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_9098)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_90BC))));

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x541,
        position.as_ptr() as usize,
        0
    );
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Advances the two balloon scales and the vertical offset of the lift actor.
///
/// `0x8015F470(value, rate, &field)` steps the two `+0x8AC`/`+0x8B0` scalars.
/// In state `1` the actor's `+0xDC`/`+0xE0` scale pair is refreshed from them
/// and `+0xB0` follows `+0x6C4 + scale * (vfunc(+0x288)/vfunc(+0x284))`; when
/// the second step converges the state advances to `2`. State `2` uses the same
/// interpolation but retires through `0x806B4F90`/`0x80072BC0` on convergence.
///
/// # Original
/// - Ghidra: `FUN_80671d70` at `0x80671D70` (536 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671d70_FUN_80671d70.c`
///
/// # Arguments
/// * `this` - lift actor; `+0x360` state, `+0x544` interface, `+0x8AC`/`+0x8B0`
///   scale steps, `+0xDC`/`+0xE0` scale pair, `+0x6C4` base height, `+0xB0`
///   world y.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scales, `+0xB0`, the state and, at retirement, `+0x1EC`.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable and `+0x544` interface.
///
/// # Confidence
/// medium - both states, all four step constants and the virtual scale ratio
/// are literal; the `+0x284`/`+0x288` virtuals and `0x806B4F90` are named by
/// their use only.
pub unsafe fn fn_80671d70(this: usize) {
    let update = ptr_at(ptr_at(this + 0x544) + 0x1C);
    abi_call1!(update, this + 0x544);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        let _ = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_9128)),
            platform::read_f32(crate::platform::rel(0x807C_9134)),
            (this + 0x8AC) as u32,
        );
        let done = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_9130)),
            platform::read_f32(crate::platform::rel(0x807C_9134)),
            (this + 0x8B0) as u32,
        );

        let width_scale = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(platform::read_f32(this + 0x8AC) * width_scale);
        let height_scale = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(platform::read_f32(this + 0x8B0) * height_scale);
        let divisor = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
        let numerator = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x288), this as u32);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(this + 0x6C4)
                + crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (numerator / divisor));
        if done != 0 {
            crate::game::layouts::DActor::at(this as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 2 {
        let _ = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_90B8)),
            platform::read_f32(crate::platform::rel(0x807C_9138)),
            (this + 0x8AC) as u32,
        );
        let done = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_90B8)),
            platform::read_f32(crate::platform::rel(0x807C_9138)),
            (this + 0x8B0) as u32,
        );

        let width_scale = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(platform::read_f32(this + 0x8AC) * width_scale);
        let height_scale = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(platform::read_f32(this + 0x8B0) * height_scale);

        if done != 0 {
            abi_call1!(crate::platform::rel(0x806B_4F90), this);
            abi_call1!(0x8007_2BC0, this + 0x1EC);
        } else {
            let divisor = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x284), this as u32);
            let numerator = call_f32_1(ptr_at(ptr_at(this + 0x60) + 0x288), this as u32);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(this + 0x6C4)
                    + crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (numerator / divisor));
        }
    }
}

/// Enters the "ball waits big" state of the Lemmy-ball actor.
///
/// Clears `+0x8A0`, counts the remaining wait steps with [`fn_80671280`], binds
/// the `wait_ball_big` clip and seeds it with the count and with the frame that
/// the `+0x584` clip currently shows; finally it queues sound `0x54B` at the
/// `+0xAC` position.
///
/// # Original
/// - Ghidra: `FUN_80671510` at `0x80671510` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671510_FUN_80671510.c`
///
/// # Arguments
/// * `this` - live Lemmy-ball actor; animation `+0x540`/`+0x544`/`+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8A0`, binds a clip through `0x8023A0B0`/`0x801651F0`, seeds the
/// frame through `0x80169F80`/`0x80168FE0`, and plays sound `0x54B` through
/// `0x80198C30`.
///
/// # Safety
/// The `+0x540`/`+0x544`/`+0x584` animation objects must be live.
///
/// # Confidence
/// medium - the count, the `wait_ball_big` name, the sound id and the call order
/// are literal; the `0x80168080` read / `0x80168FE0` reseed pair is identified by
/// shape from [`fn_80671740`].
pub unsafe fn fn_80671510(this: usize) {
    platform::write_f32(this + 0x8A0, platform::read_f32(crate::platform::rel(0x807C_90BC)));

    // observed: signed 32-bit count widened through the 0x807C9110 magic pair.
    let count = fn_80671280(this) as f32;
    let frame = call_f32_1(0x8016_8080, (this + 0x584) as u32);

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + 0x540, crate::platform::rel(0x807E_9ED0u32))]); // "wait_ball_big"
    abi_call4!(
        0x8016_51F0,
        this + 0x584,
        this + 0x544,
        clip.as_mut_ptr() as usize,
        0
    );
    call_f32_u32x2(0x8016_9F80, count, (this + 0x544) as u32, (this + 0x584) as u32);
    call_f32_u32(0x8016_8FE0, frame, (this + 0x584) as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x54B,
        position.as_ptr() as usize,
        0
    );
}

/// Rebuilds both scale tracks of the Lemmy-ball actor from its virtual scale.
///
/// Advances the `+0x544` animation, rebuilds `+0x8AC` from `1.2` and `+0x8B0`
/// from `0.8` with the shared `0.013333334` step, then multiplies the two tracks
/// by the `+0x60` vtable slot `+0x284` and derives `+0xB0` from `+0x6C4`,
/// `+0xE0` and the ratio of slots `+0x288`/`+0x284`.
///
/// # Original
/// - Ghidra: `FUN_80671a80` at `0x80671A80` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671a80_FUN_80671a80.c`
///
/// # Arguments
/// * `this` - live Lemmy-ball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0x8015F470` rebuilds, four `+0x60` vtable calls, and stores to `+0xDC`,
/// `+0xE0` and `+0xB0`.
///
/// # Safety
/// The `+0x544` animation object and the actor vtable must be live.
///
/// # Confidence
/// high - the constants `0x807C9128`/`0x807C912C`/`0x807C9130`, the four virtual
/// slots and the arithmetic order all match [`fn_80671bd0`].
pub unsafe fn fn_80671a80(this: usize) {
    vmethod0(this + 0x544, 0x1C);

    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_9128)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + 0x8AC) as u32,
    );
    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_9130)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + 0x8B0) as u32,
    );

    let scale = actor_method0_f32(this, 0x284);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(platform::read_f32(this + 0x8AC) * scale);
    let scale = actor_method0_f32(this, 0x284);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(platform::read_f32(this + 0x8B0) * scale);

    let scale = actor_method0_f32(this, 0x284);
    let rate = actor_method0_f32(this, 0x288);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(this + 0x6C4) + crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (rate / scale));
}
