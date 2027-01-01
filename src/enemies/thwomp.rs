//! `daEnDosun_c`: 18 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgBgStage, AgOwnerChainNode, DActor, DBaseActor, DaEnDosun};

/// Module data at `0x80B4_550C`.
const STR_DOSSUN: usize = 0x80B4_550C;
/// Module data at `0x80B4_54F8`.
const STR_G3D_DOSSUN_BRRES: usize = 0x80B4_54F8;
/// Module data at `0x80B4_54E8`.
const MDL_NAMES: usize = 0x80B4_54E8;
/// Module data at `0x80B4_54F0`.
const ANM_NAMES: usize = 0x80B4_54F0;
/// Module data at `0x80B2_CD68`.
const DATA_80B2CD68: usize = 0x80B2_CD68;
/// Module data at `0x80B2_CDB8`.
const DATA_80B2CDB8: usize = 0x80B2_CDB8;
/// Module data at `0x80B2_CDE8`.
const DATA_80B2CDE8: usize = 0x80B2_CDE8;
/// Module data at `0x80B4_5514`.
const STR_WM_EN_DOSSUNFALL01: usize = 0x80B4_5514;
/// Module data at `0x80B4_5528`.
const STR_WM_EN_SNDLANDSMK: usize = 0x80B4_5528;
/// Module data at `0x80B4_5540`.
const STR_WM_EN_LANDSMOKE: usize = 0x80B4_5540;
/// Module data at `0x80B4_5550`.
const STR_WM_EN_DOSSUNFALL02: usize = 0x80B4_5550;
/// Module data at `0x80B4_5564`.
const STR_WM_EN_DOSSUNFALL03: usize = 0x80B4_5564;
/// Module data at `0x80B2_CDF0`.
const DATA_80B2CDF0: usize = 0x80B2_CDF0;
/// Module data at `0x80B2_CDF8`.
const DATA_80B2CDF8: usize = 0x80B2_CDF8;
/// Module data at `0x80B7_1470`.
const STATE_80B71470: usize = 0x80B7_1470;
/// Module data at `0x80B7_14B0`.
const STATE_80B714B0: usize = 0x80B7_14B0;
/// Module data at `0x80B7_1530`.
const STATE_80B71530: usize = 0x80B7_1530;
/// Module data at `0x80B7_1570`.
const STATE_80B71570: usize = 0x80B7_1570;
/// Module data at `0x80B7_15B0`.
const STATE_80B715B0: usize = 0x80B7_15B0;
/// Module data at `0x80B2_CE08`.
const DATA_80B2CE08: usize = 0x80B2_CE08;
/// Module data at `0x80B7_1430`.
const STATE_80B71430: usize = 0x80B7_1430;
/// Module data at `0x80B2_CE0C`.
const DATA_80B2CE0C: usize = 0x80B2_CE0C;
/// Module data at `0x80B2_CD88`.
const DATA_80B2CD88: usize = 0x80B2_CD88;
/// Module data at `0x80B2_CE10`.
const DATA_80B2CE10: usize = 0x80B2_CE10;
/// Module data at `0x80B2_CD84`.
const DATA_80B2CD84: usize = 0x80B2_CD84;
/// Module data at `0x80B2_CE14`.
const DATA_80B2CE14: usize = 0x80B2_CE14;
/// Module data at `0x8035_8004`.
const STATE_80358004: u32 = 0x8035_8004;
/// Module data at `0x8035_7BF4`.
const STATE_80357BF4: u32 = 0x8035_7BF4;


