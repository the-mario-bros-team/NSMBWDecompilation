//! `daEnBossWendy_c`: 37 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c4b0e0Current, Rec80c4f1a0Current, RecDaEnBossWendyInitializeStateDemoFallEdCamera, RecGlobal80429d40};
use crate::bosses::boss::{actor_method, object_method};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossWendy};
use crate::game::bosses::*;


/// Binds the `damage` clip to the model and the damage-animation object and
/// resets the motion fields to enter the hurt state.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4d1c0`, address `0x80C4D1C0`, size 320 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4d1c0_FUN_80c4d1c0.c`.
///
/// # Arguments
/// * `actor` - actor with the name source at `+0x600`, the model at `+0x604`,
///   the main animation at `+0x644`, the damage animation at `+0x6AC` and the
///   class vtable at `+0x60`.
///
/// # Side effects
/// Binds the clip named at `0x80C6AB78` twice (main and damage object), sets
/// blend/rate from `0x80C58F78`/`0x80C58F74`, clears `+0x432`, zeros the
/// speeds, stores the side from `0x80096240` at `+0x348`, writes the heading
/// from the `0x8042C1A4` table to `+0x102`, sets `+0x794 = 1`, and calls the
/// `+0x598` slot.
///
/// # Safety
/// The model/animation objects and the class slots must be valid.
///
/// # Confidence
/// high - the clip name, dual bind sequence, table and offsets are literal.
pub unsafe fn da_en_boss_wendy_initialize_state_die_fumi(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_AB78));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let damage = platform::call2(0x8023_A200, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_AB78));
    let mut damage_word = crate::platform::GuestLocal::new( [damage]);
    DaEnBossWendy::at(actor).set_unk_6a8(damage);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        damage_word.as_mut_ptr() as u32,
        0,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossWendy::OFFSET_VPTR, 0x98, actor as u32);

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8F78));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8FF0))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));

    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);
    let heading = read_i16(0x8042_C1A4 + side as usize * 2);
    DBaseActor::at(actor as usize).angle().set_y((heading as u16) as i16);
    DaEnBossWendy::at(actor).set_unk_794(1);
    vcall1(actor + DaEnBossWendy::OFFSET_VPTR, 0x598, actor as u32);
}

/// Enters the `demo_escapeA2` clip, clears the velocity and sets state 1.
///
/// The clip name `0x80C6AC0C` (`demo_escapeA2`) is fetched with `0x8023A0B0`,
/// bound with `0x801651F0`, and blended with the constants at `0x80C58F78`
/// (0.0) and `0x80C58F74` (1.0). The same name feeds the secondary animation at
/// `+0x6AC` through `0x8023A200`/`0x80166BD0`/`0x80166F10`. The three velocity
/// words `+0xE8/+0xEC/+0xF0` are cleared, class slot `+0x550` receives 1.0 and
/// the actor, controller slot `+0x30` receives clip `0x558` and the signed
/// halfword at `+0x5F0`, and the global at `0x80429D40 + 0x18` gets `+0x3D4 = 1`
/// when non-null. Class slot `+0x59C` runs last, then the vertical speed is set
/// to `0x80C58FF8` (-160.0) and the state counter `+0x360` to 1.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4d570`, address `0x80C4D570`, size 344 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4d570_FUN_80c4d570.c`.
///
/// # Arguments
/// * `actor` - boss actor with the animation, controller and velocity fields
///   named above.
///
/// # Side effects
/// Two clip binds, six animation/blend calls, two class-slot calls, one
/// controller call, one optional global write and six state writes.
///
/// # Safety
/// The model, animation and controller objects must be initialized and the
/// string at `0x80C6AC0C` must be a valid clip name.
///
/// # Confidence
/// high - every offset, constant and string address is literal.
pub unsafe fn da_en_boss_wendy_initialize_state_demo_fall_ed(actor: usize) {
    let mut primary_clip = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_AC0C),
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        primary_clip.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let mut secondary_clip = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_AC0C),
    )]);
    DaEnBossWendy::at(actor).set_unk_6a8(secondary_clip[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        secondary_clip.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );

    let zero_velocity = platform::read_u32(crate::platform::rel(0x80C5_8F78));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(zero_velocity));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(zero_velocity));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(zero_velocity));

    let impulse = actor_method(actor, 0x550);
    call_f64_1(
        impulse,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64,
        actor as u32,
    );
    vcall4(
        actor + DEnBoss::OFFSET_SOUND,
        0x30,
        (actor + DEnBoss::OFFSET_SOUND) as u32,
        0x558,
        (DEnBoss::at(actor).unk_5f0() as i16) as i32 as u32,
        0,
    );

    let manager = platform::read_u32(0x8042_9D40) as usize;
    let camera = RecGlobal80429d40::at(manager).unk_18() as usize;
    if camera != 0 {
        RecDaEnBossWendyInitializeStateDemoFallEdCamera::at(camera).set_unk_3d4(1);
    }

    let class_fn = actor_method(actor, 0x59C);
    platform::call1(class_fn, actor as u32);
    DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8FF8))));
    DActor::at(actor).set_action_state(1);
}

