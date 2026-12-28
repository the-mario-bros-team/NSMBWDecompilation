//! `daWmKoopaJr_c`: Bowser Jr. on the world map (`koopaJr` model), 10
//! functions.
//!
//! Start at [`da_wm_koopa_jr_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmKoopaJr`] view of guest memory
//! (`layouts/worldmap/daWmKoopaJr_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmKoopaJrCreateModelMask;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{ActorProf284, DBaseActor, DaWmKoopaJr, DaWmPlayer};
use super::engine::*;

/// Data table at `0x807C_F1A0`, indexed by `da_wm_koopa_jr_create_model`.
const TBL_807CF1A0: usize = 0x807C_F1A0;

/// Data table at `0x807C_F238`, indexed by `set_field_340_8076da10`.
const TBL_807CF238: usize = 0x807C_F238;

/// Data table at `0x8081_6A50`, indexed by `da_wm_koopa_jr_create_model`.
const TBL_80816A50: usize = 0x8081_6A50;

/// `"koopaJr_all_root"`
const STR_KOOPAJR_ALL_ROOT: usize = 0x8081_6AB0;
/// `"koopaJr"`
const STR_KOOPAJR: usize = 0x8081_6A80;
/// `"g3d/koopaJr.brres"`
const STR_G3D_KOOPAJR_BRRES: usize = 0x8081_6A68;
/// `"mask"`
const STR_MASK: usize = 0x8081_6A88;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_6A90;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_6AA0;


/// Constructs a second actor subclass on the shared base constructor.
///
/// Same initialisation sequence as the `+0x1E8` block of [`da_wm_kinoko_base_ctor`], but
/// the `0x38`-stride array gets six elements instead of two and the class
/// vtable is `0x80816B08`.
///
/// # Original
/// - Ghidra: `FUN_8076d3b0` at `0x8076D3B0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d3b0_FUN_8076d3b0.c`
/// - Raw words: `bl 0x800F5FD0`; `addi r4,r4,27400` (`0x80816B08`) stored at
///   `0x60`; `bl 0x80069020` on `+0x188`; `stw r0,0x1a4`; `bl 0x80169CD0` on
///   `+0x1A8`; `bl 0x802DC9A0(+0x1E8, 0x806F0060, 0x8064B270, 0x38, 6)`.
///
/// # Arguments
/// * `this` - storage for the new object; resource block `+0x188`, handle
///   `+0x1A4`, animation object `+0x1A8`, six-element array `+0x1E8`.
///
/// # Returns
/// `this`, from the trailing `mr r3,r31`.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0` and `0x802DC9A0`, and writes
/// the vtable, the `+0x1A4` handle and the array descriptor.
///
/// # Safety
/// `this` must be writable storage for the object.
///
/// # Confidence
/// high - every displacement, the `0x38` stride and the count `6` are read from
/// the raw words, and the layout matches the already-translated [`da_wm_kinoko_base_ctor`].
pub unsafe fn da_wm_koopa_jr_ctor(this: usize) -> usize {
    let koopa_jr = DaWmKoopaJr::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmKoopaJr::OFFSET_VPTR, crate::platform::rel(0x8081_6B08));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x188);
    koopa_jr.set_unk_1a4(0);
    abi_call1!(MDL_CT, this + 0x1A8);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    this
}


