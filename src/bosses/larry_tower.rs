//! `daEnBossLarry_c`: 26 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c37ab0Current};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossLarry};
use crate::game::bosses::*;


/// Binds the `damage` clip to both the primary and the secondary animation of
/// a Larry-family actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c35c90`, address `0x80C35C90`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c35c90_FUN_80c35c90.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604`, primary animation `+0x644`,
///   secondary animation `+0x6AC` and mirror object `+0x6A8`.
///
/// # Side effects
/// Binds `damage` (`0x80C654B0`) twice, clears `+0x432`, calls class slots
/// `+0x98`/`+0x598`, writes the motion triple, the facing byte, the heading
/// (through slot `+0x520`) and the `+0x794` flag.
///
/// # Safety
/// All three animation/model objects must be valid.
///
/// # Confidence
/// high - the two clip binds and the stores are literal.
pub unsafe fn da_en_boss_larry_initialize_state_die_fumi(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_54B0))]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8348)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let mut damage_anim = crate::platform::GuestLocal::new( [platform::call2(0x8023_A200, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_54B0))]);
    DaEnBossLarry::at(actor).set_unk_6a8(damage_anim[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossLarry::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        damage_anim.as_mut_ptr() as u32,
        0,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8348)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossLarry::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + DaEnBossLarry::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossLarry::OFFSET_VPTR, 0x98, actor as u32);

    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8348))));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8398))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8348))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + DaEnBossLarry::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DaEnBossLarry::at(actor).set_unk_794(1);
    DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + DaEnBossLarry::OFFSET_VPTR, 0x598, actor as u32);
}

/// Binds the `glad` clip to the primary animation object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c35b70`, address `0x80C35B70`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c35b70_FUN_80c35b70.c`.
///
/// # Arguments
/// * `actor` - actor with the name source `+0x600`, model `+0x604` and
///   primary animation `+0x644`.
///
/// # Side effects
/// Looks up `glad` (`0x80C654F4`), binds it with `0x801651F0`, then applies
/// blend `0x80C58394` and rate `0x80C58344`.
///
/// # Safety
/// The three objects must be valid.
///
/// # Confidence
/// high - the four-call bind chain is literal.
pub unsafe fn da_en_boss_larry_initialize_state_dance(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_54F4), // observed: "glad"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8394)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
}

/// Conditionally rebinds the primary animation, zeroes the speeds and clears
/// the facing byte.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c365a0`, address `0x80C365A0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c365a0_FUN_80c365a0.c`.
///
/// # Arguments
/// * `actor` - actor with the gate object `+0x754`, animation `+0x644`, the
///   dynamic rate at `+0xACC`, the three speeds and the facing byte `+0x348`.
///
/// # Side effects
/// When the first word of the `+0x754` object is non-zero, rebinds the current
/// clip with blend `0x80C58378` and rate `+0xACC`. Then writes `0x80C58348`
/// to `+0xE8`, `+0xEC` and `+0xF0`, and clears `+0x348`.
///
/// # Safety
/// The gate object and animation objects must be valid.
///
/// # Confidence
/// medium - the guard and stores are exact; the export prints the clip lookup
/// with no name argument, so the bound clip is whatever the name source holds.
pub unsafe fn da_en_boss_larry_initialize_state_demo_escape_ready(actor: usize) {
    let gate = DEnTorideKokoopa::at(actor).unk_754() as usize;
    if platform::read_u32(gate) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(gate))]);
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_8378)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            DEnTorideKokoopa::at(actor).anim_rate() as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8348));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    DActor::at(actor as usize).set_facing(0);
}


