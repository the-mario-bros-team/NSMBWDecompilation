//! `daEnBossKoopaJrC_c`: 25 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c33a90Rig, Rec80c34ad0Current, RecResultOf8023b200BowserJrC};
use crate::game::layouts::{DActor, DBaseActor, DEnBoss, DEnBossKoopaJrBase, DaEnBossKoopaJrC};
use crate::game::bosses::*;


/// Initializes the W8 flying-boss actor's vtable and model-name fields.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c32380`, address `0x80C32380`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32380_FUN_80c32380.c`.
///
/// # Arguments
/// `this` - actor object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Base constructor `0x8009AD30`; vtable `0x80C64A58`; stores
/// `g3d/W8_Fly_Boss.brres` at `+0x6A8` and `W8_Fly_Boss` at `+0x6AC`,
/// `+0x6B0`, `+0x6B4`.
///
/// # Safety
/// `this` must be a valid actor with the fields through `+0x6B4`.
///
/// # Confidence
/// high - exact constructor, strings and four stores.
pub unsafe fn da_en_boss_koopa_jr_c_da_en_boss_koopa_jr_c_c(this: usize) -> usize {
    platform::call1(0x8009_AD30, this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x80C6_4A58));
    DEnBossKoopaJrBase::at(this).set_unk_6a8(crate::platform::rel(0x80C6_4964));
    DEnBossKoopaJrBase::at(this).set_unk_6ac(crate::platform::rel(0x80C6_497C));
    DEnBossKoopaJrBase::at(this).set_tex_srt_name(crate::platform::rel(0x80C6_497C));
    DEnBossKoopaJrBase::at(this).set_clr_anim_name(crate::platform::rel(0x80C6_497C));
    this
}

/// Seven-state action runner with an initial upward velocity and a landing
/// check against the actor's own `+0xC84/+0xC88` motion fields.
///
/// The jump-arc state (3) integrates until the actor's height at `+0xC88`
/// passes the current height; state 4 then snaps the position to the target
/// returned by vtable slot `+0x3F0` of the actor class.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c331c0`, address `0x80C331C0`, size 1,324 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c331c0_FUN_80c331c0.c`.
///
/// # Arguments
/// * `actor` - actor instance with the action-runner layout.
///
/// # Side effects
/// Position/velocity stores; clip bindings; mesh flag updates on the `apron`
/// model node at `+0x14`.
///
/// # Safety
/// `actor` must be a live actor; its `+0x544`, `+0x600`, `+0x604` and `+0x644`
/// objects must be initialized.
///
/// # Confidence
/// medium - the state machine, offsets and constants are exact. The export
/// prints an unused `double` argument on three `0x8006CDE0` calls; that is a
/// decompiler artifact and the calls are modelled with the one argument used by
/// every other call site.
pub unsafe fn run_seven_state_actions_80c331c0(actor: usize) {
    let a = actor as u32;
    let model = actor + DEnBossKoopaJrBase::OFFSET_MODEL_604;
    let anim = actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM;
    let root = actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600;

    // observed: unlike 0x80C2F0C0, this listing makes no `+0x1C` model call
    // before the dispatch.

    // observed: three jump-family constants; inferred roles from the math.
    let floor = platform::read_f32(crate::platform::rel(0x80C5_81D8));
    let step = platform::read_f32(crate::platform::rel(0x80C5_81FC));

    // observed: every arm loads the state word again after its calls and stores it plus one.
    match DActor::at(actor).action_state() as i32 {
        1 => {
            // unknown: the export passes a hoisted double to 0x8006CDE0 here.
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_y(floor);
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4998)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(0);
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 2
            }
        }
        2 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_y(floor);
            }
            let index = DActor::at(actor).facing() as usize;
            // unknown: signed-halfword table at 0x8042C1A4, selected by +0x348.
            let angle = read_i16(0x8042_C1A4 + index * 2) as i32;
            if platform::call3(0x8015_F4F0, a + 0x102, angle as u32, 0xA00) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A0)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 3
            }
        }
        3 => {
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );

                let initial = platform::read_f32(crate::platform::rel(0x80C5_8194));
                DBaseActor::at(actor).speed().set_y(initial);
                let mut elapsed = floor;
                let mut velocity = initial;
                let mut y = DBaseActor::at(actor).pos().y();
                // observed: both tests go on unless the value is less (0x80C33440, 0x80C33458), also for a NaN.
                while !(y < DaEnBossKoopaJrC::at(actor).unk_c88()) || !(velocity < floor) {
                    elapsed += step;
                    velocity += DBaseActor::at(actor).gravity();
                    y += velocity;
                }
                DBaseActor::at(actor).speed().set_x((DaEnBossKoopaJrC::at(actor).unk_c84() - DBaseActor::at(actor).pos().x())
                        / elapsed);

                platform::call1(0x8009_C810, a);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x4E6, 0);
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 4
            }
        }
        4 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            platform::call1(0x8009_C860, a);

            if DBaseActor::at(actor).pos().y() < DaEnBossKoopaJrC::at(actor).unk_c88()
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_x(floor);
                DBaseActor::at(actor).speed().set_y(floor);

                let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
                let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
                platform::call2(0x800A_4270, target.as_mut_ptr() as u32, holder);
                DBaseActor::at(actor).pos().set_x(f32::from_bits(target[0].to_bits()));
                DBaseActor::at(actor).pos().set_y(f32::from_bits(target[1].to_bits()));
                DBaseActor::at(actor).pos().set_z(f32::from_bits(target[2].to_bits()));
                DEnBossKoopaJrBase::at(actor).set_unk_7ac(1);
                platform::call3(0x8016_A0F0, model as u32, 1, 1);

                let mut mesh = crate::platform::GuestLocal::new( platform::call1(0x8016_8400, model as u32));
                let node =
                    platform::call2(0x8023_B200, (mesh.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x80C6_4988))
                        as usize;
                if node != 0 {
                    RecResultOf8023b200BowserJrC::at(node).set_unk_14(RecResultOf8023b200BowserJrC::at(node).unk_14() | 0x100);
                }
                let node =
                    platform::call2(0x8023_B200, (mesh.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x80C6_49D0))
                        as usize;
                if node != 0 {
                    RecResultOf8023b200BowserJrC::at(node).set_unk_14(RecResultOf8023b200BowserJrC::at(node).unk_14() & 0xFFFF_FEFF);
                }

                let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
                vcall2((holder as usize) + 0x60, 0xD4, holder, 0x8035_7E1C);
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 5
            }
        }
        5 => {
            let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
            if platform::call1(0x8016_9020, holder + 0x584) != 0 {
                platform::call3(0x8016_A0F0, model as u32, 1, 0);
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49D8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81D8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(1);
                DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A6) as i16);
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 6
            }
        }
        6 => {
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49E8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(DActor::at(actor).action_state().wrapping_add(1)); // 7
                vcall2(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0xD4, a, crate::platform::rel(0x80C6_F6EC));
            }
        }
        _ => {}
    }
}

