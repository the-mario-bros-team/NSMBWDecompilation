//! `daEnBossKoopaJrA_c`: 21 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c2ebe0Slot, Rec80c2feb0Current};
use crate::game::layouts::{DActor, DBaseActor, DEnBoss, DEnBossKoopaJrBase, DaEnBossKoopaJrA};
use crate::game::bosses::*;


/// Initializes the W4 flying-boss actor's vtable and model-name fields.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c2e4d0`, address `0x80C2E4D0`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e4d0_FUN_80c2e4d0.c`.
///
/// # Arguments
/// `this` - actor object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor `0x8009AD30`, writes vtable `0x80C63AA4`, clears
/// the embedded `0x802D7AA0` sub-object and installs `0x80C5A938` there, then
/// stores the `g3d/W4_Fly_Boss.brres` string and its two name fields.
///
/// # Safety
/// `this` must be a valid actor with the fields through `+0xC60`.
///
/// # Confidence
/// high - constructor shape and strings are exact; class role is inferred.
pub unsafe fn da_en_boss_koopa_jr_a_da_en_boss_koopa_jr_a_c(this: usize) -> usize {
    platform::call1(0x8009_AD30, this as u32);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x80C6_3AA4));
    platform::call1(0x802D_7AA0, (this + DaEnBossKoopaJrA::OFFSET_EFFECT) as u32);
    DaEnBossKoopaJrA::at(this).set_effect(crate::platform::rel(0x80C5_A938));
    DEnBossKoopaJrBase::at(this).set_unk_6a8(crate::platform::rel(0x80C6_3A38));
    DEnBossKoopaJrBase::at(this).set_unk_6ac(crate::platform::rel(0x80C6_3A50));
    DEnBossKoopaJrBase::at(this).set_tex_srt_name(crate::platform::rel(0x80C6_3A50));
    DEnBossKoopaJrBase::at(this).set_clr_anim_name(0);
    this
}