/// Registers Larry's nine `daEnBossLarry_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c37030`, address `0x80C37030`, size 2,216 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37030_FUN_80c37030.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words and fifteen state-id words, runs the guarded table
/// initialization keyed by `0x80C6F9E0`, then registers nine 0x34-byte states
/// with vtable `0x80C65EB4`, runner `0x80C37940` and nine different factories.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - nine complete blocks plus exact table data.
pub unsafe fn register_states_80c37030() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C650BC), platform::read_u32(crate::platform::rel(0x80C58344usize)));
    platform::write_u32(crate::platform::rel(0x80C650C0), platform::read_u32(crate::platform::rel(0x80C58428usize)));
    platform::write_u32(crate::platform::rel(0x80C650C4), platform::read_u32(crate::platform::rel(0x80C58344usize)));
    platform::write_u32(crate::platform::rel(0x80C650C8), platform::read_u32(crate::platform::rel(0x80C58398usize)));
    platform::write_u32(crate::platform::rel(0x80C650CC), platform::read_u32(crate::platform::rel(0x80C58344usize)));
    platform::write_u32(crate::platform::rel(0x80C650D0), platform::read_u32(crate::platform::rel(0x80C5842Cusize)));
    platform::write_u32(crate::platform::rel(0x80C650D4), platform::read_u32(crate::platform::rel(0x80C58344usize)));
    platform::write_u32(crate::platform::rel(0x80C650D8), platform::read_u32(crate::platform::rel(0x80C58430usize)));

    // observed: fifteen state-id words; 0x449 repeats as a separator value.
    platform::write_u32(crate::platform::rel(0x80C65390), 0x450);
    platform::write_u32(crate::platform::rel(0x80C65398), 0x451);
    platform::write_u32(crate::platform::rel(0x80C653A0), 0x449);
    platform::write_u32(crate::platform::rel(0x80C653A8), 0x452);
    platform::write_u32(crate::platform::rel(0x80C653B0), 0x449);
    platform::write_u32(crate::platform::rel(0x80C653B8), 0x453);
    platform::write_u32(crate::platform::rel(0x80C653C0), 0x44A);
    platform::write_u32(crate::platform::rel(0x80C653C8), 1099);
    platform::write_u32(crate::platform::rel(0x80C653D0), 0x44C);
    platform::write_u32(crate::platform::rel(0x80C653D8), 0x44D);
    platform::write_u32(crate::platform::rel(0x80C653E0), 0x449);
    platform::write_u32(crate::platform::rel(0x80C653E8), 0x44E);
    platform::write_u32(crate::platform::rel(0x80C653F0), 0x449);
    platform::write_u32(crate::platform::rel(0x80C653F8), 0x449);
    platform::write_u32(crate::platform::rel(0x80C65400), 0x449);

    // observed: one-time table initialization guarded by 0x80C6F9E0.
    if platform::read_u8(crate::platform::rel(0x80C6F9E0)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C65468), platform::read_u32(crate::platform::rel(0x80C58348usize)));
        platform::write_u32(crate::platform::rel(0x80C6546C), platform::read_u32(crate::platform::rel(0x80C58434usize)));
        platform::write_u32(crate::platform::rel(0x80C65470), platform::read_u32(crate::platform::rel(0x80C58424usize)));
        platform::write_u32(crate::platform::rel(0x80C65474), platform::read_u32(crate::platform::rel(0x80C58438usize)));
        platform::write_u32(crate::platform::rel(0x80C65478), platform::read_u32(crate::platform::rel(0x80C58348usize)));
        platform::write_u32(crate::platform::rel(0x80C6547C), platform::read_u32(crate::platform::rel(0x80C58378usize)));
        platform::write_u32(crate::platform::rel(0x80C65480), platform::read_u32(crate::platform::rel(0x80C58378usize)));
        platform::write_u32(crate::platform::rel(0x80C65484), platform::read_u32(crate::platform::rel(0x80C58378usize)));
        platform::write_u8(crate::platform::rel(0x80C6F9E0), 1);
    }

    // observed: s__daEnBossLarry_c__StateID_Dance_80c65d5b + 1
    register_state(crate::platform::rel(0x80C6F7AC), crate::platform::rel(0x80C65C18), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D30), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F7A0), crate::platform::rel(0x80C65D5C));
    // observed: s_daEnBossLarry_c__StateID_DieFumi_80c65d7c
    register_state(crate::platform::rel(0x80C6F7EC), crate::platform::rel(0x80C65C3C), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C379C0), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F7E0), crate::platform::rel(0x80C65D7C));
    // observed: s_daEnBossLarry_c__StateID_DemoFal_80c65da0
    register_state(crate::platform::rel(0x80C6F82C), crate::platform::rel(0x80C65C60), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D40), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F820), crate::platform::rel(0x80C65DA0));
    // observed: s_daEnBossLarry_c__StateID_DemoFal_80c65dc4
    register_state(crate::platform::rel(0x80C6F86C), crate::platform::rel(0x80C65C84), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D50), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F860), crate::platform::rel(0x80C65DC4));
    // observed: s_daEnBossLarry_c__StateID_DemoEsc_80c65de8
    register_state(crate::platform::rel(0x80C6F8AC), crate::platform::rel(0x80C65CA8), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C379B0), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F8A0), crate::platform::rel(0x80C65DE8));
    // observed: s_daEnBossLarry_c__StateID_DemoEsc_80c65e10
    register_state(crate::platform::rel(0x80C6F8EC), crate::platform::rel(0x80C65CCC), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D60), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F8E0), crate::platform::rel(0x80C65E10));
    // observed: s_daEnBossLarry_c__StateID_DemoEsc_80c65e3c
    register_state(crate::platform::rel(0x80C6F92C), crate::platform::rel(0x80C65CF0), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D70), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F920), crate::platform::rel(0x80C65E3C));
    // observed: s_daEnBossLarry_c__StateID_ShellAt_80c65e68
    register_state(crate::platform::rel(0x80C6F96C), crate::platform::rel(0x80C65D14), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C379A0), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F960), crate::platform::rel(0x80C65E68));
    // observed: s_daEnBossLarry_c__StateID_ShellAt_80c65e8c
    register_state(crate::platform::rel(0x80C6F9AC), crate::platform::rel(0x80C65D38), crate::platform::rel(0x80C65EB4), crate::platform::rel(0x80C34D80), crate::platform::rel(0x80C37940), crate::platform::rel(0x80C6F9A0), crate::platform::rel(0x80C65E8C));
}

