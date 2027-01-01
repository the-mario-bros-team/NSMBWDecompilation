//! `daEnBossCastleWendy_c`: 24 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c18390Current, RecDaEnBossCastleWendyInitializeStateDieFumiState, RecGlobal80429d40};
use crate::game::layouts::{DActor, DBaseActor, DEnBoss, DEnTorideKokoopa, DaEnBossCastleWendy};
use crate::game::bosses::*;


/// Advances the model and switches state when both hit flags are clear.
///
/// Slot `+0x1C` of the model at `+0x604` is called first. The object returned
/// by the controller chain at `+0xFA0`/`+0x394` is queried twice through slot
/// `+0x14` against `0x80830000` and `0x80830040`; the class transition slot
/// `+0xD4` fires only when both queries return zero.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c169a0`, address `0x80C169A0`, size 208 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c169a0_FUN_80c169a0.c`.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x604` and effect at `+0xFA0`.
///
/// # Side effects
/// Model update, two queries and a conditional class transition.
///
/// # Safety
/// Every vtable in the chain must be valid.
///
/// # Confidence
/// medium - the `-u | u >= 0` test is reproduced literally; the intermediate
/// call at slot `+0x28` is printed without its receiver, reconstructed as the
/// sub-object at `+0x394`.
pub unsafe fn da_en_boss_castle_wendy_execute_state_demo_awake(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);

    let owner = DaEnBossCastleWendy::at(actor).effect_fa0() as usize;
    let sub = owner + 0x394;
    let result = vcall1(sub, 0x28, sub as u32);
    let value = vcall2(result as usize, 0x14, result, crate::platform::rel(0x8083_0000));
    if (value.wrapping_neg() | value) as i32 >= 0 {
        let owner = DaEnBossCastleWendy::at(actor).effect_fa0() as usize;
        let sub = owner + 0x394;
        let result = vcall1(sub, 0x28, sub as u32);
        let value = vcall2(result as usize, 0x14, result, crate::platform::rel(0x8083_0040));
        if (value.wrapping_neg() | value) as i32 >= 0 {
            vcall2(actor + DaEnBossCastleWendy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_DEF4));
        }
    }
}

/// Per-frame `jumpA` handler.
///
/// Plays `jumpA` on dry ground or `jumpA_water` in water, advances the clip
/// cursor `+0xFB8` by the frame delta, rebuilds the motion words from
/// `+0xFA4..+0xFAC` and `+0x114` scaled by `0x80C57844` (dry) or
/// `0x80C5E320` (water), then runs physics and the ground probe.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c16b10`, address `0x80C16B10`, size 376 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c16b10_FUN_80c16b10.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, motion
///   `+0xFA4..+0xFB8` and water flag `+0xFB4`.
///
/// # Side effects
/// Binds the clip, calls `0x800E7970`, `0x80168FE0`, the model update,
/// `0x800955F0`, class slot `+0x52C`, `0x800AA150`, `0x800AA620` and the
/// ground probe `0x80072BC0`; writes `+0xE8..+0xF0`, `+0xFA8` and `+0xFB8`.
///
/// # Safety
/// Model, animation and class objects must be initialized.
///
/// # Confidence
/// high - the arithmetic and call order are literal; the GQR preamble is
/// compiler bookkeeping and is not translated.
pub unsafe fn da_en_boss_castle_wendy_execute_state_jump(actor: usize) {
    let delta = call_f32_1(0x8016_80C0, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) as f64;
    let name = if DaEnBossCastleWendy::at(actor).unk_fb4() == 0 {
        crate::platform::rel(0x80C5_E28C) // s_jumpA
    } else {
        crate::platform::rel(0x80C5_E280) // s_jumpA_water
    };
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, name)]);
    call_ff_uuuu(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x80C5_7838)) as f64,
        delta,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_1(
        0x8016_8FE0,
        DaEnBossCastleWendy::at(actor).anim_fb8() as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    DaEnBossCastleWendy::at(actor).set_anim_fb8((DaEnBossCastleWendy::at(actor).anim_fb8() as f64 + delta) as f32);

    let mut scale = platform::read_f32(crate::platform::rel(0x80C5_7844));
    if DaEnBossCastleWendy::at(actor).unk_fb4() != 0 {
        scale = platform::read_f32(crate::platform::rel(0x80C5_E320));
    }
    let z_velocity = DaEnBossCastleWendy::at(actor).velocity_z() * scale;
    let y_velocity = DaEnBossCastleWendy::at(actor).velocity_y() + DBaseActor::at(actor as usize).gravity() * scale;
    let x_velocity = DaEnBossCastleWendy::at(actor).velocity_x() * scale;
    DaEnBossCastleWendy::at(actor).set_velocity_y(y_velocity);
    let y_scaled = y_velocity * scale;
    DBaseActor::at(actor as usize).speed().set_x(x_velocity);
    DBaseActor::at(actor as usize).speed().set_y(y_scaled);
    DBaseActor::at(actor as usize).speed().set_z(z_velocity);

    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + DaEnBossCastleWendy::OFFSET_VPTR, 0x52C, actor as u32);
    platform::call1(0x800A_A150, actor as u32);
    platform::call2(0x800A_A620, actor as u32, 0x400);
    let ground = platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) as i32;
    if ground != 0 {
        vcall2(actor + DaEnBossCastleWendy::OFFSET_VPTR, 0xD4, actor as u32, 0x8035_8244);
    }
}

