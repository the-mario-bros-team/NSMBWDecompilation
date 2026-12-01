//! `daEnBossRoy_c`: 5 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


/// Binds the `damage` clip for a Roy-family actor and arms `+0x114`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c47e20`, address `0x80C47E20`, size 272 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47e20_FUN_80c47e20.c`.
///
/// # Arguments
/// * `actor` - boss actor with model `+0x604` and animation `+0x644`.
///
/// # Side effects
/// Binds `damage` (`0x80C699B4`), clears `+0x432`, writes the motion triple,
/// `+0x114`, the facing byte, the heading and the `+0x794` flag, then calls
/// slot `+0x598`.
///
/// # Safety
/// The model and animation objects must be valid.
///
/// # Confidence
/// high - clip name, stores and call order are literal.
pub unsafe fn fn_80c47e20(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C6_99B4))]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
        (actor + 0x644) as u32,
    );

    platform::write_u8(actor + 0x432, 0);
    vcall1(actor + 0x60, 0x98, actor as u32);

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D34))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D6C))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D34))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8D7C))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + 0x60, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    platform::write_u32(actor + 0x794, 1);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + 0x60, 0x598, actor as u32);
}

/// Conditionally rebinds the primary animation and runs class slot `+0x57C`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c47fc0`, address `0x80C47FC0`, size 144 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c47fc0_FUN_80c47fc0.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644` and class vtable `+0x60`.
///
/// # Side effects
/// When the second word of the effect table is non-zero, rebinds the current
/// clip with blend `0x80C58D34` and rate `0x80C58D30`. Always calls class slot
/// `+0x57C` with the actor.
///
/// # Safety
/// The effect table, animation and class vtable must be valid.
///
/// # Confidence
/// medium - the guard, bind and slot call are literal; the clip lookup has no
/// printed name argument.
pub unsafe fn fn_80c47fc0(actor: usize) {
    let table = platform::read_u32(actor + 0x760) as usize;
    if platform::read_u32(table + 4) != 0 {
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
            platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
            (actor + 0x644) as u32,
        );
    }
    vcall1(actor + 0x60, 0x57C, actor as u32);
}

/// Conditionally rebinds the primary animation and writes a negative vertical
/// acceleration.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c48390`, address `0x80C48390`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c48390_FUN_80c48390.c`.
///
/// # Arguments
/// * `actor` - actor with the effect table `+0x760`, model `+0x604`,
///   animation `+0x644` and acceleration `+0x114`.
///
/// # Side effects
/// When the word at `+0x10` of the effect table is non-zero, rebinds the
/// current clip with blend `0x80C58D34` and rate `0x80C58D30`. Always writes
/// `0x80C58D7C` (-0.1875) to `+0x114`.
///
/// # Safety
/// The effect table and animation objects must be valid.
///
/// # Confidence
/// medium - the guard and stores are exact; the clip lookup has no printed name
/// argument.
pub unsafe fn fn_80c48390(actor: usize) {
    let table = platform::read_u32(actor + 0x760) as usize;
    if platform::read_u32(table + 0x10) != 0 {
        let mut clip_word = crate::platform::GuestLocal::new( [platform::call1(0x8023_A0B0, (actor + 0x600) as u32)]);
        platform::call4(
            0x8016_51F0,
            (actor + 0x644) as u32,
            (actor + 0x604) as u32,
            clip_word.as_mut_ptr() as u32,
            0,
        );
        call_f64_2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64,
            (actor + 0x604) as u32,
            (actor + 0x644) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
            (actor + 0x644) as u32,
        );
    }
    platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x80C5_8D7C)));
}

/// Binds `demo_escapeA1` with a 30-frame blend taken from a halfword.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c48a50`, address `0x80C48A50`, size 172 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c48a50_FUN_80c48a50.c`.
///
/// # Arguments
/// * `actor` - actor with name source `+0x600`, model `+0x604` and primary
///   animation `+0x644`.
///
/// # Side effects
/// The blend is `int_to_double(halfword 0x80C6993C)` against the bias at
/// `0x80C58D88`; the clip is `demo_escapeA1` (`0x80C699BC`). Applies rate
/// `0x80C58D30`.
///
/// # Safety
/// The model, animation and name source must be valid.
///
/// # Confidence
/// high - the halfword blend (30 in this image), the clip and the rate are
/// literal.
pub unsafe fn fn_80c48a50(actor: usize) {
    let blend = int_to_double(
        read_i16(crate::platform::rel(0x80C6_993C)) as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_8D88)),
    ) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + 0x600) as u32,
        crate::platform::rel(0x80C6_99BC), // observed: "demo_escapeA1"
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
        platform::read_f32(crate::platform::rel(0x80C5_8D30)) as f64,
        (actor + 0x644) as u32,
    );
}