/// Twelve-state action runner: awake/demo flight, jump arc, airship demo
/// transitions, damage reaction and wait.
///
/// This is the longest of the `+0x360` runners. It combines the jump-arc
/// integration used by [`run_seven_state_actions_80c331c0`] with two extra airship demo states
/// (`demo_airshipA1`, `demo_airshipA2`) and a small effect trigger via
/// `0x80C33A20`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c32800`, address `0x80C32800`, size 2,492 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32800_FUN_80c32800.c`.
///
/// # Arguments
/// * `actor` - actor instance with the action-runner layout.
///
/// # Side effects
/// Position/velocity stores, clip bindings, animation-controller clip ids,
/// model-node flag updates, one call to the deferred `0x80C33A20` effect
/// trigger, and state-counter increments.
///
/// # Safety
/// `actor` must be a live actor with initialized model and animation objects;
/// the object at `+0xC74` must be valid in state 7.
///
/// # Confidence
/// medium - every case and store is exact; object roles remain inferred.
pub unsafe fn run_twelve_state_actions_80c32800(actor: usize) {
    let a = actor as u32;
    let model = actor + DEnBossKoopaJrBase::OFFSET_MODEL_604;
    let anim = actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM;
    let root = actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600;
    let floor = platform::read_f32(crate::platform::rel(0x80C5_81D8));
    let step = platform::read_f32(crate::platform::rel(0x80C5_81FC));

    match DActor::at(actor).action_state() as i32 {
        1 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_y(floor);
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4998)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(0);
                DActor::at(actor).set_action_state(2);
            }
        }
        2 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_y(floor);
            }
            let index = DActor::at(actor).facing() as usize;
            // unknown: signed-halfword table at 0x8042C1A4, selected by +0x348.
            let angle = read_i16(0x8042_C1A4 + index * 2) as i32;
            if platform::call3(0x8015_F4F0, a + 0x102, angle as u32, 0xA00) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A0)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(3);
            }
        }
        3 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_y(floor);
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );

                let initial = platform::read_f32(crate::platform::rel(0x80C5_8190));
                DBaseActor::at(actor).speed().set_y(initial);
                let mut elapsed = floor;
                let mut velocity = initial;
                let mut y = DBaseActor::at(actor).pos().y();
                while DaEnBossKoopaJrC::at(actor).unk_c7c() <= y || floor <= velocity {
                    elapsed += step;
                    velocity += DBaseActor::at(actor).gravity();
                    y += velocity;
                }
                DBaseActor::at(actor).speed().set_x((DaEnBossKoopaJrC::at(actor).unk_c78() - DBaseActor::at(actor).pos().x())
                        / elapsed);

                platform::call1(0x8009_C810, a);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x59E, 0);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x4E5, 0);
                DActor::at(actor).set_action_state(4);
            }
        }
        4 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            platform::call1(0x8009_C860, a);
            if DBaseActor::at(actor).speed().y() < floor {
                let contact = platform::call1(0x8007_2BC0, a + 0x1EC);
                if contact != 0 {
                    if DBaseActor::at(actor).speed().y() < floor {
                        DBaseActor::at(actor).speed().set_y(floor);
                    }
                    let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49B0)));
                    platform::call4(
                        0x8016_51F0,
                        anim as u32,
                        model as u32,
                        (clip.as_mut_ptr() as *mut u32) as u32,
                        1,
                    );
                    call_f64_2(
                        0x8016_9F80,
                        platform::read_f32(crate::platform::rel(0x80C5_8204)) as f64,
                        model as u32,
                        anim as u32,
                    );
                    call_f64_1(
                        0x8016_80E0,
                        platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                        anim as u32,
                    );

                    DBaseActor::at(actor).speed().set_x(floor);
                    DBaseActor::at(actor).speed().set_y(floor);
                    DBaseActor::at(actor).pos().set_x(f32::from_bits(DaEnBossKoopaJrC::at(actor).unk_c78().to_bits()));
                    DBaseActor::at(actor).pos().set_y(f32::from_bits(DaEnBossKoopaJrC::at(actor).unk_c7c().to_bits()));
                    DBaseActor::at(actor).pos().set_z(f32::from_bits(DaEnBossKoopaJrC::at(actor).unk_c80()));
                    platform::call1(0x8009_C810, a);
                    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x5A4, 0);
                    DActor::at(actor).set_action_state(5);
                }
            }
        }
        5 => {
            if call_f64_1(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x80C5_8208)) as f64,
                anim as u32,
            ) != 0
            {
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x4E9, 0);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x5A7, 0);
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4998)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(1);
                DActor::at(actor).set_action_state(6);
            }
        }
        6 => {
            // observed: the vtable slot returns a signed halfword selector.
            let selector = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x40C, a) as u16 as i16;
            if platform::call2(0x8009_B980, a, selector as i32 as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49C0)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(7);
            }
        }
        7 => {
            if call_f64_1(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x80C5_81A4)) as f64,
                anim as u32,
            ) != 0
            {
                let target = DaEnBossKoopaJrC::at(actor).effect_c74() as usize;
                vcall2(target + 0x60, 0xD4, target as u32, 0x8035_7F9C);
                // [`spawn_kickhit_effect_80c33a20`] spawns the small Wm_jr_kickhit effect.
                platform::call1(crate::platform::rel(0x80C3_3A20), a);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x5A8, 0);
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_4998)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(0);
                DActor::at(actor).set_action_state(8);
            }
        }
        8 => {
            let selector = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x40C, a) as u16 as i16;
            if platform::call2(0x8009_B980, a, selector as i32 as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A0)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(9);
            }
        }
        9 => {
            let wait = platform::read_f32(crate::platform::rel(0x80C5_81AC)) - platform::read_f32(crate::platform::rel(0x80C5_81A8));
            if call_f64_1(0x8016_9020, wait as f64, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49A8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );

                let initial = platform::read_f32(crate::platform::rel(0x80C5_8194));
                DBaseActor::at(actor).speed().set_y(initial);
                let mut elapsed = floor;
                let mut velocity = initial;
                let mut y = DBaseActor::at(actor).pos().y();
                while DaEnBossKoopaJrC::at(actor).unk_c88() <= y || floor <= velocity {
                    elapsed += step;
                    velocity += DBaseActor::at(actor).gravity();
                    y += velocity;
                }
                DBaseActor::at(actor).speed().set_x((DaEnBossKoopaJrC::at(actor).unk_c84() - DBaseActor::at(actor).pos().x())
                        / elapsed);

                platform::call1(0x8009_C810, a);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, a + 0x544, 0x4E6, 0);
                DActor::at(actor).set_action_state(10);
            }
        }
        10 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            platform::call1(0x8009_C860, a);

            if DBaseActor::at(actor).pos().y() < DaEnBossKoopaJrC::at(actor).unk_c88()
                && DBaseActor::at(actor).speed().y() < floor
            {
                DBaseActor::at(actor).speed().set_x(floor);
                DBaseActor::at(actor).speed().set_y(floor);

                let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
                let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
                platform::call2(0x800A_4270, target.as_mut_ptr() as u32, holder);
                DBaseActor::at(actor).pos().set_x(f32::from_bits(target[0].to_bits()));
                DBaseActor::at(actor).pos().set_y(f32::from_bits(target[1].to_bits()));
                DBaseActor::at(actor).pos().set_z(f32::from_bits(target[2].to_bits()));
                DEnBossKoopaJrBase::at(actor).set_unk_7ac(1);
                platform::call3(0x8016_A0F0, model as u32, 1, 1);

                let mut mesh = crate::platform::GuestLocal::new( platform::call1(0x8016_8400, model as u32));
                let node =
                    platform::call2(0x8023_B200, (mesh.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x80C6_4988))
                        as usize;
                if node != 0 {
                    RecResultOf8023b200BowserJrC::at(node).set_unk_14(RecResultOf8023b200BowserJrC::at(node).unk_14() | 0x100);
                }
                let node =
                    platform::call2(0x8023_B200, (mesh.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x80C6_49D0))
                        as usize;
                if node != 0 {
                    RecResultOf8023b200BowserJrC::at(node).set_unk_14(RecResultOf8023b200BowserJrC::at(node).unk_14() & 0xFFFF_FEFF);
                }

                let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
                vcall2((holder as usize) + 0x60, 0xD4, holder, 0x8035_7E1C);
                DActor::at(actor).set_action_state(11);
            }
        }
        11 => {
            let holder = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, a);
            if platform::call1(0x8016_9020, holder + 0x584) != 0 {
                platform::call3(0x8016_A0F0, model as u32, 1, 0);
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49D8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81D8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_facing(1);
                DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A6) as i16);
                DActor::at(actor).set_action_state(12);
            }
        }
        12 => {
            let wait = platform::read_f32(crate::platform::rel(0x80C5_81AC)) - platform::read_f32(crate::platform::rel(0x80C5_81A8));
            if call_f64_1(0x8016_9020, wait as f64, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_49E8)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(13);
                vcall2(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0xD4, a, crate::platform::rel(0x80C6_F6EC));
            }
        }
        _ => {}
    }
}