/// Loads Larry's body, damage animation and shell model.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c34f10`, address `0x80C34F10`, size 464 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34f10_FUN_80c34f10.c`.
///
/// # Arguments
/// `this` - Larry actor; `+0x600` receives the body BRRES handle, `+0x604`
/// the body model, `+0x6A8/+0x6AC` the damage animation, `+0x6D8` the shell
/// model and `+0x718` the shell animation.
///
/// # Side effects
/// Opens `g3d/larry.brres`, binds `larry`, `damage` and `shell_model_in`
/// animations, and calls the model's vtable slot `+0x18`.
///
/// # Safety
/// `this` must be a valid actor with the fields through `+0x718`.
///
/// # Confidence
/// medium - strings and call sequence exact; field roles inferred.
pub unsafe fn load_body_models_80c34f10(this: usize) {
    let a = this as u32;
    let handle = platform::call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x80C6_54A0),
        crate::platform::rel(0x80C6_5490),
    );
    platform::write_u32(this + DEnTorideKokoopa::OFFSET_RES_FILE, handle);

    let model = platform::call2(0x8023_9E30, a + 0x600, crate::platform::rel(0x80C6_54A0));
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

    let mut body_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x600, crate::platform::rel(0x80C6_54A8)));
    let mut model_again = crate::platform::GuestLocal::new( model);
    platform::call5(
        0x8016_50D0,
        a + 0x644,
        (model_again.as_mut_ptr() as *mut u32) as u32,
        (body_anim.as_mut_ptr() as *mut u32) as u32,
        a + 0x524,
        0,
    );

    let damage = platform::call2(0x8023_A200, a + 0x600, crate::platform::rel(0x80C6_54B0));
    DaEnBossLarry::at(this).set_unk_6a8(damage);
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
    damage_slot[0] = DaEnBossLarry::at(this).unk_6a8();
    platform::call5(
        0x8016_6BD0,
        a + 0x6AC,
        a + 0x604,
        damage_slot.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut shell_anim = crate::platform::GuestLocal::new( platform::call2(0x8023_A190, a + 0x600, crate::platform::rel(0x80C6_54B8)));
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

    let shell = platform::call2(0x8023_9E30, a + 0x600, crate::platform::rel(0x80C6_54C0));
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

    let mut shell_anim2 = crate::platform::GuestLocal::new( platform::call2(0x8023_A0B0, a + 0x600, crate::platform::rel(0x80C6_54CC)));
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

/// Larry state teardown runner (9 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c37940`, address `0x80C37940`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37940_FUN_80c37940.c`.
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
/// high - identical body; the role comes from the Larry registrar.
pub unsafe fn forward_80c37940(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Initializes a Larry-family boss actor.
///
/// Same constructor shape as [`init_iggy_tower_actor_80c18640`], with Larry's motion constants
/// (`0x80C58344..0x80C58354`), clip table (`0x80C65080..0x80C65218`), extra
/// four-word block at `+0x164..+0x170` and effect name `Wm_la_shelltail`
/// (`0x80C582F8`). The initial heading comes from `0x8042C1A0` scaled by the
/// value returned from class slot `+0x520`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c34d90`, address `0x80C34D90`, size 384 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d90_FUN_80c34d90.c`.
///
/// # Arguments
/// * `actor` - allocated boss actor.
///
/// # Returns
/// `1`, the constructor-success value.
///
/// # Side effects
/// Writes the full initial actor state, including the clip table and
/// `Wm_la_shelltail`.
///
/// # Safety
/// `actor` must point to a writable object of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - stores, table addresses and calls are exact; field roles are
/// inferred from the sibling constructors.
pub unsafe fn init_larry_actor_80c34d90(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossLarry::OFFSET_MODEL_CALLBACK) as u32);

    let light = platform::read_u32(crate::platform::rel(0x80C5_8344));
    let base = platform::read_u32(crate::platform::rel(0x80C5_8348));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_834C));
    let other = platform::read_u32(crate::platform::rel(0x80C5_8350));
    let tail = platform::read_u32(crate::platform::rel(0x80C5_8354));

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(other));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(base));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(tail));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(base));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);

    let scale = vcall1(actor + DaEnBossLarry::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DBaseActor::at(actor).angle().set_y(((side * scale as i32) as u16) as i16);

    platform::call0(0x800B_30C0);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_8358)));
    DBaseActor::at(actor).set_unk_844(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_835C))));
    DaEnBossLarry::at(actor).set_unk_750(crate::platform::rel(0x80C6_5080)); // &PTR_DAT_80c65080
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_50A8)); // &PTR_s_jump_st_80c650a8
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_511C)); // &PTR_s_throw_st_80c6511c
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_5180)); // &PTR_s_damage_80c65180
    DaEnBossLarry::at(actor).set_unk_760(crate::platform::rel(0x80C6_5218)); // &PTR_DAT_80c65218
    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_82F8)); // s_Wm_la_shelltail
    DaEnBossLarry::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_5390));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_82D4),
    );
    DBaseActor::at(actor).set_unk_164(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_5468))));
    DBaseActor::at(actor).set_unk_168(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_546C))));
    DBaseActor::at(actor).set_unk_16c(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_5470))));
    DActor::at(actor).set_unk_170_u32(platform::read_u32(crate::platform::rel(0x80C6_5474)));
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);

    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8294),
        crate::platform::rel(0x80C5_8288),
        crate::platform::rel(0x80C5_82A0),
    );
    1
}