/// Starts the `jumpA` animation and derives the launch speeds.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b9f0`, address `0x80C4B9F0`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b9f0_FUN_80c4b9f0.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604`, animation `+0x6AC`, animation
///   table `+0x754`, side byte `+0x348` and speed fields `+0xE8/+0xEC`.
///
/// # Side effects
/// Looks up clip `jumpA` (`0x80C6ABB0`) with `0x8023A200`, binds it through
/// `0x80166BD0`, applies the `0.0`/`1.0` blend values with `0x80169F80` and
/// `0x80166F10`, calls `0x800AB9F0`, chooses one of the two speed pairs at
/// `+0x14`/`+0x24` of the `+0x754` table from the two controller flags, and
/// writes `+0xEC/+0xE8` scaled by the signed side table at `0x8042C1A0` and
/// class slot `+0x620`.
///
/// # Safety
/// `actor` must be live, the animation/model objects initialized, and the
/// `+0x754` table must hold at least two 2-float entries.
///
/// # Confidence
/// high - the clip name, the two flags, the table offsets and the side scale
/// are literal; only the gameplay meaning of the table is inferred.
pub unsafe fn da_en_boss_wendy_initialize_state_jump(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [0u32; 2]);
    clip[0] = platform::call2(0x8023_A200, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_ABB0));
    DaEnBossWendy::at(actor).set_unk_6a8(clip[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8F78)) as f64, // 0.0
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8F74)) as f64, // 1.0
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
    platform::call1(0x800A_B9F0, actor as u32);

    let probe = DEnBoss::at(actor).hit_points() as usize;
    let has_flag = vcall0(probe, 0xC) != 0 || vcall0(probe, 0x10) != 0;
    let table = DEnTorideKokoopa::at(actor).unk_754() as usize;
    let entry = if has_flag { table + 0x14 } else { table + 0x24 };
    let horizontal = platform::read_f32(entry);
    let vertical = platform::read_f32(entry + 4);

    let speed = vcall_f32_arg1(actor + DaEnBossWendy::OFFSET_VPTR, 0x620, actor as u32) as f64;
    let side_index = DActor::at(actor as usize).facing() as usize;
    let side = platform::read_u8(0x8042_C1A0 + side_index) as i8;

    DBaseActor::at(actor as usize).speed().set_y(vertical);
    DBaseActor::at(actor as usize).speed().set_x(horizontal * ((side as f32 as f64 * speed) as f32));
}

/// Binds the `jumpB` clip and marks the effect as active.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4bbf0`, address `0x80C4BBF0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4bbf0_FUN_80c4bbf0.c`.
///
/// # Arguments
/// * `actor` - actor with resource `+0x600`, model `+0x604` and effect
///   animation `+0x6AC`.
///
/// # Side effects
/// Stores the `jumpB` handle at `+0x6A8`, installs it on `+0x6AC` with the `1`
/// flag, sets the rate `0.0` and the weight `1.0`, then calls `0x800ABDB0`.
///
/// # Safety
/// The resource, model and effect animation must be live.
///
/// # Confidence
/// high - the clip name, constants and call order are literal.
pub unsafe fn da_en_boss_wendy_initialize_state_big_jump(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A200, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_ABB8));
    DaEnBossWendy::at(actor).set_unk_6a8(handle[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        handle.as_ptr() as u32,
        0,
        1,
    );
    call_f64_2(0x8016_9F80, 0.0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32);
    call_f64_2(0x8016_6F10, 1.0, (actor + DaEnBossWendy::OFFSET_TEX_PAT_ANIM) as u32, 0);
    platform::call1(0x800A_BDB0, actor as u32);
}

/// Tail-branches to the `main.dol` helper `0x800AD4F0`.
///
/// The raw REL text is one instruction, `b 0x800AD4F0`, so every register is
/// inherited from the caller. Ghidra truncates the C export at
/// `halt_baddata()` because `0x800AD4F0` has no recovered body in the
/// `main.dol` inventory. The only in-module branch to this address is at
/// `0x80C16EA4`, inside a small unlisted helper that sets `r3` from its own
/// first argument and nothing else, so the thunk is modelled as a one-argument
/// call that forwards `this` unchanged.
///
/// # Original
/// - Ghidra: `thunk_EXT_FUN_800ad4f0` at `0x80C4C160` (4 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c4c160_thunk_EXT_FUN_800ad4f0.c`
///
/// # Arguments
/// * `this` - the first argument register; forwarded unchanged.
///
/// # Returns
/// Nothing modelled; the callee's `r3` reaches the original caller through the
/// branch.
///
/// # Side effects
/// Whatever `0x800AD4F0` does.
///
/// # Safety
/// The caller must leave the register state that `0x800AD4F0` expects.
///
/// # Confidence
/// medium - the four-byte branch target is exact, but the callee body and its
/// full argument list are absent from the `main.dol` inventory.
pub unsafe fn da_en_boss_wendy_initialize_state_shell_atk_st(this: usize) {
    platform::call1(0x800A_D4F0, this as u32);
}


