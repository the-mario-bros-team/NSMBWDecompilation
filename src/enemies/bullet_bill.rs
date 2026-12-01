//! `daEnKiller_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// `daEnKiller_c` `MagMove` middle handler: carry, roll and model commit.
///
/// The state restarts the `+0x868` splash animator on the last frame of the
/// `+0xA0A` countdown, then runs the shared sub-object step [`fn_80aa92b0`]. The position pair advances
/// by `+0xE8`/`+0xEC`; when `+0x9E0` (resp. `+0x9E4`) is `1` the matching
/// accumulated coordinate `+0x988` (resp. `+0x98C`) is used as an offset from
/// the reference point at `0x80429E00` instead, which is the "carried by the
/// player" mode. The shared roll step [`fn_80aa8d30`], the tail, the model
/// body [`fn_80aa8470`], the animator's `+0x0C` slot and the `+0x8C4` render
/// block follow.
///
/// The record table at `0x80B53D18` installs this address at record `+0x20`
/// of the `StateID_MagMove` record (`0x80B74C10`).
///
/// # Original
/// - Ghidra: `FUN_80aa9790` at `0x80AA9790` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9790_FUN_80aa9790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0x988`, `+0x98C`, the animation and render
/// holders, and calls into `0x80AA8470`.
///
/// # Safety
/// The reference object at `0x80429E00`, the holders and the animator must be
/// live.
///
/// # Confidence
/// high - the two carry branches, the shared calls and the two vtable slots are
/// literal; `0x80AA8470` is called by address because its own export is
/// GQR-damaged.
pub unsafe fn fn_80aa9790(this: usize) {
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_a0a() == 1 {
        call1(W107_FN_800DAE80, (this + 0x868) as u32);
    }

    fn_80aa92b0(this);

    let reference = platform::read_u32(W107_SCENE_REFERENCE) as usize;
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9e0() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).unk_988() + crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_988(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(carried + read_f32(reference + 0x38));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9e4() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).unk_98c() - crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_98c(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(reference + 0x3C) - carried);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }

    fn_80aa8d30(this);
    fn_80aa95e0(this);
    fn_80aa9720(this);
    call1(crate::platform::rel(W107_FN_80AA8470), this as u32);
    invoke_slot(this + 0x868, 0x0C);
    call1(FN_8008C2C0, (this + 0x8C4) as u32);
}

