//! `daEnKiller_c`: 24 functions.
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

    platform::in_frame(crate::platform::rel(0x80AA_8D30u32), || fn_80aa8d30(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || fn_80aa95e0(this));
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

    platform::in_frame(crate::platform::rel(0x80AA_8C60u32), || fn_80aa8c60(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || fn_80aa95e0(this));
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
            platform::in_frame(crate::platform::rel(0x80AA_8C30u32), || fn_80aa8c30(this, 1));
        }
    }

    if (crate::game::layouts::DaEnKiller::at(this as usize).unk_a02() as i16) == 0 {
        if call2(crate::platform::rel(W107_FN_80AA93F0), this as u32, armed) != 0 {
            platform::in_frame(crate::platform::rel(0x80AA_8C30u32), || fn_80aa8c30(this, 2));
        }
        platform::in_frame(crate::platform::rel(0x80AA_92E0u32), || fn_80aa92e0(this));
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

    platform::in_frame(crate::platform::rel(0x80AA_8B00u32), || fn_80aa8b00(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || fn_80aa95e0(this));
    platform::in_frame(crate::platform::rel(0x80AA_9720u32), || fn_80aa9720(this));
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

    platform::in_frame(crate::platform::rel(0x80AA_8D30u32), || fn_80aa8d30(this));
    platform::in_frame(crate::platform::rel(0x80AA_95E0u32), || fn_80aa95e0(this));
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
            // observed: this arm calls `bl 0x801662F0`, not 0x80166EF0.
            call3_f64(0x8016_62F0, frame, (this + 0x5EC) as u32, 0);
        }
    }
}


/// Registers the ten `daEnKiller_c` states.
///
/// States: `MagMove`, `Move`, `SearchMove`, `SearchMagM`, `DieBigFall`,
/// `DieGoal`, `EatOut`, `DieOther`, `DieFumi`, `DieFall`. The first four share
/// one vtable/callback pair; the six death/eaten states share a second pair
/// and each carries an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80aaa600` at `0x80AAA600` (2,060 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa600_FUN_80aaa600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates ten `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - ten distinct `daEnKiller_c::StateID_*` strings.
pub unsafe fn register_killer_states() {
    register_state(
        crate::platform::rel(0x80B7_4C00),
        crate::platform::rel(0x80B7_4C10),
        crate::platform::rel(0x80B5_3E80),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D18),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4C40),
        crate::platform::rel(0x80B7_4C50),
        crate::platform::rel(0x80B5_3EA0),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D3C),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4C80),
        crate::platform::rel(0x80B7_4C90),
        crate::platform::rel(0x80B5_3EBC),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D60),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4CC0),
        crate::platform::rel(0x80B7_4CD0),
        crate::platform::rel(0x80B5_3EE0),
        crate::platform::rel(0x80B5_3FFC),
        crate::platform::rel(0x80B5_3D84),
        crate::platform::rel(0x80AA_AE10),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4D00),
        crate::platform::rel(0x80B7_4D0C),
        crate::platform::rel(0x80B5_3F04),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DA8),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF20))),
    );
    register_state(
        crate::platform::rel(0x80B7_4D40),
        crate::platform::rel(0x80B7_4D4C),
        crate::platform::rel(0x80B5_3F28),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DCC),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF10))),
    );
    register_state(
        crate::platform::rel(0x80B7_4D80),
        crate::platform::rel(0x80B7_4D8C),
        crate::platform::rel(0x80B5_3F48),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3DF0),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AF00))),
    );
    register_state(
        crate::platform::rel(0x80B7_4DC0),
        crate::platform::rel(0x80B7_4DCC),
        crate::platform::rel(0x80B5_3F68),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E14),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AEF0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4E00),
        crate::platform::rel(0x80B7_4E0C),
        crate::platform::rel(0x80B5_3F88),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E38),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AEE0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4E40),
        crate::platform::rel(0x80B7_4E4C),
        crate::platform::rel(0x80B5_3FA8),
        crate::platform::rel(0x80B5_3FC8),
        crate::platform::rel(0x80B5_3E5C),
        crate::platform::rel(0x80AA_AE70),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_AED0))),
    );
}