/// Runs the sixteen-state "Koopa Jr. airship boarding" scripted sequence.
///
/// The state word at `+0x340` selects one of sixteen steps. Every step writes
/// the next state itself; the sequence first frames the camera on the player,
/// then walks the `koopaJr_all_root` helper along the bow (`+0x344`), plays the
/// `-180`/`180` rotations through `0x800F64C0`, and finally releases the helper
/// and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8076da30` at `0x8076DA30` (2,656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076da30_FUN_8076da30.c`
///
/// # Arguments
/// * `this` - sequence actor; `+0x340` state, `+0x350` timer, `+0x354`
///   sub-state, `+0x35C` helper handle, `+0x344..+0x34C` frame target,
///   `+0x220`/`+0x258`/`+0x2C8`/`+0x300` trigger volumes, `+0x280` the
///   angle scale, `+0x60` the class vtable.
///
/// # Returns
/// `1` from the terminal state `0xF`, `0` from every other state.
///
/// # Side effects
/// Writes the state/timer/position fields, spawns and releases the helper
/// handle, plays sound ids `0x3F..0x45` through `0x80105240`, and drives the
/// camera through `0x800F6CD0`.
///
/// # Safety
/// `this` must be a live sequence object whose `+0x60` vtable is valid.
///
/// # Confidence
/// medium - every state, constant and call shape is literal in the export and
/// the raw words; `0x80169020`/`0x801690E0` volume tests and the
/// `0x8006C500(0x284,0)` lookup are `main.dol` interfaces named by shape, and
/// `0x8042DCDC` is the external speed scale.
pub unsafe fn run_boarding_sequence_8076da30(this: usize) -> u32 {
    let koopa_jr = DaWmKoopaJr::at(this);
    let body = DBaseActor::at(this);
    // observed: the entry loads; the r3 receiver survives the f31 spill.
    // Every arm loads the manager pointers right before the call that uses them.
    let player = || platform::read_u32(0x8042_A1A0) as usize;
    let world = || platform::read_u32(0x8042_A27C) as usize;
    let manager = || platform::read_u32(0x8042_A26C) as usize;
    let state = koopa_jr.unk_340();

    // observed: `vcall(+0x60, 0x68)(this)` closes most states.
    let exit = || ptr_at(ptr_at(this + DaWmKoopaJr::OFFSET_VPTR) + 0x68);

    match state {
        0 => {
            let mut target = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                0x8010_0200,
                target.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                DaWmPlayer::at(player()).unk_22c()
            );
            koopa_jr.set_unk_344(target[0]);
            koopa_jr.set_unk_348(target[1]);
            koopa_jr.set_unk_34c(target[2]);

            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 3);
            // observed: 10.0, 0.2 * 2.5, 1.0 * 2.5, the vector, 0, 0x3C.
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(crate::platform::rel(0x807C_F1C0)),
                platform::read_f32(crate::platform::rel(0x807C_F1C8)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                platform::read_f32(crate::platform::rel(0x807C_F1CC)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                this as u32,
                target.as_ptr() as u32,
                0,
                0x3C,
                0x8037_7DE0,
            );

            koopa_jr.set_unk_340(1);
            koopa_jr.set_unk_350(0x1E);
        }
        1 => {
            let timer = koopa_jr.unk_350() - 1;
            koopa_jr.set_unk_350(timer);
            if timer == 0 {
                call_f32x2(crate::platform::rel(0x8075_F9E0), 1.0, 0.0);
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x3F, body.pos().addr, 1);
            }
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x40, body.pos().addr, 1);
                abi_call5!(D_WM_EFFECT_MANAGER_PLAY_EFFECT, manager(), 0xC, body.pos().addr, 0, 0);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 0.5, 0.0, this as u32, 4);
                koopa_jr.set_unk_340(2);
            }
        }
        2 => {
            if abi_call1!(FANM_IS_STOP, this + 0x2C8) != 0 {
                koopa_jr.set_unk_350(0x2D);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.5, 0.0, this as u32, 1);
                body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F1D0)));
                let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
                koopa_jr.set_unk_35c((abi_call6!(
                        0x8010_3410,
                        manager(),
                        2,
                        this + 0x1A8,
                        crate::platform::rel(STR_KOOPAJR_ALL_ROOT),
                        0,
                        0
                    )) as i32);
                koopa_jr.set_unk_340(3);
            }
        }
        3 => {
            let timer = koopa_jr.unk_350();
            if timer < 0xB {
                if timer < 1 {
                    crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 0);
                    koopa_jr.set_unk_340(4);
                    abi_call1!(exit(), this);
                } else {
                    if koopa_jr.unk_35c() >= 0 {
                        abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, manager(), (koopa_jr.unk_35c() as u32));
                        koopa_jr.set_unk_35c(-1);
                    }
                    // observed: the `0x43300000` ladder converts the literal 10,
                    // so this step is `(-180.0 / 10.0) * scale`.
                    let step = platform::read_f32(crate::platform::rel(0x807C_F258))
                        / 10.0f32
                        * platform::read_f32(0x8042_DCDC);
                    // observed: loaded again after the call (0x8076DD50).
                    koopa_jr.set_unk_350(koopa_jr.unk_350() - 1);
                    abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
                    body.set_forward_speed(0.0);
                }
            } else {
                if koopa_jr.unk_354() == 1
                    && (call_f32_u32(
                        FANM_CHECK_FRAME,
                        platform::read_f32(crate::platform::rel(0x807C_F250)),
                        (this + 0x220) as u32,
                    ) != 0
                        || call_f32_u32(
                            FANM_CHECK_FRAME,
                            platform::read_f32(crate::platform::rel(0x807C_F254)),
                            (this + 0x220) as u32,
                        ) != 0)
                {
                    abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x41, body.pos().addr, 1);
                }
                // observed: loaded again after the calls (0x8076DCB0).
                koopa_jr.set_unk_350(koopa_jr.unk_350() - 1);
                abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
                abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
                let probe = crate::platform::GuestLocal::new( [
                    koopa_jr.unk_344() + platform::read_f32(crate::platform::rel(0x807C_F1DC)),
                    koopa_jr.unk_348(),
                    koopa_jr.unk_34c(),
                ]);
                abi_call4!(
                    D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE,
                    this,
                    this + 0x344,
                    probe.as_ptr() as u32,
                    5
                );
            }
        }
        4 => {
            if koopa_jr.unk_35c() < 0 {
                koopa_jr.set_unk_35c((abi_call6!(
                        0x8010_3410,
                        manager(),
                        2,
                        this + 0x1A8,
                        crate::platform::rel(STR_KOOPAJR_ALL_ROOT),
                        0,
                        0
                    )) as i32);
            }
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            let probe = crate::platform::GuestLocal::new( [
                koopa_jr.unk_344() + platform::read_f32(crate::platform::rel(0x807C_F1DC)),
                koopa_jr.unk_348(),
                koopa_jr.unk_34c(),
            ]);
            abi_call4!(D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE, this, this + 0x344, probe.as_ptr() as u32, 5);
            // observed: 0x801C1650 returns the squared distance in f1, and
            // 0x802BE470 (a square root) takes it straight from f1.
            let squared = call_u32x2_f32(0x801C_1650, body.pos().addr, (this + 0x344) as u32);
            // observed: `dVar7` is 200.0 here, so this is `200.0 < distance`.
            if f32_of_f32(0x802B_E470, squared) > platform::read_f32(crate::platform::rel(0x807C_F1DC)) {
                if koopa_jr.unk_35c() >= 0 {
                    abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, manager(), (koopa_jr.unk_35c() as u32));
                    koopa_jr.set_unk_35c(-1);
                }
                abi_call1!(exit(), this);
            }
        }
        5 => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 0);
            body.set_forward_speed(0.0);
            koopa_jr.set_unk_350(10);
            koopa_jr.set_unk_340(6);
        }
        6 => {
            let timer = koopa_jr.unk_350();
            if (timer as u32).wrapping_sub(1) < 10 {
                let step = platform::read_f32(crate::platform::rel(0x807C_F258))
                    / 10.0f32
                    * platform::read_f32(0x8042_DCDC);
                abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            } else if timer == 0 {
                let tilt = crate::platform::GuestLocal::new( [-1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, tilt.as_ptr() as u32);
                abi_call1!(exit(), this);
                // observed: loaded again after the virtual call (0x8076DF60).
                koopa_jr.set_unk_350(koopa_jr.unk_350() + 1);
            }
            koopa_jr.set_unk_350(koopa_jr.unk_350() - 1);
        }
        7 => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 5);
            abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x42, body.pos().addr, 1);
            abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x43, body.pos().addr, 1);
            koopa_jr.set_unk_344(body.pos().x());
            koopa_jr.set_unk_348(body.pos().y());
            koopa_jr.set_unk_34c(body.pos().z());
            let tilt = crate::platform::GuestLocal::new( [-1.0f32, 0.0, 0.0]);
            abi_call2!(0x800F_6410, this, tilt.as_ptr() as u32);
            koopa_jr.set_unk_340(8);
        }
        8 => {
            if call_f32_u32(
                FANM_CHECK_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_F260)),
                (this + 0x300) as u32,
            ) != 0
                || call_f32_u32(
                    FANM_CHECK_FRAME,
                    platform::read_f32(crate::platform::rel(0x807C_F264)),
                    (this + 0x300) as u32,
                ) != 0
            {
                abi_call5!(D_WM_EFFECT_MANAGER_PLAY_EFFECT, manager(), 0xC, body.pos().addr, 0, 0);
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x40, body.pos().addr, 1);
            }
            if abi_call1!(FANM_IS_STOP, this + 0x300) != 0 {
                koopa_jr.set_unk_340(9);
                koopa_jr.set_unk_350(4);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 2.0, 0.0, this as u32, 1);
            }
        }
        9 => {
            let timer = koopa_jr.unk_350();
            if timer < 1 {
                if koopa_jr.unk_35c() < 0 {
                    koopa_jr.set_unk_35c((abi_call6!(
                            0x8010_3410,
                            manager(),
                            2,
                            this + 0x1A8,
                            crate::platform::rel(STR_KOOPAJR_ALL_ROOT),
                            0,
                            0
                        )) as i32);
                }
                body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F1D0)));
                let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
                abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
                abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
                let t = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
                let t_obj = ActorProf284::at(t);
                let probe = crate::platform::GuestLocal::new( [
                    t_obj.unk_ac(),
                    koopa_jr.unk_348(),
                    koopa_jr.unk_34c(),
                ]);
                abi_call4!(
                    D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE,
                    this,
                    this + 0x344,
                    probe.as_ptr() as u32,
                    5
                );
                let player = player();
                let done = ptr_at(ptr_at(player + 0x60) + 0x64);
                if abi_call1!(done, player) != 0 {
                    abi_call1!(exit(), this);
                }
            } else {
                // observed: the ladder converts the literal 4, so this step is
                // `(180.0 / 4.0) * scale`.
                let step = platform::read_f32(crate::platform::rel(0x807C_F26C))
                    / 4.0f32
                    * platform::read_f32(0x8042_DCDC);
                koopa_jr.set_unk_350(timer - 1);
                abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            }
        }
        0xA => {
            body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F268)) + platform::read_f32(crate::platform::rel(0x807C_F1D0)));
            let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
            abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
            koopa_jr.set_unk_340(0xB);
            koopa_jr.set_unk_344(body.pos().x());
            koopa_jr.set_unk_348(body.pos().y());
            koopa_jr.set_unk_34c(body.pos().z());
        }
        0xB => {
            if koopa_jr.unk_354() == 1
                && (call_f32_u32(
                    FANM_CHECK_FRAME,
                    platform::read_f32(crate::platform::rel(0x807C_F250)),
                    (this + 0x220) as u32,
                ) != 0
                    || call_f32_u32(
                        FANM_CHECK_FRAME,
                        platform::read_f32(crate::platform::rel(0x807C_F254)),
                        (this + 0x220) as u32,
                    ) != 0)
            {
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x41, body.pos().addr, 1);
            }
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            let t = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
            let t_obj2 = ActorProf284::at(t);
            let probe = crate::platform::GuestLocal::new( [
                t_obj2.unk_ac(),
                koopa_jr.unk_348(),
                koopa_jr.unk_34c(),
            ]);
            abi_call4!(D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE, this, this + 0x344, probe.as_ptr() as u32, 5);
            if t_obj2.unk_ac() < body.pos().x() {
                body.pos().set_x(t_obj2.unk_ac());
                body.set_forward_speed(0.0);
                koopa_jr.set_unk_340(0xC);
                if koopa_jr.unk_35c() >= 0 {
                    abi_call2!(D_WM_EFFECT_MANAGER_END_EFFECT, manager(), (koopa_jr.unk_35c() as u32));
                    koopa_jr.set_unk_35c(-1);
                }
            }
        }
        0xC => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 2);
            koopa_jr.set_unk_340(0xD);
        }
        0xD => {
            let step = platform::read_f32(crate::platform::rel(0x807C_F270))
                / koopa_jr.unk_280()
                * platform::read_f32(0x8042_DCDC);
            abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            if abi_call1!(FANM_IS_STOP, this + 0x258) != 0 {
                let t = abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
                let t_obj3 = ActorProf284::at(t);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 3);
                let target = crate::platform::GuestLocal::new( [
                    t_obj3.unk_ac(),
                    t_obj3.unk_b0(),
                    t_obj3.unk_b4(),
                ]);
                // observed: 0.0, 0.0, -1.0 (0x8076E3E8..0x8076E3F0).
                let tilt = crate::platform::GuestLocal::new( [0.0f32, 0.0, -1.0]);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(crate::platform::rel(0x807C_F1FC)),
                    platform::read_f32(crate::platform::rel(0x807C_F204)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                    platform::read_f32(crate::platform::rel(0x807C_F208)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                    this as u32,
                    target.as_ptr() as u32,
                    0,
                    0x3C,
                    tilt.as_ptr() as u32,
                );
                koopa_jr.set_unk_340(0xE);
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x44, body.pos().addr, 1);
                abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world(), 0x45, body.pos().addr, 1);
            }
        }
        0xE => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                abi_call1!(crate::platform::rel(0x8077_0AA0), 0);
                koopa_jr.set_unk_340(0xF);
            }
        }
        0xF => {
            abi_call1!(exit(), this);
            return 1;
        }
        _ => {}
    }
    0
}