/// Loads Wendy's body, damage animation and shell model.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4aad0`, address `0x80C4AAD0`, size 464 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4aad0_FUN_80c4aad0.c`.
///
/// # Arguments
/// `this` - Wendy actor; the field layout matches Larry's loader
/// (`+0x600`, `+0x604`, `+0x6A8`, `+0x6AC`, `+0x6D8`, `+0x718`).
///
/// # Side effects
/// Opens `g3d/wendy.brres`, binds `wendy`, `damage` and `shell_model_in`
/// animations, and calls the model's vtable slot `+0x18`.
///
/// # Safety
/// `this` must be a valid actor with the fields through `+0x718`.
///
/// # Confidence
/// medium - strings and call sequence exact; field roles inferred.
pub unsafe fn load_wendy_body_80c4aad0(this: usize) {
    let a = this as u32;
    let handle = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80C6_AB68),
        crate::platform::rel(0x80C6_AB58),
    );
    platform::write_u32(this + DEnTorideKokoopa::OFFSET_RES_FILE, handle);

    let model = platform::call2(0x8023_9E30, a + 0x600, crate::platform::rel(0x80C6_AB68));
    let mut body_params = crate::platform::GuestLocal::new( [0u32; 1]);
    body_params[0] = model;
    platform::call6(
        0x8016_9D90,
        a + 0x604,
        body_params.as_mut_ptr() as u32,
        a + 0x524,
        299,
        1,
        0,
    );
    platform::call1(0x8006_4C00, a + 0x604);

    let mut body_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x600, crate::platform::rel(0x80C6_AB70)));
    let mut model_again = crate::platform::GuestLocal::new( model);
    platform::call5(
        0x8016_50D0,
        a + 0x644,
        (model_again.as_mut_ptr() as *mut u32) as u32,
        (body_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    let damage = platform::call2(0x8023_A200, a + 0x600, crate::platform::rel(0x80C6_AB78));
    DaEnBossWendy::at(this).set_unk_6a8(damage);
    let mut damage_anim = crate::platform::GuestLocal::new( damage);
    let mut model_for_damage = crate::platform::GuestLocal::new( model);
    platform::call6(
        0x8016_6830,
        a + 0x6AC,
        (model_for_damage.as_mut_ptr() as *mut u32) as u32,
        (damage_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
        1,
    );

    let mut damage_slot = crate::platform::GuestLocal::new( [0u32; 1]);
    damage_slot[0] = DaEnBossWendy::at(this).unk_6a8();
    platform::call5(
        0x8016_6BD0,
        a + 0x6AC,
        a + 0x604,
        damage_slot.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut shell_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A190, a + 0x600, crate::platform::rel(0x80C6_AB80)));
    let mut model_for_shell = crate::platform::GuestLocal::new( model);
    platform::call6(
        0x8016_5C30,
        a + 0x67C,
        (model_for_shell.as_mut_ptr() as *mut u32) as u32,
        (shell_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
        2,
    );

    let body_slot = object_method(this + DEnTorideKokoopa::OFFSET_MODEL, 0x18);
    platform::call2(body_slot, a + 0x604, a + 0x67C);
    platform::call3(0x8016_6340, a + 0x67C, 0, 0);

    let shell = platform::call2(0x8023_9E30, a + 0x600, crate::platform::rel(0x80C6_AB88));
    let mut shell_params = crate::platform::GuestLocal::new( [0u32; 1]);
    shell_params[0] = shell;
    platform::call6(
        0x8016_9D90,
        a + 0x6D8,
        shell_params.as_mut_ptr() as u32,
        a + 0x524,
        0x20,
        1,
        0,
    );
    platform::call1(0x8006_4C00, a + 0x6D8);

    let mut shell_anim2 = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x600, crate::platform::rel(0x80C6_AB94)));
    let mut shell_model = crate::platform::GuestLocal::new( shell);
    platform::call5(
        0x8016_50D0,
        a + 0x718,
        (shell_model.as_mut_ptr() as *mut u32) as u32,
        (shell_anim2.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );
}

/// Initializes a Wendy-family boss actor.
///
/// Wendy's constructor derives the initial heading directly from the shared
/// table at `0x8042C1A4` (no `+0x520` scale), applies class slot `+0x484`,
/// and stores the clip table at `0x80C6A720..0x80C6A8B8`, the four-word block
/// at `+0x164..+0x170` and the effect name `Wm_we_shelltail` (`0x80C58F28`).
/// It is the only constructor in this group without a `0x800B30C0` call.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4a940`, address `0x80C4A940`, size 400 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a940_FUN_80c4a940.c`.
///
/// # Arguments
/// * `actor` - allocated boss actor.
///
/// # Returns
/// `1`, the constructor-success value.
///
/// # Side effects
/// Writes the full initial actor state, including the clip table and
/// `Wm_we_shelltail`.
///
/// # Safety
/// `actor` must point to a writable object of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - stores and calls are exact; field roles are inferred.
pub unsafe fn init_wendy_actor_80c4a940(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossWendy::OFFSET_MODEL_CALLBACK) as u32);

    let light = platform::read_u32(crate::platform::rel(0x80C5_8F74));
    let base = platform::read_u32(crate::platform::rel(0x80C5_8F78));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_8F7C));
    let other = platform::read_u32(crate::platform::rel(0x80C5_8F80));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(other));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);
    DBaseActor::at(actor).angle().set_y(platform::read_u16(0x8042_C1A4 + facing as usize * 2) as i16);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_8F84)));
    DBaseActor::at(actor).set_unk_844(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8F88))));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8F78))));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8F8C))));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8F78))));

    vcall1(actor + DaEnBossWendy::OFFSET_VPTR, 0x484, actor as u32);

    DaEnBossWendy::at(actor).set_unk_750(crate::platform::rel(0x80C6_A720)); // &PTR_DAT_80c6a720
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_A748)); // &PTR_s_jump_st_80c6a748
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_A7BC)); // &PTR_s_throw_st_80c6a7bc
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_A820)); // &PTR_s_damage_80c6a820
    DaEnBossWendy::at(actor).set_unk_760(crate::platform::rel(0x80C6_A8B8)); // &PTR_DAT_80c6a8b8

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8F04),
    );
    DBaseActor::at(actor).set_unk_164(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_AB00))));
    DBaseActor::at(actor).set_unk_168(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_AB04))));
    DBaseActor::at(actor).set_unk_16c(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_AB08))));
    DActor::at(actor).set_unk_170_u32(platform::read_u32(crate::platform::rel(0x80C6_AB0C)));
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);

    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8EBC),
        crate::platform::rel(0x80C5_8EB0),
        crate::platform::rel(0x80C5_8EC8),
    );

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_8F28)); // s_Wm_we_shelltail
    DaEnBossWendy::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_AA30));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);
    1
}