/// Per-frame `jumpB` handler.
///
/// Identical in shape to [`da_en_boss_castle_wendy_execute_state_jump`]; only the clip names differ:
/// `jumpB` on dry ground and `jumpB_water` in water.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c16d00`, address `0x80C16D00`, size 376 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c16d00_FUN_80c16d00.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, motion
///   `+0xFA4..+0xFB8` and water flag `+0xFB4`.
///
/// # Side effects
/// As [`da_en_boss_castle_wendy_execute_state_jump`], with the `jumpB` clip pair.
///
/// # Safety
/// Model, animation and class objects must be initialized.
///
/// # Confidence
/// high - byte-for-byte the same body as [`da_en_boss_castle_wendy_execute_state_jump`] except the two clip
/// addresses.
pub unsafe fn da_en_boss_castle_wendy_execute_state_big_jump(actor: usize) {
    let delta = call_f32_1(0x8016_80C0, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) as f64;
    let name = if DaEnBossCastleWendy::at(actor).unk_fb4() == 0 {
        crate::platform::rel(0x80C5_E2A0) // s_jumpB
    } else {
        crate::platform::rel(0x80C5_E294) // s_jumpB_water
    };
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, name)]);
    call_ff_uuuu(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x80C5_7838)) as f64,
        delta,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_1(
        0x8016_8FE0,
        DaEnBossCastleWendy::at(actor).anim_fb8() as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    DaEnBossCastleWendy::at(actor).set_anim_fb8((DaEnBossCastleWendy::at(actor).anim_fb8() as f64 + delta) as f32);

    let mut scale = platform::read_f32(crate::platform::rel(0x80C5_7844));
    if DaEnBossCastleWendy::at(actor).unk_fb4() != 0 {
        scale = platform::read_f32(crate::platform::rel(0x80C5_E320));
    }
    let z_velocity = DaEnBossCastleWendy::at(actor).velocity_z() * scale;
    let y_velocity = DaEnBossCastleWendy::at(actor).velocity_y() + DBaseActor::at(actor as usize).gravity() * scale;
    let x_velocity = DaEnBossCastleWendy::at(actor).velocity_x() * scale;
    DaEnBossCastleWendy::at(actor).set_velocity_y(y_velocity);
    let y_scaled = y_velocity * scale;
    DBaseActor::at(actor as usize).speed().set_x(x_velocity);
    DBaseActor::at(actor as usize).speed().set_y(y_scaled);
    DBaseActor::at(actor as usize).speed().set_z(z_velocity);

    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + DaEnBossCastleWendy::OFFSET_VPTR, 0x52C, actor as u32);
    platform::call1(0x800A_A150, actor as u32);
    platform::call2(0x800A_A620, actor as u32, 0x400);
    let ground = platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32) as i32;
    if ground != 0 {
        vcall2(actor + DaEnBossCastleWendy::OFFSET_VPTR, 0xD4, actor as u32, 0x8035_8244);
    }
}