/// Resets the `+0x33C` word and seeds the three scale floats with `0.01`.
///
/// # Original
/// - Ghidra: `FUN_8076d8b0` at `0x8076D8B0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8b0_FUN_8076d8b0.c`
///
/// # Arguments
/// * `this` - actor record; cleared word `+0x33C`, scale `+0xDC..+0xE4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words.
///
/// # Safety
/// `this` must be writable through `+0xE4`.
///
/// # Confidence
/// high - `lis r4,0x807D; lfs f0,-0xDCC(r4)` resolves to `0x807CF234 = 0.01`.
pub unsafe fn reset_scale_state_8076d8b0(this: usize) {
    let koopa_jr = DaWmKoopaJr::at(this);
    let body = DBaseActor::at(this);
    let scale = platform::read_f32(crate::platform::rel(0x807C_F234)); // 0.01
    koopa_jr.set_unk_33c(0);
    body.scale().set_x(scale);
    body.scale().set_y(scale);
    body.scale().set_z(scale);
}

/// Stores one entry of the `0x807CF238` mode table at `+0x340`.
///
/// # Original
/// - Ghidra: `FUN_8076da10` at `0x8076DA10` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076da10_FUN_8076da10.c`
///
/// # Arguments
/// * `this` - actor record; written word `+0x340`.
/// * `index` - table index; the `slwi r0,r4,2` scales it by four.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x340`.
///
/// # Safety
/// `this` must be writable at `+0x340`.
///
/// # Confidence
/// high - the base `0x807CF238` and the `lwzx` are literal; the first four
/// entries read `0, 5, 7, 0xB`.
pub unsafe fn set_field_340_8076da10(this: usize, index: u32) {
    let koopa_jr = DaWmKoopaJr::at(this);
    let value = platform::read_u32(crate::platform::rel(TBL_807CF238) + index as usize * 4);
    koopa_jr.set_unk_340((value) as i32);
}