/// Six-state action runner: jump start, jump loop, jump attack, landing,
/// damage reaction and end.
///
/// The state machine is driven by the counter at `+0x360`. Clips names observed
/// in the export: `jump_st`, `jumpA`, `jump_ed` and `clown_damage_up`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c2f0c0`, address `0x80C2F0C0`, size 1,352 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2f0c0_FUN_80c2f0c0.c`.
///
/// # Arguments
/// * `actor` - actor instance with the fields documented in the module's
///   action-runner data model.
///
/// # Side effects
/// Per frame: updates the model vtable slot `+0x1C`, applies gravity/velocity
/// to `+0xE8/+0xEC`, plays clips through `0x801651F0`/`0x80169F80`, changes the
/// meshes through `0x8016A0F0`, and increments the state counter.
///
/// # Safety
/// `actor` must be a live actor whose vtable fields and model/animation objects
/// are initialized.
///
/// # Confidence
/// medium - every store, branch and constant address is exact; the C export was
/// compiled from paired-single code and the motion constants are read from
/// memory because their numeric values are not in the export.
pub unsafe fn da_en_boss_koopa_jr_a_execute_state_demo_st(actor: usize) {
    let a = actor as u32;
    let model = actor + DEnBossKoopaJrBase::OFFSET_MODEL_604;
    let anim = actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM;
    let root = actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600;

    // observed: per-frame virtual model update before the state dispatch.
    vcall1(model, 0x1C, model as u32);

    match DActor::at(actor).action_state() as i32 {
        1 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7F74)));
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_3A64)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    0,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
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
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7F74)));
            }
            let index = DActor::at(actor as usize).facing() as usize;
            // observed: 0x8042C1A4 is a signed-halfword table selected by the
            // byte at +0x348; the table's meaning is unknown.
            let angle = read_i16(0x8042_C1A4 + index * 2) as i32;
            if platform::call3(0x8015_F4F0, a + 0x102, angle as u32, 0xA00) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_3A70)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
                    anim as u32,
                );
                DActor::at(actor).set_action_state(3);
            }
        }
        3 => {
            platform::call1(0x8006_CDE0, a);
            platform::call1(0x8009_55F0, a);
            if platform::call1(0x8007_2BC0, a + 0x1EC) != 0 {
                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7F74)));
            }
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_3A78)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
                    anim as u32,
                );

                DBaseActor::at(actor as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_7F40)));
                let holder = vcall1(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0x3F4, a);
                let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
                platform::call2(
                    0x800A_4270,
                    target.as_mut_ptr() as u32,
                    holder,
                );
                // observed: the export adds DAT_80c57f4c to the target x.
                let target_x = target[0] + platform::read_f32(crate::platform::rel(0x80C5_7F4C));
                let target_y = target[1];

                let floor = platform::read_f32(crate::platform::rel(0x80C5_7F74));
                let step = platform::read_f32(crate::platform::rel(0x80C5_7F84));
                DaEnBossKoopaJrA::at(actor).set_flight_time(floor);
                let mut velocity = DBaseActor::at(actor as usize).speed().y();
                let mut y = DBaseActor::at(actor as usize).pos().y();
                while target_y <= y || floor <= velocity {
                    velocity += DBaseActor::at(actor as usize).gravity();
                    y += velocity;
                    let elapsed = DaEnBossKoopaJrA::at(actor).flight_time() + step;
                    DaEnBossKoopaJrA::at(actor).set_flight_time(elapsed);
                }
                DBaseActor::at(actor as usize).speed().set_x((target_x - DBaseActor::at(actor as usize).pos().x())
                        / DaEnBossKoopaJrA::at(actor).flight_time());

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

            let holder = vcall1(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0x3F4, a);
            let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(0x800A_4270, target.as_mut_ptr() as u32, holder);
            if DBaseActor::at(actor as usize).pos().y() < target[1]
                && DBaseActor::at(actor as usize).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_7F74))
            {
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_3A80)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
                    anim as u32,
                );

                let floor = platform::read_f32(crate::platform::rel(0x80C5_7F74));
                DBaseActor::at(actor as usize).speed().set_x(floor);
                DBaseActor::at(actor as usize).speed().set_y(floor);
                DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(target[0].to_bits()));
                DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(target[1].to_bits()));
                DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(target[2].to_bits()));
                platform::call3(0x8016_A0F0, model as u32, 1, 1);
                DEnBossKoopaJrBase::at(actor).set_unk_7ac(1);

                let holder = vcall1(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0x3F4, a);
                vcall2((holder as usize) + 0x60, 0xD4, holder, 0x8035_7E1C);
                DActor::at(actor).set_action_state(5);
            }
        }
        5 => {
            let holder = vcall1(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0x3F4, a);
            if platform::call1(0x8016_9020, holder + 0x584) != 0 {
                platform::call3(0x8016_A0F0, model as u32, 1, 0);
                let mut clip = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, root as u32, crate::platform::rel(0x80C6_3A88)));
                platform::call4(
                    0x8016_51F0,
                    anim as u32,
                    model as u32,
                    (clip.as_mut_ptr() as *mut u32) as u32,
                    1,
                );
                call_f64_2(
                    0x8016_9F80,
                    platform::read_f32(crate::platform::rel(0x80C5_7F74)) as f64,
                    model as u32,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_80E0,
                    platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
                    anim as u32,
                );
                call_f64_1(
                    0x8016_8FE0,
                    platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
                    anim as u32,
                );
                DActor::at(actor as usize).set_facing(1);
                // observed: the 16-bit selector is copied from 0x8042C1A6.
                DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A6)) as i16);
                platform::call2(0x8009_BFD0, a, 0);
                DActor::at(actor).set_action_state(6);
            }
        }
        6 => {
            if platform::call1(0x8016_9020, anim as u32) != 0 {
                DActor::at(actor).set_action_state(7);
                vcall2(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0xD4, a, crate::platform::rel(0x80C6_F374));
            }
        }
        _ => {}
    }
}

