//! `daCastleLemmyBall_c`: 29 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80672e20Current, RecResultOf8023b200CastleLemmyBall};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DaCastleLemmyBall};
use crate::bosses::boss::actor_method;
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
/// * `this` - live actor from [`da_castle_lemmy_ball_c_class_init`].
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
pub unsafe fn da_castle_lemmy_ball_execute_state_fill_air(this: usize) {
    abi_call1!(actor_method(this, 0x370), this);
    vmethod0(this + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0x14);

    let clamp = call_f32x2_u32(
        0x8015_F470,
        DaCastleLemmyBall::at(this).step_limit(),
        platform::read_f32(crate::platform::rel(0x807C_90AC)),
        (this + DaCastleLemmyBall::OFFSET_STEP_START) as u32,
    );
    abi_call1!(actor_method(this, 0x304), this);
    crate::platform::call1(crate::platform::rel(0x806B_53F0usize), this as u32);

    if clamp == 0 {
        let mut resource = crate::platform::GuestLocal::new([0u32; 2]);
        resource[0] = abi_call1!(0x8016_8400, this + DaCastleLemmyBall::OFFSET_MODEL);
        let entry = abi_call2!(
            0x8023_B200,
            resource.as_mut_ptr() as usize,
            crate::platform::rel(0x807E_9EE0u32)
        );
        let value = if entry != 0 {
            RecResultOf8023b200CastleLemmyBall::at(entry as usize).unk_c()
        } else {
            0
        };
        let mut frame = crate::platform::GuestLocal::new([0u32; 14]); // 0x38-byte animation sample
        abi_call3!(
            0x8016_8180,
            this + DaCastleLemmyBall::OFFSET_MODEL,
            value,
            frame.as_mut_ptr() as usize
        );
        let effect_vtable = DaCastleLemmyBall::at(this).effect_8b8() as usize;
        abi_call4!(
            platform::read_u32(effect_vtable + 0xA4) as usize,
            this + DaCastleLemmyBall::OFFSET_EFFECT_8B8,
            crate::platform::rel(0x807E_9EECu32),
            0,
            frame.as_ptr() as usize
        );
    }

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(this as usize)
            .speed()
            .set_y(f32::from_bits(platform::read_u32(crate::platform::rel(
                0x807C_90BC,
            ))));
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
/// * `this` - live actor from [`da_castle_lemmy_ball_c_class_init`].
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
pub unsafe fn da_castle_lemmy_ball_initialize_state_fill_air_on_damage(this: usize) {
    DaCastleLemmyBall::at(this).set_step_start(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_90BC))));

    let mut resource = crate::platform::GuestLocal::new( [0u32; 1]);
    resource[0] = abi_call2!(0x8023_A0B0, this + DaCastleLemmyBall::OFFSET_RES_FILE, crate::platform::rel(0x807E_9E74u32));
    abi_call4!(
        0x8016_51F0,
        this + DaCastleLemmyBall::OFFSET_CHR_ANIM,
        this + DaCastleLemmyBall::OFFSET_MODEL,
        resource.as_ptr() as usize,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9108)),
        (this + DaCastleLemmyBall::OFFSET_MODEL) as u32,
        (this + DaCastleLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        (this + DaCastleLemmyBall::OFFSET_CHR_ANIM) as u32,
    );
    DaCastleLemmyBall::at(this).set_unk_89d(10);
    DActor::at(this as usize).set_action_state(1);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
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
/// * `this` - live actor from [`da_castle_lemmy_ball_c_class_init`].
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
pub unsafe fn da_castle_lemmy_ball_execute_state_fill_air_on_damage(this: usize) {
    abi_call1!(actor_method(this, 0x370), this);
    vmethod0(this + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0x14);

    let state = DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        let flag = call_f32x2_u32(
            0x8015_F470,
            DaCastleLemmyBall::at(this).step_limit(),
            platform::read_f32(crate::platform::rel(0x807C_90AC)),
            (this + DaCastleLemmyBall::OFFSET_STEP_START) as u32,
        );
        abi_call1!(actor_method(this, 0x304), this);
        crate::platform::call1(crate::platform::rel(0x806B_53F0usize), this as u32);

        // observed: the CONCAT44(0x43300000, byte) sequence only widens the
        // `+0x89D` byte to a float before the multiply.
        let byte = DaCastleLemmyBall::at(this).unk_89d() as f32;
        let mut grown = platform::read_f32(crate::platform::rel(0x807C_90D4)) * byte;
        let cap = platform::read_f32(crate::platform::rel(0x807C_9118));
        if cap < grown {
            grown = cap;
        }
        DaCastleLemmyBall::at(this).set_unk_89d(grown as i32 as u8);

        let mut resource = crate::platform::GuestLocal::new([0u32; 2]);
        resource[0] = abi_call1!(0x8016_8400, this + DaCastleLemmyBall::OFFSET_MODEL);
        let entry = abi_call2!(
            0x8023_B200,
            resource.as_mut_ptr() as usize,
            crate::platform::rel(0x807E_9EE0u32)
        );
        let value = if entry != 0 {
            RecResultOf8023b200CastleLemmyBall::at(entry as usize).unk_c()
        } else {
            0
        };
        let mut frame = crate::platform::GuestLocal::new([0u32; 12]);
        abi_call3!(
            0x8016_8180,
            this + DaCastleLemmyBall::OFFSET_MODEL,
            value,
            frame.as_mut_ptr() as usize
        );
        let effect_vtable = DaCastleLemmyBall::at(this).effect_8b8() as usize;
        abi_call4!(
            platform::read_u32(effect_vtable + 0xA4) as usize,
            this + DaCastleLemmyBall::OFFSET_EFFECT_8B8,
            crate::platform::rel(0x807E_9EECu32),
            0,
            frame.as_ptr() as usize
        );
        if flag != 0 {
            let step = DActor::at(this as usize).action_state() as i32;
            DActor::at(this as usize).set_action_state((step + 1) as u32);
        }
    } else if state == 2 {
        let byte = DaCastleLemmyBall::at(this).unk_89d() as f32;
        let shrunk = (platform::read_f32(crate::platform::rel(0x807C_911C)) * byte) as u32;
        DaCastleLemmyBall::at(this).set_unk_89d(shrunk as u8);
        if (shrunk & 0xFF) < 10 {
            DaCastleLemmyBall::at(this).set_unk_89d(0);
            DActor::at(this as usize).set_action_state(3);
        }
    }

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        DBaseActor::at(this as usize)
            .speed()
            .set_y(f32::from_bits(platform::read_u32(crate::platform::rel(
                0x807C_90BC,
            ))));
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
/// * `this` - live actor from [`da_castle_lemmy_ball_c_class_init`].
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
pub unsafe fn da_castle_lemmy_ball_initialize_state_dent(this: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x807C_90BC));
    let seed = platform::read_u32(crate::platform::rel(0x807C_90B8));
    DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    DaCastleLemmyBall::at(this).set_scale_x_base(f32::from_bits(seed));
    DaCastleLemmyBall::at(this).set_scale_y_base(f32::from_bits(seed));
    DaCastleLemmyBall::at(this).set_unk_8b4(0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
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
pub unsafe fn da_castle_lemmy_ball_execute_state_jump(this: usize) {
    vmethod0(this + DaCastleLemmyBall::OFFSET_MODEL, 0x1C);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + DaCastleLemmyBall::OFFSET_SCALE_X_BASE) as u32,
    );
    let landed = call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_90B8)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + DaCastleLemmyBall::OFFSET_SCALE_Y_BASE) as u32,
    );

    let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
    let scale = call_f32_1(platform::read_u32(vtable + 0x284) as usize, this as u32);
    DBaseActor::at(this as usize).scale().set_x(DaCastleLemmyBall::at(this).scale_x_base() * scale);
    let scale = call_f32_1(platform::read_u32(vtable + 0x284) as usize, this as u32);
    DBaseActor::at(this as usize).scale().set_y(DaCastleLemmyBall::at(this).scale_y_base() * scale);

    if landed != 0 && abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0 {
        abi_call1!(crate::platform::rel(0x806B_4F90), this);
        DaCastleLemmyBall::at(this).set_unk_8b4(1);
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
pub unsafe fn da_castle_lemmy_ball_initialize_state_jump_ed(this: usize) {
    DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_9090))));
    DBaseActor::at(this as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_9098)));
    DBaseActor::at(this as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_90BC))));

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x541,
        position.as_ptr() as usize,
        0
    );
    DActor::at(this as usize).set_action_state(1);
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
pub unsafe fn da_castle_lemmy_ball_execute_state_jump_ed(this: usize) {
    let update = ptr_at((DaCastleLemmyBall::at(this).model() as usize) + 0x1C);
    abi_call1!(update, this + DaCastleLemmyBall::OFFSET_MODEL);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    let state = DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        let _ = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_9128)),
            platform::read_f32(crate::platform::rel(0x807C_9134)),
            (this + DaCastleLemmyBall::OFFSET_SCALE_X_BASE) as u32,
        );
        let done = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_9130)),
            platform::read_f32(crate::platform::rel(0x807C_9134)),
            (this + DaCastleLemmyBall::OFFSET_SCALE_Y_BASE) as u32,
        );

        let width_scale = call_f32_1(actor_method(this, 0x284), this as u32);
        DBaseActor::at(this as usize).scale().set_x(DaCastleLemmyBall::at(this).scale_x_base() * width_scale);
        let height_scale = call_f32_1(actor_method(this, 0x284), this as u32);
        DBaseActor::at(this as usize).scale().set_y(DaCastleLemmyBall::at(this).scale_y_base() * height_scale);
        let divisor = call_f32_1(actor_method(this, 0x284), this as u32);
        let numerator = call_f32_1(actor_method(this, 0x288), this as u32);
        DBaseActor::at(this as usize).pos().set_y(DaCastleLemmyBall::at(this).base_y()
                + DBaseActor::at(this as usize).scale().y() * (numerator / divisor));
        if done != 0 {
            DActor::at(this as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 2 {
        let _ = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_90B8)),
            platform::read_f32(crate::platform::rel(0x807C_9138)),
            (this + DaCastleLemmyBall::OFFSET_SCALE_X_BASE) as u32,
        );
        let done = call_f32x2_u32(
            0x8015_F470,
            platform::read_f32(crate::platform::rel(0x807C_90B8)),
            platform::read_f32(crate::platform::rel(0x807C_9138)),
            (this + DaCastleLemmyBall::OFFSET_SCALE_Y_BASE) as u32,
        );

        let width_scale = call_f32_1(actor_method(this, 0x284), this as u32);
        DBaseActor::at(this as usize).scale().set_x(DaCastleLemmyBall::at(this).scale_x_base() * width_scale);
        let height_scale = call_f32_1(actor_method(this, 0x284), this as u32);
        DBaseActor::at(this as usize).scale().set_y(DaCastleLemmyBall::at(this).scale_y_base() * height_scale);

        if done != 0 {
            abi_call1!(crate::platform::rel(0x806B_4F90), this);
            abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC);
        } else {
            let divisor = call_f32_1(actor_method(this, 0x284), this as u32);
            let numerator = call_f32_1(actor_method(this, 0x288), this as u32);
            DBaseActor::at(this as usize).pos().set_y(DaCastleLemmyBall::at(this).base_y()
                    + DBaseActor::at(this as usize).scale().y() * (numerator / divisor));
        }
    }
}