/// Invalidates the `+0x35C` handle and falls through to [`reset_scale_state_8076d8b0`].
///
/// # Original
/// - Ghidra: `FUN_8076d8a0` at `0x8076D8A0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8a0_FUN_8076d8a0.c`
///
/// # Arguments
/// * `this` - actor record; written word `+0x35C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x35C = -1` and then runs the [`reset_scale_state_8076d8b0`] stores.
///
/// # Safety
/// `this` must be writable through `+0xE4`.
///
/// # Confidence
/// high - `li r0,-1; stw r0,0x35C(r3)` then `b 0x8076D8B0`, which is the body
/// just above.
pub unsafe fn clear_unk_35c_and_reset_scale_state_8076d8a0(this: usize) {
    let koopa_jr = DaWmKoopaJr::at(this);
    koopa_jr.set_unk_35c(-1);
    // observed: tail branch (b 0x8076D8B0), same receiver in r3.
    reset_scale_state_8076d8b0(this);
}

/// Runs `0x8076DA10` and latches `+0x33C`.
///
/// # Original
/// - Ghidra: `FUN_8076d8e0` at `0x8076D8E0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8e0_FUN_8076d8e0.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8076DA10(this)` and writes `1` at `+0x33C`.
///
/// # Safety
/// `this` must be valid for the callee.
///
/// # Confidence
/// high - the call, the literal `1` and the `stw` are literal.
pub unsafe fn call_8076da10_and_set_unk_33c_8076d8e0(this: usize, index: u32) {
    let koopa_jr = DaWmKoopaJr::at(this);
    // observed: `r4` (the index) passes straight through to 0x8076DA10.
    abi_call2!(crate::platform::rel(0x8076_DA10), this, index);
    koopa_jr.set_unk_33c(1);
}

