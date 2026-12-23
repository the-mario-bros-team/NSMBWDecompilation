//! `daEnBossKoopaJrB_c`: 25 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c30560Guard, Rec80c30940Slot, Rec80c32150Current};
use crate::game::layouts::{DActor, DBaseActor, DEn, DEnBoss, DEnBossKoopaJrBase, DaEnBossKoopaJrB};
use crate::game::bosses::*;


/// Initializes the W6 flying-boss actor's vtable, sub-object and model fields.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c30150`, address `0x80C30150`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30150_FUN_80c30150.c`.
///
/// # Arguments
/// `this` - actor object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Base constructor `0x8009AD30`; vtable `0x80C641AC`; sub-object at `+0xC3C`
/// initialized through `0x802D7AA0` and overwritten with `0x80C5A938`; model
/// names `g3d/W6_Fly_Boss.brres` and `W6_Fly_Boss` at `+0x6A8..+0x6B4`.
///
/// # Safety
/// `this` must be a valid actor with the fields through `+0xC3C`.
///
/// # Confidence
/// high - constructor shape and strings are exact.
pub unsafe fn da_en_boss_koopa_jr_b_da_en_boss_koopa_jr_b_c(this: usize) -> usize {
    platform::call1(0x8009_AD30, this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x80C6_41AC));
    platform::call1(0x802D_7AA0, (this + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32);
    DaEnBossKoopaJrB::at(this).set_effect(crate::platform::rel(0x80C5_A938));
    DEnBossKoopaJrBase::at(this).set_unk_6a8(crate::platform::rel(0x80C6_4124));
    DEnBossKoopaJrBase::at(this).set_unk_6ac(crate::platform::rel(0x80C6_413C));
    DEnBossKoopaJrBase::at(this).set_tex_srt_name(crate::platform::rel(0x80C6_413C));
    DEnBossKoopaJrBase::at(this).set_clr_anim_name(0);
    this
}

/// Six-state action runner: jump start, jump loop, jump attack, landing,
/// damage reaction and end (second constant bank).
///
/// The control flow matches [`da_en_boss_koopa_jr_a_execute_state_demo_st`] state for state; the motion
/// constants, clip pointers and two mesh-visibility calls differ.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c30d10`, address `0x80C30D10`, size 1,404 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30d10_FUN_80c30d10.c`.
///
/// # Arguments
/// * `actor` - actor instance with the fields documented in the module's
///   action-runner data model.
///
/// # Side effects
/// Updates the model vtable slot `+0x1C`, integrates `+0xE8/+0xEC`, plays
/// clips, toggles meshes `5` and `8` through `0x8000D660`, and increments the
/// state counter.
///
/// # Safety
/// `actor` must be a live actor with initialized model/animation objects.
///
/// # Confidence
/// medium - all offsets, branches and constants are exact; the constant values
/// live in REL data and are read at their original addresses.
pub unsafe fn da_en_boss_koopa_jr_b_execute_state_demo_st(actor: usize) {
    let a = actor as u32;
    let model = actor + DEnBossKoopaJrBase::OFFSET_MODEL_604;
    let anim = actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM;
    let root = actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600;

    vcall1(model, 0x1C, model as u32);

    match DActor::at(actor).action_state() as i32 {
        1 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_80B8)));
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4150)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
                    anim as u32,
                );
                DActor::at(actor as usize).set_facing(0);
                DActor::at(actor).set_action_state(2);
            }
        }
        2 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_80B8)));
            }
            let index = DActor::at(actor as usize).facing() as usize;
            // unknown: signed-halfword table at 0x8042C1A4, selected by +0x348.
            let angle = read_i16(0x8042_C1A4 + index * 2) as i32;
            if platform::call3(0x8015_F4F0, a + 0x102, angle as u32, 0xA00) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4158)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(3);
            }
        }
        3 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_80B8)));
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4160)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
                    anim as u32,
                );

                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_8078)));
                let holder = vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x3F0, a);
                let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
                platform::call2(0x800A_4270, target.as_mut_ptr() as u32, holder);
                // observed: the export adds DAT_80c58088 to the target x.
                let target_x = target[0] + platform::read_f32(crate::platform::rel(0x80C5_8088));
                let target_y = target[1];

                let floor = platform::read_f32(crate::platform::rel(0x80C5_80B8));
                let step = platform::read_f32(crate::platform::rel(0x80C5_8098));
                DaEnBossKoopaJrB::at(actor).set_flight_time(floor);
                let mut velocity = DBaseActor::at(actor as usize).speed().y();
                let mut y = DBaseActor::at(actor as usize).pos().y();
                while target_y <= y || floor <= velocity {
                    velocity += DBaseActor::at(actor as usize).gravity();
                    y += velocity;
                    let elapsed = DaEnBossKoopaJrB::at(actor).flight_time() + step;
                    DaEnBossKoopaJrB::at(actor).set_flight_time(elapsed);
                }
                DBaseActor::at(actor as usize).speed().set_x((target_x - DBaseActor::at(actor as usize).pos().x())
                        / DaEnBossKoopaJrB::at(actor).flight_time());

                platform::call1(0x8009_C810, a);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x59E, 0);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x4E5, 0);
                DActor::at(actor).set_action_state(4);
            }
        }
        4 => {
            platform::call1(0x8009_C860, a);
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);

            let holder = vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x3F0, a);
            let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(0x800A_4270, target.as_mut_ptr() as u32, holder);
            if DBaseActor::at(actor as usize).pos().y() < target[1]
                && DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_80B8))
            {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4168)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
                    anim as u32,
                );

                let floor = platform::read_f32(crate::platform::rel(0x80C5_80B8));
                DBaseActor::at(actor as usize).speed().set_x(floor);
                DBaseActor::at(actor as usize).speed().set_y(floor);
                DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(target[0].to_bits()));
                DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(target[1].to_bits()));
                DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(target[2].to_bits()));
                platform::call3(0x8016_A0F0, model as u32, 1, 1);
                DEnBossKoopaJrBase::at(actor).set_unk_7ac(1);

                let holder = vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x3F0, a);
                vcall2((holder as usize) + 0x60, 0xD4, holder, 0x8035_7E1C);
                DActor::at(actor).set_action_state(5);
            }
        }
        5 => {
            let holder = vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x3F0, a);
            if platform::call1(0x8016_9020, holder + 0x584) != 0 {
                platform::call3(0x8016_A0F0, model as u32, 1, 0);
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4170)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_80B8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_8FE0,
                    platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
                    anim as u32,
                );
                DActor::at(actor as usize).set_facing(1);
                DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A6)) as i16);
                platform::call3(0x8000_D660, model as u32, 5, 0);
                platform::call3(0x8000_D660, model as u32, 8, 0);
                DActor::at(actor).set_action_state(6);
            }
        }
        6 => {
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                platform::call3(0x8000_D660, model as u32, 5, 1);
                platform::call3(0x8000_D660, model as u32, 8, 1);
                DActor::at(actor).set_action_state(7);
                vcall2(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0xD4, a, crate::platform::rel(0x80C6_F4AC));
            }
        }
        _ => {}
    }
}