/// State entry that binds the `prov` clip and starts the `0x4E3` controller
/// clip.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2efe0`, address `0x80C2EFE0`, size 200 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2efe0_FUN_80c2efe0.c`.
///
/// # Arguments
/// * `actor` - fly-boss actor with model `+0x604`, animation `+0x644`, class
///   vtable `+0x60`, facing byte `+0x348` and animation controller `+0x544`.
///
/// # Side effects
/// Binds `prov` (`0x80C63A5C`) with blend `0x80C57FCC` and rate `0x80C57F84`,
/// derives the facing from `0x80096240(actor, actor + 0xAC)`, selects the
/// 16-bit turn direction from the table at `0x8042C1A4`, writes vertical speed
/// `0x8042C230`, plays controller clip `0x4E3` and advances to state 1.
///
/// # Safety
/// The model/animation objects and the facing helper inputs must be valid.
///
/// # Confidence
/// high - the clip name table, both constants and the state write are literal.
pub unsafe fn da_en_boss_koopa_jr_a_initialize_state_demo_st(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnBossKoopaJrBase::OFFSET_RES_FILE_600) as u32,
        crate::platform::rel(0x80C6_3A5C), // observed: "prov"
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
        platform::read_f32(crate::platform::rel(0x80C5_7FCC)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_7F84)) as f64,
        (actor + DEnBossKoopaJrBase::OFFSET_CHR_ANIM) as u32,
    );

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);
    DBaseActor::at(actor as usize).angle().set_y((platform::read_u16(0x8042_C1A4 + side as usize * 2)) as i16);
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(0x8042_C230)));
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4E3, 0);
    DActor::at(actor as usize).set_action_state(1);
}

// ---------------------------------------------------------------------------
// Wave 15 - state entries, per-frame handlers and facing helpers
// (0x80C2E5C0..0x80C53C60)
// ---------------------------------------------------------------------------

/// State entry that seeds the flight position, side byte and horizontal speeds.
///
/// Clears the three speeds at `+0xDC`, records the facing/side byte at
/// `+0x348`, clears the nine wing positions `+0xC3C..+0xC5C`, initializes the
/// collision sphere at `+0x148`, sets the model state `3`, derives the
/// reference position `+0x788`/`+0x78C` and the horizontal position `+0xAC`
/// from the model position, and spawns the three companion pieces.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e5c0`, address `0x80C2E5C0`, size 352 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e5c0_FUN_80c2e5c0.c`.
///
/// # Arguments
/// * `actor` - fly-boss actor with model at `+0x604`.
///
/// # Returns
/// `1` (the export always returns one).
///
/// # Side effects
/// Nine wing stores, the collision initialization `0x8008C3E0`, the model
/// state call `0x8000D660`, three spawner calls and one effect registration.
///
/// # Safety
/// `actor` must be a live fly-boss object.
///
/// # Confidence
/// high - every constant was read from the named analysis-image word; the
/// three `spawn_companion_object_80c2e8d0`/`seed_spawn_table_80c2e980`/`spawn_seven_actor_row_80c2eac0` callees are untranslated but
/// are called at their original addresses.
pub unsafe fn seed_flight_state_80c2e5c0(actor: usize) -> i32 {
    platform::call1(0x8009_B400, actor as u32);
    let one_point_two_five = platform::read_f32(crate::platform::rel(0x80C5_7F34));
    DBaseActor::at(actor as usize).scale().set_x(one_point_two_five);
    DBaseActor::at(actor as usize).scale().set_y(one_point_two_five);
    DBaseActor::at(actor as usize).scale().set_z(one_point_two_five);

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    DActor::at(actor as usize).set_facing(side as u8);

    let zero = platform::read_f32(crate::platform::rel(0x80C5_7F74));
    DaEnBossKoopaJrA::at(actor).set_unk_c44(zero);
    DaEnBossKoopaJrA::at(actor).set_unk_c40(zero);
    DaEnBossKoopaJrA::at(actor).set_unk_c3c(zero);
    DaEnBossKoopaJrA::at(actor).set_dir_z(zero);
    DaEnBossKoopaJrA::at(actor).set_dir_y(zero);
    DaEnBossKoopaJrA::at(actor).set_dir_x(zero);
    DaEnBossKoopaJrA::at(actor).set_far_z(zero);
    DaEnBossKoopaJrA::at(actor).set_far_y(zero);
    DaEnBossKoopaJrA::at(actor).set_far_x(zero);

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C6_3A14),
    );
    DActor::at(actor as usize).cc().set_unk_9e(0);
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);
    platform::call3(0x8000_D660, (actor + DEnBossKoopaJrBase::OFFSET_MODEL_604) as u32, 3, 0);

    let reference_x = DaEnBossKoopaJrA::at(actor).unk_77c() - platform::read_f32(crate::platform::rel(0x80C5_7F78));
    let ahead = platform::read_f32(crate::platform::rel(0x80C5_7F80)) * platform::read_f32(crate::platform::rel(0x80C5_7F58));
    let reference_z = platform::read_f32(crate::platform::rel(0x80C5_7F7C)) + DaEnBossKoopaJrA::at(actor).unk_780();
    DEnBossKoopaJrBase::at(actor).set_spawn_x(reference_x);
    DaEnBossKoopaJrA::at(actor).set_unk_78c(reference_z);
    DBaseActor::at(actor as usize).pos().set_x(reference_x + ahead);
    DaEnBossKoopaJrA::at(actor).set_unk_7a0(DaEnBossKoopaJrA::at(actor).unk_780());
    DaEnBossKoopaJrA::at(actor).set_flight_time(platform::read_f32(crate::platform::rel(0x80C5_7F84)));

    platform::call1(crate::platform::rel(0x80C2_E8D0), actor as u32);
    platform::call1(crate::platform::rel(0x80C2_E980), actor as u32);
    platform::call1(crate::platform::rel(0x80C2_EAC0), actor as u32);
    platform::call6(
        0x8006_4680,
        0x136,
        actor as u32,
        0,
        (actor + DEnBossKoopaJrBase::OFFSET_SPAWN_X) as u32,
        0,
        0,
    );
    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_7F08),
        crate::platform::rel(0x80C5_7EF8),
        crate::platform::rel(0x80C5_7F18),
    );
    DEnBossKoopaJrBase::at(actor).set_unk_7ac(0);
    1
}

