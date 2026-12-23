//! `daEnBossMorton_c`: 37 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c43860Slot, Rec80c46640Current, RecDEnTorideKokoopaEffectNames};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossMorton};
use crate::game::bosses::*;


/// Bounce/phase runner, Morton-range variant with a different facing flip.
///
/// The body matches [`da_en_boss_iggy_execute_state_shell_atk`] state for state, with three differences:
/// the bounce constant is `0x80C58B00`, the played id is `0x512`, the child
/// helper is `0x80C43D10`, and the final action string is `0x80C70604`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c44770`, address `0x80C44770`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44770_FUN_80c44770.c`.
///
/// # Arguments
/// * `actor` - actor with the shared action layout.
///
/// # Side effects
/// Field/physics updates, a facing flip, two speed negations, a heading
/// increment and an action dispatch.
///
/// # Safety
/// `actor` must be a live actor with its vtable and animation controller.
///
/// # Confidence
/// medium - the stores and branches are exact; the Morton-range attribution
/// comes from the neighbouring registrar, and the remaining callee roles are
/// inferred from the sibling above.
pub unsafe fn da_en_boss_morton_execute_state_shell_atk(actor: usize) {
    platform::call1(0x8006_CD90, actor as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) != 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8B00))));
    }

    let contact = platform::call2(0x8006_FA40, (actor + DActor::OFFSET_BC) as u32, 0);
    if contact != 0 {
        platform::call1(0x800A_AF80, actor as u32);
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x512, 0);
        DActor::at(actor).set_facing(DActor::at(actor).facing() ^ 1);
        DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        DBaseActor::at(actor).speed_target().set_x(-DBaseActor::at(actor).speed_target().x());
    }

    vcall1(actor + DaEnBossMorton::OFFSET_VPTR, 0x544, actor as u32);
    platform::call2(crate::platform::rel(0x80C4_3D10), actor as u32, u32::from(contact != 0));
    vcall1(actor + DaEnBossMorton::OFFSET_VPTR, 0x570, actor as u32);

    DBaseActor::at(actor).angle().set_y(((DBaseActor::at(actor).angle().y() as u16).wrapping_add(DEnTorideKokoopa::at(actor).shell_spin() as u16)) as i16);

    match DActor::at(actor).action_state() as i32 {
        1 => {
            if DEn::at(actor).timer_0() == 0 {
                DActor::at(actor).set_action_state(2);
            }
        }
        2 => {
            vcall2(actor + DaEnBossMorton::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C7_0604));
        }
        _ => {}
    }
}

/// State entry that binds `jump_quake_ed`, rings the quake and starts the
/// `0x4B5` controller clip.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44570`, address `0x80C44570`, size 212 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44570_FUN_80c44570.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, controller
///   `+0x544` and timer `+0x500`.
///
/// # Side effects
/// Binds `jump_quake_ed` (`0x80C68944`) with blend `0x80C58B00` and rate
/// `0x80C58AFC`, zeroes the three speeds from `0x80C58B00`, sends sound event
/// `0x800D8C60(..., 0, 1, 0, 0)`, runs [`relay_stomp_to_players_80c43860`] to relay the quake,
/// plays controller clip `0x4B5` and writes timer `0x3C`.
///
/// # Safety
/// The model, animation, controller and audio object must be valid.
///
/// # Confidence
/// high - the clip, effect call, relay call and timer are literal.
pub unsafe fn da_en_boss_morton_initialize_state_quake(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_8944), // observed: "jump_quake_ed"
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
        platform::read_f32(crate::platform::rel(0x80C5_8B00)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8B00));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(speed));

    platform::call5(
        0x800D_8C60,
        platform::read_u32(0x8042_A008),
        0,
        1,
        0,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80C4_3860u32), || relay_stomp_to_players_80c43860(actor));
    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4B5, 0);
    DEn::at(actor).set_timer_0(0x3C);
}

/// Binds `demo_escapeA1` to both animation objects with a 4-frame blend.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44c30`, address `0x80C44C30`, size 260 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44c30_FUN_80c44c30.c`.
///
/// # Arguments
/// * `actor` - actor with name source `+0x600`, model `+0x604`, primary
///   animation `+0x644`, secondary handle `+0x6A8` and animation `+0x6AC`.
///
/// # Side effects
/// The blend is `int_to_double(4)` against the bias at `0x80C58B20`; the clip
/// is `demo_escapeA1` (`0x80C6895C`). The second lookup stores its handle at
/// `+0x6A8`, binds `+0x6AC` with blend `0x80C58B00` and applies rate
/// `0x80C58AFC`.
///
/// # Safety
/// Both animation objects and the name source must be valid.
///
/// # Confidence
/// high - the constant 4, the two bind chains and both rates are literal.
pub unsafe fn da_en_boss_morton_initialize_state_demo_fall(actor: usize) {
    let blend = int_to_double(4, read_f64(crate::platform::rel(0x80C5_8B20))) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_895C), // observed: "demo_escapeA1"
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
        blend,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_895C),
    )]);
    DaEnBossMorton::at(actor).set_unk_6a8(secondary[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossMorton::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8B00)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossMorton::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8AFC)) as f64,
        (actor + DaEnBossMorton::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );
}