/// State entry that starts the `damage` clip and zeros the velocity.
///
/// [`da_en_boss_wendy_initialize_state_die_fumi`] is called first (the export prints it without arguments;
/// the receiver is `actor`). The three current velocity words `+0xE8..+0xF0`
/// are saved to `+0xFA4..+0xFAC`, the vertical speed `+0xB4` and the word
/// `+0xF8` are overwritten, the absolute word `0x8082FFEC` becomes 3 and the
/// actor's slot `+0x18->+0x3D4` becomes 1. The state words `+0xFBC`, `+0xFC0`
/// and the state counter `+0x360` are then set.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c17550`, address `0x80C17550`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c17550_FUN_80c17550.c`.
///
/// # Arguments
/// * `actor` - actor entering the state.
///
/// # Side effects
/// Calls [`da_en_boss_wendy_initialize_state_die_fumi`] and writes the velocity copy, `+0xB4`, `+0xF8`,
/// `0x8082FFEC`, the owner flag at `+0x3D4`, `+0xFBC`, `+0xFC0` and `+0x360`.
///
/// # Safety
/// `actor` must be live, and `0x80429D40` must be an initialized owner
/// object.
///
/// # Confidence
/// medium - the stores are literal; the export prints the first call without
/// its receiver, reconstructed as `actor`.
pub unsafe fn da_en_boss_castle_wendy_initialize_state_die_fumi(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80C4_D1C0u32), || da_en_boss_wendy_initialize_state_die_fumi(actor));

    let vertical = platform::read_u32(crate::platform::rel(0x80C5_786C));
    DaEnBossCastleWendy::at(actor).set_velocity_x(f32::from_bits(DBaseActor::at(actor as usize).speed().x().to_bits()));
    DaEnBossCastleWendy::at(actor).set_velocity_y(f32::from_bits(DBaseActor::at(actor as usize).speed().y().to_bits()));
    DaEnBossCastleWendy::at(actor).set_velocity_z(f32::from_bits(DBaseActor::at(actor as usize).speed().z().to_bits()));
    DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(vertical));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_E328))));
    platform::write_u32(crate::platform::rel(0x8082_FFEC), 3);

    let owner = platform::read_u32(0x8042_9D40) as usize;
    let state = RecGlobal80429d40::at(owner).unk_18() as usize;
    RecDaEnBossCastleWendyInitializeStateDieFumiState::at(state).set_unk_3d4(1);

    DaEnBossCastleWendy::at(actor).set_unk_fbc(2);
    DaEnBossCastleWendy::at(actor).set_unk_fc0(0xFFFF_FFFF);
    DActor::at(actor as usize).set_action_state(1);
}


/// Allocates the `0xFD0`-byte actor and installs its class vtables.
///
/// `// observed:` the vtable word at `+0x60` is written twice: `0x80C6AC34`
/// first and `0x80C5E360` last, so only the second value survives.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c15c20`, address `0x80C15C20`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15c20_FUN_80c15c20.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when allocation failed.
///
/// # Side effects
/// Allocates `0xFD0` bytes, writes the two class vtables, the embedded
/// controller vtable `0x80C5A938` and the back-pointer `+0xE78`.
///
/// # Safety
/// The runtime allocator must be ready.
///
/// # Confidence
/// high - every allocation, store and guard is literal.
pub unsafe fn da_en_boss_castle_wendy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0xFD0) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossCastleWendy::OFFSET_VPTR, crate::platform::rel(0x80C6_AC34));
        DaEnBossCastleWendy::at(this).set_unk_e74(crate::platform::rel(0x80C5_E988));
        DaEnBossCastleWendy::at(this).set_self_ptr(this as u32);
        platform::call1(0x802D_7AA0, (this + DaEnBossCastleWendy::OFFSET_EFFECT) as u32);
        platform::write_u32(this + DaEnBossCastleWendy::OFFSET_EFFECT, crate::platform::rel(0x80C5_A938));
        platform::write_u32(this + DaEnBossCastleWendy::OFFSET_VPTR, crate::platform::rel(0x80C5_E360));
    }
    this
}