/// Binds `g3d/dossun.brres`, the per-variant model and the two clips.
///
/// The model holder `+0x524` is reset with `0x800690C0`, the archive is loaded
/// with `0x800DF180` and stored at `+0x540`, the per-variant name is taken from
/// the table at `0x80B454E8` (`dossun` / `dossun_big`) and bound to the model
/// record `+0x544` with id `0x60`, then the animation name from `0x80B454F0`
/// is bound through `0x80167C40`/`0x80167D60`. The two `0x80B2CD68` (`0.0f`)
/// calls install the initial blend.
///
/// # Original
/// - Ghidra: `FUN_80a53710` at `0x80A53710` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53710_FUN_80a53710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor whose variant is read from `+0x5D0`.
///
/// # Side effects
/// Loads an archive, writes `+0x540` and initialises `+0x544`/`+0x584`.
///
/// # Safety
/// The actor, the archive manager at `0x8042A038` and every holder must be
/// valid.
///
/// # Confidence
/// high - the two name tables, the two holder calls and every store are
/// literal; the variant names were dumped from the ELF.
pub unsafe fn da_en_dosun_setup_body_model(actor: usize) {
    let dosun = DaEnDosun::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        dosun.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_DOSSUN) as u32,
        crate::platform::rel(STR_G3D_DOSSUN_BRRES) as u32,
    );
    dosun.set_unk_540(resource);

    let variant = dosun.unk_5d0() as usize;
    let model = crate::platform::GuestLocal::new( call2(
        RES_FILE_GET_RES_MDL,
        (actor + DaEnDosun::OFFSET_UNK_540) as u32,
        platform::read_u32(crate::platform::rel(MDL_NAMES) + variant * 4),
    ));
    call6(
        MDL_CREATE,
        dosun.unk_544_addr(),
        ((model.as_ptr() as *const u32)) as u32,
        dosun.unk_524_addr(),
        0x60,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, dosun.unk_544_addr());

    let anim = call2(
        RES_FILE_GET_RES_ANM_VIS,
        (actor + DaEnDosun::OFFSET_UNK_540) as u32,
        platform::read_u32(crate::platform::rel(ANM_NAMES) + variant * 4),
    );

    // The export passes the model and the animation as two adjacent words; the
    // pair is laid out as [animation, model] in the frame.
    let mut pair = crate::platform::GuestLocal::new( [anim, *model]);
    call5(
        ANM_VIS_CREATE,
        dosun.unk_584_addr(),
        pair.as_mut_ptr().add(1) as u32,
        pair.as_mut_ptr() as u32,
        dosun.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, dosun.unk_524_addr());

    let mut clip = crate::platform::GuestLocal::new( [anim]);
    call4(
        ANM_VIS_SET_ANM,
        dosun.unk_584_addr(),
        dosun.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );

    let weight = read_f32(crate::platform::rel(DATA_80B2CD68)) as f64;
    w91_call_f64_2(
        MDL_SET_ANM,
        weight,
        dosun.unk_544_addr(),
        dosun.unk_584_addr(),
    );
    w91_call_f64_1(FANM_SET_FRAME, weight, dosun.unk_584_addr());
}

/// Emits the three landing effects and the ground smoke at the actor position.
///
/// The position is `(+0xAC, +0xB0, 5500.0)`. In variant `0` the scale triple is
/// `0.6` and only `Wm_en_dossunfall01` is raised; in variant `1` the scale
/// pointer is null and all three `Wm_en_dossunfall0N` effects are raised. Both
/// paths finish with `Wm_en_sndlandsmk` when the `0x80070720` contact id is
/// `0xC`, and with `Wm_en_landsmoke` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80a539c0` at `0x80A539C0` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a539c0_FUN_80a539c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5D0`, `+0xAC`, `+0xB0`, `+0x1EC`.
///
/// # Side effects
/// Spawns between two and five named effects.
///
/// # Safety
/// The actor and its `+0x1EC` contact block must be live.
///
/// # Confidence
/// high - every name, the scale choice and the branch are explicit.
pub unsafe fn da_en_dosun_spawn_effects(actor: usize) {
    let act = DActor::at(actor);
    let dosun = DaEnDosun::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(DATA_80B2CDB8)),
    ]);

    if dosun.unk_5d0() == 0 {
        let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(DATA_80B2CDE8)); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_DOSSUNFALL01) as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
        let kind = call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16 as i16;
        let name = if kind == 0xC {
            crate::platform::rel(STR_WM_EN_SNDLANDSMK)
        } else {
            crate::platform::rel(STR_WM_EN_LANDSMOKE)
        };
        call5(
            M_EF_CREATE_EFFECT,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    } else {
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_DOSSUNFALL01) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_DOSSUNFALL02) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(STR_WM_EN_DOSSUNFALL03) as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        let kind = call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16 as i16;
        let name = if kind == 0xC {
            crate::platform::rel(STR_WM_EN_SNDLANDSMK)
        } else {
            crate::platform::rel(STR_WM_EN_LANDSMOKE)
        };
        call5(
            M_EF_CREATE_EFFECT,
            name as u32,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Counts the spin delay down and enters the spin state when it expires.
///
/// While the `+0x5DC` countdown is non-zero it is simply decremented. At zero,
/// `0x800978C0(delay[variant], 256.0)` is tested; a non-zero result enters the
/// state slot `0x80B71470` through the class vtable `+0xD4` and zeroes the
/// `+0xEC` timer.
///
/// # Original
/// - Ghidra: `FUN_80a53bd0` at `0x80A53BD0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53bd0_FUN_80a53bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5DC`, `+0x5D0` and `+0x60`.
///
/// # Side effects
/// Decrements `+0x5DC`, may switch state and writes `+0xEC`.
///
/// # Safety
/// The actor and its class vtable must be valid.
///
/// # Confidence
/// high - the two-`f64` test, the state switch and the timer store are literal.
pub unsafe fn da_en_dosun_execute_state_up_wait(actor: usize) {
    let dosun = DaEnDosun::at(actor);
    if dosun.unk_5dc() == 0 {
        let variant = dosun.unk_5d0() as usize;
        // observed 0x80A53C08..0x80A53C1C: r3 is still the actor
        // (`dEn_c::Area_XY_check(float, float)`).
        if crate::platform::guest_fn!(D_EN_AREA_XY_CHECK, fn(u32, f64, f64) -> u32)(
            actor as u32,
            read_f32(crate::platform::rel(DATA_80B2CDF0) + variant * 4) as f64,
            read_f32(crate::platform::rel(DATA_80B2CDF8)) as f64,
        ) != 0
        {
            w90_set_state(actor, crate::platform::rel(STATE_80B71470));
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CD68))));
        }
    } else {
        let left = dosun.unk_5dc().wrapping_sub(1);
        dosun.set_unk_5dc(left);
    }
}