/// `daEnKiller_c` `Move` middle handler: spin, impact spark and roll.
///
/// The state commits the pending track on the `+0x148` holder on the last
/// frame of the `+0xA0A` countdown, then runs [`fn_80aa92b0`]. While `+0x9CC` is set, the x speed
/// `+0xE8` is halved and - when `+0x9D0` is clear and arming spin mode `1`
/// moves `+0x9D8` to `2` - the `Wm_ob_cmnspark` effect is raised at
/// `(+0x9AC, +0x9B0, +0xB4)` together with sound `0x1BF`, and `+0x9D8` drops
/// back to `1`. The position pair then advances and the shared roll step,
/// tail and the `+0x544`/`+0x5C0` animation slots are serviced.
///
/// The record table at `0x80B53D3C` installs this address at record `+0x20`
/// of the `StateID_Move` record (`0x80B74C50`).
///
/// # Original
/// - Ghidra: `FUN_80aa9900` at `0x80AA9900` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9900_FUN_80aa9900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0x9D8`, `+0xE8`, `+0xAC`, `+0xB0`; raises one effect and one
/// sound.
///
/// # Safety
/// The holders, the effect spawner and the sound manager must be live.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the roles of `+0x9CC`,
/// `+0x9D0` and `+0x9D8` are inferred from the spin helpers of section 71,
/// which write the same word.
pub unsafe fn fn_80aa9900(this: usize) {
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_a0a() == 1 {
        call1(FN_8008C330, (this + 0x148) as u32);
    }

    fn_80aa92b0(this);

    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9cc() != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(crate::game::layouts::DBaseActor::at(this as usize).speed().x() * read_f32(crate::platform::rel(W107_F32_HALF)));
        if crate::game::layouts::DaEnKiller::at(this as usize).unk_9d0() == 0 {
            fn_80aa8c30(this, 1);
            if crate::game::layouts::DaEnKiller::at(this as usize).unk_9d8() == 2 {
                crate::game::layouts::DaEnKiller::at(this as usize).set_unk_9d8(1);
                let mut point = crate::platform::GuestLocal::new( [
                    crate::game::layouts::DaEnKiller::at(this as usize).unk_9ac(),
                    crate::game::layouts::DaEnKiller::at(this as usize).unk_9b0(),
                    crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
                ]);
                call5(
                    FN_8016C890,
                    crate::platform::rel(W107_STR_CMNSPARK) as u32,
                    0,
                    point.as_mut_ptr() as u32,
                    0,
                    0,
                );
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
                call4(
                    FN_80197F00,
                    platform::read_u32(W107_SOUND_MANAGER),
                    0x1BF,
                    position.as_mut_ptr() as u32,
                    0,
                );
            }
        }
    }

    let reference = platform::read_u32(W107_SCENE_REFERENCE) as usize;
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9e0() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).unk_988() + crate::game::layouts::DBaseActor::at(this as usize).speed().x();
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_988(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(carried + read_f32(reference + 0x38));
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::DBaseActor::at(this as usize).speed().x());
    }
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9e4() == 1 {
        let carried = crate::game::layouts::DaEnKiller::at(this as usize).unk_98c() - crate::game::layouts::DBaseActor::at(this as usize).speed().y();
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_98c(carried);
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(reference + 0x3C) - carried);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::DBaseActor::at(this as usize).speed().y());
    }

    fn_80aa8c60(this);
    fn_80aa95e0(this);
    fn_80aa9720(this);
}

/// `daEnKiller_c` `SearchMove` middle handler: countdown, spin and lane run.
///
/// The `+0xA02` countdown ticks first. A non-zero `+0x9CC` arms spin mode `1`
/// (when `+0x9D0` is clear) and reports `1` to the movement step. When the
/// countdown has run out, `0x80AA93F0` runs the lane movement and a non-zero
/// result arms spin mode `2`, followed by [`fn_80aa92e0`]; otherwise the last
/// countdown frame lowers `+0xB4` to `1564.0 - 16.0 * +0x9F0` and the actor
/// runs at the per-side speed from `0x80B2F5C8` in `+0xE8`/`+0xF4`.
///
/// The record table at `0x80B53D60` installs this address at record `+0x20`
/// of the `StateID_SearchMove` record (`0x80B74C90`).
///
/// # Original
/// - Ghidra: `FUN_80aa9ae0` at `0x80AA9AE0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9ae0_FUN_80aa9ae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xA02`, `+0x9D4`, `+0x9FC`, `+0xA14`, `+0xB4`, `+0xE8` and
/// `+0xF4`, and services three holders.
///
/// # Safety
/// The actor must be live and `0x80AA93F0` callable.
///
/// # Confidence
/// medium - the branches and every store are literal; `0x80AA93F0` is called by
/// address because its export keeps GQR artefacts and removed blocks.
pub unsafe fn fn_80aa9ae0(this: usize) {
    let countdown = crate::game::layouts::DaEnKiller::at(this as usize).unk_a02() as i16;
    if countdown != 0 {
        crate::game::layouts::DaEnKiller::at(this as usize).set_unk_a02((countdown - 1) as u16);
    }

    let mut armed = 0u32;
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9cc() != 0 {
        armed = 1;
        if crate::game::layouts::DaEnKiller::at(this as usize).unk_9d0() == 0 {
            fn_80aa8c30(this, 1);
        }
    }

    if (crate::game::layouts::DaEnKiller::at(this as usize).unk_a02() as i16) == 0 {
        if call2(crate::platform::rel(W107_FN_80AA93F0), this as u32, armed) != 0 {
            fn_80aa8c30(this, 2);
        }
        fn_80aa92e0(this);
    } else {
        if (crate::game::layouts::DaEnKiller::at(this as usize).unk_a02() as i16) == 1 {
            let level = w90_u32_to_f32(crate::game::layouts::DaEnKiller::at(this as usize).unk_9f0());
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(read_f32(crate::platform::rel(W107_F32_HEIGHT_LOW)) - read_f32(crate::platform::rel(W107_F32_LEVEL_STEP)) * level);
        }
        let speed = read_f32(crate::platform::rel(W107_SIDE_SPEEDS) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 4);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(speed);
        call1(FN_8006CD40, this as u32);
    }

    fn_80aa8b00(this);
    fn_80aa95e0(this);
    fn_80aa9720(this);
    invoke_slot(this + 0x5C0, 0x14);
    invoke_slot(this + 0x544, 0x1C);
}