/// Allocates `0xF98` bytes and constructs the `0xF98`-byte base phase object.
///
/// `// inferred:` the class vtable `0x80C6AC34` is the base vtable that the
/// wave-12 `0xFD0` constructor `0x80C15C20` installs before switching to
/// `0x80C5E360`, so this is the base-class allocator of that family.
/// The constructor installs the class vtable `0x80C6AC34`, stores the profile
/// pointer `0x80C5E988` at `+0xE74`, points `+0xE78` back to the actor,
/// initializes the `+0xE7C` controller and installs its vtable `0x80C5A938`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a870`, address `0x80C4A870`, size 124 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a870_FUN_80c4a870.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocation fails.
///
/// # Side effects
/// Allocation, base-constructor call, one controller initialization and five
/// stores.
///
/// # Safety
/// The runtime allocator must be ready.
///
/// # Confidence
/// high - every store and constant is literal.
pub unsafe fn da_en_boss_wendy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xF98) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossWendy::OFFSET_VPTR, crate::platform::rel(0x80C6_AC34));
        platform::write_u32(this + DaEnBossWendy::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C5_E988));
        DaEnBossWendy::at(this).set_self_ptr(this as u32);
        platform::call1(0x802D_7AA0, (this + DaEnBossWendy::OFFSET_EFFECT) as u32);
        DaEnBossWendy::at(this).set_effect(crate::platform::rel(0x80C5_A938));
    }
    this
}

/// Steps the `+0x394` controller and clears the actor with `0x80064F50`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4aca0`, address `0x80C4ACA0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4aca0_FUN_80c4aca0.c`.
///
/// # Arguments
/// * `actor` - actor with the controller `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call and one `0x80064F50(actor, 0)` call.
///
/// # Safety
/// The controller vtable must be readable.
///
/// # Confidence
/// high - the slot, the clear call and the return value are literal.
pub unsafe fn update_state_and_check_offscreen_80c4aca0(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
    platform::call2(0x8006_4F50, actor as u32, 0);
    1
}

/// Returns the `0x107` object with the lowest `+0x534` value when at least
/// three exist.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b0e0`, address `0x80C4B0E0`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b0e0_FUN_80c4b0e0.c`.
///
/// # Arguments
/// None; the object list is walked through `0x80162D50`.
///
/// # Returns
/// The selected object pointer, or null when fewer than three type-`0x107`
/// objects were seen.
///
/// # Side effects
/// At most `0x32` list iterations.
///
/// # Safety
/// `0x80162D50` must implement the `(type, previous)` list walk.
///
/// # Confidence
/// medium - the `+0x534` field and the three-object threshold are exact; their
/// gameplay meaning is inferred.
pub unsafe fn find_lowest_0x107_object_80c4b0e0() -> usize {
    let mut current = 0u32;
    let mut best = 0usize;
    let mut best_value = 0xFFFF_FFFFu32;
    let mut seen = 0i32;
    let mut iterations = 0i32;

    loop {
        current = platform::call2(0x8016_2D50, 0x107, current);
        if current == 0 {
            break;
        }
        seen += 1;
        let value = Rec80c4b0e0Current::at(current as usize).unk_534();
        if value < best_value {
            best_value = value;
            best = current as usize;
        }
        iterations += 1;
        if iterations >= 0x32 {
            break;
        }
    }

    if seen < 3 {
        best = 0;
    }
    best
}