/// Entry point of the Mr. electric-shock attack.
///
/// Resets the shared attack helper `0x8009CC20`, writes the three `+0xDC..+0xE4`
/// motion words from class slot `+0x418`, runs class slot `+0x424`, stores the
/// constant `0x80C580B8` into `+0x770..+0x778`, chooses clip `0x5AE` or `0x5AD`
/// from the counter at `+0x5F8`, and spawns `Wm_mr_electricshock`
/// (`0x80C64198`) through the effect object at `+0xC3C` (slot `+0xA0`).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c31520`, address `0x80C31520`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c31520_FUN_80c31520.c`.
///
/// # Arguments
/// * `actor` - Mr. boss actor.
///
/// # Side effects
/// Motion writes, two virtual class calls, one clip change and one effect
/// spawn.
///
/// # Safety
/// The class vtable at `+0x60`, the effect object at `+0xC3C` and the counter
/// object at `+0x5F8` must be valid.
///
/// # Confidence
/// high - the effect name, slot numbers, clip ids and stores are literal.
pub unsafe fn da_en_boss_koopa_jr_b_initialize_state_needle_hit_rot(actor: usize) {
    platform::call1(0x8009_CC20, actor as u32);

    let value = vcall_f64_arg1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x418, actor as u32) as f32;
    DBaseActor::at(actor as usize).scale().set_x(value);
    DBaseActor::at(actor as usize).scale().set_y(value);
    DBaseActor::at(actor as usize).scale().set_z(value);
    vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x424, actor as u32);

    DaEnBossKoopaJrB::at(actor).set_unk_770(platform::read_u32(crate::platform::rel(0x80C5_80B8)));
    DaEnBossKoopaJrB::at(actor).set_unk_774(platform::read_u32(crate::platform::rel(0x80C5_80B8)));
    DaEnBossKoopaJrB::at(actor).set_unk_778(platform::read_u32(crate::platform::rel(0x80C5_80B8)));

    let counter = DEnBoss::at(actor).hit_points() as usize;
    if platform::read_i32(counter + 4) < 1 {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5AE, 0);
    } else {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5AD, 0);
    }

    vcall6(
        actor + DaEnBossKoopaJrB::OFFSET_EFFECT,
        0xA0,
        (actor + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32,
        crate::platform::rel(0x80C6_4198), // s_Wm_mr_electricshock
        0,
        (actor + DBaseActor::OFFSET_POS) as u32,
        0,
        0,
    );
}