/// `daEnKiller_c` `SearchMagM` middle handler: fly to the saved target.
///
/// While `+0xA19` is `0` the handler steers towards the target pair
/// `+0x9A0`/`+0x9A4`: the delta against `+0xAC`/`+0xB0` is normalised by
/// `0x80170A00` and stored as the speed `+0xE8`/`+0xEC` (with `+0xF0` zero).
/// Once both axes are within `1.0`, the position snaps to the target,
/// `+0xA19` becomes `1`, `+0xF4` takes the per-side speed sign and `+0x11C`
/// becomes `0.03125`. The `1` stage then decelerates `+0xEC` by `0.031` per
/// frame down to zero. The shared roll step, the tail, the model body, the
/// animator and the `+0x5EC` slot close the frame.
///
/// The record table at `0x80B53D84` installs this address at record `+0x20`
/// of the `StateID_SearchMagM` record (`0x80B74CD0`).
///
/// # Original
/// - Ghidra: `FUN_80aa9c70` at `0x80AA9C70` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9c70_FUN_80aa9c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF0`, `+0xAC`, `+0xB0`, `+0xA19`, `+0xF4` and
/// `+0x11C`; services four holders.
///
/// # Safety
/// The target pair must have been seeded by [`fn_80aa9630`]; the holders and
/// `0x80AA8470` must be valid.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the `+0xA19` values are
/// inferred to mean "still flying" (`0`) and "arrived" (`1`) from the snap
/// store. The three `* 1.0` multiplies in the export are no-ops and are
/// omitted.
pub unsafe fn fn_80aa9c70(this: usize) {
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_a0a() == 1 {
        call1(W107_FN_800DAE80, (this + 0x868) as u32);
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).unk_a19() == 0 {
        let mut delta = crate::platform::GuestLocal::new( [
            crate::game::layouts::DaEnKiller::at(this as usize).unk_9a0() - crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DaEnKiller::at(this as usize).unk_9a4() - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            read_f32(crate::platform::rel(W107_F32_ZERO)),
        ]);
        call1(W107_FN_80170A00, delta.as_mut_ptr() as u32);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(delta[0]);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(delta[1]);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(W107_F32_ZERO)));
        call1(FN_8006CD40, this as u32);

        let on_x = (crate::game::layouts::DaEnKiller::at(this as usize).unk_9a0() - crate::game::layouts::DBaseActor::at(this as usize).pos().x()).abs()
            < read_f32(crate::platform::rel(W107_F32_ONE));
        let on_z = (crate::game::layouts::DaEnKiller::at(this as usize).unk_9a4() - crate::game::layouts::DBaseActor::at(this as usize).pos().y()).abs()
            < read_f32(crate::platform::rel(W107_F32_ONE));
        if on_x && on_z {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaEnKiller::at(this as usize).unk_9a0());
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaEnKiller::at(this as usize).unk_9a4());
            crate::game::layouts::DaEnKiller::at(this as usize).set_unk_a19(1);
            crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(W107_SIDE_SPEEDS) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 4));
            crate::game::layouts::DBaseActor::at(this as usize).set_accel(read_f32(crate::platform::rel(W107_ARRIVAL_RATE)));
        }
    } else if crate::game::layouts::DaEnKiller::at(this as usize).unk_a19() == 1 {
        if crate::game::layouts::DBaseActor::at(this as usize).speed().y() != read_f32(crate::platform::rel(W107_F32_ZERO)) {
            let mut next = crate::game::layouts::DBaseActor::at(this as usize).speed().y() - read_f32(crate::platform::rel(W107_DECELERATION));
            if next <= read_f32(crate::platform::rel(W107_F32_ZERO)) {
                next = read_f32(crate::platform::rel(W107_F32_ZERO));
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(next);
        }
        call1(FN_8006CD90, this as u32);
        call1(FN_8006CD40, this as u32);
    }

    fn_80aa8d30(this);
    fn_80aa95e0(this);
    fn_80aa9720(this);
    call1(crate::platform::rel(W107_FN_80AA8470), this as u32);
    invoke_slot(this + 0x868, 0x0C);
    call1(FN_8008C2C0, (this + 0x8C4) as u32);
    invoke_slot(this + 0x5EC, 0x14);
}