/// Enters the "ball waits big" state of the Lemmy-ball actor.
///
/// Clears `+0x8A0`, counts the remaining wait steps with [`count_float_steps_80671280`], binds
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
/// shape from [`da_castle_lemmy_ball_initialize_state_fill_air_on_damage`].
pub unsafe fn da_castle_lemmy_ball_initialize_state_fill_air(this: usize) {
    DaCastleLemmyBall::at(this).set_step_start(platform::read_f32(crate::platform::rel(0x807C_90BC)));

    // observed: signed 32-bit count widened through the 0x807C9110 magic pair.
    let count = count_float_steps_80671280(this) as f32;
    let frame = call_f32_1(0x8016_8080, (this + DaCastleLemmyBall::OFFSET_CHR_ANIM) as u32);

    let mut clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, this + DaCastleLemmyBall::OFFSET_RES_FILE, crate::platform::rel(0x807E_9ED0u32))]); // "wait_ball_big"
    abi_call4!(
        0x8016_51F0,
        this + DaCastleLemmyBall::OFFSET_CHR_ANIM,
        this + DaCastleLemmyBall::OFFSET_MODEL,
        clip.as_mut_ptr() as usize,
        0
    );
    call_f32_u32x2(0x8016_9F80, count, (this + DaCastleLemmyBall::OFFSET_MODEL) as u32, (this + DaCastleLemmyBall::OFFSET_CHR_ANIM) as u32);
    call_f32_u32(0x8016_8FE0, frame, (this + DaCastleLemmyBall::OFFSET_CHR_ANIM) as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    let sound_object = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound_object,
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
/// slots and the arithmetic order all match [`da_castle_lemmy_ball_execute_state_jump`].
pub unsafe fn da_castle_lemmy_ball_execute_state_dent(this: usize) {
    vmethod0(this + DaCastleLemmyBall::OFFSET_MODEL, 0x1C);

    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_9128)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + DaCastleLemmyBall::OFFSET_SCALE_X_BASE) as u32,
    );
    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_9130)),
        platform::read_f32(crate::platform::rel(0x807C_912C)),
        (this + DaCastleLemmyBall::OFFSET_SCALE_Y_BASE) as u32,
    );

    let scale = actor_method0_f32(this, 0x284);
    DBaseActor::at(this as usize).scale().set_x(DaCastleLemmyBall::at(this).scale_x_base() * scale);
    let scale = actor_method0_f32(this, 0x284);
    DBaseActor::at(this as usize).scale().set_y(DaCastleLemmyBall::at(this).scale_y_base() * scale);

    let scale = actor_method0_f32(this, 0x284);
    let rate = actor_method0_f32(this, 0x288);
    DBaseActor::at(this as usize).pos().set_y(DaCastleLemmyBall::at(this).base_y() + DBaseActor::at(this as usize).scale().y() * (rate / scale));
}