/// Projects a model-space point into world space and refreshes the three
/// cached positions at `+0xC48/+0xC4C/+0xC50`.
///
/// The body asks `0x80168180` for the current transformation of the model at
/// `+0x604`, transforms the caller's point with `0x8016F130`, stores the three
/// result components, calls `0x80170980` on them, then writes the caller's
/// point plus an 8-unit forward offset and a 100-unit far marker:
/// `+0xC54/+0xC58/+0xC5C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2edc0`, address `0x80C2EDC0`, size 292 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2edc0_FUN_80c2edc0.c`.
///
/// # Arguments
/// * `point` - pointer to three `f32` values, updated in place by the body.
/// * `actor` - actor with model `+0x604`.
///
/// # Side effects
/// Writes 3 floats through `point`, six actor fields, and calls three
/// `main.dol` matrix helpers.
///
/// # Safety
/// `point` must point to three writable floats and `actor + 0x604` must be a
/// live model object.
///
/// # Confidence
/// high - the 16-byte stride of the temporary vectors was verified in the
/// disassembly; the field offsets and constants are literal.
pub unsafe fn project_point_cache_80c2edc0(point: usize, actor: usize) {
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
    DaEnBossKoopaJrA::at(actor).set_dir_x(x);
    DaEnBossKoopaJrA::at(actor).set_dir_y(y);
    DaEnBossKoopaJrA::at(actor).set_dir_z(z);
    platform::call1(0x8017_0980, (actor + DaEnBossKoopaJrA::OFFSET_DIR_X) as u32);
    // observed: the listing reloads +0xC48..+0xC50 after 0x80170980 rewrites
    // them in place (normalised).
    let x = DaEnBossKoopaJrA::at(actor).dir_x();
    let y = DaEnBossKoopaJrA::at(actor).dir_y();
    let z = DaEnBossKoopaJrA::at(actor).dir_z();

    let near = platform::read_f32(crate::platform::rel(0x80C5_7F50));
    let far = platform::read_f32(crate::platform::rel(0x80C5_7FC8));
    let base_z = platform::read_f32(crate::platform::rel(0x80C5_7FC4));
    let near_x = platform::read_f32(point) + x * near;
    let near_y = platform::read_f32(point + 4) + y * near;
    platform::write_f32(point, near_x);
    platform::write_f32(point + 4, near_y);
    platform::write_f32(point + 8, base_z);
    DaEnBossKoopaJrA::at(actor).set_far_x(near_x + x * far);
    DaEnBossKoopaJrA::at(actor).set_far_y(near_y + y * far);
    DaEnBossKoopaJrA::at(actor).set_far_z(base_z + z * far);
}