/// Normalizes the actor to the side of its ground contact and starts a short
/// recovery.
///
/// The side comes from `0x80096240(actor, actor + 0xAC)`; the `+0xF4` value is
/// the `f32` at `0x80C58A38 + side * 4` (`4.0` or `-4.0`), and the `+0x11C`
/// rate is `0.3` (`0x80C58B50`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c446f0`, address `0x80C446F0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c446f0_FUN_80c446f0.c`.
///
/// # Arguments
/// * `actor` - actor with position `+0xAC`, side byte `+0x348`, flags `+0x120`
///   and the timer `+0x360`.
///
/// # Side effects
/// Writes `+0x348`, clears bit `0x200` of `+0x120`, sets the `+0x500` timer to
/// `200`, and stores `+0x11C`, `+0xF4` and `+0x360 = 1`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the side call, the two-entry table, the mask and all stores are
/// literal.
pub unsafe fn da_en_boss_morton_initialize_state_shell_atk(actor: usize) {
    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    let rate = platform::read_u32(crate::platform::rel(0x80C5_8B50)); // 0.3
    let entry = platform::read_u32(crate::platform::rel(0x80C5_8A38) + side as usize * 4); // +4.0 / -4.0

    DActor::at(actor as usize).set_facing(side);
    DBaseActor::at(actor as usize).set_flags_120(DBaseActor::at(actor as usize).flags_120() & 0xFFFF_FDFF);
    DEn::at(actor).set_timer_0(200);
    DBaseActor::at(actor as usize).set_accel(f32::from_bits(rate));
    DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(entry));
    DActor::at(actor as usize).set_action_state(1);
}

/// Chooses one of two aim heights and forwards it to the clamp.
///
/// `0x800AB9F0` runs first. The elevation starts at `30.0` (0x80C58B38); when
/// the object stored at `+0x5F8` reports nonzero through vtable slot `+0x14`,
/// the elevation becomes `45.0` (0x80C58B3C). The chosen value is handed to
/// [`adjust_x_speed_for_terrain_80c43b20`] with `this`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c44110`, address `0x80C44110`, size 116 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c44110_FUN_80c44110.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x5F8` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One vtable predicate call, `0x800AB9F0` and one [`adjust_x_speed_for_terrain_80c43b20`] call.
///
/// # Safety
/// The object at `+0x5F8` must be live and expose vtable slot `+0x14`.
///
/// # Confidence
/// medium - both constants and the predicate are literal; the export's GQR
/// preamble is noise and the predicate's role is unknown.
pub unsafe fn da_en_boss_morton_initialize_state_jump(this: usize) {
    platform::call1(0x800A_B9F0, this as u32);

    let mut elevation = platform::read_f32(crate::platform::rel(0x80C5_8B38)); // observed: 30.0
    let probe = vcall0(DEnBoss::at(this).hit_points() as usize, 0x14);
    if probe != 0 {
        elevation = platform::read_f32(crate::platform::rel(0x80C5_8B3C)); // observed: 45.0
    }
    platform::in_frame(crate::platform::rel(0x80C4_3B20u32), || adjust_x_speed_for_terrain_80c43b20(elevation, this));
}