/// Destroys the `0xFD0`-byte actor.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c15cf0`, address `0x80C15CF0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15cf0_FUN_80c15cf0.c`.
///
/// # Arguments
/// * `this` - actor to destroy, or null.
/// * `free_it` - positive means "release after teardown".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Tears down `+0xE7C` with `0x802D7B20`, calls `0x800A8B10` and optionally
/// `0x80162920`.
///
/// # Safety
/// `this` must be null or a live object from [`da_en_boss_castle_wendy_c_class_init`].
///
/// # Confidence
/// high - the nested null test and the call order are literal.
pub unsafe fn destroy_actor_80c15cf0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        if (this as u32).wrapping_add(0xE7C) != 0 {
            platform::call2(
                0x802D_7B20,
                (this + DaEnBossCastleWendy::OFFSET_EFFECT) as u32,
                0,
            );
        }
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Moves the actor to its spawn point and attaches effect `0x111`.
///
/// The old position is saved at `+0xF94..+0xF9C`, then `+0xAC/+0xB0/+0xB4`
/// are advanced by `0x80C5E314/E318` and `0x80C57838 + 0x80C5E31C`. The three
/// saved words are copied to the absolute words `0x8082FFE0..0x8082FFE8`
/// with `0x8082FFEC = 0`. The effect handle lands at `+0xFA0` and the water
/// flag `+0xFB4` is cleared.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c15d60`, address `0x80C15D60`, size 228 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15d60_FUN_80c15d60.c`.
///
/// # Arguments
/// * `actor` - actor to reposition.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes the actor position, calls [`init_wendy_actor_80c4a940`], writes three absolute
/// DOL words and spawns effect `0x111`.
///
/// # Safety
/// `actor` must be a live actor and the effect factory must be ready.
///
/// # Confidence
/// medium - all arithmetic is literal; the export prints
/// `FUN_80c4a940()` without its receiver, reconstructed as `actor`.
pub unsafe fn offset_position_and_spawn_actor_111_80c15d60(actor: usize) -> u32 {
    let z = platform::read_f32(crate::platform::rel(0x80C5_7838));
    DaEnBossCastleWendy::at(actor).set_base_x(DBaseActor::at(actor).pos().x());
    DaEnBossCastleWendy::at(actor).set_base_y(DBaseActor::at(actor).pos().y());
    DaEnBossCastleWendy::at(actor).set_base_z(z);
    let z = z + platform::read_f32(crate::platform::rel(0x80C5_E31C));
    let y = DBaseActor::at(actor).pos().y() + platform::read_f32(crate::platform::rel(0x80C5_E318));
    DBaseActor::at(actor).pos().set_x(DBaseActor::at(actor).pos().x() + platform::read_f32(crate::platform::rel(0x80C5_E314)));
    DBaseActor::at(actor).pos().set_y(y);
    DBaseActor::at(actor).pos().set_z(z);

    platform::in_frame(crate::platform::rel(0x80C4_A940u32), || init_wendy_actor_80c4a940(actor));

    platform::write_u32(crate::platform::rel(0x8082_FFE8), DaEnBossCastleWendy::at(actor).base_z().to_bits());
    platform::write_u32(crate::platform::rel(0x8082_FFE4), DaEnBossCastleWendy::at(actor).base_y().to_bits());
    platform::write_u32(crate::platform::rel(0x8082_FFE0), DaEnBossCastleWendy::at(actor).base_x().to_bits());
    platform::write_u32(crate::platform::rel(0x8082_FFEC), 0);

    let effect = platform::call5(0x8006_4610, 0x111, 0, 0, 0, 0);
    DaEnBossCastleWendy::at(actor).set_effect_fa0(effect);
    DaEnBossCastleWendy::at(actor).set_unk_fb4(0);
    1
}