/// State entry that binds the `prov` clip for the second fly boss and starts
/// the `0x4E3` controller clip.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30c30`, address `0x80C30C30`, size 200 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30c30_FUN_80c30c30.c`.
///
/// # Arguments
/// * `actor` - fly-boss actor with the same layout as [`da_en_boss_koopa_jr_a_initialize_state_demo_st`].
///
/// # Side effects
/// Identical to [`da_en_boss_koopa_jr_a_initialize_state_demo_st`] but with clip address `0x80C64148` (`prov` in
/// the second fly-boss string block), blend `0x80C580C0` and rate
/// `0x80C58098`.
///
/// # Safety
/// As [`da_en_boss_koopa_jr_a_initialize_state_demo_st`].
///
/// # Confidence
/// high - the body is byte-for-byte the same shape with different constants.
pub unsafe fn da_en_boss_koopa_jr_b_initialize_state_demo_st(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        crate::platform::rel(0x80C6_4148), // observed: "prov"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_80C0)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8098)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(side);
    DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A4 + side as usize * 2) as i16);
    DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(0x8042_C230)));
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4E3, 0);
    DActor::at(actor).set_action_state(1);
}

/// State entry that seeds the same flight fields as [`seed_flight_state_80c2e5c0`] but with a
/// different forward offset and spawn set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30240`, address `0x80C30240`, size 276 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30240_FUN_80c30240.c`.
///
/// # Arguments
/// * `actor` - second fly-boss actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Same shape as [`seed_flight_state_80c2e5c0`]: speed clear, side byte, collision init,
/// model state `3`, reference positions, three untranslated sub-spawners
/// (`0x80C30560`, `0x80C30760`, `0x80C30820`) and one effect registration.
///
/// # Safety
/// `actor` must be a live fly-boss object.
///
/// # Confidence
/// high - the store order and all constants are literal.
pub unsafe fn seed_flight_state_80c30240(actor: usize) -> i32 {
    platform::call1(0x8009_B400, actor as u32);
    let one_point_two_five = platform::read_f32(crate::platform::rel(0x80C5_806C));
    DBaseActor::at(actor as usize).scale().set_x(one_point_two_five);
    DBaseActor::at(actor as usize).scale().set_y(one_point_two_five);
    DBaseActor::at(actor as usize).scale().set_z(one_point_two_five);

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    DActor::at(actor as usize).set_facing(side as u8);

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8038),
    );
    DActor::at(actor as usize).cc().set_unk_9e(0);
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);
    platform::call3(0x8000_D660, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, 3, 0);

    let reference_x = DaEnBossKoopaJrB::at(actor).unk_77c() - platform::read_f32(crate::platform::rel(0x80C5_8090));
    DaEnBossKoopaJrB::at(actor).set_unk_78c(platform::read_f32(crate::platform::rel(0x80C5_8094)) + DaEnBossKoopaJrB::at(actor).unk_780());
    DEnBossKoopaJrBase::at(actor).set_spawn_x(reference_x);
    DaEnBossKoopaJrB::at(actor).set_unk_7a0(DaEnBossKoopaJrB::at(actor).unk_780());
    DaEnBossKoopaJrB::at(actor).set_flight_time(platform::read_f32(crate::platform::rel(0x80C5_8098)));

    platform::call1(crate::platform::rel(0x80C3_0560), actor as u32);
    platform::call1(crate::platform::rel(0x80C3_0760), actor as u32);
    platform::call1(crate::platform::rel(0x80C3_0820), actor as u32);
    platform::call5(
        0x8006_4610,
        0x136,
        0,
        (actor + DEnBossKoopaJrBase::OFFSET_SPAWN_X) as u32,
        0,
        0,
    );
    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8018),
        crate::platform::rel(0x80C5_8008),
        crate::platform::rel(0x80C5_8028),
    );
    DEnBossKoopaJrBase::at(actor).set_unk_7ac(0);
    1
}