/// Advances to the `0x80B714B0` state once the current clip has finished.
///
/// The `+0x584` holder is queried with `0x80169020`; a non-zero answer switches
/// state through the class vtable `+0xD4`. The holder is then released through
/// its own vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80a53ca0` at `0x80A53CA0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53ca0_FUN_80a53ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May switch state; always advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - the finish test, the state switch and the holder call are literal.
pub unsafe fn da_en_dosun_execute_state_down_move_wait(actor: usize) {
    let dosun = DaEnDosun::at(actor);
    if call1(FANM_IS_STOP, dosun.unk_584_addr()) != 0 {
        w90_set_state(actor, crate::platform::rel(STATE_80B714B0));
    }
    w91_holder_release(dosun.unk_584_addr() as usize);
}

/// Advances to the `0x80B71530` state once the current clip has finished.
///
/// Byte-for-byte the same shape as [`da_en_dosun_execute_state_down_move_wait`]; only the destination state
/// slot differs.
///
/// # Original
/// - Ghidra: `FUN_80a53de0` at `0x80A53DE0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53de0_FUN_80a53de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor with the animation holder at `+0x584`.
///
/// # Side effects
/// May switch state; always advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - same literal sequence as [`da_en_dosun_execute_state_down_move_wait`].
pub unsafe fn da_en_dosun_execute_state_down_move_kameck(actor: usize) {
    let dosun = DaEnDosun::at(actor);
    if call1(FANM_IS_STOP, dosun.unk_584_addr()) != 0 {
        w90_set_state(actor, crate::platform::rel(STATE_80B71530));
    }
    w91_holder_release(dosun.unk_584_addr() as usize);
}