/// Allocates and constructs a `0xA20`-byte `killer_mag` actor.
///
/// The body is the standard descriptor of this family: base constructor
/// `0x80094E80`, class vtable `0x80B53A80`, the model-holder context at
/// `+0x524`, the model record at `+0x544`, three animation holders at
/// `+0x584`/`+0x5C0`/`+0x5EC` (each rewritten from `0x803295D8` to a
/// concrete vtable), two `0x802D7AA0` helpers at `+0x618`/`+0x740`, the
/// animator at `+0x868` and the render block at `+0x8C4`.
///
/// This address, `0x80AA63E0`, `0x80AA6520` and `0x80AA6660` are four
/// byte-identical copies of the same constructor, installed for the four
/// spawn variants of the class.
///
/// # Original
/// - Ghidra: `FUN_80aa62a0` at `0x80AA62A0` (320 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa62a0_FUN_80aa62a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or 0 when `0x801628C0` fails. The export declares the
/// function `void`, but the allocator result is live in `r3`.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and the holder
/// initialisers.
///
/// # Safety
/// The allocator and every engine constructor must be callable; the class
/// vtable and the holder vtables must be readable.
///
/// # Confidence
/// high - every allocation, store and call is literal; the class label comes
/// from the model binder [`fn_80aa86c0`].
pub unsafe fn fn_80aa62a0() -> usize {
    let this = call1(FN_801628C0, 0xA20) as usize;
    if this != 0 {
        call1(FN_80094E80, this as u32);
        platform::write_u32(this + 0x60, crate::platform::rel(W90_VTABLE_CLASS) as u32);
        call1(FN_80069020, (this + 0x524) as u32);
        platform::write_u32(this + 0x540, 0);
        call1(FN_80169CD0, (this + 0x544) as u32);
        call1(FN_80168D10, (this + 0x584) as u32);
        platform::write_u32(this + 0x584, crate::platform::rel(W90_VTABLE_80B330E0) as u32);
        platform::write_u32(this + 0x5BC, 0);
        platform::write_u32(this + 0x5C0, W90_VTABLE_803295D8 as u32);
        platform::write_u32(this + 0x5C4, 0);
        platform::write_u32(this + 0x5C8, 0);
        call1(FN_8016A5E0, (this + 0x5CC) as u32);
        platform::write_u32(this + 0x5C0, W90_VTABLE_80329548 as u32);
        platform::write_u32(this + 0x5E8, 0);
        platform::write_u32(this + 0x5EC, W90_VTABLE_803295D8 as u32);
        platform::write_u32(this + 0x5F0, 0);
        platform::write_u32(this + 0x5F4, 0);
        call1(FN_8016A5E0, (this + 0x5F8) as u32);
        platform::write_u32(this + 0x5EC, W90_VTABLE_80329518 as u32);
        platform::write_u32(this + 0x614, 0);
        call1(FN_802D7AA0, (this + 0x618) as u32);
        platform::write_u32(this + 0x618, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x72C, 0);
        platform::write_u32(this + 0x730, 0);
        platform::write_u8(this + 0x734, 0);
        platform::write_u8(this + 0x735, 0);
        platform::write_u32(this + 0x738, 0);
        platform::write_u32(this + 0x73C, 0);
        call1(FN_802D7AA0, (this + 0x740) as u32);
        platform::write_u32(this + 0x740, W90_VTABLE_80329958 as u32);
        platform::write_u32(this + 0x854, 0);
        platform::write_u32(this + 0x858, 0);
        platform::write_u8(this + 0x85C, 0);
        platform::write_u8(this + 0x85D, 0);
        platform::write_u32(this + 0x860, 0);
        platform::write_u32(this + 0x864, 0);
        call1(FN_800DB450, (this + 0x868) as u32);
        call1(FN_8008C200, (this + 0x8C4) as u32);
    }
    this
}

/// Tests whether a spawn slot id is still free.
///
/// The id is accepted when it is non-zero and not above the live count kept in
/// the shared counter block at `0x80429F10 + 0x148` (`u16`).
///
/// # Original
/// - Ghidra: `FUN_80aaa330` at `0x80AAA330` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa330_FUN_80aaa330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `slot` - candidate slot id.
///
/// # Returns
/// `1` when `0 < slot <= count`, `0` otherwise.
///
/// # Side effects
/// None; the counter block is only read.
///
/// # Safety
/// The block at `0x80429F10` must be mapped.
///
/// # Confidence
/// high - the two comparisons and the `u16` load are literal.
pub unsafe fn fn_80aaa330(slot: u32) -> u32 {
    // `0x80429F10` holds a pointer to the counter block.
    if slot != 0 && slot <= platform::read_u16(platform::read_u32(W107_PLAYER_COUNTERS) as usize + 0x148) as u32 {
        return 1;
    }
    0
}