/// Spawns the `0x128` companion object and places it above the actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e8d0`, address `0x80C2E8D0`, size 168 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e8d0_FUN_80c2e8d0.c`.
///
/// # Arguments
/// * `actor` - flying boss with the reference position `+0x788`/`+0x78C`
///   and the height `+0x7A0`.
///
/// # Side effects
/// Spawns type `0x128` at `(x, y, 3064)`, stores it at `+0x7A8`, writes the
/// owner word `+0x738`, and derives its `+0xB0` height from the result of
/// class slots `+0x3F4` and `+0x314` with the `0.7` constant at
/// `0x80C57F8C`.
///
/// # Safety
/// `actor` must be live and both class slots must return objects.
///
/// # Confidence
/// medium - the export drops the receiver argument of slot `+0x314`; the
/// translation passes the object returned by slot `+0x3F4`, by convention.
pub unsafe fn spawn_companion_object_80c2e8d0(actor: usize) {
    // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    point[0] = DEnBossKoopaJrBase::at(actor).spawn_x().to_bits();
    point[1] = DaEnBossKoopaJrA::at(actor).unk_78c().to_bits();
    point[2] = platform::read_u32(crate::platform::rel(0x80C5_7F88));

    let partner = platform::call6(
        0x8006_4680,
        0x128,
        actor as u32,
        0,
        point.as_ptr() as u32,
        0,
        0,
    ) as usize;
    DEnBossKoopaJrBase::at(actor).set_partner(partner as u32);
    DBaseActor::at(partner).set_unk_738(actor as u32);

    let owner = class_call1(actor, 0x3F4, actor as u32) as usize;
    // observed: slot +0x314 returns f32 and is called without a printed
    // argument; the receiver is passed by convention.
    let value = vcall_f32_arg1(owner + DActor::OFFSET_VPTR, 0x314, owner as u32) as f64;
    let scale = platform::read_f32(crate::platform::rel(0x80C5_7F8C)) as f64;
    DBaseActor::at(partner).pos().set_y(DaEnBossKoopaJrA::at(actor).unk_7a0() + (scale * value) as f32);
}