/// Water/ground impact probe at a requested height.
///
/// The function stores `height` at `+0xFB0`, calls the ground probe
/// `0x800757B0` with the actor x, the requested height and `0x80C5783C` as
/// z, and marks a landing when the probe hit and the remaining distance is
/// below `0x80C57840`. A landing on dry ground
/// (`+0xFB4 == 0`) builds the sound argument `(side << 16) | 1` and plays
/// sound `0x282`; the ground mode is 7 on dry ground and 6 in water.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c15e50`, address `0x80C15E50`, size 348 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15e50_FUN_80c15e50.c`.
///
/// # Arguments
/// * `height` - requested world height, passed and compared as `f64`.
/// * `actor` - actor with the side byte `+0x38F` and water flag `+0xFB4`.
///
/// # Side effects
/// Writes `+0xFB0`, calls the ground probe `0x800757B0`, the sound helper
/// `0x800929F0`, the spline/ground helpers `0x80078410`/`0x8006A4B0` and
/// the audio call `0x80198FC0`.
///
/// # Safety
/// `actor` must be live; the grid and audio globals must be initialized.
///
/// # Confidence
/// high - the store order, the probe arguments and both mode constants are
/// literal. The GQR/`ldexpf` preamble is compiler bookkeeping and is not
/// translated.
pub unsafe fn probe_ground_impact_80c15e50(height: f64, actor: usize) {
    DaEnBossCastleWendy::at(actor).set_unk_fb0(height as f32);

    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        (height as f32).to_bits(),
        platform::read_u32(crate::platform::rel(0x80C5_783C)),
    ]);
    let mut landed = crate::platform::GuestLocal::new( height as f32);
    let hit = platform::call5(
        0x8007_57B0,
        position.as_mut_ptr() as u32,
        ((landed.as_mut_ptr() as *mut f32)) as u32,
        DActor::at(actor).layer() as u32,
        1,
        0xFFFF_FFFF,
    );

    let mut on_ground = false;
    if hit != 0 && ((height - *landed as f64) as f32) < platform::read_f32(crate::platform::rel(0x80C5_7840)) {
        on_ground = true;
    }
    let touched = (DaEnBossCastleWendy::at(actor).unk_fb4() == 0 && on_ground) as u32;

    let mut sound_position = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x80C5_7844)); 3]);
    platform::call5(
        0x8009_29F0,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        (touched.wrapping_neg() >> 31) | ((DActor::at(actor).layer() as u32) << 16),
        0xFFFF_FFFF,
        sound_position.as_mut_ptr() as u32,
    );

    let mut mode = 7u32;
    if DaEnBossCastleWendy::at(actor).unk_fb4() != 0 {
        mode = 6;
    }
    call_ff_uu(
        0x8007_8410,
        DBaseActor::at(actor).pos().x() as f64,
        height,
        platform::read_u32(0x8042_9DD0),
        mode,
    );

    let unk_fb4 = DaEnBossCastleWendy::at(actor).unk_fb4() as u32;
    let audio = platform::read_u32(0x8042_9D60);
    let mut splash = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        splash.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    platform::call5(
        0x8019_8FC0,
        audio,
        0x282,
        splash.as_mut_ptr() as u32,
        unk_fb4,
        0,
    );
}

/// Aligns `value` to the nearest multiple of `*step` around `*target`.
///
/// This is the integer wrap helper used by the actor movement code. It first
/// truncates `(target - value) / step`, then walks the result back inside the
/// half-open `[target, target + step)` window; the sign of `step` selects
/// which loop runs first.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c16320`, address `0x80C16320`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c16320_FUN_80c16320.c`.
///
/// # Arguments
/// * `value` - starting value.
/// * `target_ptr` - pointer to the target value.
/// * `step_ptr` - pointer to the signed step; zero returns `*target_ptr`.
///
/// # Returns
/// The aligned value.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both pointers must be readable and `step` must not cause i32 overflow in
/// the original's unchecked arithmetic.
///
/// # Confidence
/// high - the four loops and the two pointer loads are literal.
pub unsafe fn align_value_to_step_80c16320(value: i32, target_ptr: usize, step_ptr: usize) -> i32 {
    let step = platform::read_i32(step_ptr);
    if step == 0 {
        return platform::read_i32(target_ptr);
    }
    let target = platform::read_i32(target_ptr);
    let mut aligned = value + step * ((target - value) / step);
    if step < 1 {
        while target < aligned {
            aligned += step;
        }
        while aligned <= target + step {
            aligned -= step;
        }
        return aligned;
    }
    while aligned < target {
        aligned += step;
    }
    while target + step <= aligned {
        aligned -= step;
    }
    aligned
}