/// Registers the seven `daCastleLemmyBall_c` states and their object array.
///
/// The body first initialises a small context object at `0x80829A04` and links
/// it with destructor `0x80672B20`, then builds a six-element array of
/// `0x28`-byte elements at `0x80829A30` using `0x80672B90`/`0x80672BE0`.
/// After a class-name node it registers the state descriptors `Dem`, `Fil`
/// (twice), `Wai`, `Den`, `Jum` (twice). The export truncates the names after
/// three characters, so only the visible prefixes are claimed.
///
/// # Original
/// `FUN_80672500`, `0x80672500`, 1,556 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672500_FUN_80672500.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the context object, builds the array, installs seven state
/// descriptors at `0x80829B2C..0x80829CB0`, and pushes eight registry nodes.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - the class string, state names, vtable, array builder and destructors
/// are explicit.
pub unsafe fn register_lemmy_ball_states_80672500() {
    platform::write_u32(crate::platform::rel(0x8082_9A10), 0x8035_0068);
    platform::write_u32(crate::platform::rel(0x8082_9A0C), crate::platform::rel(0x8082_9A10));
    platform::write_u32(crate::platform::rel(0x8082_9A08), 0);
    platform::write_u32(crate::platform::rel(0x8082_9A14), crate::platform::rel(0x8082_9A04));
    platform::write_u32(crate::platform::rel(0x8082_9A18), 0);
    platform::write_u32(crate::platform::rel(0x8082_9A1C), 0);
    platform::write_u32(crate::platform::rel(0x8082_9A04), crate::platform::rel(0x807E_A5B0));

    push_registry_node_80600160(crate::platform::rel(0x8082_9A04), crate::platform::rel(0x8067_2B20), crate::platform::rel(0x8082_99F8));

    // observed: six elements of 0x28 bytes with the element constructor and
    // destructor translated below.
    abi_call5!(
        0x802D_C9A0,
        crate::platform::rel(0x8082_9A30u32),
        crate::platform::rel(0x8067_2B90u32),
        crate::platform::rel(0x8067_2BE0u32),
        0x28,
        6
    );

    // unknown: 0x80672C40 has no exported body; it is the class-name node
    // callback and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8067_2C40), crate::platform::rel(0x8082_9A20));

    let handler0 = get_static_8082cc04_80672d30();
    register_state_desc(
        crate::platform::rel(0x8082_9B2C),
        crate::platform::rel(0x807E_A468),
        crate::platform::rel(0x807E_A57C),
        crate::platform::rel(0x807E_A36C),
        crate::platform::rel(0x8067_2CC0),
        crate::platform::rel(0x8082_9B20),
    );
    platform::write_u32(crate::platform::rel(0x8082_9B2C) + 0x30, handler0);

    register_state_desc(
        crate::platform::rel(0x8082_9B70),
        crate::platform::rel(0x807E_A490),
        crate::platform::rel(0x807E_A5BC),
        crate::platform::rel(0x807E_A390),
        crate::platform::rel(0x8067_2C60),
        crate::platform::rel(0x8082_9B60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9BB0),
        crate::platform::rel(0x807E_A4B8),
        crate::platform::rel(0x807E_A5BC),
        crate::platform::rel(0x807E_A3B4),
        crate::platform::rel(0x8067_2C60),
        crate::platform::rel(0x8082_9BA0),
    );

    let handler3 = get_static_8082ce04_80672d20();
    register_state_desc(
        crate::platform::rel(0x8082_9BEC),
        crate::platform::rel(0x807E_A4E8),
        crate::platform::rel(0x807E_A57C),
        crate::platform::rel(0x807E_A3D8),
        crate::platform::rel(0x8067_2CC0),
        crate::platform::rel(0x8082_9BE0),
    );
    platform::write_u32(crate::platform::rel(0x8082_9BEC) + 0x30, handler3);

    register_state_desc(
        crate::platform::rel(0x8082_9C30),
        crate::platform::rel(0x807E_A50C),
        crate::platform::rel(0x807E_A5BC),
        crate::platform::rel(0x807E_A3FC),
        crate::platform::rel(0x8067_2C60),
        crate::platform::rel(0x8082_9C20),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9C70),
        crate::platform::rel(0x807E_A530),
        crate::platform::rel(0x807E_A5BC),
        crate::platform::rel(0x807E_A420),
        crate::platform::rel(0x8067_2C60),
        crate::platform::rel(0x8082_9C60),
    );
    register_state_desc(
        crate::platform::rel(0x8082_9CB0),
        crate::platform::rel(0x807E_A554),
        crate::platform::rel(0x807E_A5BC),
        crate::platform::rel(0x807E_A444),
        crate::platform::rel(0x8067_2C60),
        crate::platform::rel(0x8082_9CA0),
    );
}