/// Loads the `koopaJr` model and binds its six animation clips.
///
/// # Original
/// - Ghidra: `FUN_8076d680` at `0x8076D680` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d680_FUN_8076d680.c`
///
/// # Arguments
/// * `this` - the actor being constructed; resource block `+0x188`, BRRES handle
///   `+0x1A4`, animation object `+0x1A8`, six clip slots at `+0x1E8` (stride
///   `0x38`) with their start bytes at `+0x21C`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact; `r3` survives.
///
/// # Side effects
/// Builds the resource block, loads `g3d/koopaJr.brres` (`koopaJr`), resolves
/// the model, creates the animation object, binds the six clip names
/// `wait`/`run`/`jump_st`/`jumpA`/`jump_ed`/`shock_wmap`, clears bit 8 of the
/// `mask` node's `+0x14`, releases `+0x1A8` and `+0x188` and installs the
/// `character_SV` / `g3d/model.brres` pair.
///
/// # Safety
/// `this` must be the freshly allocated block and the resource system and
/// relocated string table at `0x808169D8` must be readable.
///
/// # Confidence
/// high - the same call sequence as [`da_wm_surrender_create_model`], with the six clip names
/// read out of the relocated pointer table and `0x807CF1A0` a six-word table.
pub unsafe fn da_wm_koopa_jr_create_model(this: usize) {
    let koopa_jr = DaWmKoopaJr::at(this);
    // unknown: 0x800690C0 builds the BRRES accessor; G_GAME_HEAP is the arena
    // handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        this + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    koopa_jr.set_unk_1a4(abi_call3!(
            D_RES_GET_RES,
            platform::read_u32(G_RES_MNG) + 4,
            crate::platform::rel(STR_KOOPAJR),
            crate::platform::rel(STR_G3D_KOOPAJR_BRRES),
        ));
    // unknown: 0x80239E30 resolves one named model inside the BRRES.
    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A4, crate::platform::rel(STR_KOOPAJR)));
    // unknown: 0x80169D90 constructs one model-part adapter (0x20 = part size,
    // 1 = initially visible).
    abi_call6!(
        MDL_CREATE,
        this + 0x1A8,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0x20,
        1,
        0
    );

    for slot in 0..6usize {
        // observed: 0x80816A50 is the relocated clip-name pointer table.
        let clip = abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x1A4,
            platform::read_u32(crate::platform::rel(TBL_80816A50) + slot * 4)
        );
        let mut binding = crate::platform::GuestLocal::new( [*model]);
        let mut source = crate::platform::GuestLocal::new( [clip]);
        let record = this + 0x1E8 + slot * 0x38;
        // unknown: 0x801650D0 binds one clip to one animation slot.
        abi_call5!(
            ANM_CHR_CREATE,
            record,
            binding.as_mut_ptr() as u32,
            source.as_mut_ptr() as u32,
            this + 0x188,
            0
        );
        // observed: 0x807CF1A0 holds six words (0, 0, 1, 1, 1, 1); `lwz` with
        // stride 4, then `stb` of the low byte.
        WmByteCell::at(this + DaWmKoopaJr::OFFSET_UNK_21C + slot * 0x38).set_value(
            platform::read_u32(crate::platform::rel(TBL_807CF1A0) + slot * 4) as u8,
        );
        // observed: 0x807CF230 is 0.0f.
        call_f32_u32(BANM_SET_RATE, platform::read_f32(crate::platform::rel(0x807C_F230)), record as u32);
        call_f32_u32(FANM_SET_FRAME, platform::read_f32(crate::platform::rel(0x807C_F230)), record as u32);
    }

    // observed: the "mask" node's +0x14 word has bit 8 cleared.
    let mask = abi_call2!(RES_MDL_GET_RES_NODE, (model.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(STR_MASK));
    if mask != 0 {
        let flags = RecDaWmKoopaJrCreateModelMask::at(mask as usize).unk_14();
        RecDaWmKoopaJrCreateModelMask::at(mask as usize).set_unk_14(flags & 0xFFFF_FEFF);
    }

    // unknown: 0x800F2A40 releases the animation object.
    abi_call1!(0x800F_2A40, this + 0x1A8);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, this + 0x188);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Closes the animation object, then tells `0x800F6920` the actor is finished.