/// Resolves the wall/ground contact of the falling `dossun`.
///
/// After the base update, `0x80072BC0` reports the `+0x1EC` contact word. In
/// mode `1` a `0x8000` bit zeroes the `+0xEC` timer. In mode `2` the
/// `0x400000` bit is forced on. With that bit clear the actor enters the
/// `0x80B71570` state, arms the `0x40` countdown and requests the camera/rumble
/// effect; with the bit set it sets the `+0x5BC` flag, calls `0x8006D000` on
/// the contact block (role unknown: no export) and requests the same effect.
/// Both paths then emit the landing effects
/// through [`da_en_dosun_spawn_effects`] and the sound `0x211`/`0x212` (variant `0`/`1`).
///
/// # Original
/// - Ghidra: `FUN_80a53e70` at `0x80A53E70` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53e70_FUN_80a53e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5D4`, `+0x5D0`, `+0x1EC` and `+0xAC`.
///
/// # Side effects
/// May switch state, writes `+0xEC`, `+0x5DC`, `+0x5BC`, emits effects and one
/// sound.
///
/// # Safety
/// The actor, its class vtable, the sound manager and the contact block must be
/// valid.
///
/// # Confidence
/// medium - every branch and store is literal; the base update `0x8006CDE0`
/// prints no argument, so it is called with the actor's `r3`.
pub unsafe fn da_en_dosun_execute_state_down_move(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let dosun = DaEnDosun::at(actor);
    // inferred: the export prints no argument for either base update.
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let mut flags = call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
    if flags != 0 {
        if dosun.unk_5d4() == 1 && (flags & 0x8000) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CD68))));
        }
        let timer = platform::read_u32(crate::platform::rel(DATA_80B2CD68));
        if dosun.unk_5d4() == 2 {
            flags |= 0x40_0000;
        }
        if (flags & 0x40_0000) == 0 {
            w90_set_state(actor, crate::platform::rel(STATE_80B71570));
            dosun.set_unk_5dc(0x40);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(timer));
            call5(D_QUAKE_START_SHOCK_ALL, platform::read_u32(DAT_8042A008), 0, 1, 0, 0);
        } else {
            dosun.set_unk_5bc(1);
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(timer));
            call5(D_QUAKE_START_SHOCK_ALL, platform::read_u32(DAT_8042A008), 0, 1, 0, 0);
            call1(D_BC_CLEAR, act.bc().addr);
        }

        platform::in_frame(crate::platform::rel(0x80A5_39C0u32), || da_en_dosun_spawn_effects(actor));

        let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        let id = if dosun.unk_5d0() == 0 {
            0x211
        } else {
            0x212
        };
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            platform::read_u32(DAT_80429D5C),
            id,
            point.as_ptr() as u32,
            0,
        );
    }
}

/// Counts the fall countdown down and enters the wait state at `0x20`.
///
/// At zero the actor switches to `0x80B715B0` immediately. Otherwise the
/// `+0x5DC` byte is decremented and, when it reaches `0x20`, the mode byte
/// `+0x5B8` is raised to `3`. The animation holder is advanced either way.
///
/// # Original
/// - Ghidra: `FUN_80a54010` at `0x80A54010` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54010_FUN_80a54010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x5DC`, writes `+0x5B8`.
///
/// # Side effects
/// May switch state, writes `+0x5DC`/`+0x5B8` and advances the holder.
///
/// # Safety
/// The actor, its class vtable and the holder must be valid.
///
/// # Confidence
/// high - the branch, the `0x20` comparison and the holder call are literal.
pub unsafe fn da_en_dosun_execute_state_down_wait(actor: usize) {
    let dosun = DaEnDosun::at(actor);
    if dosun.unk_5dc() == 0 {
        w90_set_state(actor, crate::platform::rel(STATE_80B715B0));
    } else {
        let left = dosun.unk_5dc().wrapping_sub(1);
        dosun.set_unk_5dc(left);
        if left == 0x20 {
            dosun.set_unk_5b8(3);
        }
    }
    w91_holder_release(dosun.unk_584_addr() as usize);
}

/// Enters the `0x80B71430` attack state when the ground is reached.
///
/// The `+0xEC` timer is set to `0.875`, the base update runs, and
/// `0x8006EF40(+0x1EC, 0)` (the landing probe) selects the switch: on a
/// non-zero result the actor enters `0x80B71430` and arms the `0xC` countdown.
///
/// # Original
/// - Ghidra: `FUN_80a540b0` at `0x80A540B0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a540b0_FUN_80a540b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor; reads `+0x1EC`.
///
/// # Side effects
/// Writes `+0xEC`/`+0x5DC` and may switch state.
///
/// # Safety
/// The actor, its class vtable and the physics block must be valid.
///
/// # Confidence
/// medium - the probe, the state switch and both stores are literal; the base
/// update `0x8006CD40` prints no argument in this export, so the actor is
/// passed in `r3` as in every sibling.
pub unsafe fn da_en_dosun_execute_state_up_move(actor: usize) {
    let act = DActor::at(actor);
    let dosun = DaEnDosun::at(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CE08))));
    // inferred: same base update as da_en_dosun_execute_state_down_move; the export omits r3 here.
    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
        w90_set_state(actor, crate::platform::rel(STATE_80B71430));
        dosun.set_unk_5dc(0x0C);
    }
}