/// Selects one of two duration words by querying two class slots.
///
/// `// observed:` both queries are virtual calls with no printed argument;
/// the receiver is the object stored at `+0x5F8`. The pair `+0xC`/`+0x10` is
/// evaluated with `&&`, so the second slot is only called when the first
/// returns zero. When both return zero the result comes from
/// `0x80C5E2D4`, otherwise from `0x80C5E2D2`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c16520`, address `0x80C16520`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c16520_FUN_80c16520.c`.
///
/// # Arguments
/// * `actor` - owner of the object at `+0x5F8`.
///
/// # Returns
/// The signed 16-bit duration word selected by the two queries.
///
/// # Side effects
/// Up to two virtual calls; no stores.
///
/// # Safety
/// `actor+0x5F8` must hold a readable vtable and both slots must be valid.
///
/// # Confidence
/// high - the short-circuit order and the two table reads are literal.
pub unsafe fn select_value_by_query_80c16520(actor: usize) -> i32 {
    let object = DEnBoss::at(actor).hit_points() as usize;
    let mut both = true;
    let first = vcall1(object, 0x0C, object as u32);
    if first == 0 {
        let second = vcall1(object, 0x10, object as u32);
        if second == 0 {
            both = false;
        }
    }
    if both {
        read_i16(crate::platform::rel(0x80C5_E2D2)) as i32
    } else {
        read_i16(crate::platform::rel(0x80C5_E2D4)) as i32
    }
}

/// Spawns the land-smoke effect at the actor's position.
///
/// On dry ground the name comes from the effect slot at
/// `*(int *)(+0xAF0) + 4`; in water it is the literal
/// `Wm_we_wlandsmoke` at `0x80C5E258`. A null name suppresses the spawn. The
/// position is `(+0xAC, +0xB0, 0x80C57850)`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c166e0`, address `0x80C166E0`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c166e0_FUN_80c166e0.c`.
///
/// # Arguments
/// * `actor` - actor with the water flag `+0xFB4` and effect slot `+0xAF0`.
///
/// # Side effects
/// May call the effect factory `0x8016C890` once.
///
/// # Safety
/// The selected name must be a valid C string when non-null.
///
/// # Confidence
/// high - the branch, the pointer chase and the position words are literal.
pub unsafe fn da_en_boss_castle_wendy_jump_effect(actor: usize) {
    let name = if DaEnBossCastleWendy::at(actor).unk_fb4() == 0 {
        platform::read_u32(DEnTorideKokoopa::at(actor).effect_names() as usize + 4)
    } else {
        crate::platform::rel(0x80C5_E258) // s_Wm_we_wlandsmoke
    };
    if name != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x().to_bits(),
            DBaseActor::at(actor).pos().y().to_bits(),
            platform::read_u32(crate::platform::rel(0x80C5_7850)),
        ]);
        platform::call5(
            0x8016_C890,
            name,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c181d0`, address `0x80C181D0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c181d0_FUN_80c181d0.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free_it > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - the two guards, the teardown and the release are literal.
pub unsafe fn destroy_object_80c181d0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Resolves five `+0x30` links and recurses on the fifth.
///
/// Each node is probed with `(*(node + 0x30))->vtable[+0x0C]` through
/// [`chain_probe`]. The first node whose probe returns nonzero is returned.
/// When all five probes return zero, the helper recurses on the `+0x30` link
/// of the last probed node.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18390`, address `0x80C18390`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18390_FUN_80c18390.c`.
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
/// high - the body matches the translated [`find_pending_chain_node_80c15a20`] after relocation.
pub unsafe fn find_pending_chain_node_80c18390(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c18390Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C1_8390u32), || find_pending_chain_node_80c18390(Rec80c18390Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Both strings are cut at the first `:` (`0x3A`); the candidate side advances
/// only when a delimiter exists, the object side always advances. The two
/// remainders are compared with `0x802E1AB4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18470`, address `0x80C18470`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18470_FUN_80c18470.c`.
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
pub unsafe fn compare_name_suffix_80c18470(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

// --- Wave 31, cluster 2: the last five 0x802DCBFC adapter pairs ------------
//
// Every pair is two 48-byte forwarders 0x30 bytes apart, and every pair starts
// 0x60 bytes before a factory or constructor translated in an earlier wave.
// The raw REL text of all ten bodies is byte-identical apart from the two
// immediates:
//
//   stwu r1,-0x10(r1) / mflr r0 / mr r5,r3 / mr r3,r4 / stw r0,0x14(r1)
//   addi r12,r5,0x18 | 0x24 / bl <0x802DCBFC through the import slot> / nop
//   lwz r0,0x14(r1) / mtlr r0 / addi r1,r1,0x10 / blr
//
// The first body of every pair uses +0x18 and the second +0x24; this was read
// from work/rels/d_en_bossNP.rel, not inferred. Because `platform::call3`
// cannot load `r12`, each body stays `partial` even though the visible call is
// exact. These ten bodies close the module's 44-body adapter family.

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0xE80`-byte actor constructor [`da_en_boss_iggy_c_class_init`]; the second
/// half [`call_interface_slot_24_80c18560`] is `0x30` bytes further on.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18530`, address `0x80C18530`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18530_FUN_80c18530.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c18530(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits `0x60`
/// bytes before the `0xE80`-byte actor constructor [`da_en_boss_iggy_c_class_init`]; the first
/// half [`call_interface_slot_18_80c18530`] is `0x30` bytes earlier.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c18560`, address `0x80C18560`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c18560_FUN_80c18560.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c18560(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the fixed address of the module-image word `DAT_80c70ccc`.
///
/// `// inferred:` first of the 8-entry 12-byte constant-return run at
/// `0x80C18230..0x80C182A0`; the previous inventory entry is `FUN_80c181d0`
/// at `0x80C181D0` (92 bytes); the next is `FUN_80c18240` at `0x80C18240` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c18230` at `0x80C18230` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18230_FUN_80c18230.c`
///
/// # Returns
/// `0x80C70CCC`, the address of `DAT_80c70ccc`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70ccc_80c18230() -> usize {
    crate::platform::rel(0x80C7_0CCC)
}

/// Returns the fixed address of the module-image word `DAT_80c70dcc`.
///
/// `// inferred:` entry 2 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18240` at `0x80C18240` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18240_FUN_80c18240.c`
///
/// # Returns
/// `0x80C70DCC`, the address of `DAT_80c70dcc`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70dcc_80c18240() -> usize {
    crate::platform::rel(0x80C7_0DCC)
}

/// Returns the fixed address of the module-image word `DAT_80c70d8c`.
///
/// `// inferred:` entry 3 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18250` at `0x80C18250` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18250_FUN_80c18250.c`
///
/// # Returns
/// `0x80C70D8C`, the address of `DAT_80c70d8c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70d8c_80c18250() -> usize {
    crate::platform::rel(0x80C7_0D8C)
}

/// Returns the fixed address of the module-image word `DAT_80c7108c`.
///
/// `// inferred:` entry 4 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18260` at `0x80C18260` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18260_FUN_80c18260.c`
///
/// # Returns
/// `0x80C7108C`, the address of `DAT_80c7108c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c7108c_80c18260() -> usize {
    crate::platform::rel(0x80C7_108C)
}