/// Per-frame handler for the `+0x360` state counter: steps the model, updates
/// the wing controller and advances from state 1 to state 2.
///
/// State 1 waits for the `+0x644` clip to finish, releases the object at
/// `+0x7A8`, plays controller clip `0x5AF`, calls `0x8009BFE0(actor, 0)`,
/// increments `+0x360` and writes the 20-frame timer at `+0x500`. State 2 waits
/// for that timer to reach zero and then sends the notification
/// `0x80C6F5F0` through class slot `+0xD4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c316d0`, address `0x80C316D0`, size 284 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c316d0_FUN_80c316d0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation controller `+0x544`,
///   clip `+0x644`, wing controller `+0xC3C` and timer `+0x500`.
///
/// # Side effects
/// Three virtual calls per frame, one clip query, one release call and the
/// class notification in state 2.
///
/// # Safety
/// All four embedded objects must be live.
///
/// # Confidence
/// high - every slot, clip id and store is literal.
pub unsafe fn da_en_boss_koopa_jr_b_execute_state_needle_hit_rot_damp(actor: usize) {
    vcall1(actor + DEnBossKoopaJrBase::OFFSET_MODEL_604, 0x1C, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32);
    vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x2DC, actor as u32);
    vcall4(
        actor + DaEnBossKoopaJrB::OFFSET_EFFECT,
        0xB0,
        (actor + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
        0,
        0,
    );

    if (DActor::at(actor).action_state() as i32) == 1 {
        if platform::call1(0x8016_9020, (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32) != 0 {
            platform::call1(
                0x800A_47B0,
                DEnBossKoopaJrBase::at(actor).partner(),
            );
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5AF, 0);
            platform::call2(0x8009_BFE0, actor as u32, 0);
            let timer = platform::read_f32(crate::platform::rel(0x80C5_8084));
            DActor::at(actor).set_action_state(((DActor::at(actor).action_state() as i32) + 1) as u32);
            DEn::at(actor).set_timer_0(timer as i32 as u16);
        }
    } else if (DActor::at(actor).action_state() as i32) == 2
        && DEn::at(actor).timer_0() == 0
    {
        vcall2(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_F5F0));
    }
}

/// Spawns a mirrored pair of `0x186` objects below the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30760`, address `0x80C30760`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30760_FUN_80c30760.c`.
///
/// # Arguments
/// * `actor` - second flying boss.
///
/// # Side effects
/// Two spawns of type `0x186` at `(x-224, z, -3500)` and
/// `(x+224, z, -3500)`, with the second one flagged as index `1`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both points and the two index arguments are literal.
pub unsafe fn spawn_mirrored_pair_80c30760(actor: usize) {
    let offset = platform::read_f32(crate::platform::rel(0x80C5_80B0)); // 224
    let x = DEnBossKoopaJrBase::at(actor).spawn_x();
    let y = DaEnBossKoopaJrB::at(actor).unk_78c().to_bits();
    let z = platform::read_u32(crate::platform::rel(0x80C5_80B4)); // -3500.0 bits

    // observed: `addi r5,r1,0x14` (left) and `addi r5,r1,8` (right); 0x80064610
    // keeps each slot's address in `0x80429D98`.
    let mut left = crate::platform::GuestLocal::at_frame(0x14, [0u32; 3]);
    let mut right = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    left[0] = (x - offset).to_bits();
    left[1] = y;
    left[2] = z;
    right[0] = (offset + x).to_bits();
    right[1] = y;
    right[2] = z;

    platform::call5(0x8006_4610, 0x186, 0, left.as_ptr() as u32, 0, 0);
    platform::call5(0x8006_4610, 0x186, 1, right.as_ptr() as u32, 0, 0);
}

/// Spawns the second flying boss's seven-object arc of `0x12D` objects.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30820`, address `0x80C30820`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30820_FUN_80c30820.c`.
///
/// # Arguments
/// * `actor` - second flying boss.
///
/// # Side effects
/// Seven spawns of type `0x12D` at `(32 + (x-224) + 64*i, z-120, 0)`; each
/// result is stored at `+0xD54 + i*4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the translation is the same verified shape as [`spawn_seven_actor_row_80c2eac0`] with
/// the constants at `0x80C58090/0x80C580B0/0x80C580BC`.
pub unsafe fn spawn_seven_actor_row_80c30820(actor: usize) {
    let step = platform::read_f32(crate::platform::rel(0x80C5_80BC)); // 64
    let start = step * platform::read_f32(crate::platform::rel(0x80C5_80A4)); // 32
    let base_x = DEnBossKoopaJrBase::at(actor).spawn_x() - platform::read_f32(crate::platform::rel(0x80C5_80B0));
    let y = DaEnBossKoopaJrB::at(actor).unk_78c() - platform::read_f32(crate::platform::rel(0x80C5_8090));
    let z = platform::read_f32(crate::platform::rel(0x80C5_80B8)); // 0

    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    point[1] = y.to_bits();
    point[2] = z.to_bits();

    let mut i = 0u32;
    loop {
        point[0] = (start + base_x + step * i as f32).to_bits();
        let spawned = platform::call5(0x8006_4610, 0x12D, 0, point.as_ptr() as u32, 0, 0);
        platform::write_u32(actor + DaEnBossKoopaJrB::OFFSET_UNK_D54 + i as usize * 4, spawned);
        i += 1;
        if i >= 7 {
            break;
        }
    }
}