/// Resets the actor for the wait/fall state and fires the entry sound.
///
/// Clears both halfword angles `+0x100`/`+0x102`, requests sound `0x20F`
/// (variant `0`) or `0x210` (variant `1`), refreshes the embedded object at
/// `+0x148` with `0x8008C380`, seeds `+0xB4` (`4500.0`), `+0xF8` (`-8.0`) and
/// `+0xEC` (`2.0`), picks the per-variant speed `-0.25` (`dossun_big`) or
/// `-0.2` (`dossun`) into `+0x114`, and stores the halfword state id `0x0D` at
/// `+0x500`.
///
/// # Original
/// - Ghidra: `FUN_80a54120` at `0x80A54120` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54120_FUN_80a54120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `dossun` actor whose variant is read from `+0x5D0`.
///
/// # Side effects
/// Writes seven fields and emits one sound.
///
/// # Safety
/// The actor, its `+0x148` object and the sound manager must be valid.
///
/// # Confidence
/// high - all nine stores, the two sound ids and the variant branch are
/// literal; the constant values were read from the ELF.
pub unsafe fn da_en_dosun_die_fall_begin(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let dosun = DaEnDosun::at(actor);
    // unknown: 0x800A16A0 is a per-frame bookkeeping call with no visible
    // field writes of its own.
    call1(D_EN_INITIALIZE_STATE_DIE_FALL, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0) as i16);

    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    let id = if dosun.unk_5d0() == 0 {
        0x20F
    } else {
        0x210
    };
    call4(
        SND_OBJCT_CMN_EMY_START_SOUND,
        platform::read_u32(DAT_80429D5C),
        id,
        point.as_ptr() as u32,
        0,
    );

    call1(D_CC_RELEASE, act.cc().addr);

    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CE0C))));
    let speed = if dosun.unk_5d0() == 1 {
        crate::platform::rel(DATA_80B2CD88)
    } else {
        crate::platform::rel(DATA_80B2CE10)
    };
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(speed)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CD84))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2CE14))));
    dosun.set_unk_500(0x0D);
}

// --- 131b.11 `0x80A53850` rail-record snap plus surface-crossing effect -----

/// Emits the surface-crossing effect when the record height lies between the
/// actor's two heights.
///
/// The `0x50`-entry record table behind `0x8042A100` is asked for the nearest
/// record to `(this+0xAC, this+0xB0)` on the `+0x38F` layer; a matched kind of
/// `1` sets bit 0 of the flag word. The stage object at `0x80429DD0` contributes
/// bit 1 and its `+0x8FEC4` surface height when its `+0x9002C` mode byte is `3`.
/// The record height then replaces or is raised by the surface height, and when
/// the result falls inside the half-open interval spanned by `+0xBC` and `+0xB0`
/// the effect `0x80065DC0` is emitted at `x + dx` with scale `0.7` (or `1.0` and
/// `dx = 16.0` when `+0x5D0` is set), `dx` flipping with the `+0xE8` sign.
///
/// # Original
/// - Ghidra: `FUN_80a53850` at `0x80A53850` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a53850_FUN_80a53850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC`/`+0xB0`/`+0xBC` the position and second height,
///   `+0xE8` x speed, `+0x38F` layer byte, `+0x5D0` variant word.
///
/// # Side effects
/// One record-table scan and at most one effect request.
///
/// # Safety
/// The record table, the stage object and the effect manager must be live.
///
/// # Confidence
/// medium - every store, branch, constant and call argument is literal, and the
/// surface offset is pinned by the raw `addis 9` + `-0x13C` pair to `+0x8FEC4`
/// (the specification's `+0x8FEF0`); only the *roles* of `+0x9002C`
/// (`// inferred: stage mode`) and `+0x8FEC4` (`// inferred: surface height`)
/// are inferred from the `== 3` gate and the max/replace arithmetic.
pub unsafe fn da_en_dosun_s_809_f6530(this: usize) {
    let dosun = DaEnDosun::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::write_u32(point.as_mut_ptr() as usize, crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    platform::write_u32(
        point.as_mut_ptr() as usize + 4,
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
    );

    let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
    let mut height = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut angle = crate::platform::GuestLocal::new( [0u32; 1]);
    let kind = call6(
        D_WATER_MANAGER_QUERY_POSITION,
        platform::read_u32(0x8042_A100),
        point.as_ptr() as u32,
        pair.as_mut_ptr() as u32,
        height.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
    ) as u8;

    let mut flags: u8 = if kind == 1 { 1 } else { 0 };
    let stage = platform::read_u32(0x8042_9DD0) as usize;
    let rec_stage = AgBgStage::at(stage as usize);
    let mut surface = 0f32;
    if rec_stage.unk_9002c() == 3 {
        surface = rec_stage.unk_8fec4();
        flags |= 2;
    }

    let mut record_height = read_f32(height.as_ptr() as usize);
    if flags == 2 {
        record_height = surface;
    } else if flags == 3 && record_height <= surface {
        record_height = surface;
    }

    let lower = crate::game::layouts::DBaseActor::at(this as usize).prev_pos().y();
    let upper = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    if flags != 0
        && ((lower <= record_height && record_height < upper)
            || (upper <= record_height && record_height < lower))
    {
        let mut scale = read_f32(crate::platform::rel(0x80B2_CDD8));
        let mut dx = read_f32(crate::platform::rel(0x80B2_CDDC));
        if dosun.unk_5d0() != 0 {
            scale = read_f32(crate::platform::rel(0x80B2_CD80));
            dx = read_f32(crate::platform::rel(0x80B2_CDE0));
        }
        if crate::game::layouts::DBaseActor::at(this as usize).speed().x() < read_f32(crate::platform::rel(0x80B2_CD68)) {
            dx = -dx;
        }

        let mut emit = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = emit.as_mut_ptr() as usize;
        write_f32(base, crate::game::layouts::DBaseActor::at(this as usize).pos().x() + dx);
        write_f32(base + 4, record_height);
        write_f32(base + 8, read_f32(crate::platform::rel(0x80B2_CDE4)));
        // unknown: `0x80065DC0`'s sound id is descended from the caller's
        // `+4` word and is not printed by the export.
        call3_f64(0x8006_5DC0, scale as f64, this as u32, base as u32);
    }
}


/// First deleting destructor of the skeleton in front of the `jugem` actor.
///
/// Same guard/teardown shape as [`s_f_state_virtual_id_da_en_dokan_pakkun_down_destruct`]: `0x8015F800(state, 0)` and,
/// for a positive `mode`, the storage release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a54c00` at `0x80A54C00` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54c00_FUN_80a54c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_dosun_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the same skeleton, 4 bytes longer.
///
/// The printed body is identical to [`s_f_state_virtual_id_da_en_dosun_destruct`]; the size difference is
/// alignment padding.
///
/// # Original
/// - Ghidra: `FUN_80a54c60` at `0x80A54C60` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54c60_FUN_80a54c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - same literal sequence as [`s_f_state_virtual_id_da_en_dosun_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_dosun_destruct_80a54c60(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Returns the state descriptor `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80a54cc0` at `0x80A54CC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54cc0_FUN_80a54cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a54cc0() -> u32 {
    STATE_80358004
}