/// Destroys the `daCastleLemmyBall_c` context object at `0x80829A04`.
///
/// # Original
/// `FUN_80672b20`, `0x80672B20`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672b20_FUN_80672b20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - context object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x802BE7C0(state + 0x0C, -1)`, `0x802BE7C0(state, 0)`, and, when
/// `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live context object.
///
/// # Confidence
/// high - the two-stage teardown shape and offsets are explicit.
pub unsafe fn destroy_context_object_80672b20(state: usize, free: i32) -> usize {
    if state != 0 {
        // unknown: 0x802BE7C0 clears a main.dol sub-object; the first call
        // targets the sub-object at +0x0C, the second the header at +0.
        abi_call2!(0x802B_E7C0, state + 0x0C, 0xFFFF_FFFF);
        abi_call2!(0x802B_E7C0, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs one `0x28`-byte `daCastleLemmyBall_c` array element.
///
/// Clears the two element words at `+4`/`+8`, installs element vtable
/// `0x807EA5F0` at `+0`, and initialises the embedded sub-object at `+0x0C`
/// through `0x800E8340`.
///
/// # Original
/// `FUN_80672b90`, `0x80672B90`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672b90_FUN_80672b90.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `element` - writable 0x28-byte array element.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Writes the element header and initialises the sub-object at `+0x0C`.
///
/// # Safety
/// `element` must point to 0x28 writable bytes.
///
/// # Confidence
/// high - the body and offsets are explicit; the element role is
/// `// inferred:` from its use by the array builder.
pub unsafe fn construct_lemmy_element_80672b90(element: usize) -> usize {
    platform::write_u32(element + 4, 0);
    platform::write_u32(element + 8, 0);
    platform::write_u32(element, crate::platform::rel(0x807E_A5F0));
    // unknown: 0x800E8340 initialises an embedded main.dol sub-object.
    abi_call1!(0x800E_8340, element + 0x0C);
    element
}

/// Destroys one `0x28`-byte `daCastleLemmyBall_c` array element.
///
/// # Original
/// `FUN_80672be0`, `0x80672BE0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672be0_FUN_80672be0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `element` - array element, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `element` unchanged.
///
/// # Side effects
/// Calls `0x802BE7C0(element, 0)` and, when `free > 0`, `0x802B9280(element)`.
///
/// # Safety
/// `element` must be null or a live array element.
///
/// # Confidence
/// high - standard element destructor shape.
pub unsafe fn destroy_lemmy_element_80672be0(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x802B_E7C0, element, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Destroys one registered `daCastleLemmyBall_c` state object.
///
/// # Original
/// `FUN_80672c60`, `0x80672C60`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672c60_FUN_80672c60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_state_object_80672c60(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one registered `daCastleLemmyBall_c` demo/wait state object.
///
/// # Original
/// `FUN_80672cc0`, `0x80672CC0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672cc0_FUN_80672cc0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_state_object_80672cc0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the `daCastleLemmyBall_c` shared data block at `0x8082CE04`.
///
/// # Original
/// `FUN_80672d20`, `0x80672D20`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672d20_FUN_80672d20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The address `0x8082CE04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned pointer must be treated as read-only by the handler.
///
/// # Confidence
/// high - the body is a single address return.
pub unsafe fn get_static_8082ce04_80672d20() -> u32 {
    crate::platform::rel(0x8082_CC04)
}

/// Returns the `daCastleLemmyBall_c` shared data block at `0x8082CC04`.
///
/// # Original
/// `FUN_80672d30`, `0x80672D30`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/80672d30_FUN_80672d30.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The address `0x8082CC04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned pointer must be treated as read-only by the handler.
///
/// # Confidence
/// high - the body is a single address return.
pub unsafe fn get_static_8082cc04_80672d30() -> u32 {
    crate::platform::rel(0x8082_CE04)
}

/// Allocates `0xC20` bytes and constructs the multi-interface Lemmy-ball screen.
///
/// The object installs three successive interface vtables at `+0x60`
/// (`0x807F5880`, `0x807F8200`, `0x807E9F00`), initialises the NW4R helpers at
/// `+0x524`, `+0x544`, `+0x5E0`, `+0x6DC`, `+0x84C`, and builds three
/// interface records at `+0x6FC`, `+0x8B8` and `+0x9E0` (all with the common
/// `0x80310ED8` vtable) plus the `+0xAF4` record. The wrapper at `+0x840`
/// receives `0x803295D8`/`0x80329578`.
///
/// # Original
/// - Ghidra: `FUN_80670640` at `0x80670640` (436 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670640_FUN_80670640.c`
///
/// # Arguments
/// None; the export allocates the object itself.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0xC20` bytes, writes every interface vtable/field and calls the
/// NW4R constructors.
///
/// # Safety
/// The allocator and NW4R object constructors must be initialised.
///
/// # Confidence
/// high - every vtable and field offset is a literal store in the export.
pub unsafe fn da_castle_lemmy_ball_c_class_init() -> usize {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks.
    let object = abi_call1!(0x8016_28C0, 0xC20) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80094E80.
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_VPTR, crate::platform::rel(0x807F_5880));
        abi_call1!(0x8006_9020, object + DaCastleLemmyBall::OFFSET_ALLOCATOR_524);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_RES_FILE, 0);
        abi_call1!(0x8016_9CD0, object + DaCastleLemmyBall::OFFSET_MODEL);
        abi_call1!(0x8016_8D10, object + DaCastleLemmyBall::OFFSET_CHR_ANIM);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_CHR_ANIM, crate::platform::rel(0x807E_3E98));
        abi_call1!(0x8007_F7A0, object + DaCastleLemmyBall::OFFSET_BG_COLLISION);
        DaCastleLemmyBall::at(object).set_unk_6cc(0);
        DaCastleLemmyBall::at(object).set_unk_6d0(0);
        abi_call1!(0x800E_8130, object + DaCastleLemmyBall::OFFSET_UNK_6DC);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_VPTR, crate::platform::rel(0x807F_8200));
        abi_call1!(0x802D_7AA0, object + DaCastleLemmyBall::OFFSET_EFFECT_6FC);
        DaCastleLemmyBall::at(object).set_unk_810(0);
        DaCastleLemmyBall::at(object).set_unk_814(0);
        DaCastleLemmyBall::at(object).set_unk_818(0);
        DaCastleLemmyBall::at(object).set_unk_819(0);
        DaCastleLemmyBall::at(object).set_unk_81c(0);
        DaCastleLemmyBall::at(object).set_unk_820(0);
        DaCastleLemmyBall::at(object).set_effect_6fc(0x8031_0ED8);
        DaCastleLemmyBall::at(object).set_unk_834(crate::platform::rel(0x807F_8570));
        DaCastleLemmyBall::at(object).set_self_ref(object as u32);
        DaCastleLemmyBall::at(object).set_unk_83c(0);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaCastleLemmyBall::at(object).set_unk_844(0);
        DaCastleLemmyBall::at(object).set_unk_848(0);
        abi_call1!(0x8016_A5E0, object + DaCastleLemmyBall::OFFSET_ALLOCATOR_84C);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0x8032_9578);
        DaCastleLemmyBall::at(object).set_unk_868(0);
        DaCastleLemmyBall::at(object).set_unk_870(0);
        DaCastleLemmyBall::at(object).set_unk_874(0);
        DaCastleLemmyBall::at(object).set_unk_878(0);
        DaCastleLemmyBall::at(object).set_unk_87c(0);
        DaCastleLemmyBall::at(object).set_unk_880(0);
        DaCastleLemmyBall::at(object).set_unk_884(0);
        DaCastleLemmyBall::at(object).set_unk_888(0);
        DaCastleLemmyBall::at(object).set_unk_88c(0);
        DaCastleLemmyBall::at(object).set_unk_890(0);
        DaCastleLemmyBall::at(object).set_unk_894(0);
        platform::write_u32(object + DaCastleLemmyBall::OFFSET_VPTR, crate::platform::rel(0x807E_9F00));
        abi_call1!(0x802D_7AA0, object + DaCastleLemmyBall::OFFSET_EFFECT_8B8);
        DaCastleLemmyBall::at(object).set_unk_9cc(0);
        DaCastleLemmyBall::at(object).set_unk_9d0(0);
        DaCastleLemmyBall::at(object).set_unk_9d4(0);
        DaCastleLemmyBall::at(object).set_unk_9d5(0);
        DaCastleLemmyBall::at(object).set_unk_9d8(0);
        DaCastleLemmyBall::at(object).set_unk_9dc(0);
        DaCastleLemmyBall::at(object).set_effect_8b8(0x8031_0ED8);
        abi_call1!(0x802D_7AA0, object + DaCastleLemmyBall::OFFSET_EFFECT_9E0);
        DaCastleLemmyBall::at(object).set_effect_9e0(crate::platform::rel(0x807E_2740));
        abi_call1!(0x802D_7AA0, object + DaCastleLemmyBall::OFFSET_EFFECT_AF4);
        DaCastleLemmyBall::at(object).set_unk_c08(0);
        DaCastleLemmyBall::at(object).set_unk_c0c(0);
        DaCastleLemmyBall::at(object).set_unk_c10(0);
        DaCastleLemmyBall::at(object).set_unk_c11(0);
        DaCastleLemmyBall::at(object).set_unk_c14(0);
        DaCastleLemmyBall::at(object).set_unk_c18(0);
        DaCastleLemmyBall::at(object).set_effect_af4(0x8031_0ED8);
    }
    object
}