/// Seeds the module-global `0x19D` spawn table and emits its rows.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e980`, address `0x80C2E980`, size 312 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e980_FUN_80c2e980.c`.
///
/// # Arguments
/// * `actor` - flying boss whose `+0x788`/`+0x78C` position anchors the rows.
///
/// # Side effects
/// On the first call (`0x80C6F428 == 0`) fills four 3-float rows at
/// `0x80C6F430`:
/// `(x-184, z-112, 500)`, `(x+184, z-112, 500)`, `(x-208, z-112, 500)`,
/// `(x+208, z-112, 500)`, then sets the flag. Spawns `0x19D` once per row;
/// the row count comes from the four-word table at `0x80C57F90`
/// (`2, 2, 3, 4`) indexed by the value returned from `0x8005FEF0`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `actor` must be live. `0x8005FEF0` is expected to return `1..=4`, the
/// range the original indexes without a bounds check.
///
/// # Confidence
/// high - every table word and store is quoted from the analysis image; the
/// `0x8005FEF0` role is unknown but its index use is literal.
pub unsafe fn seed_spawn_table_80c2e980(actor: usize) {
    let players = call0_ret(0x8005_FEF0);
    let x = DEnBossKoopaJrBase::at(actor).spawn_x();
    let z = DaEnBossKoopaJrA::at(actor).unk_78c();
    let center_offset = platform::read_f32(crate::platform::rel(0x80C5_7FA0)); // 184
    let outer_offset = platform::read_f32(crate::platform::rel(0x80C5_7FA8)); // 208
    let below = platform::read_f32(crate::platform::rel(0x80C5_7F7C)); // 112
    let height = platform::read_f32(crate::platform::rel(0x80C5_7FA4)); // 500

    if platform::read_u8(crate::platform::rel(0x80C6_F428)) == 0 {
        platform::write_f32(crate::platform::rel(0x80C6_F434), z - below);
        platform::write_f32(crate::platform::rel(0x80C6_F430), x - center_offset);
        platform::write_f32(crate::platform::rel(0x80C6_F448), x - outer_offset);
        platform::write_f32(crate::platform::rel(0x80C6_F43C), center_offset + x);
        platform::write_f32(crate::platform::rel(0x80C6_F454), outer_offset + x);
        platform::write_f32(crate::platform::rel(0x80C6_F438), height);
        platform::write_f32(crate::platform::rel(0x80C6_F444), height);
        platform::write_f32(crate::platform::rel(0x80C6_F450), height);
        platform::write_f32(crate::platform::rel(0x80C6_F45C), height);
        platform::write_u8(crate::platform::rel(0x80C6_F428), 1);
        platform::write_f32(crate::platform::rel(0x80C6_F440), z - below);
        platform::write_f32(crate::platform::rel(0x80C6_F44C), z - below);
        platform::write_f32(crate::platform::rel(0x80C6_F458), z - below);
    }

    let counts = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(crate::platform::rel(0x80C5_7F90)),
        platform::read_u32(crate::platform::rel(0x80C5_7F94)),
        platform::read_u32(crate::platform::rel(0x80C5_7F98)),
        platform::read_u32(crate::platform::rel(0x80C5_7F9C)),
    ]);
    let offset = (players as u32).wrapping_sub(1) << 2;
    let row_count = platform::read_i32((counts.as_ptr() as u32).wrapping_add(offset) as usize);
    let mut i = 0i32;
    while i < row_count {
        platform::call6(
            0x8006_4680,
            0x19D,
            actor as u32,
            0,
            (crate::platform::rel(0x80C6_F430) + i as usize * 0x0C) as u32,
            0,
            0,
        );
        i += 1;
    }
}

/// Spawns a seven-object arc of `0x12C` objects into `+0xD78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2eac0`, address `0x80C2EAC0`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2eac0_FUN_80c2eac0.c`.
///
/// # Arguments
/// * `actor` - first flying boss with `+0x788`/`+0x78C` reference position.
///
/// # Side effects
/// Seven spawns of type `300` (`0x12C`) at
/// `(32 + (x-224) + 64*i, z-120, 0)`; each result is stored at
/// `+0xD78 + i*4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the export's GQR/`ldexpf` preamble is compiler bookkeeping; the
/// arithmetic and the seven stores are literal.
pub unsafe fn spawn_seven_actor_row_80c2eac0(actor: usize) {
    // observed: the CONCAT44 conversion reduces to `i as f64`; see the
    // section header.
    let step = platform::read_f32(crate::platform::rel(0x80C5_7FAC)); // 64
    let start = step * platform::read_f32(crate::platform::rel(0x80C5_7FB0)); // 32
    let y = DaEnBossKoopaJrA::at(actor).unk_78c() - platform::read_f32(crate::platform::rel(0x80C5_7F78));
    let z = platform::read_f32(crate::platform::rel(0x80C5_7F74)); // 0

    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    point[1] = y.to_bits();
    point[2] = z.to_bits();

    let mut i = 0u32;
    loop {
        // observed: x is reloaded each pass and summed as
        // `start + ((x - 224) + 64 * i)` (two `fadds`, in that order).
        let base_x = DEnBossKoopaJrBase::at(actor).spawn_x() - platform::read_f32(crate::platform::rel(0x80C5_7FB4));
        point[0] = (start + (base_x + step * i as f32)).to_bits();
        let spawned = platform::call5(0x8006_4610, 300, 0, point.as_ptr() as u32, 0, 0);
        platform::write_u32(actor + DaEnBossKoopaJrA::OFFSET_UNK_D78 + i as usize * 4, spawned);
        i += 1;
        if i >= 7 {
            break;
        }
    }
}