/// Spawns the `0x107` helper used by the three-object check, returning its
/// first word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b230`, address `0x80C4B230`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b230_FUN_80c4b230.c`.
///
/// # Arguments
/// * `actor` - owner passed as the second spawn argument.
///
/// # Returns
/// The first word of the spawned object (its vtable word), or `0` when the
/// spawn failed.
///
/// # Side effects
/// Calls `0x806B7690` when [`find_lowest_0x107_object_80c4b0e0`] found a target, selects subtype
/// `0x107` for side byte zero and `0x105` otherwise, and spawns type `0x107`
/// at the actor position.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export drops the argument to `0x806B7690`; the translation
/// passes the selected object, by convention.
pub unsafe fn spawn_helper_object_80c4b230(actor: usize) -> u32 {
    let target = platform::in_frame(crate::platform::rel(0x80C4_B0E0u32), || find_lowest_0x107_object_80c4b0e0());
    if target != 0 {
        // observed 0x80C4B250: relocated to `0x806B7690`; `r3` is the object.
        platform::call1(crate::platform::rel(0x806B_7690), target as u32);
    }

    let variant = if DActor::at(actor).facing() == 0 {
        0x107
    } else {
        0x105
    };
    // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut point = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    point[0] = DBaseActor::at(actor).pos().x().to_bits();
    point[1] = DBaseActor::at(actor).pos().y().to_bits();
    point[2] = DBaseActor::at(actor).pos().z().to_bits();

    let spawned = platform::call6(
        0x8006_4680,
        0x107,
        actor as u32,
        variant,
        point.as_ptr() as u32,
        0,
        0,
    ) as usize;
    if spawned == 0 {
        0
    } else {
        platform::read_u32(spawned)
    }
}