/// Destroys the base (`0x84C`-tail) part of the `0xC20`-byte screen object.
///
/// Releases the wrapper at `+0x840`, the interface at `+0x6FC` (restoring
/// `0x80329958` and calling `0x8016D4B0`/`0x802D7B20`), then the `+0x6DC`,
/// `+0x5E0`, `+0x584`, `+0x544` and `+0x524` sub-objects, and finally the base
/// object through `0x80095130`.
///
/// # Original
/// - Ghidra: `FUN_806708e0` at `0x806708e0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806708e0_FUN_806708e0.c`
///
/// # Arguments
/// * `this` - live object; may be null.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Tears down six sub-objects and optionally frees the allocation.
///
/// # Safety
/// `this` must be null or a fully constructed object.
///
/// # Confidence
/// high - every destructor call and vtable store is literal.
pub unsafe fn destroy_lemmy_ball_806708e0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8016_76A0, this + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0xFFFF_FFFF);
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_EFFECT_6FC) {
            DaCastleLemmyBall::at(this).set_effect_6fc(0x8032_9958);
            abi_call1!(0x8016_D4B0, this + DaCastleLemmyBall::OFFSET_EFFECT_6FC);
            abi_call2!(0x802D_7B20, this + DaCastleLemmyBall::OFFSET_EFFECT_6FC, 0);
        }
        abi_call2!(0x800E_8160, this + DaCastleLemmyBall::OFFSET_UNK_6DC, 0xFFFF_FFFF);
        abi_call2!(0x8007_F810, this + DaCastleLemmyBall::OFFSET_BG_COLLISION, 0xFFFF_FFFF);
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_CHR_ANIM) {
            abi_call2!(0x8016_8D80, this + DaCastleLemmyBall::OFFSET_CHR_ANIM, 0);
        }
        abi_call2!(0x8016_9D20, this + DaCastleLemmyBall::OFFSET_MODEL, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + DaCastleLemmyBall::OFFSET_ALLOCATOR_524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free > 0 {
            // observed: `bl 0x80162920` (`fBase_c::operator delete`).
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Counts how many animation steps fit between two cached floats.
///
/// The C iterates `+0x8A0` up to `+0x8A4` by the constant at `0x807C90AC` and
/// returns the iteration count.
///
/// # Original
/// - Ghidra: `FUN_80671280` at `0x80671280` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671280_FUN_80671280.c`
///
/// # Arguments
/// * `this` - live actor with the two float fields.
///
/// # Returns
/// Number of steps of `0x807C90AC` needed to reach `+0x8A4` from `+0x8A0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x8A0..0x8A8` must be readable.
///
/// # Confidence
/// high - the loop bound, step and result are literal.
pub unsafe fn count_float_steps_80671280(this: usize) -> i32 {
    let step = platform::read_f32(crate::platform::rel(0x807C_90AC));
    let limit = DaCastleLemmyBall::at(this).step_limit();
    let mut value = DaCastleLemmyBall::at(this).step_start();
    let mut count = 0;
    while value < limit {
        count += 1;
        value += step;
    }
    count
}

/// Destroys the full `0xC20`-byte Lemmy-ball object and optionally frees it.
///
/// Releases the `+0xAF4`, `+0x9E0`, `+0x8B8` and `+0x6FC` interfaces inside
/// out, then the wrapper at `+0x840`, the `+0x6DC`, `+0x5E0`, `+0x584`,
/// `+0x544`, `+0x524` sub-objects and the base through `0x80095130`.
///
/// # Original
/// - Ghidra: `FUN_80672390` at `0x80672390` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672390_FUN_80672390.c`
///
/// # Arguments
/// * `this` - live object; may be null.
/// * `free` - when positive, release `this` through `0x802B9280`.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Tears down four interfaces and five sub-objects; optionally frees.
///
/// # Safety
/// `this` must be null or a fully constructed object.
///
/// # Confidence
/// high - the destructor order, vtables and guards are literal.
pub unsafe fn da_castle_lemmy_ball_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: each embedded member's teardown sits behind the
        // compiler's `addic.`/`beq` null test of its address.
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_EFFECT_AF4) {
            DaCastleLemmyBall::at(this).set_effect_af4(0x8032_9958);
            abi_call1!(0x8016_D4B0, this + DaCastleLemmyBall::OFFSET_EFFECT_AF4);
            abi_call2!(0x802D_7B20, this + DaCastleLemmyBall::OFFSET_EFFECT_AF4, 0);
        }
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_EFFECT_9E0) {
            abi_call2!(0x802D_7B20, this + DaCastleLemmyBall::OFFSET_EFFECT_9E0, 0);
        }
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_EFFECT_8B8) {
            DaCastleLemmyBall::at(this).set_effect_8b8(0x8032_9958);
            abi_call1!(0x8016_D4B0, this + DaCastleLemmyBall::OFFSET_EFFECT_8B8);
            abi_call2!(0x802D_7B20, this + DaCastleLemmyBall::OFFSET_EFFECT_8B8, 0);
        }
        abi_call2!(0x8016_76A0, this + DaCastleLemmyBall::OFFSET_TEX_SRT_ANIM, 0xFFFF_FFFF);
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_EFFECT_6FC) {
            DaCastleLemmyBall::at(this).set_effect_6fc(0x8032_9958);
            abi_call1!(0x8016_D4B0, this + DaCastleLemmyBall::OFFSET_EFFECT_6FC);
            abi_call2!(0x802D_7B20, this + DaCastleLemmyBall::OFFSET_EFFECT_6FC, 0);
        }
        abi_call2!(0x800E_8160, this + DaCastleLemmyBall::OFFSET_UNK_6DC, 0xFFFF_FFFF);
        abi_call2!(0x8007_F810, this + DaCastleLemmyBall::OFFSET_BG_COLLISION, 0xFFFF_FFFF);
        if platform::member_addr_nonzero(this, DaCastleLemmyBall::OFFSET_CHR_ANIM) {
            abi_call2!(0x8016_8D80, this + DaCastleLemmyBall::OFFSET_CHR_ANIM, 0);
        }
        abi_call2!(0x8016_9D20, this + DaCastleLemmyBall::OFFSET_MODEL, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + DaCastleLemmyBall::OFFSET_ALLOCATOR_524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free > 0 {
            // observed: `bl 0x80162920` (`fBase_c::operator delete`).
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Wave 82: Lemmy-ball helpers, the flag-pole member tail and the Larry
// magic-attack effect actor, 0x80670BB0..0x8067A8B0
//
// Three clusters that the earlier `0x8067` pass (wave 57) left behind:
// two member bodies of the `0xC20`-byte Lemmy-ball actor, the animation-state
// tail of the flag-pole actor built by `da_chukan_point_c_class_init`, and the effect actor that
// loads `boss_ef_attack` with the `larry_attack` clips.
// ---------------------------------------------------------------------------

/// Writes the per-player colour index into the Lemmy-ball actor's `+0x544`
/// animation block.
///
/// The current block state is read into a stack word with `0x8000D5B0`; the low
/// byte is replaced with the actor's `+0x89D` slot byte, and the word is written
/// back through `0x80168880` (`slot 0`, `count 2`). The shared interface refresh
/// [`call_member_544_slot_14_if_flag_6d0_806b58e0`] then runs.
///
/// # Original
/// - Ghidra: `FUN_80670BB0` at `0x80670BB0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670bb0_FUN_80670bb0.c`
///
/// # Arguments
/// * `this` - Lemmy-ball actor; animation block `+0x544`, slot byte `+0x89D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `+0x544` animation slot through `0x80168880` and calls
/// [`call_member_544_slot_14_if_flag_6d0_806b58e0`].
///
/// # Safety
/// `this + 0x544` must hold a live animation object.
///
/// # Confidence
/// medium - the merge, the two calls and the byte source are literal; the width
/// of the `0x8000D5B0` output is `// inferred:` from the one-word copy.
pub unsafe fn set_model_color_low_byte_80670bb0(this: usize) {
    let mut state = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call4!(
        0x8000_D5B0,
        (state.as_mut_ptr() as *mut u32) as u32,
        this + DaCastleLemmyBall::OFFSET_MODEL,
        0,
        2
    );
    // observed: CONCAT31 keeps the upper three bytes and replaces the low one.
    *state = (*state & 0xFFFF_FF00) | DaCastleLemmyBall::at(this).unk_89d() as u32;
    let mut value = crate::platform::GuestLocal::new( [*state]);
    abi_call5!(
        0x8016_8880,
        this + DaCastleLemmyBall::OFFSET_MODEL,
        0,
        2,
        value.as_mut_ptr() as u32,
        0
    );
    platform::in_frame(crate::platform::rel(0x806B_58E0u32), || call_member_544_slot_14_if_flag_6d0_806b58e0(this));
}

/// Returns the Lemmy-ball actor's ball-size multiplier.
///
/// The actor from `0x80162590` owns an interface at `+0x5F8`; when both virtual
/// slots `+0x0C` and `+0x10` answer zero the small constant at `0x807C9100` is
/// returned, otherwise the large one at `0x807C90FC`.
///
/// # Original
/// - Ghidra: `FUN_80670F10` at `0x80670F10` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670f10_FUN_80670f10.c`
///
/// # Arguments
/// * `this` - actor whose `+0x10` payload is queried for the owner; the caller
///   leaves it in `r3` (`work/rel-d_basesNP`, `0x80670F24`).
///
/// # Returns
/// The `f32` at `0x807C90FC` when either virtual reports activity, otherwise the
/// `f32` at `0x807C9100`. The C prints a `double` return because the callee has
/// no prototype.
///
/// # Side effects
/// Runs two virtual queries on the `+0x5F8` interface.
///
/// # Safety
/// `0x80162590` must return a live actor and its `+0x5F8` word a valid vtable.
///
/// # Confidence
/// medium - the branch and the two constants are literal; the query meaning and
/// the dropped `this` arguments are `// inferred:`.
pub unsafe fn select_float_by_parent_query_80670f10(this: usize) -> f32 {
    let owner = abi_call1!(0x8016_2590, this) as usize;
    let interface = ptr_at(owner + 0x5F8);
    let mut active = true;
    if vmethod0(interface, 0x0C) == 0 && vmethod0(interface, 0x10) == 0 {
        active = false;
    }
    if active {
        platform::read_f32(crate::platform::rel(0x807C_90FC))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_9100))
    }
}

