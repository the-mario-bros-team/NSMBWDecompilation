//! `daEnBossCastleWendy_c`: 4 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80c169a0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);

    let owner = platform::read_u32(actor + 0xFA0) as usize;
    let sub = owner + 0x394;
    let result = vcall1(sub, 0x28, sub as u32);
    let value = vcall2(result as usize, 0x14, result, crate::platform::rel(0x8083_0000));
    if (value.wrapping_neg() | value) as i32 >= 0 {
        let owner = platform::read_u32(actor + 0xFA0) as usize;
        let sub = owner + 0x394;
        let result = vcall1(sub, 0x28, sub as u32);
        let value = vcall2(result as usize, 0x14, result, crate::platform::rel(0x8083_0040));
        if (value.wrapping_neg() | value) as i32 >= 0 {
            vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_DEF4));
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
pub unsafe fn fn_80c16b10(actor: usize) {
    let delta = call_f32_1(0x8016_80C0, (actor + 0x644) as u32) as f64;
    let name = if platform::read_u8(actor + 0xFB4) == 0 {
        crate::platform::rel(0x80C5_E28C) // s_jumpA
    } else {
        crate::platform::rel(0x80C5_E280) // s_jumpA_water
    };
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, name)]);
    call_ff_uuuu(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x80C5_7838)) as f64,
        delta,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_1(
        0x8016_8FE0,
        platform::read_f32(actor + 0xFB8) as f64,
        (actor + 0x644) as u32,
    );
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::write_f32(
        actor + 0xFB8,
        (platform::read_f32(actor + 0xFB8) as f64 + delta) as f32,
    );

    let mut scale = platform::read_f32(crate::platform::rel(0x80C5_7844));
    if platform::read_u8(actor + 0xFB4) != 0 {
        scale = platform::read_f32(crate::platform::rel(0x80C5_E320));
    }
    let z_velocity = platform::read_f32(actor + 0xFAC) * scale;
    let y_velocity = platform::read_f32(actor + 0xFA8) + crate::game::layouts::DBaseActor::at(actor as usize).gravity() * scale;
    let x_velocity = platform::read_f32(actor + 0xFA4) * scale;
    platform::write_f32(actor + 0xFA8, y_velocity);
    let y_scaled = y_velocity * scale;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x_velocity);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(y_scaled);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(z_velocity);

    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + 0x60, 0x52C, actor as u32);
    platform::call1(0x800A_A150, actor as u32);
    platform::call2(0x800A_A620, actor as u32, 0x400);
    let ground = platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) as i32;
    if ground != 0 {
        vcall2(actor + 0x60, 0xD4, actor as u32, 0x8035_8244);
    }
}

/// Per-frame `jumpB` handler.
///
/// Identical in shape to [`fn_80c16b10`]; only the clip names differ:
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
/// As [`fn_80c16b10`], with the `jumpB` clip pair.
///
/// # Safety
/// Model, animation and class objects must be initialized.
///
/// # Confidence
/// high - byte-for-byte the same body as [`fn_80c16b10`] except the two clip
/// addresses.
pub unsafe fn fn_80c16d00(actor: usize) {
    let delta = call_f32_1(0x8016_80C0, (actor + 0x644) as u32) as f64;
    let name = if platform::read_u8(actor + 0xFB4) == 0 {
        crate::platform::rel(0x80C5_E2A0) // s_jumpB
    } else {
        crate::platform::rel(0x80C5_E294) // s_jumpB_water
    };
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, name)]);
    call_ff_uuuu(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x80C5_7838)) as f64,
        delta,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_1(
        0x8016_8FE0,
        platform::read_f32(actor + 0xFB8) as f64,
        (actor + 0x644) as u32,
    );
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::write_f32(
        actor + 0xFB8,
        (platform::read_f32(actor + 0xFB8) as f64 + delta) as f32,
    );

    let mut scale = platform::read_f32(crate::platform::rel(0x80C5_7844));
    if platform::read_u8(actor + 0xFB4) != 0 {
        scale = platform::read_f32(crate::platform::rel(0x80C5_E320));
    }
    let z_velocity = platform::read_f32(actor + 0xFAC) * scale;
    let y_velocity = platform::read_f32(actor + 0xFA8) + crate::game::layouts::DBaseActor::at(actor as usize).gravity() * scale;
    let x_velocity = platform::read_f32(actor + 0xFA4) * scale;
    platform::write_f32(actor + 0xFA8, y_velocity);
    let y_scaled = y_velocity * scale;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(x_velocity);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(y_scaled);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(z_velocity);

    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + 0x60, 0x52C, actor as u32);
    platform::call1(0x800A_A150, actor as u32);
    platform::call2(0x800A_A620, actor as u32, 0x400);
    let ground = platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) as i32;
    if ground != 0 {
        vcall2(actor + 0x60, 0xD4, actor as u32, 0x8035_8244);
    }
}

/// State entry that starts the `damage` clip and zeros the velocity.
///
/// [`fn_80c4d1c0`] is called first (the export prints it without arguments;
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
/// Calls [`fn_80c4d1c0`] and writes the velocity copy, `+0xB4`, `+0xF8`,
/// `0x8082FFEC`, the owner flag at `+0x3D4`, `+0xFBC`, `+0xFC0` and `+0x360`.
///
/// # Safety
/// `actor` must be live, and `0x80429D40` must be an initialized owner
/// object.
///
/// # Confidence
/// medium - the stores are literal; the export prints the first call without
/// its receiver, reconstructed as `actor`.
pub unsafe fn fn_80c17550(actor: usize) {
    fn_80c4d1c0(actor);

    let vertical = platform::read_u32(crate::platform::rel(0x80C5_786C));
    platform::write_u32(actor + 0xFA4, crate::game::layouts::DBaseActor::at(actor as usize).speed().x().to_bits());
    platform::write_u32(actor + 0xFA8, crate::game::layouts::DBaseActor::at(actor as usize).speed().y().to_bits());
    platform::write_u32(actor + 0xFAC, crate::game::layouts::DBaseActor::at(actor as usize).speed().z().to_bits());
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(vertical));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_E328))));
    platform::write_u32(crate::platform::rel(0x8082_FFEC), 3);

    let owner = platform::read_u32(0x8042_9D40) as usize;
    let state = platform::read_u32(owner + 0x18) as usize;
    platform::write_u32(state + 0x3D4, 1);

    platform::write_u32(actor + 0xFBC, 2);
    platform::write_u32(actor + 0xFC0, 0xFFFF_FFFF);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}