/// Spawns object `0x7F` when the requested slot is free.
///
/// The output flag is cleared first; when [`fn_80aaa330`] accepts `slot` the
/// flag becomes `1` and `0x80064610` is asked for a `0x7F` object with the
/// actor and owner words. Otherwise the call is skipped and `0` is returned.
///
/// # Original
/// - Ghidra: `FUN_80aaa360` at `0x80AAA360` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa360_FUN_80aaa360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - first spawn argument (passed as `0x80064610`'s third word).
/// * `actor` - second spawn argument (passed second).
/// * `flag` - output byte; `1` when an object was created.
/// * `slot` - slot id tested against the live count.
///
/// # Returns
/// The object handle from `0x80064610`, or `0` when the slot was busy.
///
/// # Side effects
/// Writes the one-byte output flag and may create an object.
///
/// # Safety
/// `flag` must be writable and the object factory must be callable.
///
/// # Confidence
/// medium - the guard, the flag store and the five call arguments are literal;
/// the identity of object kind `0x7F` is not established.
pub unsafe fn fn_80aaa360(owner: u32, actor: u32, flag: usize, slot: u32) -> u32 {
    platform::write_u8(flag, 0);
    if fn_80aaa330(slot) == 0 {
        platform::write_u8(flag, 1);
        return call5(FN_80064610, 0x7F, actor, owner, 0, 0);
    }
    0
}

/// Spawns object `0x80` when the requested slot is free.
///
/// Byte-identical to [`fn_80aaa360`] except for the object kind: `0x80`
/// instead of `0x7F`.
///
/// # Original
/// - Ghidra: `FUN_80aaa400` at `0x80AAA400` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa400_FUN_80aaa400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - first spawn argument (passed as `0x80064610`'s third word).
/// * `actor` - second spawn argument (passed second).
/// * `flag` - output byte; `1` when an object was created.
/// * `slot` - slot id tested against the live count.
///
/// # Returns
/// The object handle from `0x80064610`, or `0` when the slot was busy.
///
/// # Side effects
/// Writes the one-byte output flag and may create an object.
///
/// # Safety
/// `flag` must be writable and the object factory must be callable.
///
/// # Confidence
/// medium - only the object kind differs from [`fn_80aaa360`].
pub unsafe fn fn_80aaa400(owner: u32, actor: u32, flag: usize, slot: u32) -> u32 {
    platform::write_u8(flag, 0);
    if fn_80aaa330(slot) == 0 {
        platform::write_u8(flag, 1);
        return call5(FN_80064610, 0x80, actor, owner, 0, 0);
    }
    0
}

