//! `daEnBossLudwig_c`: 8 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Binds the `damage` clip for a Ludwig-family actor and arms the recoil
/// fields `+0xF8` and `+0x114`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c40220`, address `0x80C40220`, size 280 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c40220_FUN_80c40220.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604` and animation `+0x644`.
///
/// # Side effects
/// Binds `damage` (`0x80C67688`), clears `+0x432`, writes the motion triple,
/// `+0x114`/`+0xF8`, the facing byte and the slot-`+0x520` heading, then calls
/// slot `+0x598`.
///
/// # Safety
/// The model and animation objects must be valid.
///
/// # Confidence
/// high - clip name, stores and call order are literal.
pub unsafe fn fn_80c40220(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C6_7688))]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + 0x644) as u32,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8824))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8894))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8824))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8860))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8888))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + 0x60, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    platform::write_u32(actor + 0x794, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + 0x60, 0x598, actor as u32);
}

/// State entry that binds the `jump_st` clip, zeroes the speeds and picks the
/// facing.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e5f0`, address `0x80C3E5F0`, size 156 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e5f0_FUN_80c3e5f0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, facing `+0x348`
///   and the three speed fields `+0xE8/+0xEC/+0xF0`.
///
/// # Side effects
/// Binds `jump_st` (`0x80C67650`) with blend `0x80C58824` (0.0) and rate
/// `0x80C58820` (1.0), writes `0x80C58824` to all three speed fields, and
/// stores the side from `0x80096240`.
///
/// # Safety
/// The model and animation objects must be valid.
///
/// # Confidence
/// high - the clip string and all five stores are literal.
pub unsafe fn fn_80c3e5f0(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_7650), // observed: "jump_st"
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
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + 0x644) as u32,
    );

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8824));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
}

/// State entry that binds the `jump_HB2` clip and seeds the horizontal
/// approach speed.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e970`, address `0x80C3E970`, size 272 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e970_FUN_80c3e970.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644`, facing `+0x348`,
///   acceleration `+0x114`, timer `+0x500`, retry word `+0x848` and the
///   `+0x11C`/`+0xE90`/`+0xF8` speed words.
///
/// # Side effects
/// Binds `jump_HB2` (`0x80C67664`) with blend `0x80C58868` and rate
/// `0x80C58820`, writes constants from `0x80C5886C`, `0x80C58824`,
/// `0x80C6755C` and `0x80C58870`, computes `+0xF4` from the signed direction
/// byte at `0x8042C1A0[+0x348]` through the `0x43300000` idiom (bias at
/// `0x80C58878`) times `0x80C58850 * 0x80C67550`, plays controller clip
/// `0x4CA`, and decrements the `+0x848` retry counter.
///
/// # Safety
/// The animation/controller objects must be valid.
///
/// # Confidence
/// high - the halfword source, the integer-to-double conversion, the scale
/// multiply and the counter decrement are literal.
pub unsafe fn fn_80c3e970(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_7664), // observed: "jump_HB2"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8868)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + 0x644) as u32,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_886C))));
    let direction = platform::read_u8(0x8042_C1A0 + crate::game::layouts::DActor::at(actor as usize).facing() as usize)
        as i8;
    platform::write_u32(actor + 0xE90, platform::read_u32(crate::platform::rel(0x80C5_8824)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_755C))));

    let scale = platform::read_f32(crate::platform::rel(0x80C5_8850)) * platform::read_f32(crate::platform::rel(0x80C6_7550));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8870))));
    let lifted = int_to_double(direction as i32 as u32, read_f64(crate::platform::rel(0x80C5_8878))) as f32;
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(lifted * scale);

    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x4CA, 0);
    platform::write_i32(actor + 0x848, platform::read_i32(actor + 0x848) - 1);
}

/// Binds `demo_escapeA1` to both animation objects with a short variable
/// blend.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c403d0`, address `0x80C403D0`, size 268 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c403d0_FUN_80c403d0.c`.
///
/// # Arguments
/// * `actor` - actor with name source `+0x600`, model `+0x604`, primary
///   animation `+0x644`, secondary handle `+0x6A8` and animation `+0x6AC`.
///
/// # Side effects
/// The blend is `int_to_double(halfword 0x80C675AA)` against the bias at
/// `0x80C58878`; the clip name is `demo_escapeA1` (`0x80C67690`). After the
/// primary bind, the same name is looked up again with `0x8023A200`, stored at
/// `+0x6A8`, bound to `+0x6AC`, and given blend `0x80C58824` and rate
/// `0x80C58820`.
///
/// # Safety
/// Both animation objects and the name source must be valid.
///
/// # Confidence
/// high - the halfword blend source, the second bind chain and every constant
/// are literal.
pub unsafe fn fn_80c403d0(actor: usize) {
    let blend = int_to_double(
        read_i16(crate::platform::rel(0x80C6_75AA)) as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_8878)),
    ) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_7690), // observed: "demo_escapeA1"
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
        blend,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + 0x644) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_7690),
    )]);
    platform::write_u32(actor + 0x6A8, secondary[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + 0x6AC) as u32,
        (actor + 0x604) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x6AC) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + 0x6AC) as u32,
        0,
    );
}