/// Selects one of two controller clips from the current animation progress.
///
/// If any of the three progress values `8`, `28` or `47` matches the `+0x644`
/// animation, the controller plays clip `0x522`. Otherwise it checks `21`, `40`
/// and `60`; if any of those matches it plays clip `0x508`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c35990`, address `0x80C35990`, size 236 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c35990_FUN_80c35990.c`.
///
/// # Arguments
/// * `actor` - actor with animation `+0x644` and controller `+0x544`.
///
/// # Side effects
/// Up to seven `0x801690E0` queries and one controller clip call.
///
/// # Safety
/// Both embedded objects must be live.
///
/// # Confidence
/// high - the three-way `||`/`&&` structure and all six progress values are
/// literal.
pub unsafe fn play_sound_on_anim_frames_80c35990(actor: usize) {
    let first = call_f64_1(
        0x8016_90E0,
        platform::read_f32(crate::platform::rel(0x80C5_8378)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    let early = first != 0
        || call_f64_1(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x80C5_8380)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        ) != 0
        || call_f64_1(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x80C5_8384)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        ) != 0;

    if early {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x522, 0);
        return;
    }

    let late = call_f64_1(
        0x8016_90E0,
        platform::read_f32(crate::platform::rel(0x80C5_8388)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    ) != 0
        || call_f64_1(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x80C5_838C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        ) != 0
        || call_f64_1(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x80C5_8390)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        ) != 0;
    if late {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x508, 0);
    }
}