/// Emits a splash at the actor position when the `+0xAF0` child exists.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b5b0`, address `0x80C4B5B0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b5b0_FUN_80c4b5b0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, height `+0xB0` and the effect child
///   at `+0xAF0`.
///
/// # Side effects
/// Builds a point from the model with `0x800E7880`, clamps its y to the actor
/// height, writes `5500.0` (`0x80C58FA8`) as z, and submits it through
/// `0x8016C890`.
///
/// # Safety
/// `+0xAF0` must point at a live child whose `+8` is a valid effect target.
///
/// # Confidence
/// medium - the effect-child role is inferred; the clamp, the constant and the
/// call arguments are exact.
pub unsafe fn spawn_effect_at_model_joint_80c4b5b0(actor: usize) {
    let child = DEnTorideKokoopa::at(actor).effect_names() as usize;
    if platform::read_u32(child + 8) != 0 {
        let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call4(
            0x800E_7880,
            point.as_mut_ptr() as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            platform::read_u32(crate::platform::rel(0x80C6_AB2C)), // integer 1
            0x8037_7DC8,
        );
        if platform::read_f32(point.as_ptr() as usize + 4) < DBaseActor::at(actor).pos().y() {
            point[1] = DBaseActor::at(actor).pos().y().to_bits();
        }
        point[2] = platform::read_u32(crate::platform::rel(0x80C5_8FA8)); // 5500.0
        platform::call5(
            0x8016_C890,
            platform::read_u32(child + 8),
            0,
            point.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Lifts the actor to the `y` of its model-space point minus the `+0xD4`
/// offset.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b700`, address `0x80C4B700`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b700_FUN_80c4b700.c`.
///
/// # Arguments
/// * `actor` - actor with the model `+0x604`, the height offset `+0xD4` and
///   the height `+0xB0`.
///
/// # Side effects
/// Calls `0x800A9EC0`, builds a point with `0x800E7880`, subtracts `+0xD4` from
/// its `y`, and raises `+0xB0` when the result is higher.
///
/// # Safety
/// `actor` must be live and the model transform readable.
///
/// # Confidence
/// medium - `0x800A9EC0` is unnamed; the point layout, the subtraction and the
/// one-way clamp are exact.
pub unsafe fn lift_actor_to_model_y_80c4b700(actor: usize) {
    platform::call1(0x800A_9EC0, actor as u32);

    let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call4(
        0x800E_7880,
        point.as_mut_ptr() as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(0x80C6_AB2C)), // integer 1
        0x8037_7DC8,
    );

    let y = platform::read_f32(point.as_ptr() as usize + 4)
        - DBaseActor::at(actor).center_offset().y();
    if DBaseActor::at(actor).pos().y() < y {
        DBaseActor::at(actor).pos().set_y(y);
    }
}

/// Sends `0x8082C600` to every type-`0x107` object in the list.
///
/// The export prints the list probe with only the type and prints the recursive
/// call with two arguments. `// inferred:` from the sibling
/// [`find_lowest_0x107_object_80c4b0e0`] the probe is `0x80162D50(type, previous)`, so the walk is
/// expressed as a loop with the found object as the next cursor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4b870`, address `0x80C4B870`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4b870_FUN_80c4b870.c`.
///
/// # Arguments
/// * `previous` - cursor for the list walk; pass `0` to start at the head.
///
/// # Side effects
/// One class notification per type-`0x107` object.
///
/// # Safety
/// The list and every returned object must be readable.
///
/// # Confidence
/// medium - the notification and the descriptor are exact; the second probe
/// argument is reconstructed from the sibling walker because the export drops
/// it.
pub unsafe fn send_event_to_0x107_objects_80c4b870(mut previous: usize) {
    loop {
        let object = platform::call2(0x8016_2D50, 0x107, previous as u32) as usize;
        if object == 0 {
            break;
        }
        vcall2(object + 0x394, 0x18, (object + 0x394) as u32, crate::platform::rel(0x8082_C600));
        previous = object;
    }
    vcall2(object + 0x394, 0x18, (object + 0x394) as u32, crate::platform::rel(0x8082_C600));
    platform::in_frame(crate::platform::rel(0x80C4_B870u32), || {
        send_event_to_0x107_objects_80c4b870(this, object)
    });
}

// --- Wendy: the first five state-id factories -----------------------------
//
// 0x80C4E010 registers seventeen Wendy states. The five factories below are
// the entries called from 0x80C4A8F0..0x80C4A930; all five return 0x80377A04.
// The remaining twelve Wendy entries at 0x80C4F000..0x80C4F0B0 are translated
// in the wave-30 block at the end of this file.
// The `DieFumi` string used by that block carries a stray backtick
// byte before `da`; the readable text is quoted in the docs.

/// Returns the opaque Wendy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a8f0`, address `0x80C4A8F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a8f0_FUN_80c4a8f0.c`.
///
/// # Returns
/// `0x80377A04`, shared by all five factories in this block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c4a8f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Wendy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoFallEd` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a900`, address `0x80C4A900`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a900_FUN_80c4a900.c`.
///
/// # Returns
/// `0x80377A04`, shared by all five factories in this block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c4a900() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Wendy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoEscape_Ready` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a910`, address `0x80C4A910`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a910_FUN_80c4a910.c`.
///
/// # Returns
/// `0x80377A04`, shared by all five factories in this block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c4a910() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Wendy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoEscape_Jump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a920`, address `0x80C4A920`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a920_FUN_80c4a920.c`.
///
/// # Returns
/// `0x80377A04`, shared by all five factories in this block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c4a920() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Wendy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellAtk_Ed` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4a930`, address `0x80C4A930`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4a930_FUN_80c4a930.c`.
///
/// # Returns
/// `0x80377A04`, shared by all five factories in this block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c4a930() -> u32 {
    0x8037_7A04
}


/// Registers Wendy's 17 `daEnBossWendy_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4e010`, address `0x80C4E010`, size 3,880 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4e010_FUN_80c4e010.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words and fifteen state-id words, runs the guarded table
/// initialization keyed by `0x80C71100`, then registers seventeen 0x34-byte
/// states with vtable `0x80C6B8AC`, runner `0x80C4EFA0` and the
/// `0x80C4F0xx`/`0x80C4A9xx` factories.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - seventeen complete blocks plus exact table data.
pub unsafe fn register_wendy_states_80c4e010() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C6A75C), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A760), platform::read_u32(crate::platform::rel(0x80C58FE8usize)));
    platform::write_u32(crate::platform::rel(0x80C6A764), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A768), platform::read_u32(crate::platform::rel(0x80C58FF0usize)));
    platform::write_u32(crate::platform::rel(0x80C6A76C), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A770), platform::read_u32(crate::platform::rel(0x80C59060usize)));
    platform::write_u32(crate::platform::rel(0x80C6A774), platform::read_u32(crate::platform::rel(0x80C58F74usize)));
    platform::write_u32(crate::platform::rel(0x80C6A778), platform::read_u32(crate::platform::rel(0x80C59064usize)));

    // observed: fifteen state-id words; 0x449 repeats as a separator value.
    platform::write_u32(crate::platform::rel(0x80C6AA30), 0x48B);
    platform::write_u32(crate::platform::rel(0x80C6AA38), 0x48C);
    platform::write_u32(crate::platform::rel(0x80C6AA40), 0x48D);
    platform::write_u32(crate::platform::rel(0x80C6AA48), 0x48E);
    platform::write_u32(crate::platform::rel(0x80C6AA50), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AA58), 0x48F);
    platform::write_u32(crate::platform::rel(0x80C6AA60), 0x484);
    platform::write_u32(crate::platform::rel(0x80C6AA68), 0x485);
    platform::write_u32(crate::platform::rel(0x80C6AA70), 0x486);
    platform::write_u32(crate::platform::rel(0x80C6AA78), 0x487);
    platform::write_u32(crate::platform::rel(0x80C6AA80), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AA88), 0x488);
    platform::write_u32(crate::platform::rel(0x80C6AA90), 0x489);
    platform::write_u32(crate::platform::rel(0x80C6AA98), 0x449);
    platform::write_u32(crate::platform::rel(0x80C6AAA0), 0x449);

    // observed: one-time table initialization guarded by 0x80C71100.
    if platform::read_u8(crate::platform::rel(0x80C71100)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C6AB00), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB04), platform::read_u32(crate::platform::rel(0x80C59068usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB08), platform::read_u32(crate::platform::rel(0x80C58FA0usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB0C), platform::read_u32(crate::platform::rel(0x80C59068usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB10), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB14), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB18), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB1C), platform::read_u32(crate::platform::rel(0x80C59008usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB20), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB24), platform::read_u32(crate::platform::rel(0x80C58F78usize)));
        platform::write_u32(crate::platform::rel(0x80C6AB28), platform::read_u32(crate::platform::rel(0x80C58F7Cusize)));
        platform::write_u8(crate::platform::rel(0x80C71100), 1);
    }

    // observed: s__daEnBossWendy_c__StateID_DieFum_80c6b623 + 1
    register_state(crate::platform::rel(0x80C70CCC), crate::platform::rel(0x80C6B3C0), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F0B0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70CC0), crate::platform::rel(0x80C6B624));
    // observed: s_daEnBossWendy_c__StateID_ShellOu_80c6b648
    register_state(crate::platform::rel(0x80C70D0C), crate::platform::rel(0x80C6B3E4), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F0A0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D00), crate::platform::rel(0x80C6B648));
    // observed: s_daEnBossWendy_c__StateID_Attack_80c6b670
    register_state(crate::platform::rel(0x80C70D4C), crate::platform::rel(0x80C6B408), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F090), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D40), crate::platform::rel(0x80C6B670));
    // observed: s_daEnBossWendy_c__StateID_Jump_80c6b690
    register_state(crate::platform::rel(0x80C70D8C), crate::platform::rel(0x80C6B42C), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F080), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70D80), crate::platform::rel(0x80C6B690));
    // observed: s_daEnBossWendy_c__StateID_BigJump_80c6b6b0
    register_state(crate::platform::rel(0x80C70DCC), crate::platform::rel(0x80C6B450), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F070), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70DC0), crate::platform::rel(0x80C6B6B0));
    // observed: s_daEnBossWendy_c__StateID_DemoAwa_80c6b6d4
    register_state(crate::platform::rel(0x80C70E0C), crate::platform::rel(0x80C6B474), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F060), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E00), crate::platform::rel(0x80C6B6D4));
    // observed: s_daEnBossWendy_c__StateID_DemoAwa_80c6b6f8
    register_state(crate::platform::rel(0x80C70E4C), crate::platform::rel(0x80C6B498), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F050), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E40), crate::platform::rel(0x80C6B6F8));
    // observed: s_daEnBossWendy_c__StateID_DemoIka_80c6b720
    register_state(crate::platform::rel(0x80C70E8C), crate::platform::rel(0x80C6B4BC), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F040), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70E80), crate::platform::rel(0x80C6B720));
    // observed: s_daEnBossWendy_c__StateID_DemoIka_80c6b748
    register_state(crate::platform::rel(0x80C70ECC), crate::platform::rel(0x80C6B4E0), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F030), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70EC0), crate::platform::rel(0x80C6B748));
    // observed: s_daEnBossWendy_c__StateID_DemoFal_80c6b770
    register_state(crate::platform::rel(0x80C70F0C), crate::platform::rel(0x80C6B504), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A8F0), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F00), crate::platform::rel(0x80C6B770));
    // observed: s_daEnBossWendy_c__StateID_DemoFal_80c6b794
    register_state(crate::platform::rel(0x80C70F4C), crate::platform::rel(0x80C6B528), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A900), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F40), crate::platform::rel(0x80C6B794));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b7b8
    register_state(crate::platform::rel(0x80C70F8C), crate::platform::rel(0x80C6B54C), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F020), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70F80), crate::platform::rel(0x80C6B7B8));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b7e0
    register_state(crate::platform::rel(0x80C70FCC), crate::platform::rel(0x80C6B570), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A910), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C70FC0), crate::platform::rel(0x80C6B7E0));
    // observed: s_daEnBossWendy_c__StateID_DemoEsc_80c6b80c
    register_state(crate::platform::rel(0x80C7100C), crate::platform::rel(0x80C6B594), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A920), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71000), crate::platform::rel(0x80C6B80C));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b838
    register_state(crate::platform::rel(0x80C7104C), crate::platform::rel(0x80C6B5B8), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F010), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71040), crate::platform::rel(0x80C6B838));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b860
    register_state(crate::platform::rel(0x80C7108C), crate::platform::rel(0x80C6B5DC), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4F000), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C71080), crate::platform::rel(0x80C6B860));
    // observed: s_daEnBossWendy_c__StateID_ShellAt_80c6b884
    register_state(crate::platform::rel(0x80C710CC), crate::platform::rel(0x80C6B600), crate::platform::rel(0x80C6B8AC), crate::platform::rel(0x80C4A930), crate::platform::rel(0x80C4EFA0), crate::platform::rel(0x80C710C0), crate::platform::rel(0x80C6B884));
}