/// Re-reads the actor position from class slot `+0x3F4` and runs the base
/// frame update.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e720`, address `0x80C2E720`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e720_FUN_80c2e720.c`.
///
/// # Arguments
/// * `actor` - actor with the position-source flag at `+0x7AC` and the class
///   vtable at `+0x60`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// When `+0x7AC` is non-zero: calls class slot `+0x3F4`, converts its result
/// with `0x800A4270`, and writes the three output words to `+0xAC/+0xB0/+0xB4`.
/// Then calls `0x8009B540(actor)`.
///
/// # Safety
/// `actor` must be live; the slot result and the `0x800A4270` output buffer
/// must be readable/writable.
///
/// # Confidence
/// medium - the two helpers are unnamed; their argument shapes, the guard and
/// all six stores come directly from the export.
pub unsafe fn da_en_boss_koopa_jr_a_execute(actor: usize) -> u32 {
    if (DEnBossKoopaJrBase::at(actor).unk_7ac() as u32) != 0 {
        let source = vcall1(actor + DaEnBossKoopaJrA::OFFSET_VPTR, 0x3F4, actor as u32);
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(0x800A_4270, position.as_mut_ptr() as u32, source);
        DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(position[0]));
        DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(position[1]));
        DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(position[2]));
    }
    platform::call1(0x8009_B540, actor as u32);
    1
}