/// Adds a heading offset to the `face_1` joint of a model.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c36f60`, address `0x80C36F60`, size 208 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c36f60_FUN_80c36f60.c`.
///
/// # Arguments
/// * `owner` - object whose `+4` points at the controller holding the signed
///   angle at `+0x790`.
/// * `_unused` - printed as `param_2` but never read by the export.
/// * `joint` - the `face_1` joint object.
/// * `resource` - resource/animation handle searched with `0x8023B300`.
///
/// # Side effects
/// When the resource name suffix equals `face_1`, reads the joint rotation
/// through `0x80241710`, adds `angle * 90 / 0x4000` to its third `f32`
/// component, and writes it back through `0x80241AA0`.
///
/// # Safety
/// `owner`, `joint` and `resource` must be live and the rotation buffer must
/// hold three floats.
///
/// # Confidence
/// medium - the joint/rotation roles are inferred from the `face_1` string and
/// the 90-degree scale; the arithmetic and calls are literal.
pub unsafe fn add_joint_heading_80c36f60(owner: usize, _unused: u32, joint: usize, resource: usize) {
    let entry = platform::call2(0x8023_B300, resource as u32, _unused) as usize;
    let name = if platform::read_i32(entry + 8) == 0 {
        0
    } else {
        entry + platform::read_i32(entry + 8) as usize
    };

    if platform::call2(0x802E_1AB4, name as u32, crate::platform::rel(0x80C6_552C)) == 0 {
        // observed: 0x5A is 90 degrees and 0x4000 is a quarter turn of the
        // 16-bit angle unit, so this converts the controller angle to degrees.
        let raw = read_i16(platform::read_u32(owner + 4) as usize + 0x790) as i32;
        let degrees = (raw * 0x5A) / 0x4000;

        let mut rotation = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(0x8024_1710, joint as u32, rotation.as_mut_ptr() as u32);
        rotation[2] = ((f32::from_bits(rotation[2]) as f64 + degrees as f64) as f32).to_bits();
        platform::call2(0x8024_1AA0, joint as u32, rotation.as_ptr() as u32);
    }
}

/// Constructs the `0xE98`-byte boss actor.
///
/// Allocates `0xE98` bytes, runs the shared base constructor `0x800A88A0`,
/// installs vtable `0x80C65534` at `+0x60`, installs `0x80C65B68` at `+0xE74`
/// and stores the self pointer at `+0xE78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34cd0`, address `0x80C34CD0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34cd0_FUN_80c34cd0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0(0xE98)` fails.
///
/// # Side effects
/// Allocates `0xE98` bytes and writes three fields.
///
/// # Safety
/// The allocator and the base constructor must be valid.
///
/// # Confidence
/// high - the size, both vtables and the self pointer are literal.
pub unsafe fn da_en_boss_larry_c_class_init() -> usize {
    let object = platform::call1(0x8016_28C0, 0xE98) as usize;
    if object != 0 {
        platform::call1(0x800A_88A0, object as u32);
        platform::write_u32(object + DaEnBossLarry::OFFSET_VPTR, crate::platform::rel(0x80C6_5534));
        platform::write_u32(object + DaEnBossLarry::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C6_5B68));
        DaEnBossLarry::at(object).set_self_ptr(object as u32);
    }
    object
}

/// Steps the `+0x394` controller, clears the actor, and reports success.
///
/// The controller step is slot `+0x10` of the object at `+0x394`; the clear is
/// `0x80064F50(actor, 0)`. The function always returns `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c350e0`, address `0x80C350E0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c350e0_FUN_80c350e0.c`.
///
/// # Arguments
/// * `actor` - actor with the controller at `+0x394`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call and one platform clear call.
///
/// # Safety
/// The controller must be live.
///
/// # Confidence
/// high - the slot, the clear call and the return value are literal; the body
/// is the same shape as the already-translated [`update_state_and_check_offscreen_80c4aca0`].
pub unsafe fn update_state_and_check_offscreen_80c350e0(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
    platform::call2(0x8006_4F50, actor as u32, 0);
    1
}