/// Wendy state teardown runner (17 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4efa0`, address `0x80C4EFA0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4efa0_FUN_80c4efa0.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown and release calls as [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the Wendy registrar.
pub unsafe fn forward_80c4efa0(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f1a0`, address `0x80C4F1A0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f1a0_FUN_80c4f1a0.c`.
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
pub unsafe fn find_pending_chain_node_80c4f1a0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c4f1a0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C4_F1A0u32), || find_pending_chain_node_80c4f1a0(Rec80c4f1a0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`compare_name_suffix_80c18470`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f280`, address `0x80C4F280`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f280_FUN_80c4f280.c`.
///
/// # Confidence
/// medium - byte-identical to [`compare_name_suffix_80c37b90`] after relocation; the two string
/// helpers are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c4f280(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// --- Wendy: the twelve remaining state-id factories ------------------------
//
// 0x80C4E010 registers seventeen Wendy states. Wave 29 translated the five
// entries at 0x80C4A8F0..0x80C4A930; the twelve bodies below complete that
// registrar's table. Unlike the first block, every entry here returns a
// distinct 0x8035.... word. The registrar calls them in descending address
// order, from 0x80C4F0B0 down to 0x80C4F000, and stores each result at the
// matching state's +0x30 word.
//
// `DieFumi` (0x80C4F0B0) is registered from a data string that begins with a
// stray backtick byte; 0x80C4E010 passes `...+ 1` to 0x8015F7C0. The readable
// text is quoted in that function's doc.

/// Returns the opaque Wendy state id `0x80358584`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellAtk` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f000`, address `0x80C4F000`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f000_FUN_80c4f000.c`.
///
/// # Returns
/// `0x80358584`, the id registered for `StateID_ShellAtk`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c4f000() -> u32 {
    0x8035_8584
}