/// Conditionally rebinds the primary animation, zeroes the speeds and clears
/// the facing byte.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c40ad0`, address `0x80C40AD0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c40ad0_FUN_80c40ad0.c`.
///
/// # Arguments
/// * `actor` - actor with the gate object `+0x754`, animation `+0x644`, the
///   dynamic rate at `+0xACC` and the facing byte `+0x348`.
///
/// # Side effects
/// When the first word of the `+0x754` object is non-zero, rebinds the current
/// clip with blend `0x80C5882C` and rate `+0xACC`. Then copies `0x80C58824`
/// to all three speed fields and clears `+0x348`.
///
/// # Safety
/// The gate object and animation objects must be valid.
///
/// # Confidence
/// medium - the guard and stores are exact; the clip lookup has no printed name
/// argument.
pub unsafe fn fn_80c40ad0(actor: usize) {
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
            platform::read_f32(crate::platform::rel(0x80C5_882C)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(actor + 0xACC) as f64,
            (actor + 0x644) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8824));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    crate::game::layouts::DActor::at(actor as usize).set_facing(0);
}

/// Binds the `jump_HB3` clip to the `+0x644` animation object.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3f840`, address `0x80C3F840`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3f840_FUN_80c3f840.c`.
///
/// # Arguments
/// * `actor` - actor with resource `+0x600`, model `+0x604` and animation
///   `+0x644`.
///
/// # Side effects
/// Looks up `jump_HB3`, installs it, sets the rate `3.0` and the weight `0.0`,
/// then writes `0.0` to `+0x11C` and `-0.25` to `+0x114`.
///
/// # Safety
/// The three objects must be live.
///
/// # Confidence
/// high - the clip name, constants and both tail stores are literal.
pub unsafe fn fn_80c3f840(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C6_7670));
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        handle.as_ptr() as u32,
        0,
    );
    call_f64_2(0x8016_9F80, 3.0, (actor + 0x604) as u32, (actor + 0x644) as u32);
    call_f64_1(0x8016_80E0, 0.0, (actor + 0x644) as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(0.0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(0xBE80_0000)); // -0.25
}

/// Binds the unnamed jump effect clip when the `+0x758` slot is armed.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3ff40`, address `0x80C3FF40`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3ff40_FUN_80c3ff40.c`.
///
/// # Arguments
/// * `actor` - actor with the effect slot pointer `+0x758`, resource `+0x600`,
///   model `+0x604` and animation `+0x644`.
///
/// # Side effects
/// Looks up the default clip, installs it with the `1` flag, sets the rate
/// `3.0`, and weights it by `+0xACC`.
///
/// # Safety
/// `+0x758` must point at a readable word and the resource/model/animation
/// objects must be live.
///
/// # Confidence
/// high - the guard, the two constants and all offsets are literal.
pub unsafe fn fn_80c3ff40(actor: usize) {
    if platform::read_u32(platform::read_u32(actor + 0x758) as usize) != 0 {
        let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
        handle[0] = platform::call1(0x8023_A0B0, (actor + 0x600) as u32);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            handle.as_ptr() as u32,
            1,
        );
        call_f64_2(0x8016_9F80, 3.0, (actor + 0x604) as u32, (actor + 0x644) as u32);
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(actor + 0xACC) as f64,
            (actor + 0x644) as u32,
        );
    }
}

/// Resets through `0x800AC7A0` and raises the `+0x360` latch.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3fd90`, address `0x80C3FD90`, size 52 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3fd90_FUN_80c3fd90.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x360` latch.
///
/// # Side effects
/// One call and one word store.
///
/// # Safety
/// `this + 0x360` must be writable.
///
/// # Confidence
/// medium - the store is literal; the export prints `0x800AC7A0` without
/// arguments, so its inputs are unknown.
pub unsafe fn fn_80c3fd90(this: usize) {
    platform::call1(0x800A_C7A0, this as u32);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}