/// Spawns the `Wm_jr_kickhit` effect just above the actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c33a20`, address `0x80C33A20`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c33a20_FUN_80c33a20.c`.
///
/// # Arguments
/// * `actor` - actor whose x/y are offset by `0x80C581B0`/`0x80C581B4`.
///
/// # Side effects
/// Calls `0x8016C890(0x80C64A28, 0, &pos, 0, 0)`; the third word of the
/// position comes from `0x80C58220`.
///
/// # Safety
/// `actor` must be valid.
///
/// # Confidence
/// high - the effect name address, offsets and zero arguments are literal.
pub unsafe fn spawn_kickhit_effect_80c33a20(actor: usize) {
    let mut pos = crate::platform::GuestLocal::new( [0u32; 3]);
    pos[0] = (DBaseActor::at(actor as usize).pos().x() + platform::read_f32(crate::platform::rel(0x80C5_81B0))).to_bits();
    pos[1] = (DBaseActor::at(actor as usize).pos().y() + platform::read_f32(crate::platform::rel(0x80C5_81B4))).to_bits();
    pos[2] = platform::read_u32(crate::platform::rel(0x80C5_8220));
    platform::call5(
        0x8016_C890,
        crate::platform::rel(0x80C6_4A28),
        0,
        pos.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// State entry that binds the `prov` clip, sets the downward acceleration and
/// advances to state 1.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34130`, address `0x80C34130`, size 216 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34130_FUN_80c34130.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604`, animation `+0x644`, facing byte
///   `+0x348`, acceleration `+0x114` and controller `+0x544`.
///
/// # Side effects
/// Binds `prov` (`0x80C64990`) with blend `0x80C581F8` and rate `0x80C581FC`,
/// derives the facing, writes vertical speed `0x8042C230`, plays controller
/// clip `0x4E3`, writes acceleration `0x80C58200` and advances to state 1.
///
/// # Safety
/// The model/animation objects must be valid.
///
/// # Confidence
/// high - every constant, table lookup and store is literal.
pub unsafe fn da_en_boss_koopa_jr_c_initialize_state_demo_st(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        crate::platform::rel(0x80C6_4990), // observed: "prov"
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
        platform::read_f32(crate::platform::rel(0x80C5_81F8)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_81FC)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);
    DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + side as usize * 2)) as i16);
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(0x8042_C230)));
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4E3, 0);
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8200))));
    DActor::at(actor as usize).set_action_state(1);
}