/// State-arm callback at `+0x08` of the move-state vtable `0x80B53FFC`.
///
/// The four `daEnKiller_c` move records (`MagMove`, `Move`, `SearchMove` and
/// `SearchMagM`) all store this address in their vtable's `+0x08` slot, which
/// [`register_killer_states`] installs.
///
/// A null state is returned untouched; otherwise `0x8015F800(state, 0)`
/// detaches it and a positive `count` also calls `0x802B9280(state)`.
///
/// # Original
/// - Ghidra: `FUN_80aaae10` at `0x80AAAE10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaae10_FUN_80aaae10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - the state object; may be null.
/// * `count` - only positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the state.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the vtable slot is visible in the nine-word record tables at
/// `0x80B53D18..0x80B53DA8`, and the body is the module-wide arm shape.
pub unsafe fn fn_80aaae10(state: usize, count: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if count > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

/// State-arm callback at `+0x08` of the death-state vtable `0x80B53FC8`.
///
/// The six `daEnKiller_c` death records (`DieBigFall`, `DieGoal`, `EatOut`,
/// `DieOther`, `DieFumi` and `DieFall`) store this address in their vtable's
/// `+0x08` slot. The body is byte-identical to [`fn_80aaae10`].
///
/// # Original
/// - Ghidra: `FUN_80aaae70` at `0x80AAAE70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaae70_FUN_80aaae70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - the state object; may be null.
/// * `count` - only positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the state.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - the second death vtable at `0x80B53FC8` names this address at
/// `+0x08`, and the body matches [`fn_80aaae10`].
pub unsafe fn fn_80aaae70(state: usize, count: i32) -> usize {
    if state != 0 {
        call2(0x8015_F800, state as u32, 0);
        if count > 0 {
            call1(0x802B_9280, state as u32);
        }
    }
    state
}

/// Extra callback word of the `StateID_DieFall` record.
///
/// The body is a bare constant return. [`register_killer_states`] stores the
/// result in `+0x30` of the record at `0x80B74E4C`. The value `0x80357BF4` is a
/// `main.dol` address, so the word is a function pointer rather than data in
/// this REL.
///
/// # Original
/// - Ghidra: `FUN_80aaaed0` at `0x80AAAED0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaed0_FUN_80aaaed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single constant is the whole function and the call site that
/// consumes it is literal.
pub unsafe fn fn_80aaaed0() -> u32 {
    0x8035_7BF4
}

/// Extra callback word of the `StateID_DieFumi` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74E0C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaee0` at `0x80AAAEE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaee0_FUN_80aaaee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80aaaee0() -> u32 {
    0x8035_7BB4
}

/// Extra callback word of the `StateID_DieOther` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74DCC`.
///
/// # Original
/// - Ghidra: `FUN_80aaaef0` at `0x80AAAEF0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaef0_FUN_80aaaef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80aaaef0() -> u32 {
    0x8035_7D74
}

/// Extra callback word of the `StateID_EatOut` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D8C`. It is the same
/// word that the Puku family uses for its own `EatOut` record.
///
/// # Original
/// - Ghidra: `FUN_80aaaf00` at `0x80AAAF00` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf00_FUN_80aaaf00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80358104`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80aaaf00() -> u32 {
    0x8035_8104
}

/// Extra callback word of the `StateID_DieGoal` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D4C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaf10` at `0x80AAAF10` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf10_FUN_80aaaf10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357D34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80aaaf10() -> u32 {
    0x8035_7D34
}

/// Extra callback word of the `StateID_DieBigFall` record.
///
/// The constant goes to `+0x30` of the record at `0x80B74D0C`.
///
/// # Original
/// - Ghidra: `FUN_80aaaf20` at `0x80AAAF20` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaaf20_FUN_80aaaf20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - a single literal return.
pub unsafe fn fn_80aaaf20() -> u32 {
    0x8035_7C34
}

/// Five-level `+0x30` owner walk with recursion.
///
/// Starting at `this`, the function asks the object stored at `+0x30` whether
/// it satisfies vtable slot `+0x0C`. The first level that answers non-zero is
/// returned as the *current* node; otherwise the walk descends five times and
/// then recurses on the last owner. The result is therefore the closest
/// ancestor whose `+0x30` object accepts the predicate.
///
/// # Original
/// - Ghidra: `FUN_80aab010` at `0x80AAB010` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab010_FUN_80aab010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the actor whose owner chain is walked.
///
/// # Returns
/// The matching owner, or the recursive result of the rest of the chain.
///
/// # Side effects
/// One virtual call per visited level.
///
/// # Safety
/// Every `+0x30` pointer must be null-free and point at a readable vtable.
///
/// # Confidence
/// medium - the five unrolled tests and the recursive tail are literal; the
/// predicate is passed `this` in `r3` by the original calling convention, which
/// Ghidra does not print.
pub unsafe fn fn_80aab010(this: usize) -> usize {
    let mut node = this;
    let mut level = 0;
    while level < 5 {
        let owner = platform::read_u32(node + 0x30) as usize;
        if invoke_slot(owner, 0x0C) != 0 {
            return node;
        }
        node = owner;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x80AA_B010u32), || fn_80aab010(node))
}