/// Walks at most five `+0x30` links and returns the last node that failed the
/// child probe.
///
/// Each level asks the *child* (`*(node + 0x30)`) through its vtable slot
/// `+0xC`; a non-zero answer stops the walk and the parent node is returned.
/// After five successful failures the walk recurses on the fifth child, so the
/// whole chain is eventually visited.
///
/// # Original
/// - Ghidra: `FUN_80672e20` at `0x80672E20` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672e20_FUN_80672e20.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, the deepest node when the probe never
/// fires, or whatever the recursive call returns.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be a live object whose first word is a valid vtable.
///
/// # Confidence
/// medium - the unrolling and the recursion are literal; the export drops the
/// `this` argument of the `+0xC` call (it is `r3`, i.e. the child), and the
/// meaning of the probe is unknown.
pub unsafe fn find_ancestor_with_child_80672e20(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec80672e20Current::at(current).unk_30() as usize;
        // observed: Ghidra prints `(**(code **)(*child + 0xc))()` with no
        // arguments; the receiver is the child itself.
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec80672e20Current::at(current).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8067_2E20u32), || find_ancestor_with_child_80672e20(current))
}

/// Compares the actor's name with `name` after trimming both at the first `:`.
///
/// The argument is advanced past its `:`; the actor name is fetched through the
/// vtable slot `+0x20` and trimmed the same way before `0x802E1AB4` compares
/// the two strings.
///
/// # Original
/// - Ghidra: `FUN_80672f00` at `0x80672F00` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672f00_FUN_80672f00.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the vtable slot must return a C string.
///
/// # Confidence
/// medium - both library helpers are identified only by argument shape
/// (`0x802E1C40` scans for `:`; `0x802E1AB4` is the name compare used by
/// [`compare_node_name_to_start_point_8079a350`]); the export also adds one to a null `strchr` result, which
/// is kept literally.
pub unsafe fn compare_name_suffix_80672f00(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

// ---------------------------------------------------------------------------
// Wave 136: `0x8067` planner-bucket bodies (0x80670FA0..0x8067DD60)
// ---------------------------------------------------------------------------

/// Emits a `Wm_en_landsmoke_s` effect at an interpolated height.
///
/// Reads the base point at `+0xAC`, divides the two virtual scalar queries of
/// the `+0x60` vtable (slots `0x284` and `0x288`), lifts `+0xB0` by
/// `+0xE0 * ratio`, and submits the three-float point through slot `0xA0` of the
/// effect object at `+0x9E0` with the effect name `"Wm_en_landsmoke_s"`.
///
/// # Original
/// - Ghidra: `FUN_80670fa0` at `0x80670FA0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80670fa0_FUN_80670fa0.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC`/`+0xB0`, lift `+0xE0`, effect `+0x9E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls; the last one emits the effect.
///
/// # Safety
/// Both vtables must be live and the effect object must accept the submission.
///
/// # Confidence
/// medium - every offset, the division and the six submission arguments are
/// literal; the two scalar queries have no external contract.
pub unsafe fn emit_landsmoke_effect_80670fa0(this: usize) {
    // observed: slot 0x284 takes `this` and returns a float in `f1`; slot 0x288
    // does the same. The second result is divided by the first (fdivs).
    let total = actor_method0_f32(this, 0x284);
    let current = actor_method0_f32(this, 0x288);

    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    point[0] = DBaseActor::at(this).pos().x();
    point[1] = DBaseActor::at(this).pos().y()
        + DBaseActor::at(this).scale().y() * (current / total);
    // observed: the third word is the float at 0x807D9104 (Ghidra labels it
    // DAT_807c9104); it is stored, not read as a pointer.
    point[2] = platform::read_f32(crate::platform::rel(0x807C_9104));

    // unknown: slot 0xA0 of the effect vtable at `this+0x9E0` takes
    // (receiver, name, 0, &point3, 0, 0).
    let vtable = DaCastleLemmyBall::at(this).effect_9e0() as usize;
    abi_call6!(
        platform::read_u32(vtable + 0xA0) as usize,
        this + DaCastleLemmyBall::OFFSET_EFFECT_9E0,
        crate::platform::rel(0x807E_9EB0u32), // observed: "Wm_en_landsmoke_s"
        0,
        point.as_ptr() as u32,
        0,
        0
    );
}

/// Emits a `Wm_en_landsmoke_s` effect through the alternate submission slot.
///
/// Same interpolation as [`emit_landsmoke_effect_80670fa0`], but the three-float point is handed to
/// slot `0xB0` of the effect object at `+0x9E0` with two zero arguments instead
/// of the named four-argument submission.
///
/// # Original
/// - Ghidra: `FUN_80671060` at `0x80671060` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80671060_FUN_80671060.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC`/`+0xB0`, lift `+0xE0`, effect `+0x9E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls; the last one emits the effect.
///
/// # Safety
/// Both vtables must be live.
///
/// # Confidence
/// medium - identical to [`emit_landsmoke_effect_80670fa0`] except for the final slot and its two
/// zero arguments, both literal in the export.
pub unsafe fn emit_landsmoke_alt_80671060(this: usize) {
    let total = actor_method0_f32(this, 0x284);
    let current = actor_method0_f32(this, 0x288);

    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    point[0] = DBaseActor::at(this).pos().x();
    point[1] = DBaseActor::at(this).pos().y()
        + DBaseActor::at(this).scale().y() * (current / total);
    point[2] = platform::read_f32(crate::platform::rel(0x807C_9104));

    // unknown: slot 0xB0 of the effect vtable at `this+0x9E0` takes
    // (receiver, &point3, 0, 0).
    let vtable = DaCastleLemmyBall::at(this).effect_9e0() as usize;
    abi_call4!(
        platform::read_u32(vtable + 0xB0) as usize,
        this + DaCastleLemmyBall::OFFSET_EFFECT_9E0,
        point.as_ptr() as u32,
        0,
        0
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80672fc0` at `0x80672FC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672fc0_FUN_80672fc0.c`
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
/// - Ghidra: `FUN_80672fc0` at `0x80672FC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672fc0_FUN_80672fc0.c`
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
pub unsafe fn call_interface_slot_18_80672fc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80672ff0` at `0x80672FF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672ff0_FUN_80672ff0.c`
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
/// - Ghidra: `FUN_80672ff0` at `0x80672FF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80672ff0_FUN_80672ff0.c`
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
pub unsafe fn call_interface_slot_24_80672ff0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