/// Builds a matrix block from the actor's stored handle and forwards it to the
/// current partner's `+0x128` handler.
///
/// The handle at `+0x764` is resolved with `0x8005F900`. When that returns an
/// object and the selector at `+0x770` yields a partner, `0x8006CED0` fills a
/// sixteen-byte local block and slot `+0x128` of the partner consumes it.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c35640`, address `0x80C35640`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c35640_FUN_80c35640.c`.
///
/// # Arguments
/// * `actor` - actor with the handle at `+0x764` and selector at `+0x770`.
///
/// # Side effects
/// One handle lookup, one partner lookup, one block fill and one virtual call.
///
/// # Safety
/// The handle and partner must be live; the local block must hold whatever
/// `0x8006CED0` writes (sixteen bytes are reserved, as in the export).
///
/// # Confidence
/// medium - the guards and offsets are literal; the buffer size comes from the
/// export's 16-byte stack slot and the partner lookup is printed without
/// arguments.
pub unsafe fn send_player_position_to_linked_actor_80c35640(actor: usize) {
    let source = platform::call1(0x8005_F900, DEnTorideKokoopa::at(actor).look_player_no()) as usize;
    if source != 0 {
        let partner = if DEnTorideKokoopa::at(actor).base_id() == 0 {
            0
        } else {
            platform::call1(0x8016_2D00, DEnTorideKokoopa::at(actor).base_id()) as usize
        };
        if partner != 0 {
            // observed: the export reserves `undefined1 auStack_18[16]`.
            let mut block = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(0x8006_CED0, block.as_mut_ptr() as u32, source as u32);
            vcall2(
                partner + 0x60,
                0x128,
                partner as u32,
                block.as_ptr() as u32,
            );
        }
    }
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37ab0`, address `0x80C37AB0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37ab0_FUN_80c37ab0.c`.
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
pub unsafe fn find_chain_node_80c37ab0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c37ab0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C3_7AB0u32), || find_chain_node_80c37ab0(Rec80c37ab0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`compare_name_suffix_80c18470`]: both strings are cut at the first `:`, the
/// candidate side advances only when a delimiter exists, the object side
/// always advances, and `0x802E1AB4` compares the remainders.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37b90`, address `0x80C37B90`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37b90_FUN_80c37b90.c`.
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
/// medium - the byte flow is literal; `0x802E1C40`/`0x802E1AB4` are named as
/// `strchr`/`strcmp` from their calling shape only.
pub unsafe fn compare_name_suffix_80c37b90(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Reports success without touching any state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c35140`, address `0x80C35140`, size 8 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c35140_FUN_80c35140.c`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - one `li r3, 1; blr`.
pub unsafe fn return_1_80c35140() -> i32 {
    1
}

// --- Larry: the first six state-id factories (0x80C34D30..0x80C34D80) ------

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_Dance` and stores the result in that
/// state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d30`, address `0x80C34D30`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d30_FUN_80c34d30.c`.
///
/// # Returns
/// `0x80377A04`, the word shared by all six entries in this block and by the
/// three cage entries below.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d30() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DemoFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d40`, address `0x80C34D40`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d40_FUN_80c34d40.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other five entries in this block.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d40() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DemoFallEd` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d50`, address `0x80C34D50`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d50_FUN_80c34d50.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other five entries in this block.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d50() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DemoEscape_Ready` and stores the
/// result in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d60`, address `0x80C34D60`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d60_FUN_80c34d60.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other five entries in this block.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d60() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DemoEscape_Jump` and stores the
/// result in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d70`, address `0x80C34D70`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d70_FUN_80c34d70.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other five entries in this block.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d70() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Larry state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_ShellAtk_Ed` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c34d80`, address `0x80C34D80`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c34d80_FUN_80c34d80.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other five entries in this block.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c34d80() -> u32 {
    0x8037_7A04
}

// --- Larry: the last three state-id factories (0x80C379A0..0x80C379C0) -----

/// Returns the opaque Larry state id `0x80358584`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_ShellAtk` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c379a0`, address `0x80C379A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c379a0_FUN_80c379a0.c`.
///
/// # Returns
/// `0x80358584`, one of the three distinct values in the Larry table.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c379a0() -> u32 {
    0x8035_8584
}

/// Returns the opaque Larry state id `0x80358804`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DemoEscape_St` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c379b0`, address `0x80C379B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c379b0_FUN_80c379b0.c`.
///
/// # Returns
/// `0x80358804`, one of the three distinct values in the Larry table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358804_80c379b0() -> u32 {
    0x8035_8804
}

/// Returns the opaque Larry state id `0x803576F4`.
///
/// `// inferred:` state-id factory. [`register_states_80c37030`] calls it once while
/// registering `daEnBossLarry_c::StateID_DieFumi` and stores the result in
/// that state's `+0x30` word. The same word is returned by the Castle Iggy
/// factory [`return_data_803576f4_80c047b0`]; the two factories are separate bodies.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c379c0`, address `0x80C379C0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c379c0_FUN_80c379c0.c`.
///
/// # Returns
/// `0x803576F4`, one of the three distinct values in the Larry table.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c379c0() -> u32 {
    0x8035_76F4
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Larry teardown pair; the sibling
/// [`call_interface_slot_24_80c37c80`] differs only in the hidden `r12` adjustment (`+0x18` here,
/// `+0x24` there).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37c50`, address `0x80C37C50`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37c50_FUN_80c37c50.c`.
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
pub unsafe fn call_interface_slot_18_80c37c50(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// `// inferred:` second half of the Larry teardown pair; byte-identical to
/// [`call_interface_slot_18_80c37c50`] except for the hidden `r12` adjustment, which is `+0x24`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c37c80`, address `0x80C37C80`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c37c80_FUN_80c37c80.c`.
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
pub unsafe fn call_interface_slot_24_80c37c80(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