/// Sends the `0x8082F150` notification to every armed `0x186` actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30a00`, address `0x80C30A00`, size 176 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30a00_FUN_80c30a00.c`.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Walks the `0x186` list through `0x80162D50`; for each actor whose controller
/// reports `0x80357BF4` through slot `+0x18`, sends `0x8082F150` through class
/// slot `+0xD4`.
///
/// # Safety
/// Every listed actor and its `+0x394` controller must be live.
///
/// # Confidence
/// high - the list walk, the identity test and the notification are literal.
pub unsafe fn notify_0x186_actors_by_state_80c30a00() {
    let mut actor = platform::call2(0x8016_2D50, 0x186, 0) as usize;
    while actor != 0 {
        let controller = vcall1(actor + 0x394, 0x28, (actor + 0x394) as u32) as usize;
        if vcall2(controller, 0x18, controller as u32, 0x8035_7BF4) != 0 {
            class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x8082_F150));
        }
        actor = platform::call2(0x8016_2D50, 0x186, actor as u32) as usize;
    }
}

/// Runs the `0x186` list teardown hook on every entry.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30ab0`, address `0x80C30AB0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30ab0_FUN_80c30ab0.c`.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Calls `0x8009BE40` once, then `0x80700260(actor)` for every `0x186` actor.
///
/// # Safety
/// Every listed actor must be live.
///
/// # Confidence
/// high - the loop and both calls are literal.
pub unsafe fn call_hook_on_0x186_actors_80c30ab0(this: u32) {
    // observed: `r3` passes straight through to 0x8009BE40.
    platform::call1(0x8009_BE40, this);
    let mut actor = platform::call2(0x8016_2D50, 0x186, 0) as usize;
    while actor != 0 {
        platform::call1(crate::platform::rel(0x8070_0260), actor as u32);
        actor = platform::call2(0x8016_2D50, 0x186, actor as u32) as usize;
    }
}