/// Registers Morton's 14 `daEnBossMorton_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c45810`, address `0x80C45810`, size 3,132 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c45810_FUN_80c45810.c`.
/// - Removed: the modelled `_savegpr_18` prologue call (`0x802DCD50`) and the
///   `_restgpr_18` epilogue call (`0x802DCD9C`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words and fifteen state-id words, then registers fourteen
/// 0x34-byte states with vtable `0x80C694A0`, runner `0x80C464B0` and the
/// `0x80C42xxx`/`0x80C465xx` factories.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - fourteen complete blocks plus exact table data.
pub unsafe fn register_morton_states_80c45810() {
    // observed: eight static table words written before registration; role unknown.
    platform::write_u32(crate::platform::rel(0x80C68554), platform::read_u32(crate::platform::rel(0x80C58AFCusize)));
    platform::write_u32(crate::platform::rel(0x80C68558), platform::read_u32(crate::platform::rel(0x80C58BBCusize)));
    platform::write_u32(crate::platform::rel(0x80C6855C), platform::read_u32(crate::platform::rel(0x80C58AFCusize)));
    platform::write_u32(crate::platform::rel(0x80C68560), platform::read_u32(crate::platform::rel(0x80C58BC0usize)));
    platform::write_u32(crate::platform::rel(0x80C68564), platform::read_u32(crate::platform::rel(0x80C58AFCusize)));
    platform::write_u32(crate::platform::rel(0x80C68568), platform::read_u32(crate::platform::rel(0x80C58BC4usize)));
    platform::write_u32(crate::platform::rel(0x80C6856C), platform::read_u32(crate::platform::rel(0x80C58AFCusize)));
    platform::write_u32(crate::platform::rel(0x80C68570), platform::read_u32(crate::platform::rel(0x80C58BC8usize)));

    // observed: fifteen state-id words; 0x449 repeats as a separator value.
    platform::write_u32(crate::platform::rel(0x80C68828), 0x4BB);
    platform::write_u32(crate::platform::rel(0x80C68830), 0x4BC);
    platform::write_u32(crate::platform::rel(0x80C68838), 0x449);
    platform::write_u32(crate::platform::rel(0x80C68840), 0x4BD);
    platform::write_u32(crate::platform::rel(0x80C68848), 0x449);
    platform::write_u32(crate::platform::rel(0x80C68850), 0x4BE);
    platform::write_u32(crate::platform::rel(0x80C68858), 0x4B2);
    platform::write_u32(crate::platform::rel(0x80C68860), 0x4B4);
    platform::write_u32(crate::platform::rel(0x80C68868), 0x4B6);
    platform::write_u32(crate::platform::rel(0x80C68870), 0x4B7);
    platform::write_u32(crate::platform::rel(0x80C68878), 0x449);
    platform::write_u32(crate::platform::rel(0x80C68880), 0x4B8);
    platform::write_u32(crate::platform::rel(0x80C68888), 0x4B9);
    platform::write_u32(crate::platform::rel(0x80C68890), 0x449);
    platform::write_u32(crate::platform::rel(0x80C68898), 0x449);

    // observed: s__daEnBossMorton_c__StateID_AirSp_80c6928f + 1
    register_state(crate::platform::rel(0x80C70504), crate::platform::rel(0x80C69098), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42CE0), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C704F8), crate::platform::rel(0x80C69290));
    // observed: s_daEnBossMorton_c__StateID_AirWai_80c692b4
    register_state(crate::platform::rel(0x80C70544), crate::platform::rel(0x80C690BC), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42CF0), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70538), crate::platform::rel(0x80C692B4));
    // observed: s_daEnBossMorton_c__StateID_QuakeF_80c692d8
    register_state(crate::platform::rel(0x80C70584), crate::platform::rel(0x80C690E0), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D00), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70578), crate::platform::rel(0x80C692D8));
    // observed: s_daEnBossMorton_c__StateID_Quake_80c69300
    register_state(crate::platform::rel(0x80C705C4), crate::platform::rel(0x80C69104), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D10), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C705B8), crate::platform::rel(0x80C69300));
    // observed: s_daEnBossMorton_c__StateID_ShellA_80c69320
    register_state(crate::platform::rel(0x80C70604), crate::platform::rel(0x80C69128), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D20), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C705F8), crate::platform::rel(0x80C69320));
    // observed: s_daEnBossMorton_c__StateID_DieFum_80c69348
    register_state(crate::platform::rel(0x80C70644), crate::platform::rel(0x80C6914C), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C46550), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70638), crate::platform::rel(0x80C69348));
    // observed: s_daEnBossMorton_c__StateID_Jump_80c6936c
    register_state(crate::platform::rel(0x80C70684), crate::platform::rel(0x80C69170), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C46540), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70678), crate::platform::rel(0x80C6936C));
    // observed: s_daEnBossMorton_c__StateID_BigJum_80c6938c
    register_state(crate::platform::rel(0x80C706C4), crate::platform::rel(0x80C69194), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C46530), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C706B8), crate::platform::rel(0x80C6938C));
    // observed: s_daEnBossMorton_c__StateID_ShellA_80c693b0
    register_state(crate::platform::rel(0x80C70704), crate::platform::rel(0x80C691B8), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C46520), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C706F8), crate::platform::rel(0x80C693B0));
    // observed: s_daEnBossMorton_c__StateID_DemoFa_80c693d4
    register_state(crate::platform::rel(0x80C70744), crate::platform::rel(0x80C691DC), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D30), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70738), crate::platform::rel(0x80C693D4));
    // observed: s_daEnBossMorton_c__StateID_DemoFa_80c693f8
    register_state(crate::platform::rel(0x80C70784), crate::platform::rel(0x80C69200), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D40), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70778), crate::platform::rel(0x80C693F8));
    // observed: s_daEnBossMorton_c__StateID_DemoEs_80c69420
    register_state(crate::platform::rel(0x80C707C4), crate::platform::rel(0x80C69224), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C46510), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C707B8), crate::platform::rel(0x80C69420));
    // observed: s_daEnBossMorton_c__StateID_DemoEs_80c69448
    register_state(crate::platform::rel(0x80C70804), crate::platform::rel(0x80C69248), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D50), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C707F8), crate::platform::rel(0x80C69448));
    // observed: s_daEnBossMorton_c__StateID_DemoEs_80c69474
    register_state(crate::platform::rel(0x80C70844), crate::platform::rel(0x80C6926C), crate::platform::rel(0x80C694A0), crate::platform::rel(0x80C42D60), crate::platform::rel(0x80C464B0), crate::platform::rel(0x80C70838), crate::platform::rel(0x80C69474));

}