/// Returns the first shared base-class state descriptor `0x80357BF4`.
///
/// The same word comes back from [`get_state_80a4c8a0`] and [`get_state_80a4c8b0`]'s sibling
/// skeleton, so it names no individual class.
///
/// # Original
/// - Ghidra: `FUN_80a54cd0` at `0x80A54CD0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54cd0_FUN_80a54cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn get_state_80a54cd0() -> u32 {
    STATE_80357BF4
}

/// Walks the `+0x30` owner chain of the `jugem` skeleton.
///
/// Five unrolled steps invoking the `+0xC` slot of `owner = *(object + 0x30)`,
/// then a recursive call on the fifth owner. Same algorithm as
/// [`s_f_state_virtual_id_da_en_dokan_pakkun_down_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a54dc0` at `0x80A54DC0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54dc0_FUN_80a54dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must be valid until the walk leaves it.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the slot argument is
/// inferred from the live `r3`.
pub unsafe fn s_f_state_virtual_id_da_en_dosun_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
        step += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A5_4DC0u32), || s_f_state_virtual_id_da_en_dosun_super_id(current))
}

/// Compares the `jugem` skeleton object's `:`-suffixed name with a candidate.
///
/// Same trim-then-compare shape as [`s_f_state_id_da_en_dokan_pakkun_down_is_same_name`].
///
/// # Original
/// - Ghidra: `FUN_80a54ea0` at `0x80A54EA0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54ea0_FUN_80a54ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the callee roles are inferred.
pub unsafe fn s_f_state_id_da_en_dosun_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(STRRCHR, own as u32, 0x3A);

    call2(STRCMP, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the `jugem` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a54f60` at `0x80A54F60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54f60_FUN_80a54f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - only the argument reshuffle is certain.
pub unsafe fn s_f_state_id_da_en_dosun_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second forwarder of the `jugem` skeleton, identical to [`s_f_state_id_da_en_dosun_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a54f90` at `0x80A54F90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a54f90_FUN_80a54f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_dosun_execute_state`].
pub unsafe fn s_f_state_id_da_en_dosun_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