/// Rebuilds the model matrix from the rig at `+0x604` and refreshes the two
/// cached world positions.
///
/// When `+0x7AC` is zero the body only calls `0x8009B5A0`. Otherwise it copies
/// the 12-word matrix from `0x800A42B0` into `+0x7C`, applies the rig heading
/// `+0xD80 + 0x4000` and the actor selector `+0x102`, pushes the matrix and
/// `+0xDC` into the model at `+0x604`, and calls `0x8009BEB0(actor)`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c33a90`, address `0x80C33A90`, size 292 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c33a90_FUN_80c33a90.c`.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x604` and cached matrix at `+0x7C`.
///
/// # Side effects
/// Writes the 12-word matrix at `+0x7C..+0xA8`, calls three model setters and
/// one actor update.
///
/// # Safety
/// The rig object returned by class slot `+0x3F0` must be live.
///
/// # Confidence
/// high - the local matrix copy and every call are literal; the exact meaning
/// of `+0x7AC` is unknown and kept as a raw gate.
pub unsafe fn rebuild_model_matrix_80c33a90(actor: usize) {
    if DEnBossKoopaJrBase::at(actor).unk_7ac() == 0 {
        platform::call1(0x8009_B5A0, actor as u32);
        return;
    }

    // `[u64; 6]` keeps the 8-byte alignment the original stack buffer had.
    let mut matrix = crate::platform::GuestLocal::new( [0u64; 6]);
    let source = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, actor as u32);
    platform::call2(0x800A_42B0, matrix.as_mut_ptr() as u32, source);
    for index in 0..12 {
        platform::write_u32(
            actor + DBaseActor::OFFSET_MATRIX + index * 4,
            platform::read_u32(matrix.as_ptr() as usize + index * 4),
        );
    }

    let rig = vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x3F0, actor as u32) as usize;
    let mut heading = crate::platform::GuestLocal::new( [0u16; 2]);
    heading[0] = (Rec80c33a90Rig::at(rig).unk_d80() as i32 + 0x4000) as u16;
    platform::call2(0x8016_EDD0, (actor + DBaseActor::OFFSET_MATRIX) as u32, heading.as_mut_ptr() as u32);

    let mut selector = crate::platform::GuestLocal::new( [0u16; 2]);
    selector[0] = DBaseActor::at(actor as usize).angle().y() as u16;
    platform::call2(0x8016_EDD0, (actor + DBaseActor::OFFSET_MATRIX) as u32, selector.as_mut_ptr() as u32);

    platform::call2(0x8016_A170, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(0x8016_A150, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    platform::call2(0x8016_A1A0, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, 0);
    platform::call1(0x8009_BEB0, actor as u32);
}

/// Second model-space projection helper, writing the `+0xC9C` cache group.
///
/// Identical in shape to [`project_point_cache_80c2edc0`] but with the mirrored cache offsets
/// (`+0xC9C/+0xCA0/+0xCA4` for the transformed point and
/// `+0xCA8/+0xCAC/+0xCB0` for the far marker) and its own constant block.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c33880`, address `0x80C33880`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c33880_FUN_80c33880.c`.
///
/// # Arguments
/// * `point` - pointer to three `f32` values, updated in place.
/// * `actor` - actor with model `+0x604`.
///
/// # Side effects
/// Same three helpers and six fields as [`project_point_cache_80c2edc0`], at different offsets.
///
/// # Safety
/// `point` must point to three writable floats and the model must be live.
///
/// # Confidence
/// high - the displacements and constants are literal.
pub unsafe fn project_point_cache_80c33880(point: usize, actor: usize) {
    // `[u64; 6]` keeps the 8-byte alignment of the original stack buffer.
    let mut transform = crate::platform::GuestLocal::new( [0u64; 6]);
    platform::call3(
        0x8016_8180,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        0x1E,
        transform.as_mut_ptr() as u32,
    );
    platform::call2(0x8016_F130, transform.as_mut_ptr() as u32, point as u32);

    let x = platform::read_f32(transform.as_ptr() as usize);
    let y = platform::read_f32(transform.as_ptr() as usize + 0x10);
    let z = platform::read_f32(transform.as_ptr() as usize + 0x20);
    DaEnBossKoopaJrC::at(actor).set_dir_x(x);
    DaEnBossKoopaJrC::at(actor).set_dir_y(y);
    DaEnBossKoopaJrC::at(actor).set_dir_z(z);
    platform::call1(0x8017_0980, (actor + DaEnBossKoopaJrC::OFFSET_DIR_X) as u32);
    // observed: the listing reloads +0xC9C..+0xCA4 after 0x80170980 rewrites
    // them in place (normalised).
    let x = DaEnBossKoopaJrC::at(actor).dir_x();
    let y = DaEnBossKoopaJrC::at(actor).dir_y();
    let z = DaEnBossKoopaJrC::at(actor).dir_z();

    let near = platform::read_f32(crate::platform::rel(0x80C5_821C));
    let far = platform::read_f32(crate::platform::rel(0x80C5_8224));
    let base_z = platform::read_f32(crate::platform::rel(0x80C5_8220));
    let near_x = platform::read_f32(point) + x * near;
    let near_y = platform::read_f32(point + 4) + y * near;
    platform::write_f32(point, near_x);
    platform::write_f32(point + 4, near_y);
    platform::write_f32(point + 8, base_z);
    DaEnBossKoopaJrC::at(actor).set_far_x(near_x + x * far);
    DaEnBossKoopaJrC::at(actor).set_far_y(near_y + y * far);
    DaEnBossKoopaJrC::at(actor).set_far_z(base_z + z * far);
}

/// Spawns the `0x137`/`0x12A` pair used by the second flying boss.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c32680`, address `0x80C32680`, size 324 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32680_FUN_80c32680.c`.
///
/// # Arguments
/// * `actor` - second flying boss with reference position `+0x788`/`+0x78C`
///   and height `+0x7A0`.
///
/// # Side effects
/// When the import thunk `0x80663290` returns zero, spawns `0x137` at
/// `(x, z, 3064)`, stores it at `+0xC74`, links the owner at `+0x738`, and
/// offsets it by `40` on x and `0.7` times class slot `+0x314` on y. Then
/// always spawns `0x12A` at the same point into `+0x7A8` with offset `136`
/// and `0.8` times the height returned by slot `+0x3F0`/`+0x314`.
///
/// # Safety
/// `actor` must be live; the class slots must return valid objects.
///
/// # Confidence
/// medium - the `0x80663290` thunk's meaning is unknown, and the export drops
/// the receiver argument of slot `+0x314`.
pub unsafe fn spawn_two_owned_actors_80c32680(actor: usize) {
    // observed: `mr r30,r3` at 0x80C3269C, then `bl 0x80C336F0`, the bare
    // `b 0x80663290` thunk; the predicate receives the actor in `r3`.
    if platform::call1(crate::platform::rel(0x8066_3290), actor as u32) == 0 {
        // `addi r5,r1,0x14`: 0x80064610 keeps this slot's address in
        // `0x80429D98`. The listing fills it only on this path.
        let mut point = crate::platform::GuestLocal::at_frame(0x14, [0u32; 3]);
        point[0] = DEnBossKoopaJrBase::at(actor).spawn_x().to_bits();
        point[1] = DaEnBossKoopaJrC::at(actor).spawn_y();
        point[2] = platform::read_u32(crate::platform::rel(0x80C5_81E4)); // 3064.0
        let guard = platform::call5(0x8006_4610, 0x137, 0, point.as_ptr() as u32, 0, 0) as usize;
        DaEnBossKoopaJrC::at(actor).set_effect_c74(guard as u32);
        DBaseActor::at(guard).set_unk_738(actor as u32);
        DBaseActor::at(guard).pos().set_x(platform::read_f32(crate::platform::rel(0x80C5_81E8)) + DEnBossKoopaJrBase::at(actor).spawn_x());
        let value = vcall_f32_arg1(guard + DBaseActor::OFFSET_UNK_60, 0x314, guard as u32);
        // observed: `fmuls f1,f2,f1` at 0x80C32714 - single precision.
        let scale = platform::read_f32(crate::platform::rel(0x80C5_81EC));
        // 0x80C32718: `+0xC74` is loaded again after the call.
        let guard = DaEnBossKoopaJrC::at(actor).effect_c74() as usize;
        DBaseActor::at(guard).pos().set_y(DaEnBossKoopaJrC::at(actor).unk_7a0() + scale * value);
    }

    // observed: the second spawn reloads the three words into its own slot,
    // `addi r5,r1,8`, whose address 0x80064610 keeps in `0x80429D98`.
    let second = crate::platform::GuestLocal::at_frame(8, [
        DEnBossKoopaJrBase::at(actor).spawn_x().to_bits(),
        DaEnBossKoopaJrC::at(actor).spawn_y(),
        platform::read_u32(crate::platform::rel(0x80C5_81E4)),
    ]);
    let partner = platform::call5(0x8006_4610, 0x12A, 0, second.as_ptr() as u32, 0, 0) as usize;
    DEnBossKoopaJrBase::at(actor).set_partner(partner as u32);
    DBaseActor::at(partner).set_unk_738(actor as u32);
    DBaseActor::at(partner).pos().set_x(platform::read_f32(crate::platform::rel(0x80C5_81F0)) + DEnBossKoopaJrBase::at(actor).spawn_x());

    let owner = class_call1(actor, 0x3F0, actor as u32) as usize;
    let value = vcall_f32_arg1(owner + DActor::OFFSET_VPTR, 0x314, owner as u32);
    // observed: `fmuls f1,f2,f1` at 0x80C3279C - single precision.
    let scale = platform::read_f32(crate::platform::rel(0x80C5_81F4));
    // 0x80C327A0: `+0x7A8` is loaded again after the calls.
    let partner = DEnBossKoopaJrBase::at(actor).partner() as usize;
    DBaseActor::at(partner).pos().set_y(DaEnBossKoopaJrC::at(actor).unk_7a0() + scale * value);
}

/// Binds the `clown_wait` clip to the `+0x644` animation object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34280`, address `0x80C34280`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34280_FUN_80c34280.c`.
///
/// # Arguments
/// * `actor` - actor with the resource `+0x600`, model `+0x604` and animation
///   `+0x644`.
///
/// # Side effects
/// Looks up `clown_wait`, installs it on `+0x644`, and sets the rate `3.0` and
/// the weight `1.0`.
///
/// # Safety
/// The three objects must be live.
///
/// # Confidence
/// high - the clip name and both constants are literal.
pub unsafe fn da_en_boss_koopa_jr_c_initialize_state_demo_awake(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A0B0, (actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32, crate::platform::rel(0x80C6_49E8));
    platform::call4(
        0x8016_51F0,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        handle.as_ptr() as u32,
        0,
    );
    call_f64_2(0x8016_9F80, 3.0, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32);
    call_f64_1(0x8016_80E0, 1.0, (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32);
}

/// Per-frame dispatch between the two Castle Iggy action runners.
///
/// Slot `+0x1C` of the `+0x604` model updates first, then `0x80663290(actor)`
/// selects [`run_twelve_state_actions_80c32800`] when it returns zero and [`run_seven_state_actions_80c331c0`] otherwise.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34220`, address `0x80C34220`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34220_FUN_80c34220.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x604` model.
///
/// # Side effects
/// One model-slot call and one of the two action runners.
///
/// # Safety
/// The model and the actor must be live.
///
/// # Confidence
/// high - the slot, the test and the two translated callees are literal.
pub unsafe fn da_en_boss_koopa_jr_c_execute_state_demo_st(actor: usize) {
    vcall1(
        actor + DEnBossKoopaJrBase::OFFSET_MODEL_604,
        0x1C,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
    );
    if platform::call1(crate::platform::rel(0x8066_3290), actor as u32) == 0 {
        crate::platform::call1(crate::platform::rel(0x80C3_2800usize), actor as u32);
    } else {
        crate::platform::call1(crate::platform::rel(0x80C3_31C0usize), actor as u32);
    }
}

/// Copies the render scale from class slot `+0x418` into the three `+0xDC`
/// scale fields and resets the `+0x770` block.
///
/// Slot `+0x418` returns one `f32` that is stored at `+0xDC`, `+0xE0` and
/// `+0xE4`; slot `+0x424` then applies it. The three words at `+0x770`,
/// `+0x774` and `+0x778` are reset to the `0x80C581D8` constant (`0.0`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34360`, address `0x80C34360`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34360_FUN_80c34360.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x60` class and the scale/field block.
///
/// # Side effects
/// Calls `0x8009CC20`, two virtual slots and writes six fields.
///
/// # Safety
/// The class vtable and the actor storage must be live.
///
/// # Confidence
/// medium - the slot numbers and the field writes are literal; the two slot
/// roles are inferred from the `f32` return and the following apply call.
pub unsafe fn da_en_boss_koopa_jr_c_initialize_state_fumi_hit_rot(actor: usize) {
    platform::call1(0x8009_CC20, actor as u32);
    let scale = vcall_f32_arg1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x418, actor as u32) as f64;
    DBaseActor::at(actor as usize).scale().set_x(scale as f32);
    DBaseActor::at(actor as usize).scale().set_y(scale as f32);
    DBaseActor::at(actor as usize).scale().set_z(scale as f32);
    vcall1(actor + DaEnBossKoopaJrC::OFFSET_VPTR, 0x424, actor as u32);

    let zero = platform::read_u32(crate::platform::rel(0x80C5_81D8));
    DaEnBossKoopaJrC::at(actor).set_unk_770(zero);
    DaEnBossKoopaJrC::at(actor).set_unk_774(zero);
    DaEnBossKoopaJrC::at(actor).set_unk_778(zero);
}

/// Forwards a point to the current partner's `+0x128` handler.
///
/// The partner is resolved with `0x80162D00()` when the selector at `+0x7B0`
/// is nonzero. The three floats are copied to a local block and passed to
/// class slot `+0x128` of the partner.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c339a0`, address `0x80C339A0`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c339a0_FUN_80c339a0.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x7B0` partner selector.
/// * `point` - pointer to three readable words.
///
/// # Side effects
/// One partner lookup and one virtual call.
///
/// # Safety
/// `point + 12` must be readable and the selected partner must be live.
///
/// # Confidence
/// medium - the guard, the copy and the call are literal; the partner lookup
/// is printed without arguments, following [`forward_to_partner_slot128_80c2ef60`].
pub unsafe fn forward_to_partner_slot128_80c339a0(actor: usize, point: usize) {
    let partner = if DEnBossKoopaJrBase::at(actor).base_id() == 0 {
        0
    } else {
        platform::call1(0x8016_2D00, DEnBossKoopaJrBase::at(actor).base_id()) as usize
    };
    if partner != 0 {
        let local = crate::platform::GuestLocal::new( [
            platform::read_u32(point),
            platform::read_u32(point + 4),
            platform::read_u32(point + 8),
        ]);
        vcall2(
            partner + 0x60,
            0x128,
            partner as u32,
            local.as_ptr() as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// Wave 107: the eight truncated exports, recovered from the raw REL text
// ---------------------------------------------------------------------------
//
// Ghidra's C export for these eight entries stops at `halt_baddata()`. For the
// three four-byte thunks and the 28-byte helper the export recovers no
// statement at all, and the four 72-byte bodies lose their tail call. The raw
// REL text is intact, so every body below was decoded from
// `work/rels/d_en_bossNP.rel` (text section 1; file offset `address -
// 0x80C00000`) and every branch target was read from the relocated branch
// field in `work/rels/elf/d_en_bossNP.elf` (REL24 entries in the module-0
// import stream, verified against the `main.dol` exports).
//
// The eight entries are exactly the bucket `0x80C30000` leftovers recorded in
// `docs/COVERAGE_WAVE34_BOSSES.md`; their sizes sum to 328 bytes, matching
// `GAP_REPORT.md`.

/// Spawns actor type `0x12F` with this actor's `+0x788` output record.
///
/// `// observed:` the raw text is `mr r4,r3; li r3,0x12F; addi r5,r4,0x788;
/// li r6,0; li r4,0; li r7,0; b 0x80064610`. The `main.dol` factory
/// `0x80064610` takes five arguments and forwards the first four to
/// `0x8006CA80`, so this is the usual `(id, resource, out, 0, 0)` spawn shape
/// already used by [`crate::game::bases::big_hana_mgr_create_actor_from_sprite`].
///
/// # Original
/// - Ghidra: `FUN_80c32660` at `0x80C32660` (28 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c32660_FUN_80c32660.c`
///
/// # Arguments
/// * `this` - owner actor; only `+0x788` is used.
///
/// # Returns
/// Nothing. The tail branch leaves the callee's `r3` in place.
///
/// # Side effects
/// Calls `0x80064610(0x12F, 0, this + 0x788, 0, 0)`, which builds the actor
/// and writes its output record at `this + 0x788`.
///
/// # Safety
/// `this + 0x788` must be a writable output record accepted by `0x8006CA80`.
///
/// # Confidence
/// high - all seven instructions are literal, and the five-argument callee
/// signature is printed by the `main.dol` export `80064610_FUN_80064610.c`.
pub unsafe fn spawn_actor_12f_80c32660(this: usize) {
    // observed: `li r4,0` overwrites the copied `this` after `r5` is formed,
    // so only `r5` carries the actor-relative record.
    platform::call5(
        0x8006_4610,
        0x12F,
        0,
        (this + DEnBossKoopaJrBase::OFFSET_SPAWN_X) as u32,
        0,
        0,
    );
}

/// Tail-branches to the `main.dol` memory predicate `0x80663290`.
///
/// The raw text is one instruction, `b 0x80663290`, so all argument registers
/// are inherited from the caller. The target is the already translated
/// [`crate::game::bases::da_boss_koopa_jr_demo_check_restart`], which reads no argument register and
/// returns either `0x8042A180` or zero.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_80663290` at `0x80C336F0` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c336f0_thunk_EXT_FUN_80663290.c`
///
/// # Arguments
/// None; the target takes no arguments.
///
/// # Returns
/// `0x8042A180` when `0x80315B98` holds zero, otherwise `0`.
///
/// # Side effects
/// Two reads, both in the target; the thunk itself writes nothing.
///
/// # Safety
/// `0x80315B98` and `0x8042A180` must be readable.
///
/// # Confidence
/// high - the single branch target is exact and the translated target has no
/// parameters, so nothing is lost by calling it directly.
pub unsafe fn da_boss_koopa_jr_demo_check_restart_thunk_80c336f0() -> u32 {
    crate::game::bases::da_boss_koopa_jr_demo_check_restart()
}


/// Allocates and constructs the W8 flying-boss actor.
///
/// `0x801628C0(0xCB8)` returns the new block; on success
/// [`da_en_boss_koopa_jr_c_da_en_boss_koopa_jr_c_c`] initializes it.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c32350`, address `0x80C32350`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c32350_FUN_80c32350.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor in `r3` (the constructor's return), or `0` when allocation
/// fails: the listing returns `r3` untouched after the `bl`.
///
/// # Side effects
/// Allocates `0xCB8` bytes and runs the constructor when allocation succeeds.
///
/// # Safety
/// The allocator and constructor must be valid.
///
/// # Confidence
/// medium - the size and call order are literal; the constructor argument is
/// the allocated block in `r3`.
pub unsafe fn da_en_boss_koopa_jr_c_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xCB8) as usize;
    if this != 0 {
        return platform::in_frame(crate::platform::rel(0x80C3_2380u32), || da_en_boss_koopa_jr_c_da_en_boss_koopa_jr_c_c(this));
    }
    this
}

/// Resolves five `+0x30` links and recurses on the fifth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34ad0`, address `0x80C34AD0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34ad0_FUN_80c34ad0.c`.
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
pub unsafe fn resolve_chain_probe_80c34ad0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c34ad0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C3_4AD0u32), || resolve_chain_probe_80c34ad0(Rec80c34ad0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34bb0`, address `0x80C34BB0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34bb0_FUN_80c34bb0.c`.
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
pub unsafe fn compare_name_suffix_80c34bb0(object: usize, name: usize) -> bool {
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
/// `FUN_80c348f0`, address `0x80C348F0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c348f0_FUN_80c348f0.c`.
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
pub unsafe fn destroy_state_object_80c348f0(this: usize, free_it: i32) -> usize {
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
/// `FUN_80c34950`, address `0x80C34950`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34950_FUN_80c34950.c`.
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
pub unsafe fn destroy_state_object_80c34950(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// --- Larry teardown pair (0x802DCBFC) --------------------------------------
//
// The pair sits immediately before the 0xE98-byte Larry actor factory
// da_en_boss_larry_c_class_init and the Larry constructor init_larry_actor_80c34d90. No C function references
// the two adapters; the Larry ownership is inferred from that layout. Both
// bodies repeat the hidden-r12 forwarder shape and stay `partial`.

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Larry teardown pair; the sibling
/// [`call_interface_slot_24_80c34ca0`] differs only in the hidden `r12` adjustment
/// (`+0x24` there, `+0x18` here). The pair sits immediately
/// before the `0xE98`-byte Larry actor factory [`da_en_boss_larry_c_class_init`] and the Larry
/// constructor [`init_larry_actor_80c34d90`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34c70`, address `0x80C34C70`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34c70_FUN_80c34c70.c`.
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
pub unsafe fn call_interface_slot_18_80c34c70(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the Larry teardown pair; the sibling
/// [`call_interface_slot_18_80c34c70`] differs only in the hidden `r12` adjustment
/// (`+0x18` there, `+0x24` here). The pair sits immediately
/// before the `0xE98`-byte Larry actor factory [`da_en_boss_larry_c_class_init`] and the Larry
/// constructor [`init_larry_actor_80c34d90`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34ca0`, address `0x80C34CA0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34ca0_FUN_80c34ca0.c`.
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
pub unsafe fn call_interface_slot_24_80c34ca0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x80357AB4`.
///
/// `// inferred:` first of the 4-entry 12-byte constant-return run at
/// `0x80C349B0..0x80C349E0`; the previous inventory entry is `FUN_80c34950`
/// at `0x80C34950` (92 bytes); the next is `FUN_80c349c0` at `0x80C349C0` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c349b0` at `0x80C349B0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c349b0_FUN_80c349b0.c`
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
pub unsafe fn return_data_80357ab4_80c349b0() -> u32 {
    0x8035_7AB4
}

/// Returns the opaque state word `0x80357974`.
///
/// `// inferred:` entry 2 of 4 in the 12-byte constant-return run at
/// `0x80C349B0..0x80C349E0` (head: [`return_data_80357ab4_80c349b0`]).
///
/// # Original
/// - Ghidra: `FUN_80c349c0` at `0x80C349C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c349c0_FUN_80c349c0.c`
///
/// # Returns
/// `0x80357974`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. No other single-return export
/// in this module returns this word.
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
pub unsafe fn return_data_80357974_80c349c0() -> u32 {
    0x8035_7974
}

/// Returns the opaque state word `0x803578B4`.
///
/// `// inferred:` entry 3 of 4 in the 12-byte constant-return run at
/// `0x80C349B0..0x80C349E0` (head: [`return_data_80357ab4_80c349b0`]).
///
/// # Original
/// - Ghidra: `FUN_80c349d0` at `0x80C349D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c349d0_FUN_80c349d0.c`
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
pub unsafe fn return_data_803578b4_80c349d0() -> u32 {
    0x8035_78B4
}

/// Returns the opaque state word `0x80357874`.
///
/// `// inferred:` entry 4 of 4 in the 12-byte constant-return run at
/// `0x80C349B0..0x80C349E0` (head: [`return_data_80357ab4_80c349b0`]).
///
/// # Original
/// - Ghidra: `FUN_80c349e0` at `0x80C349E0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c349e0_FUN_80c349e0.c`
///
/// # Returns
/// `0x80357874`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. No other single-return export
/// in this module returns this word.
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
pub unsafe fn return_data_80357874_80c349e0() -> u32 {
    0x8035_7874
}