/// `:`-suffix name predicate of the descriptor state vtables.
///
/// Both state vtables (`0x80B53FFC` and `0x80B53FC8`) install this address at
/// `+0x1C`. The candidate name `wanted` and the object's own name - fetched
/// through class slot `+0x20` - are each trimmed at the first `:`, and the two
/// suffixes are compared.
///
/// # Original
/// - Ghidra: `FUN_80aab0f0` at `0x80AAB0F0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab0f0_FUN_80aab0f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the state object; its name is fetched through `+0x20`.
/// * `wanted` - the full name to compare against.
///
/// # Returns
/// `true` when both suffixes after the colon are equal.
///
/// # Side effects
/// None; both strings are read only.
///
/// # Safety
/// Both names must be NUL-terminated strings.
///
/// # Confidence
/// high - `0x802E1C40` is the module-wide `strchr` and `0x802E1AB4` the
/// `strcmp` used by every other name predicate of this file.
pub unsafe fn fn_80aab0f0(this: usize, wanted: usize) -> bool {
    let mut wanted = wanted;
    let colon = call2(0x802E_1C40, wanted as u32, 0x3A) as usize;
    if colon != 0 {
        wanted = colon + 1;
    }
    let name = invoke_slot(this, 0x20) as usize;
    let colon = call2(0x802E_1C40, name as u32, 0x3A) as usize;
    call2(0x802E_1AB4, (colon + 1) as u32, wanted as u32) == 0
}

/// Argument-swapping `0x802DCBFC` forwarder of the death-state vtable.
///
/// The death-state vtable `0x80B53FC8` installs this address at `+0x2C`. The
/// two incoming words are reshuffled to `(second, second, first)` before the
/// tail call.
///
/// # Original
/// - Ghidra: `FUN_80aab1b0` at `0x80AAB1B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab1b0_FUN_80aab1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal but the hidden `r12` this-adjust pointer of
/// the C export drops the hidden `r12` value, and the target's
/// role is not established.
pub unsafe fn fn_80aab1b0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x18);
}

/// Second argument-swapping `0x802DCBFC` forwarder of the death-state vtable.
///
/// The death-state table `0x80B53FC8` names this address at `+0x30`; the
/// move-state table `0x80B53FFC` is one word shorter and carries only the
/// [`fn_80aab1b0`] copy. The two bodies are byte-identical.
///
/// # Original
/// - Ghidra: `FUN_80aab1e0` at `0x80AAB1E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aab1e0_FUN_80aab1e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`fn_80aab1b0`]; only the slot differs.
pub unsafe fn fn_80aab1e0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    interface_call(first as usize, second, 0x24);
}

/// Spawns object kind `0x81` with the caller's two words.
///
/// # Original
/// - Ghidra: `FUN_80aaa3e0` at `0x80AAA3E0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa3e0_FUN_80aaa3e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `owner`: the first caller word (`r3`), moved to the factory's third
///   argument.
/// - `actor`: the second caller word (`r4`), forwarded as the factory's second
///   argument.
///
/// # Returns
/// The created object, or `0`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x81, actor, owner, 0, 0)`.
///
/// # Safety
/// The factory must be usable with the caller's live words.
///
/// # Confidence
/// high - the argument shuffle, the kind and both zeros are literal; the
/// "shot spawn" name is inferred from the caller's slot/record handling, and
/// the operand order matches [`fn_80aaa360`] (`0x7F`) and [`fn_80aaa400`]
/// (`0x80`).
pub unsafe fn fn_80aaa3e0(owner: u32, actor: u32) -> u32 {
    call5(W140_FN_80064610, 0x81, actor, owner, 0, 0)
}

// --- 122b. the nine remaining class-B rows ---------------------------------

/// Spawns object kind `0x82`: the five-word sibling of [`fn_80aaa3e0`].
///
/// # Original
/// - Ghidra: `FUN_80aaa480` at `0x80AAA480` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aaa480_FUN_80aaa480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `owner`: the first caller word (`r3`), moved to the factory's third
///   argument.
/// - `actor`: the second caller word (`r4`).
///
/// # Returns
/// The created object, or `0`.
///
/// # Side effects
/// Tail-branches to `0x80064610(0x82, actor, owner, 0, 0)`.
///
/// # Safety
/// The factory must be usable with the caller's live words.
///
/// # Confidence
/// high - word-identical to [`fn_80aaa3e0`] except for the kind byte, and the
/// tail target is the same import addend `0x80064610`.
pub unsafe fn fn_80aaa480(owner: u32, actor: u32) -> u32 {
    call5(W140_FN_80064610, 0x82, actor, owner, 0, 0)
}