/// Destructor for the `0xC60` controller object.
///
/// Releases the controller at `+0xC60` with `0x802D7B20(ptr, 0)`, runs the
/// base teardown `0x8009AF40(ptr, 0)` and, when `free_it` is positive, frees
/// the block with `0x80162920`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e550`, address `0x80C2E550`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e550_FUN_80c2e550.c`.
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
pub unsafe fn da_en_boss_koopa_jr_a_destruct(this: usize, free_it: i32) -> usize {
    if this != 0 {
        // observed: `param_1 + 0xc60 != 0` is always true; kept as printed.
        if this + DaEnBossKoopaJrA::OFFSET_EFFECT != 0 {
            platform::call2(0x802D_7B20, (this + DaEnBossKoopaJrA::OFFSET_EFFECT) as u32, 0);
        }
        platform::call2(0x8009_AF40, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Forwards a point to the `+0x128` handler of the current partner.
///
/// The partner is `0x80162D00()` when `+0x7B0` is nonzero. The three-float
/// point is copied to a stack block and handed to class slot `+0x128` on the
/// partner object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2ef60`, address `0x80C2EF60`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2ef60_FUN_80c2ef60.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x7B0` partner selector.
/// * `point` - pointer to three readable floats.
///
/// # Side effects
/// One `0x80162D00` lookup and one virtual call through slot `+0x128`.
///
/// # Safety
/// `point + 12` must be readable and the selected partner must be live.
///
/// # Confidence
/// medium - the guard, the copy and the call are literal; `0x80162D00` is
/// printed without arguments.
pub unsafe fn forward_to_partner_slot128_80c2ef60(actor: usize, point: usize) {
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

/// Advances seven effect slots by a fixed time step.
///
/// The manager is the incoming `r3`. The body starts at
/// `manager + 0x18 + 0xD78` and walks backwards in four-byte strides, so the
/// seven handles are `manager + 0xD90, +0xD8C, ... +0xD78`. Each handle is sent
/// to `0x80683870` with an accumulating progress value and a `0`/`1` parity
/// toggle. The progress starts at `0` and grows by `5.0` (0x80C57F54) per
/// iteration.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2ebe0`, address `0x80C2EBE0`, size 184 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2ebe0_FUN_80c2ebe0.c`.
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
/// high - the loop count (`6` down to `0`, seven bodies), stride, offsets and
/// both constants are literal. The export's GQR/`ldexpf` blocks are
/// paired-single register noise and are not translated.
pub unsafe fn notify_seven_spawned_actors_80c2ebe0(manager: usize) {
    let bias = read_f64(crate::platform::rel(0x80C5_7FB8));
    let step = platform::read_f32(crate::platform::rel(0x80C5_7F54)) as f64;
    let mut slot = manager + 0x18;
    let mut progress = 0u32;
    let mut parity = 0u32;
    let mut remaining = 6i32;
    loop {
        platform::call3(
            crate::platform::rel(0x8068_3870),
            Rec80c2ebe0Slot::at(slot).unk_d78(),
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


/// Allocates and constructs the W4 flying-boss actor.
///
/// `0x801628C0(0xD98)` returns the new block; on success
/// [`da_en_boss_koopa_jr_a_da_en_boss_koopa_jr_a_c`] initializes it.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2e490`, address `0x80C2E490`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2e490_FUN_80c2e490.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor in `r3` (the constructor's return), or `0` when allocation
/// fails: the listing returns `r3` untouched after the `bl`.
///
/// # Side effects
/// Allocates `0xD98` bytes and runs the constructor when allocation succeeds.
///
/// # Safety
/// The allocator and constructor must be valid.
///
/// # Confidence
/// medium - the size and call order are literal; the export drops the
/// constructor argument, which is the allocated block in `r3`.
pub unsafe fn da_en_boss_koopa_jr_a_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xD98) as usize;
    if this != 0 {
        return platform::in_frame(crate::platform::rel(0x80C2_E4D0u32), || da_en_boss_koopa_jr_a_da_en_boss_koopa_jr_a_c(this));
    }
    this
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2feb0`, address `0x80C2FEB0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2feb0_FUN_80c2feb0.c`.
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
pub unsafe fn resolve_chain_probe_80c2feb0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c2feb0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_FEB0u32), || resolve_chain_probe_80c2feb0(Rec80c2feb0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2ff90`, address `0x80C2FF90`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2ff90_FUN_80c2ff90.c`.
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
pub unsafe fn compare_name_suffix_80c2ff90(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2fcf0`, address `0x80C2FCF0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2fcf0_FUN_80c2fcf0.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c2fcf0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c2fd50`, address `0x80C2FD50`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c2fd50_FUN_80c2fd50.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c2fd50(this: usize, free_it: i32) -> usize {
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
/// `// inferred:` first half of the W6 flying-boss destructor pair; it sits
/// immediately before the `0xD78`-allocation factory [`da_en_boss_koopa_jr_b_c_class_init`] and the W6
/// constructor [`da_en_boss_koopa_jr_b_da_en_boss_koopa_jr_b_c`]. The sibling [`call_interface_slot_24_80c30080`] differs only in
/// the hidden `r12` adjustment (`+0x24` there, `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30050`, address `0x80C30050`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30050_FUN_80c30050.c`.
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
pub unsafe fn call_interface_slot_18_80c30050(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the W6 flying-boss destructor pair; it sits
/// immediately before the `0xD78`-allocation factory [`da_en_boss_koopa_jr_b_c_class_init`] and the W6
/// constructor [`da_en_boss_koopa_jr_b_da_en_boss_koopa_jr_b_c`]. The sibling [`call_interface_slot_18_80c30050`] differs only in
/// the hidden `r12` adjustment (`+0x18` there, `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c30080`, address `0x80C30080`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c30080_FUN_80c30080.c`.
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
pub unsafe fn call_interface_slot_24_80c30080(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x80357AB4`.
///
/// `// inferred:` first of two adjacent factories. [`clear_object_80c2fd50`] ends
/// immediately before it and [`resolve_chain_probe_80c2feb0`] starts `0xF0` bytes after the
/// pair. No caller or module relocation names the slot.
///
/// # Original
/// - Ghidra: `FUN_80c2fdb0` at `0x80C2FDB0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2fdb0_FUN_80c2fdb0.c`
///
/// # Returns
/// `0x80357AB4`, an opaque `main.dol`-range word the export never
/// dereferences.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the 12-byte size matches
/// `functions.tsv`.
pub unsafe fn return_data_80357ab4_80c2fdb0() -> u32 {
    0x8035_7AB4
}

/// Returns the opaque state word `0x803578B4`.
///
/// `// inferred:` second of the two adjacent factories that start at
/// [`return_data_80357ab4_80c2fdb0`]. The next function is [`resolve_chain_probe_80c2feb0`], `0xF0` bytes later.
///
/// # Original
/// - Ghidra: `FUN_80c2fdc0` at `0x80C2FDC0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c2fdc0_FUN_80c2fdc0.c`
///
/// # Returns
/// `0x803578B4`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803578b4_80c2fdc0() -> u32 {
    0x8035_78B4
}