/// Class-vtable slot `+0x184` of `daEnKiller_c`: the per-frame bookkeeping and
/// animation reset.
///
/// The slot runs the base bookkeeping `0x800A16A0`, then - when the arm flag
/// `+0xA0C` is set - stops the `+0x868` animator (`0x800DAED0`) and releases
/// the `+0x8C4` render block. In the `killer` variant (`+0x9F4 == 1`) the
/// speed triple `+0xDC`/`+0xE0`/`+0xE4` is reset to `1.0`. Finally, when
/// `+0x9EC == 1`, the frame of the active animation holder - `+0x5C0` for the
/// `killer` variant, `+0x5EC` otherwise - is set to `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80aa9e40` at `0x80AA9E40` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa9e40_FUN_80aa9e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `daEnKiller_c` instance.
///
/// # Side effects
/// Stops the animator, releases the render block, writes `+0xDC..+0xE4` and
/// sets one animation frame.
///
/// # Safety
/// The animator, the render block and the two animation holders must be live.
///
/// # Confidence
/// medium - the branches, the three stores and the two `0x80166EF0`-
/// shaped calls are literal, but Ghidra prints the `f64` frame before the
/// holder instead of in `f1`; the two-argument call is modelled as
/// `(f64, holder, 0)` like every other `0x80166EF0` site in this file. The
/// `0x800A16A0` call is printed without arguments and receives `this` in `r3`
/// by the original calling convention.
pub unsafe fn fn_80aa9e40(this: usize) {
    call1(FN_800A16A0, this as u32);
    if crate::game::layouts::DaEnKiller::at(this as usize).unk_a0c() != 0 {
        call1(W107_FN_800DAED0, (this + 0x868) as u32);
        call1(FN_8008C380, (this + 0x8C4) as u32);
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9f4() == 1 {
        let one = read_f32(crate::platform::rel(W107_F32_ONE));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(one);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(one);
    }

    if crate::game::layouts::DaEnKiller::at(this as usize).unk_9ec() == 1 {
        let frame = read_f32(crate::platform::rel(W107_F32_ZERO)) as f64;
        if crate::game::layouts::DaEnKiller::at(this as usize).unk_9f4() == 1 {
            call3_f64(FN_80166EF0, frame, (this + 0x5C0) as u32, 0);
        } else {
            call3_f64(FN_80166EF0, frame, (this + 0x5EC) as u32, 0);
        }
    }
}