/// Morton state teardown runner (14 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c464b0`, address `0x80C464B0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c464b0_FUN_80c464b0.c`.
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
/// high - identical body; the role comes from the Morton registrar.
pub unsafe fn forward_80c464b0(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Plays the movement-dependent `Wm_mo_drop` sound/effect and the landing
/// effect for the Morton actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c43d10`, address `0x80C43D10`, size 380 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43d10_FUN_80c43d10.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table at `+0xAF0`, the two effect vtables
///   at `+0xC1C`/`+0xD44`, the shared position at `+0xAE4`, the horizontal
///   speed at `+0xE8` and the vertical speed at `+0xF4`.
/// * `flag` - non-zero enables the second (sound) branch.
///
/// # Side effects
/// Dispatches table entries `+0x28`/`+0x2C` or `+0x28`, then `+0x30`/`+0x34`,
/// then `+0x38` through the `+0xA0` slot of the two effect objects. The
/// threshold for both speed tests is `0x80C58B00`.
///
/// # Safety
/// The table and both effect objects must be valid.
///
/// # Confidence
/// medium - control flow and offsets are exact; the table fields and vtable
/// slots are named by position only.
pub unsafe fn emit_speed_based_effects_80c43d10(actor: usize, flag: i32) {
    let table = DEnTorideKokoopa::at(actor).effect_names() as usize;
    let threshold = platform::read_f32(crate::platform::rel(0x80C5_8B00));
    let speed = DBaseActor::at(actor).speed().x();

    // `fcmpo` / `ble`: an unordered speed takes this arm too.
    if !(speed > threshold) {
        if speed < threshold && RecDEnTorideKokoopaEffectNames::at(table).unk_28() != 0 {
            vcall6(
                actor + DaEnBossMorton::OFFSET_UNK_C1C,
                0xA0,
                (actor + DaEnBossMorton::OFFSET_UNK_C1C) as u32,
                RecDEnTorideKokoopaEffectNames::at(table).unk_2c(),
                0,
                (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                0,
                0,
            );
        }
    } else {
        let effect = RecDEnTorideKokoopaEffectNames::at(table).unk_28();
        if effect != 0 {
            vcall6(
                actor + DaEnBossMorton::OFFSET_UNK_C1C,
                0xA0,
                (actor + DaEnBossMorton::OFFSET_UNK_C1C) as u32,
                effect as u32,
                0,
                (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                0,
                0,
            );
        }
    }

    if flag != 0 {
        let sound = RecDEnTorideKokoopaEffectNames::at(table).unk_30();
        // `cror eq,gt,eq` / `bne`: anything not `>=` (unordered too) takes `+0x34`.
        if !(DBaseActor::at(actor).speed_target().x() >= threshold) {
            if sound != 0 {
                platform::call5(
                    0x8016_C890,
                    RecDEnTorideKokoopaEffectNames::at(table).unk_34(),
                    0,
                    (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                    0,
                    0,
                );
            }
        } else if sound != 0 {
            platform::call5(
                0x8016_C890,
                sound as u32,
                0,
                (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
                0,
                0,
            );
        }
    }

    let effect = RecDEnTorideKokoopaEffectNames::at(table).unk_38();
    if effect != 0 {
        vcall6(
            actor + DaEnBossMorton::OFFSET_UNK_D44,
            0xA0,
            (actor + DaEnBossMorton::OFFSET_UNK_D44) as u32,
            effect as u32,
            0,
            (actor + DEnTorideKokoopa::OFFSET_SHELL_JOINT_POS) as u32,
            0,
            0,
        );
    }
}

/// Emits the `Wm_mo_drop` effect through the actor's effect object.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c43e90`, address `0x80C43E90`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43e90_FUN_80c43e90.c`.
///
/// # Arguments
/// * `actor` - effect owner with the effect object at `+0xAF4` and the origin
///   at `+0xAD8/+0xADC`.
///
/// # Side effects
/// Calls the object's `+0xA0` slot with the name `0x80C68908`
/// (`Wm_mo_drop`), a zero, the three-word origin and two zeros. The z word is
/// the constant `0x80C58B30`.
///
/// # Safety
/// The effect object must be valid.
///
/// # Confidence
/// high - name address and arguments are literal.
pub unsafe fn emit_drop_effect_80c43e90(actor: usize) {
    let mut pos = crate::platform::GuestLocal::new( [
        DEnTorideKokoopa::at(actor).root_joint_pos().x().to_bits(),
        DEnTorideKokoopa::at(actor).root_joint_pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_8B30)),
    ]);
    vcall6(
        actor + DaEnBossMorton::OFFSET_UNK_AF4,
        0xA0,
        (actor + DaEnBossMorton::OFFSET_UNK_AF4) as u32,
        crate::platform::rel(0x80C6_8908),
        0,
        pos.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Emits the `Wm_mo_landsmokebig` effect at the actor's position.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c43ef0`, address `0x80C43EF0`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43ef0_FUN_80c43ef0.c`.
///
/// # Arguments
/// * `actor` - actor whose x/y at `+0xAC/+0xB0` seed the effect origin.
///
/// # Side effects
/// Calls `0x8016C890(0x80C68914, 0, &pos, 0, 0)`; the z word is
/// `0x80C58B30`.
///
/// # Safety
/// `actor` must be valid.
///
/// # Confidence
/// high - the effect name address and offsets are literal.
pub unsafe fn emit_landsmoke_effect_80c43ef0(actor: usize) {
    let mut pos = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_8B30)),
    ]);
    platform::call5(
        0x8016_C890,
        crate::platform::rel(0x80C6_8914),
        0,
        pos.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Initializes a Morton-family boss actor.
///
/// The constructor snapshots the spawn position into `+0xE90..+0xE98`, uses
/// the clip table at `0x80C68510..0x80C686B0` and the effect name
/// `Wm_mo_shelltail` (`0x80C58A44`). The clip-name block at `+0x750..+0x760`
/// is installed before the physics probe, unlike the Iggy/Larry order.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c42d70`, address `0x80C42D70`, size 392 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d70_FUN_80c42d70.c`.
///
/// # Arguments
/// * `actor` - allocated boss actor.
///
/// # Returns
/// `1`, the constructor-success value.
///
/// # Side effects
/// Writes the full initial actor state and the spawn-position copy.
///
/// # Safety
/// `actor` must point to a writable object of at least `0xAF4` bytes.
///
/// # Confidence
/// medium - stores and calls are exact; field roles are inferred.
pub unsafe fn init_morton_actor_80c42d70(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossMorton::OFFSET_MODEL_CALLBACK) as u32);

    let light = platform::read_u32(crate::platform::rel(0x80C5_8AFC));
    let base = platform::read_u32(crate::platform::rel(0x80C5_8B00));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_8B04));
    let other = platform::read_u32(crate::platform::rel(0x80C5_8B08));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(base));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(mid));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(mid));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);

    let scale = vcall1(actor + DaEnBossMorton::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;

    DaEnBossMorton::at(actor).set_start_x(DBaseActor::at(actor).pos().x().to_bits());
    DaEnBossMorton::at(actor).set_start_y(f32::from_bits(DBaseActor::at(actor).pos().y().to_bits()));
    DBaseActor::at(actor).angle().set_y(((side * scale as i32) as u16) as i16);
    DaEnBossMorton::at(actor).set_start_z(DBaseActor::at(actor).pos().z().to_bits());

    platform::call0(0x800B_30C0);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_8B0C)));
    DBaseActor::at(actor).set_unk_844(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8B10))));
    DaEnBossMorton::at(actor).set_unk_750(crate::platform::rel(0x80C6_8510)); // &PTR_DAT_80c68510
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_8540)); // &PTR_s_jump_st_80c68540
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_85B4)); // &PTR_s_throw_st_80c685b4
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_8618)); // &PTR_s_damage_80c68618
    DaEnBossMorton::at(actor).set_unk_760(crate::platform::rel(0x80C6_86B0)); // &PTR_DAT_80c686b0

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8A14),
    );
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);
    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_89C0),
        crate::platform::rel(0x80C5_89B0),
        crate::platform::rel(0x80C5_89D0),
    );

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_8A44)); // s_Wm_mo_shelltail
    DaEnBossMorton::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_8828));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);
    1
}