/// Returns the fixed address of the module-image word `DAT_80c7104c`.
///
/// `// inferred:` entry 5 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18270` at `0x80C18270` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18270_FUN_80c18270.c`
///
/// # Returns
/// `0x80C7104C`, the address of `DAT_80c7104c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c7104c_80c18270() -> usize {
    crate::platform::rel(0x80C7_104C)
}

/// Returns the fixed address of the module-image word `DAT_80c70e4c`.
///
/// `// inferred:` entry 6 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18280` at `0x80C18280` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18280_FUN_80c18280.c`
///
/// # Returns
/// `0x80C70E4C`, the address of `DAT_80c70e4c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70e4c_80c18280() -> usize {
    crate::platform::rel(0x80C7_0E4C)
}

/// Returns the fixed address of the module-image word `DAT_80c70e0c`.
///
/// `// inferred:` entry 7 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c18290` at `0x80C18290` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c18290_FUN_80c18290.c`
///
/// # Returns
/// `0x80C70E0C`, the address of `DAT_80c70e0c`. The export returns the
/// address and never dereferences it. No other single-return export in this
/// module returns this address.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is a single literal data-address return and the
/// 12-byte size matches `functions.tsv`.
pub unsafe fn get_static_80c70e0c_80c18290() -> usize {
    crate::platform::rel(0x80C7_0E0C)
}

/// Returns the opaque state word `0x803586C4`.
///
/// `// inferred:` entry 8 of 8 in the 12-byte constant-return run at
/// `0x80C18230..0x80C182A0` (head: [`get_static_80c70ccc_80c18230`]).
///
/// # Original
/// - Ghidra: `FUN_80c182a0` at `0x80C182A0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c182a0_FUN_80c182a0.c`
///
/// # Returns
/// `0x803586C4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 8 single-return exports in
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
pub unsafe fn return_data_803586c4_80c182a0() -> u32 {
    0x8035_86C4
}