///
/// # Original
/// - Ghidra: `FUN_8076d620` at `0x8076D620` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d620_FUN_8076d620.c`
/// - Raw words: `lwz r12,0x1a8(r3)`, `lwz r12,0x14(r12)`, `addi r3,r3,0x1a8`,
///   `bcctr`; then `mr r3,r31`, `li r4,1`, `bl 0x800F6920`, `li r3,1`.
/// - Neighbour: the already-translated [`da_wm_koopa_jr_create_model`], the `koopaJr` loader.
///
/// # Arguments
/// * `this` - the ship actor; animation object at `+0x1A8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs virtual slot `+0x14` of the `+0x1A8` object with `this + 0x1A8`, then
/// `0x800F6920(this, 1)`.
///
/// # Safety
/// `this` must be live and `+0x1A8` must hold a valid vtable pointer.
///
/// # Confidence
/// high - the vtable fetch, slot `0x14` and the reversed call order (virtual
/// first, `0x800F6920` second) are explicit; it is the mirror of [`draw_koopa_ship_8076ec00`].
pub unsafe fn draw_koopa_jr_8076d620(this: usize) -> u32 {
    vmethod0(this + 0x1A8, 0x14);
    abi_call2!(0x800F_6920, this, 1);
    1
}

/// Applies the model's halfword source angles and copies the transform to the
/// `+0x1A8` animation object.
///
/// Builds three two-halfword vectors from `+0x100`, `+0x102`, `+0x104`, applies
/// them through `0x8016EF50`, then copies the matrix at `+0x7C` and the colour
/// at `+0xDC` to the animation object.
///
/// # Original
/// - Ghidra: `FUN_8076d7f0` at `0x8076D7F0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076d7f0_FUN_8076d7f0.c`
/// - Raw words: `lfs r1,0xac` / `lfs r2,0xb0` / `lfs r3,0xb4` are the three
///   float arguments lost by Ghidra before `addi r3,r3,124` and
///   `bl 0x801c0bd0`; the three `lha` + `sth` + `lhz` + `sth` pairs place
///   `+0x100`/`+0x102`/`+0x104` into the `r1+8`/`r1+0xC`/`r1+0x10` slots;
///   `addi r3,r31,424` is `+0x1A8`.
///
/// # Arguments
/// * `this` - actor with the position `+0xAC..+0xB4`, the matrix `+0x7C`,
///   the source angles `+0x100..+0x104`, the colour `+0xDC` and the
///   animation object `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150` and
/// `0x8016A1A0`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// high - identical shape to the translated `da_wm_anchor_calc_model`, with every offset
/// read out of the raw words; only the engine role of `0x8016EF50` is
/// unnamed.
pub unsafe fn da_wm_koopa_jr_calc_model(this: usize) {
    let body = DBaseActor::at(this);
    let source_x = body.angle().x() as u16;
    let source_y = body.angle().y() as u16;
    let source_z = body.angle().z() as u16;

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra printed only the matrix pointer.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );

    // observed: each local is a two-halfword slot; the C sets only element 0.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, this + 0x1A8, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, this + 0x1A8, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, this + 0x1A8, 0);
}