/// Destructor for the `0xC3C` controller object.
///
/// The exact sibling of [`da_en_boss_koopa_jr_a_destruct`] with the controller at `+0xC3C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c301d0`, address `0x80C301D0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c301d0_FUN_80c301d0.c`.
///
/// # Arguments
/// * `this` - controller object, or null.
/// * `free_it` - positive to release the block after teardown.
///
/// # Returns
/// `this`, unchanged.
///
/// # Safety
/// `this` must be null or a live controller object.
///
/// # Confidence
/// high - the guard, the three calls and the release condition are literal.
pub unsafe fn da_en_boss_koopa_jr_b_destruct(this: usize, free_it: i32) -> usize {
    if this != 0 {
        // observed: `param_1 + 0xc3c != 0` is always true; kept as printed.
        if this + DaEnBossKoopaJrB::OFFSET_EFFECT != 0 {
            platform::call2(0x802D_7B20, (this + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32, 0);
        }
        platform::call2(0x8009_AF40, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Spawns a `0x129` guard and a ring of `299` effects in front of the actor.
///
/// The guard is placed at `+0x7A8` and its `+0x738` owner word is set to the
/// actor; its height is seeded from slot `+0x314` of the `+0x60` class. The
/// effect count comes from `0x8005FEF0()`; each effect is spaced by
/// `224 / (1 + count)` along X starting at `+0x788 - 112.0`, and its
/// `+0xB0`/`+0xEA4` heights are `+0x7A0 + 0.5 * slot(+0x314)`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30560`, address `0x80C30560`, size 512 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30560_FUN_80c30560.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x788..+0x7A8` placement fields.
///
/// # Side effects
/// Spawns one `0x129` object and `count` objects of type `299`; writes
/// `+0x7A8`, `+0x738`, `+0xAC`, `+0xB0` and `+0xEA4`.
///
/// # Safety
/// The actor must be live and the spawners must accept the three-float
/// position.
///
/// # Confidence
/// medium - every field and constant is literal; the paired-single staging and
/// the two `0x80064610`/`0x80064680` argument orders are taken from the export.
pub unsafe fn spawn_partner_and_actor_row_80c30560(actor: usize) {
    // `addi r6,r1,0x14`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x14, [0f32; 3]);
    position[0] = DEnBossKoopaJrBase::at(actor).spawn_x();
    position[1] = DaEnBossKoopaJrB::at(actor).unk_78c();
    position[2] = platform::read_f32(crate::platform::rel(0x80C5_809C)); // 3064.0

    let guard = platform::call6(
        0x8006_4680,
        0x129,
        actor as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    DEnBossKoopaJrBase::at(actor).set_partner(guard as u32);
    Rec80c30560Guard::at(guard).set_unk_738(actor as u32);

    let holder = vcall1(actor + DaEnBossKoopaJrB::OFFSET_VPTR, 0x3F0, actor as u32) as usize;
    // observed: the `+0x314` slot gets its object in r3 (here and below).
    let height = vcall_f32_arg1(holder + 0x60, 0x314, holder as u32);
    platform::write_f32(
        DEnBossKoopaJrBase::at(actor).partner() as usize + 0xB0,
        (DaEnBossKoopaJrB::at(actor).unk_7a0() as f64 + height as f64) as f32,
    );

    let count = call0_ret(0x8005_FEF0);
    let bias = read_f64(crate::platform::rel(0x80C5_80A8)); // 2^52 + 2^31
    let spread = platform::read_f32(crate::platform::rel(0x80C5_80A0)) * platform::read_f32(crate::platform::rel(0x80C5_807C));
    let denominator =
        platform::read_f32(crate::platform::rel(0x80C5_8098)) + int_to_double(count, bias) as f32;
    let step = (spread as f64 / denominator as f64) as f32;
    let base = DEnBossKoopaJrBase::at(actor).spawn_x() + platform::read_f32(crate::platform::rel(0x80C5_8080))
        - spread * platform::read_f32(crate::platform::rel(0x80C5_80A4));

    // observed: the loop's position is a second slot, `addi r5,r1,8`;
    // 0x80064610 keeps its address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    let mut index = 0i32;
    while index < count as i32 {
        point[0] = DEnBossKoopaJrBase::at(actor).spawn_x();
        point[1] = DaEnBossKoopaJrB::at(actor).unk_78c();
        point[2] = platform::read_f32(crate::platform::rel(0x80C5_809C));
        let effect =
            platform::call5(0x8006_4610, 299, 0, point.as_mut_ptr() as u32, 0, 0) as usize;

        let offset = int_to_double((index + 1) as u32, bias) as f32;
        let delta = (step as f64 * offset as f64) as f32;
        DBaseActor::at(effect).pos().set_x((base as f64 + delta as f64) as f32);

        let height = vcall_f32_arg1(effect + DBaseActor::OFFSET_UNK_60, 0x314, effect as u32);
        DBaseActor::at(effect).pos().set_y(DaEnBossKoopaJrB::at(actor).unk_7a0()
                + (height as f64 * platform::read_f32(crate::platform::rel(0x80C5_80A4)) as f64) as f32);
        let height = vcall_f32_arg1(effect + DBaseActor::OFFSET_UNK_60, 0x314, effect as u32);
        DBaseActor::at(effect).set_unk_ea4(DaEnBossKoopaJrB::at(actor).unk_7a0()
                + (height as f64 * platform::read_f32(crate::platform::rel(0x80C5_80A4)) as f64) as f32);
        index += 1;
    }
}

/// Steps the `+0xC3C` controller and publishes the actor position to it.
///
/// The first call is a controller step on the actor itself; the second is
/// class slot `+0xB0` of the controller at `+0xC3C`, receiving the controller
/// address, the actor position `+0xAC` and two zero flags.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c31630`, address `0x80C31630`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c31630_FUN_80c31630.c`.
///
/// # Arguments
/// * `actor` - actor with the controller at `+0xC3C` and position at `+0xAC`.
///
/// # Side effects
/// One platform call and one four-argument virtual call.
///
/// # Safety
/// The controller and position must be live.
///
/// # Confidence
/// medium - the export prints the first call without arguments; the
/// disassembly at `0x80C31644` shows `r3` holding the actor.
pub unsafe fn da_en_boss_koopa_jr_b_execute_state_needle_hit_rot(actor: usize) {
    platform::call1(0x8009_CED0, actor as u32);
    vcall4(
        actor + DaEnBossKoopaJrB::OFFSET_EFFECT,
        0xB0,
        (actor + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
        0,
        0,
    );
}

/// Resets the `+0xC3C` controller through slot `+0x10`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c31690`, address `0x80C31690`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c31690_FUN_80c31690.c`.
///
/// # Arguments
/// * `actor` - actor with the controller at `+0xC3C`.
///
/// # Side effects
/// One platform call and one virtual call.
///
/// # Safety
/// The controller must be live.
///
/// # Confidence
/// medium - the export prints the first call without arguments; the
/// disassembly at `0x80C316A4` shows `r3` holding the actor.
pub unsafe fn da_en_boss_koopa_jr_b_finalize_state_needle_hit_rot_damp(actor: usize) {
    platform::call1(0x8009_D090, actor as u32);
    vcall1(actor + DaEnBossKoopaJrB::OFFSET_EFFECT, 0x10, (actor + DaEnBossKoopaJrB::OFFSET_EFFECT) as u32);
}

/// Advances seven effect slots by a fixed time step.
///
/// Same shape as [`notify_seven_spawned_actors_80c2ebe0`], but the slot window starts at
/// `manager + 0xD6C` and walks down to `manager + 0xD54`, and the step is
/// `5.0` from `0x80C5808C` against the bias at `0x80C580A8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30940`, address `0x80C30940`, size 184 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30940_FUN_80c30940.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the manager
///   from the incoming `r3` (`addi r30,r3,0x18`) and has no return value.
///
/// # Arguments
/// * `manager` - the actor manager; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seven `0x80683870` calls.
///
/// # Safety
/// The manager and all seven handles must be live.
///
/// # Confidence
/// high - the loop count, stride, offsets and both constants are literal; the
/// GQR/`ldexpf` blocks are paired-single register noise.
pub unsafe fn notify_seven_spawned_actors_80c30940(manager: usize) {
    let bias = read_f64(crate::platform::rel(0x80C5_80A8));
    let step = platform::read_f32(crate::platform::rel(0x80C5_808C)) as f64;
    let mut slot = manager + 0x18;
    let mut progress = 0u32;
    let mut parity = 0u32;
    let mut remaining = 6i32;
    loop {
        platform::call3(
            crate::platform::rel(0x8068_3870),
            Rec80c30940Slot::at(slot).unk_d54(),
            progress,
            parity,
        );
        remaining -= 1;
        parity ^= 1;
        slot -= 4;
        progress = ((int_to_double(progress, bias) as f32 as f64) + step) as u32;
        if remaining <= -1 {
            break;
        }
    }
}


/// Calls the base handler unless the owner is in the `0x38C == 1` special
/// state with token `0x4F`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c300e0`, address `0x80C300E0`, size 100 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c300e0_FUN_80c300e0.c`.
///
/// # Arguments
/// * `handler` - first argument forwarded to `0x80095950`.
/// * `object` - object whose `+4` word points at the owner.
///
/// # Side effects
/// Calls `0x80056CF0(owner, 0x4F)` and conditionally `0x80095950`.
///
/// # Safety
/// `object + 8` must be readable and the owner must be live.
///
/// # Confidence
/// medium - the byte guard and the token test are literal; the two callee
/// roles are inferred from their arguments.
pub unsafe fn call_base_handler_unless_80c300e0(handler: usize, object: usize) {
    let owner = platform::read_u32(object + 4) as usize;
    if DActor::at(owner).kind() != 1
        || platform::call2(0x8005_6CF0, owner as u32, 0x4F) == 0
    {
        platform::call2(0x8009_5950, handler as u32, object as u32);
    }
}

/// Allocates and constructs the W6 flying-boss actor.
///
/// `0x801628C0(0xD78)` returns the new block; on success
/// [`da_en_boss_koopa_jr_b_da_en_boss_koopa_jr_b_c`] initializes it.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c300b0`, address `0x80C300B0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c300b0_FUN_80c300b0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor in `r3` (the constructor's return), or `0` when allocation
/// fails: the listing returns `r3` untouched after the `bl`.
///
/// # Side effects
/// Allocates `0xD78` bytes and runs the constructor when allocation succeeds.
///
/// # Safety
/// The allocator and constructor must be valid.
///
/// # Confidence
/// medium - the size and call order are literal; the constructor argument is
/// the allocated block in `r3`.
pub unsafe fn da_en_boss_koopa_jr_b_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xD78) as usize;
    if this != 0 {
        return platform::in_frame(crate::platform::rel(0x80C3_0150u32), || da_en_boss_koopa_jr_b_da_en_boss_koopa_jr_b_c(this));
    }
    this
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c32150`, address `0x80C32150`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32150_FUN_80c32150.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn resolve_chain_probe_80c32150(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c32150Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C3_2150u32), || resolve_chain_probe_80c32150(Rec80c32150Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c32230`, address `0x80C32230`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32230_FUN_80c32230.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c32230(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Destroys one state object through `0x8015F800`, then releases it if asked.
///
/// Same shape as [`destroy_state_object_80c09d20`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c31f90`, address `0x80C31F90`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c31f90_FUN_80c31f90.c`.
///
/// # Arguments
/// * `this` - state object to destroy; may be null.
/// * `free_it` - when positive, also release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`; may call the allocator release `0x802B9280`.
///
/// # Safety
/// `this` must be null or an object accepted by `0x8015F800`.
///
/// # Confidence
/// high - byte-identical to [`destroy_state_object_80c09d20`] after relocation.
pub unsafe fn destroy_state_object_80c31f90(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destroys one state object through `0x8015F800`, then releases it if asked.
///
/// Same shape as [`destroy_state_object_80c09d20`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c31ff0`, address `0x80C31FF0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c31ff0_FUN_80c31ff0.c`.
///
/// # Arguments
/// * `this` - state object to destroy; may be null.
/// * `free_it` - when positive, also release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`; may call the allocator release `0x802B9280`.
///
/// # Safety
/// `this` must be null or an object accepted by `0x8015F800`.
///
/// # Confidence
/// high - byte-identical to [`destroy_state_object_80c09d20`] after relocation.
pub unsafe fn destroy_state_object_80c31ff0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the W8 flying-boss destructor pair; it sits
/// immediately before the `0xCB8`-allocation factory [`da_en_boss_koopa_jr_c_c_class_init`] and the W8
/// constructor [`da_en_boss_koopa_jr_c_da_en_boss_koopa_jr_c_c`]. The sibling [`call_interface_slot_24_80c32320`] differs only in
/// the hidden `r12` adjustment (`+0x24` there, `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c322f0`, address `0x80C322F0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c322f0_FUN_80c322f0.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80c322f0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the W8 flying-boss destructor pair; it sits
/// immediately before the `0xCB8`-allocation factory [`da_en_boss_koopa_jr_c_c_class_init`] and the W8
/// constructor [`da_en_boss_koopa_jr_c_da_en_boss_koopa_jr_c_c`]. The sibling [`call_interface_slot_18_80c322f0`] differs only in
/// the hidden `r12` adjustment (`+0x18` there, `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c32320`, address `0x80C32320`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32320_FUN_80c32320.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// Same hidden-`r12` this-adjust convention as `game::bases::call_interface_slot_18_806512f0`.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80c32320(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- Wave 34: the 0x80C30000 bucket factory runs (23 bodies, 0x80C32050..0x80C3D720) ---
//
// Every body below is a 12-byte `lis`/`addi`/`blr` factory: the export is
// one literal return, either an opaque state word or the fixed address of a
// module-image data word. Runs are grouped by adjacent inventory entries;
// the per-body notes give the run extent and the neighbouring entries, so
// each block can be checked against `functions.tsv` without guessing.
// The owner registrar of each run is not named by any decompiled caller or
// data-section relocation in this module, so the entries are reported
// body-for-body only.

/// Returns the opaque state word `0x80357AB4`.
///
/// `// inferred:` first of the 2-entry 12-byte constant-return run at
/// `0x80C32050..0x80C32060`; the previous inventory entry is `FUN_80c31ff0`
/// at `0x80C31FF0` (92 bytes); the next is `FUN_80c32060` at `0x80C32060` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c32050` at `0x80C32050` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c32050_FUN_80c32050.c`
///
/// # Returns
/// `0x80357AB4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 3 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_80357ab4_80c32050() -> u32 {
    0x8035_7AB4
}

/// Returns the opaque state word `0x803578B4`.
///
/// `// inferred:` entry 2 of 2 in the 12-byte constant-return run at
/// `0x80C32050..0x80C32060` (head: [`return_data_80357ab4_80c32050`]).
///
/// # Original
/// - Ghidra: `FUN_80c32060` at `0x80C32060` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c32060_FUN_80c32060.c`
///
/// # Returns
/// `0x803578B4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 3 single-return exports in
/// this module return this word, this one included.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal constant return and the 12-byte
/// size matches `functions.tsv`.
pub unsafe fn return_data_803578b4_80c32060() -> u32 {
    0x8035_78B4
}