/// Relays a stomp/damage event to the four player actors that share the same
/// side byte.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43860`, address `0x80C43860`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43860_FUN_80c43860.c`.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the image reads the player base
///   from the incoming `r3` (`mr r25,r3`) and has no return value.
///
/// # Arguments
/// * `base` - the shared player base; the incoming `r3`.
///
/// # Side effects
/// For each of four slots it clears `+0xE80`, fetches player `i` with
/// `0x8005F900(i)`, and when that player exists, has a live `+0x1EC` probe and
/// the same byte at `+0x349`, calls `0x80137510(player, 1)`, writes `100` to
/// `+0xE7C` and marks the slot with `+0xE80 = 1`.
///
/// # Safety
/// The locked base object and the four player objects must be valid.
///
/// # Confidence
/// high - the four-slot loop, the three guards and the two stores are literal.
pub unsafe fn relay_stomp_to_players_80c43860(base: usize) {
    for index in 0..4u32 {
        let slot = base + index as usize * 4;
        Rec80c43860Slot::at(slot).set_unk_e80(0);
        let other = platform::call1(0x8005_F900, index) as usize;
        if other != 0
            && platform::call1(0x8007_0CB0, (other + DActor::OFFSET_BC) as u32) != 0
            && DActor::at(other).unk_349() == DActor::at(base).unk_349()
        {
            platform::call2(0x8013_7510, other as u32, 1);
            DaEnBossMorton::at(base).set_countdown(100);
            Rec80c43860Slot::at(slot).set_unk_e80(1);
        }
    }
}

/// Chooses the hit/guard clip pair after a `0x803585C4` controller query.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43fd0`, address `0x80C43FD0`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43fd0_FUN_80c43fd0.c`.
///
/// # Arguments
/// * `actor` - actor with the controller chain `+0x394` and animation
///   controller `+0x544`.
///
/// # Side effects
/// Queries slot `+0x28`/`+0x14` on the controller with the BSS name at
/// `0x80C706C4`. A non-zero result plays clips `0x507` and `0x4B3`; zero plays
/// clip `0x505`.
///
/// # Safety
/// The controller chain and animation controller must be initialized.
///
/// # Confidence
/// high - the query and the three clip ids are literal.
pub unsafe fn play_sounds_by_state_80c43fd0(actor: usize) {
    let controller = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
    let found = vcall2(controller, 0x14, controller as u32, crate::platform::rel(0x80C7_06C4));

    if found != 0 {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x507, 0);
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4B3, 0);
    } else {
        vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x505, 0);
    }
}