/// Returns the opaque Wendy state id `0x80358544`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellAtk_St` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f010`, address `0x80C4F010`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f010_FUN_80c4f010.c`.
///
/// # Returns
/// `0x80358544`, the id registered for `StateID_ShellAtk_St`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358544_80c4f010() -> u32 {
    0x8035_8544
}

/// Returns the opaque Wendy state id `0x80358804`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoEscape_St` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f020`, address `0x80C4F020`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f020_FUN_80c4f020.c`.
///
/// # Returns
/// `0x80358804`, the id registered for `StateID_DemoEscape_St`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358804_80c4f020() -> u32 {
    0x8035_8804
}

/// Returns the opaque Wendy state id `0x803587C4`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoIkaku_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f030`, address `0x80C4F030`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f030_FUN_80c4f030.c`.
///
/// # Returns
/// `0x803587C4`, the id registered for `StateID_DemoIkaku_Wait`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803587c4_80c4f030() -> u32 {
    0x8035_87C4
}

/// Returns the opaque Wendy state id `0x80358784`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoIkaku` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f040`, address `0x80C4F040`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f040_FUN_80c4f040.c`.
///
/// # Returns
/// `0x80358784`, the id registered for `StateID_DemoIkaku`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358784_80c4f040() -> u32 {
    0x8035_8784
}

/// Returns the opaque Wendy state id `0x80358744`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoAwake_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f050`, address `0x80C4F050`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f050_FUN_80c4f050.c`.
///
/// # Returns
/// `0x80358744`, the id registered for `StateID_DemoAwake_Wait`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c4f050() -> u32 {
    0x8035_8744
}

/// Returns the opaque Wendy state id `0x80358704`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DemoAwake` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f060`, address `0x80C4F060`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f060_FUN_80c4f060.c`.
///
/// # Returns
/// `0x80358704`, the id registered for `StateID_DemoAwake`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c4f060() -> u32 {
    0x8035_8704
}

/// Returns the opaque Wendy state id `0x80358204`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_BigJump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f070`, address `0x80C4F070`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f070_FUN_80c4f070.c`.
///
/// # Returns
/// `0x80358204`, the id registered for `StateID_BigJump`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358204_80c4f070() -> u32 {
    0x8035_8204
}

/// Returns the opaque Wendy state id `0x80358184`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_Jump` and stores the result in that
/// state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f080`, address `0x80C4F080`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f080_FUN_80c4f080.c`.
///
/// # Returns
/// `0x80358184`, the id registered for `StateID_Jump`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358184_80c4f080() -> u32 {
    0x8035_8184
}

/// Returns the opaque Wendy state id `0x80358344`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_Attack` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f090`, address `0x80C4F090`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f090_FUN_80c4f090.c`.
///
/// # Returns
/// `0x80358344`, the id registered for `StateID_Attack`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358344_80c4f090() -> u32 {
    0x8035_8344
}

/// Returns the opaque Wendy state id `0x803585C4`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_ShellOut` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f0a0`, address `0x80C4F0A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f0a0_FUN_80c4f0a0.c`.
///
/// # Returns
/// `0x803585C4`, the id registered for `StateID_ShellOut`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803585c4_80c4f0a0() -> u32 {
    0x8035_85C4
}

/// Returns the opaque Wendy state id `0x803576F4`.
///
/// `// inferred:` state-id factory. [`register_wendy_states_80c4e010`] calls it once while
/// registering `daEnBossWendy_c::StateID_DieFumi` and stores the result in
/// that state's `+0x30` word. The state name is passed to `0x8015F7C0` as
/// `0x80C6B623 + 1`; byte `0x80C6B623` is a stray backtick, so the readable
/// text is quoted here.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f0b0`, address `0x80C4F0B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f0b0_FUN_80c4f0b0.c`.
///
/// # Returns
/// `0x803576F4`, the id registered for `StateID_DieFumi`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c4f0b0() -> u32 {
    0x8035_76F4
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the effect-slot publisher [`pre_game_set_player_rest`]; the second half
/// [`call_interface_slot_24_80c4f370`] is `0x30` bytes further on. The owner is not proven: the
/// following body publishes effect slots and is not a constructor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f340`, address `0x80C4F340`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f340_FUN_80c4f340.c`.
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
pub unsafe fn call_interface_slot_18_80c4f340(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the effect-slot publisher [`pre_game_set_player_rest`]; the first half
/// [`call_interface_slot_18_80c4f340`] is `0x30` bytes earlier. The owner is not proven.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f370`, address `0x80C4F370`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f370_FUN_80c4f370.c`.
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
pub unsafe fn call_interface_slot_24_80c4f370(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