/// Sets the side heading and the two lean accumulators from the model slots.
///
/// The function asks `0x80096240` for the current side, samples the two model
/// angles through slots `+0x624`/`+0x620`, flips the side when the sampled
/// height falls behind the actor, then reduces both angles to their
/// `0.1`-step remainders.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c484c0`, address `0x80C484C0`, size 556 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c484c0_FUN_80c484c0.c`.
///
/// # Arguments
/// * `actor` - actor with the side byte `+0x348`, position `+0xAC` and the
///   angle block `+0xE7C..+0xE90`.
///
/// # Side effects
/// Writes the side byte, `+0xE7C/+0xE80/+0xE84/+0xE88/+0xE8C/+0xE90`, the
/// heading `+0xF4`, the scale `+0xE8`, the step `+0x11C`, `+0x500 = 200` and
/// `+0x360 = 1`.
///
/// # Safety
/// The actor and its `+0x60` class vtable must be live.
///
/// # Confidence
/// medium - the arithmetic and all stores are literal; the two virtual slots'
/// roles are inferred from their use as angle values.
pub unsafe fn fn_80c484c0(actor: usize) {
    platform::call1(0x800A_D9D0, actor as u32);

    let side = platform::call2(0x8009_6240, actor as u32, (actor + 0xAC) as u32) as u8;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);

    let base = call_f32_0(0x800B_30C0) as f64;
    let angle = vcall_f32_arg1(actor + 0x60, 0x624, actor as u32) as f64;
    platform::write_f32(actor + 0xE7C, angle as f32);

    let second = vcall_f32_arg1(actor + 0x60, 0x620, actor as u32) as f64;
    platform::write_f32(actor + 0xE8C, (base + second) as f32);

    let angle_again = vcall_f32_arg1(actor + 0x60, 0x624, actor as u32) as f64;
    platform::write_f32(actor + 0xE80, -angle_again as f32);

    let second_again = vcall_f32_arg1(actor + 0x60, 0x620, actor as u32) as f64;
    let side_signed = platform::read_u8(0x8042_C1A0 + side as usize) as i8 as i32;
    platform::write_f32(actor + 0xE90, (base - second_again) as f32);

    let bias = read_f64(crate::platform::rel(0x80C5_8D88));
    let offset = int_to_double(side_signed as u32, bias) as f32;
    let sample = platform::read_f32(actor + 0xE8C + side as usize * 4);
    if (offset * (sample - crate::game::layouts::DBaseActor::at(actor as usize).pos().x())) as f64
        <= platform::read_f32(crate::platform::rel(0x80C5_8D34)) as f64
    {
        crate::game::layouts::DActor::at(actor as usize).set_facing(side ^ 1);
    }

    let zero = platform::read_f32(crate::platform::rel(0x80C5_8D34)); // 0.0
    let step = platform::read_f32(crate::platform::rel(0x80C5_8D84)); // 0.1
    let new_side = crate::game::layouts::DActor::at(actor as usize).facing();

    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(actor + 0xE7C + new_side as usize * 4)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(step);
    platform::write_u32(actor + 0xE84, platform::read_u32(actor + 0xE8C));

    let mut value = platform::read_f32(actor + 0xE7C);
    'first: loop {
        loop {
            if !(platform::read_f32(actor + 0xE7C) <= zero) {
                break;
            }
            value += crate::game::layouts::DBaseActor::at(actor as usize).accel();
            platform::write_f32(
                actor + 0xE84,
                platform::read_f32(actor + 0xE84) - value,
            );
            if zero < value {
                break 'first;
            }
        }
        value -= crate::game::layouts::DBaseActor::at(actor as usize).accel();
        platform::write_f32(
            actor + 0xE84,
            platform::read_f32(actor + 0xE84) - value,
        );
        if !(zero <= value) {
            break;
        }
    }

    platform::write_u32(actor + 0xE88, platform::read_u32(actor + 0xE90));
    value = platform::read_f32(actor + 0xE80);
    'second: loop {
        loop {
            if !(platform::read_f32(actor + 0xE80) <= zero) {
                break;
            }
            value += crate::game::layouts::DBaseActor::at(actor as usize).accel();
            platform::write_f32(
                actor + 0xE88,
                platform::read_f32(actor + 0xE88) - value,
            );
            if zero < value {
                break 'second;
            }
        }
        value -= crate::game::layouts::DBaseActor::at(actor as usize).accel();
        platform::write_f32(
            actor + 0xE88,
            platform::read_f32(actor + 0xE88) - value,
        );
        if !(zero <= value) {
            break;
        }
    }

    platform::write_u16(actor + 0x500, 200);
    crate::game::layouts::DActor::at(actor as usize).set_action_state((1) as u32);
}