/// Decrements the `+0xE7C` countdown and runs the expiry handler at zero.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c430d0`, address `0x80C430D0`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c430d0_FUN_80c430d0.c`.
///
/// # Arguments
/// * `actor` - actor with the controller chain `+0x394` and the countdown at
///   `+0xE7C`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Ticks controller slot `+0x10`, decrements the countdown while it is positive,
/// calls `0x80C43900(actor)` when it reaches zero, then calls
/// `0x80064F50(actor, 0)`.
///
/// # Safety
/// The controller chain must be valid and `actor` live.
///
/// # Confidence
/// high - the decrement, the zero test and both calls are literal.
pub unsafe fn step_countdown_80c430d0(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);

    let remaining = DaEnBossMorton::at(actor).countdown();
    if 0 < remaining {
        let next = remaining - 1;
        DaEnBossMorton::at(actor).set_countdown(next);
        if next == 0 {
            platform::call1(crate::platform::rel(0x80C4_3900), actor as u32);
        }
    }
    platform::call2(0x8006_4F50, actor as u32, 0);
    1
}

/// Writes the four-word angle block at `+0x164..+0x174`.
///
/// The first word is the signed side table at `0x8042C1A0` converted through
/// the `2^52 + 2^31` bias at `0x80C58B20` and multiplied by `0.0`
/// (`0x80C58AE0`), so it is a signed zero. The other three words are the
/// constants `12.0`, `19.0` and `12.0`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43490`, address `0x80C43490`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43490_FUN_80c43490.c`.
///
/// # Arguments
/// * `actor` - actor with the side byte `+0x348` and the angle block at
///   `+0x164`.
///
/// # Side effects
/// Four `f32` stores.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the table index, the integer-to-double idiom and all four constants
/// are literal.
pub unsafe fn set_collider_offset_and_size_80c43490(actor: usize) {
    let bias = read_f64(crate::platform::rel(0x80C5_8B20)); // 2^52 + 2^31
    let side = platform::read_u8(0x8042_C1A0 + DActor::at(actor).facing() as usize) as i8;

    DBaseActor::at(actor).set_unk_168(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8AE4)))); // 12.0
    let angle = (int_to_double(side as i32 as u32, bias) as f32)
        * platform::read_f32(crate::platform::rel(0x80C5_8AE0)); // 0.0
    DBaseActor::at(actor).set_unk_16c(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8AE8)))); // 19.0
    DActor::at(actor).set_unk_170_u32(platform::read_u32(crate::platform::rel(0x80C5_8AEC))); // 12.0
    DBaseActor::at(actor).set_unk_164(angle);
}

/// Runs the per-player radius hook for four consecutive `+0xE80` slots.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43900`, address `0x80C43900`, size 100 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43900_FUN_80c43900.c`.
///
/// # Arguments
/// * `owner` - first `+0xE80` slot word; the loop advances by one word.
///
/// # Side effects
/// Calls `0x8005F900(index)` four times and, when both the player and the slot
/// word are non-zero, calls `0x80137650` once per player.
///
/// # Safety
/// `owner + 0xE80 + 0xC` must be readable.
///
/// # Confidence
/// medium - the loop and guard are literal; `0x80137650` is printed without
/// arguments, so its receiver is recovered by convention.
pub unsafe fn release_flagged_players_80c43900(mut owner: usize) {
    let mut index = 0u32;
    while index < 4 {
        let player = platform::call1(0x8005_F900, index) as usize;
        if player != 0 && DaEnBossMorton::at(owner).unk_e80() != 0 {
            // unknown: the export prints `func_0x80137650();`; r3 still holds
            // the player at the call site.
            platform::call1(0x8013_7650, player as u32);
        }
        index += 1;
        owner += 4;
    }
}

/// Allocates and constructs a `0xEA0`-byte actor with two interface vtables.
///
/// `0x801628C0(0xEA0)` returns the block; the shared base constructor
/// `0x800A88A0` then runs, class vtable `0x80C68998` is installed at `+0x60`,
/// interface vtable `0x80C68FE8` at `+0xE74`, and the self pointer at `+0xE78`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42c80`, address `0x80C42C80`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42c80_FUN_80c42c80.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0xEA0` bytes and writes three fields.
///
/// # Safety
/// The allocator and base constructor must be valid.
///
/// # Confidence
/// medium - the size, both vtables and the self pointer are literal; the
/// base-constructor argument is inferred from the identical wave-21 body
/// [`da_en_boss_iggy_c_class_init`].
pub unsafe fn da_en_boss_morton_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xEA0) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossMorton::OFFSET_VPTR, crate::platform::rel(0x80C6_8998));
        platform::write_u32(this + DaEnBossMorton::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C6_8FE8));
        DaEnBossMorton::at(this).set_self_ptr(this as u32);
    }
    this
}