/// Re-points one of the six animation bindings when the selected index changes.
///
/// # Original
/// - Ghidra: `FUN_8076e490` at `0x8076E490` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076e490_FUN_8076e490.c`
///
/// # Arguments
/// * `this` - actor; current binding index at `+0x354`, resource at `+0x1A4`,
///   animation holder at `+0x1A8`, six bindings at `+0x1E8` stride `0x38`.
/// * `index` - binding index `0..5` (also indexes the `0x80816A50` and
///   `0x807CF1A0` tables).
/// * `f1` - first float forwarded to `0x80169F80`.
/// * `f2` - second float forwarded to `0x801680E0`.
/// * `f3` - third float forwarded to `0x80168FE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the binding and stores `index` at `+0x354` when it differs from the
/// current value.
///
/// # Safety
/// `this` must be live and `index` in `0..6`.
///
/// # Confidence
/// high - the guard, the three table reads, the `0x38` stride and the mixed
/// float/integer register use are literal.
pub unsafe fn repoint_animation_binding_8076e490(this: usize, index: usize, f1: f32, f2: f32, f3: f32) {
    let koopa_jr = DaWmKoopaJr::at(this);
    if (koopa_jr.unk_354() as u32) != index as u32 {
        let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
        binding[0] = abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x1A4,
            platform::read_u32(crate::platform::rel(TBL_80816A50) + index * 4)
        );
        let slot = this + index * 0x38 + 0x1E8;
        abi_call4!(
            ANM_CHR_SET_ANM,
            slot,
            this + 0x1A8,
            binding.as_mut_ptr() as u32,
            platform::read_u32(crate::platform::rel(TBL_807CF1A0) + index * 4)
        );
        call_f32_u32x2(MDL_SET_ANM, f1, (this + 0x1A8) as u32, slot as u32);
        call_f32_u32(BANM_SET_RATE, f2, slot as u32);
        call_f32_u32(FANM_SET_FRAME, f3, slot as u32);
        koopa_jr.set_unk_354((index as u32) as i32);
    }
}
