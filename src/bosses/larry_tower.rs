//! `daEnBossLarry_c`: 3 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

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
pub unsafe fn fn_80c35c90(actor: usize) {
    let mut clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C6_54B0))]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8348)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + 0x644) as u32,
    );

    let mut damage_anim = crate::platform::GuestLocal::new( [platform::call2(0x8023_A200, (actor + 0x600) as u32, crate::platform::rel(0x80C6_54B0))]);
    platform::write_u32(actor + 0x6A8, damage_anim[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        damage_anim.as_mut_ptr() as u32,
        0,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8348)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8348))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8398))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8348))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + 0x60, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    platform::write_u32(actor + 0x794, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + 0x60, 0x598, actor as u32);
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
pub unsafe fn fn_80c35b70(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_54F4), // observed: "glad"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8394)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8344)) as f64,
        (actor + 0x644) as u32,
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
pub unsafe fn fn_80c365a0(actor: usize) {
    let gate = platform::read_u32(actor + 0x754) as usize;
    if platform::read_u32(gate) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            1,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_8378)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(actor + 0xACC) as f64,
            (actor + 0x644) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8348));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    crate::game::layouts::DActor::at(actor as usize).set_facing(0);
}