/// Forwards the current collision handle to the selected partner object.
///
/// `0x8005F900(*(this + 0x764))` resolves the collision handle. When the
/// `+0x770` gate is set, `0x80162D00` selects the partner. The partner receives
/// a sixteen-byte block filled by `0x8006CED0` through class slot `+0x128`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43670`, address `0x80C43670`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43670_FUN_80c43670.c`.
///
/// # Arguments
/// * `this` - actor with the collision word `+0x764` and gate `+0x770`.
///
/// # Side effects
/// One collision query, one optional selection and one virtual call.
///
/// # Safety
/// `this` must be live; the partner must accept the buffer.
///
/// # Confidence
/// high - the original body is byte-identical to [`send_player_position_to_linked_actor_80c191a0`]; this
/// translation dispatches through `target + 0x60`, as the C expression
/// `*(int *)(target + 0x60)` requires. Only the address differs.
pub unsafe fn send_player_position_to_linked_actor_80c43670(this: usize) {
    let source = platform::call1(0x8005_F900, DEnTorideKokoopa::at(this).look_player_no());
    if source != 0 {
        let target = if DEnTorideKokoopa::at(this).base_id() == 0 {
            0
        } else {
            platform::call1(0x8016_2D00, DEnTorideKokoopa::at(this).base_id())
        };
        if target != 0 {
            let mut buffer = crate::platform::GuestLocal::new( [0u32; 4]);
            platform::call2(0x8006_CED0, buffer.as_mut_ptr() as u32, source);
            vcall2(
                target as usize + 0x60,
                0x128,
                target,
                buffer.as_mut_ptr() as u32,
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
/// `FUN_80c46640`, address `0x80C46640`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46640_FUN_80c46640.c`.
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
pub unsafe fn find_pending_chain_node_80c46640(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c46640Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C4_6640u32), || find_pending_chain_node_80c46640(Rec80c46640Current::at(current).unk_30() as usize))
    }
}

/// Clamps the vertical aim against the ground under two sampled targets.
///
/// The body builds two candidate heights around the actor's `+0xAC` height:
/// `base + spread * (target - 10)` (0x80C58B2C is `10.0`) and
/// `base + spread * (target + 10)`, where `spread` is the signed direction byte
/// `0x8042C1A0[+0x348]` converted through the `0x43300000` idiom with the bias
/// at `0x80C58B20`. A random sample (`0x800B30C0`) is added to `+0x840` or
/// `+0x844` depending on the facing byte `+0x348`; when the sample is inside
/// the candidate window the body returns without touching the velocity.
/// Otherwise it queries the ground at both candidates through `0x80070BA0`
/// with the height `8.0` (0x80C58B08) plus `+0xE94` and the collision byte
/// `+0x38F`. If the two ground codes differ, the vertical speed `+0xE8` is
/// multiplied by `(1.0 + target) / target` (0x80C58AFC is `1.0`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c43b20`, address `0x80C43B20`, size 372 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c43b20_FUN_80c43b20.c`.
///
/// # Arguments
/// * `target` - aim height offset, in world units; the caller supplies `30.0`
///   or `45.0`.
/// * `actor` - actor with the facing index `+0x348`, the base height `+0xAC`,
///   the window `+0x840/+0x844`, the ground offset `+0xE94` and the vertical
///   speed `+0xE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two ground queries and one write to `+0xE8`.
///
/// # Safety
/// The direction table, the actor and the ground query must be valid.
///
/// # Confidence
/// medium - every store, branch and constant is literal; the export's
/// paired-single/GQR preamble and its `double` promotion of single-precision
/// values are decompiler artifacts, modelled as `f32` here, and the direction
/// table's role is inferred from [`da_en_boss_ludwig_initialize_state_air_rise_1st`]/[`da_en_boss_koopa_initialize_state_defeat`].
pub unsafe fn adjust_x_speed_for_terrain_80c43b20(target: f32, actor: usize) {
    // unknown: the export opens with four `unaff_GQR0`/`ldexpf` blocks from the
    // paired-single register save area; they have no memory effect.
    let base = DBaseActor::at(actor).pos().x() as f64;
    let direction = platform::read_u8(0x8042_C1A0 + DActor::at(actor).facing() as usize)
        as i8;
    let spread = int_to_double(direction as i32 as u32, read_f64(crate::platform::rel(0x80C5_8B20))) as f32;
    let half = platform::read_f32(crate::platform::rel(0x80C5_8B2C)); // observed: 10.0

    let down = ((target as f64) - (half as f64)) as f32;
    let up = ((half as f64) + (target as f64)) as f32;
    let low = (base + (spread * down) as f64) as f32 as f64;
    let high = (base + (spread * up) as f64) as f32 as f64;

    // unknown: the export prints three leftover float registers as arguments to
    // 0x800B30C0; the function is the crate-wide no-argument f32 sampler.
    let first_sample =
        (platform::read_f32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT) + call_f32_0(0x800B_30C0)) as f64;
    let second_sample =
        (DBaseActor::at(actor).unk_844() + call_f32_0(0x800B_30C0)) as f64;

    let inside = if DActor::at(actor).facing() == 0 {
        first_sample <= high
    } else {
        high <= second_sample
    };
    if inside {
        return;
    }

    let ground = (platform::read_f32(crate::platform::rel(0x80C5_8B08)) + DaEnBossMorton::at(actor).start_y()) as f64;
    let mask = DActor::at(actor).layer() as u32;
    let low_code = call_ff_u(0x8007_0BA0, low, ground, mask);
    let high_code = call_ff_u(0x8007_0BA0, high, ground, mask);
    if low_code != high_code {
        let ratio = (1.0f32 + target) / target;
        DBaseActor::at(actor).speed().set_x(DBaseActor::at(actor).speed().x() * ratio);
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`compare_name_suffix_80c18470`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46720`, address `0x80C46720`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46720_FUN_80c46720.c`.
///
/// # Confidence
/// medium - byte-identical to [`compare_name_suffix_80c37b90`] after relocation; the two string
/// helpers are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c46720(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// --- Morton: the fourteen remaining state-id factories ---------------------
//
// 0x80C45810 registers fourteen Morton states and calls one factory per state.
// This is the complete set of calls that registrar makes, so the block closes
// the Morton table. Nine entries return 0x80377A04; the five entries at
// 0x80C46510..0x80C46550 return the distinct words listed below.

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_AirSpin` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42ce0`, address `0x80C42CE0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42ce0_FUN_80c42ce0.c`.
///
/// # Returns
/// `0x80377A04`, the word shared by nine of the fourteen Morton entries.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42ce0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_AirWait` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42cf0`, address `0x80C42CF0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42cf0_FUN_80c42cf0.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42cf0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_QuakeFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d00`, address `0x80C42D00`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d00_FUN_80c42d00.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d00() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_Quake` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d10`, address `0x80C42D10`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d10_FUN_80c42d10.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d10() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_ShellAtk_Ed` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d20`, address `0x80C42D20`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d20_FUN_80c42d20.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d20() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DemoFall` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d30`, address `0x80C42D30`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d30_FUN_80c42d30.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d30() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DemoFallEd` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d40`, address `0x80C42D40`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d40_FUN_80c42d40.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d40() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DemoEscape_Ready` and stores the
/// result in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d50`, address `0x80C42D50`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d50_FUN_80c42d50.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d50() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DemoEscape_Jump` and stores the
/// result in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42d60`, address `0x80C42D60`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42d60_FUN_80c42d60.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other eight entries in this group.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c42d60() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Morton state id `0x80358804`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DemoEscape_St` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46510`, address `0x80C46510`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46510_FUN_80c46510.c`.
///
/// # Returns
/// `0x80358804`; one of the five distinct values in the Morton
/// `0x80C46510..0x80C46550` block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358804_80c46510() -> u32 {
    0x8035_8804
}

/// Returns the opaque Morton state id `0x80358584`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_ShellAtk` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46520`, address `0x80C46520`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46520_FUN_80c46520.c`.
///
/// # Returns
/// `0x80358584`; one of the five distinct values in the Morton
/// `0x80C46510..0x80C46550` block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358584_80c46520() -> u32 {
    0x8035_8584
}

/// Returns the opaque Morton state id `0x80358204`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_BigJump` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46530`, address `0x80C46530`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46530_FUN_80c46530.c`.
///
/// # Returns
/// `0x80358204`; one of the five distinct values in the Morton
/// `0x80C46510..0x80C46550` block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358204_80c46530() -> u32 {
    0x8035_8204
}

/// Returns the opaque Morton state id `0x80358184`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_Jump` and stores the result in that
/// state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46540`, address `0x80C46540`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46540_FUN_80c46540.c`.
///
/// # Returns
/// `0x80358184`; one of the five distinct values in the Morton
/// `0x80C46510..0x80C46550` block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358184_80c46540() -> u32 {
    0x8035_8184
}

/// Returns the opaque Morton state id `0x803576F4`.
///
/// `// inferred:` state-id factory. [`register_morton_states_80c45810`] calls it once while
/// registering `daEnBossMorton_c::StateID_DieFumi` and stores the result in
/// that state's `+0x30` word. The same word is returned by the Castle Iggy
/// factory [`return_data_803576f4_80c047b0`] and the Larry factory [`return_data_803576f4_80c379c0`]; the bodies
/// are separate.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46550`, address `0x80C46550`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46550_FUN_80c46550.c`.
///
/// # Returns
/// `0x803576F4`; one of the five distinct values in the Morton
/// `0x80C46510..0x80C46550` block.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803576f4_80c46550() -> u32 {
    0x8035_76F4
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Roy teardown pair; the sibling
/// [`call_interface_slot_24_80c46810`] differs only in the hidden `r12` adjustment (`+0x18` here,
/// `+0x24` there). The pair sits immediately before the Roy base constructor
/// [`da_en_boss_roy_c_class_init`] and the `0x80C468E0` factory block.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c467e0`, address `0x80C467E0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c467e0_FUN_80c467e0.c`.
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
pub unsafe fn call_interface_slot_18_80c467e0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the Roy teardown pair; byte-identical to
/// [`call_interface_slot_18_80c467e0`] except for the hidden `r12` adjustment, which is `+0x24`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c46810`, address `0x80C46810`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c46810_FUN_80c46810.c`.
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
pub unsafe fn call_interface_slot_24_80c46810(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
