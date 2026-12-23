//! `daEnBossLudwig_c`: 48 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossLudwig};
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
pub unsafe fn da_en_boss_ludwig_initialize_state_die_fumi(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_7688))]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip.as_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    DEn::at(actor).set_death_pending(0);
    vcall1(actor + DaEnBossLudwig::OFFSET_VPTR, 0x98, actor as u32);

    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8824))));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8894))));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8824))));
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8860))));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8888))));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(facing);
    let scale = vcall1(actor + DaEnBossLudwig::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DaEnBossLudwig::at(actor).set_unk_794(1);
    DBaseActor::at(actor as usize).angle().set_y(((side * scale as i32) as u16) as i16);
    vcall1(actor + DaEnBossLudwig::OFFSET_VPTR, 0x598, actor as u32);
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
pub unsafe fn da_en_boss_ludwig_initialize_state_air_begin(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_7650), // observed: "jump_st"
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
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8824));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    let side = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(side);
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
pub unsafe fn da_en_boss_ludwig_initialize_state_air_rise_1st(actor: usize) {
    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_7664), // observed: "jump_HB2"
    )]);
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8868)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    DBaseActor::at(actor as usize).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_886C))));
    let direction = platform::read_u8(0x8042_C1A0 + DActor::at(actor as usize).facing() as usize)
        as i8;
    DaEnBossLudwig::at(actor).set_lift_ramp(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8824))));
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_755C))));

    let scale = platform::read_f32(crate::platform::rel(0x80C5_8850)) * platform::read_f32(crate::platform::rel(0x80C6_7550));
    DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_8870))));
    let lifted = int_to_double(direction as i32 as u32, read_f64(crate::platform::rel(0x80C5_8878))) as f32;
    DBaseActor::at(actor as usize).speed_target().set_x(lifted * scale);

    vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4CA, 0);
    DaEnBossLudwig::at(actor).set_unk_848(DaEnBossLudwig::at(actor).unk_848() - 1);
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
pub unsafe fn da_en_boss_ludwig_initialize_state_demo_fall(actor: usize) {
    let blend = int_to_double(
        read_i16(crate::platform::rel(0x80C6_75AA)) as i32 as u32,
        read_f64(crate::platform::rel(0x80C5_8878)),
    ) as f32 as f64;

    let mut clip_word = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A0B0,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_7690), // observed: "demo_escapeA1"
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
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
    );

    let mut secondary = crate::platform::GuestLocal::new( [platform::call2(
        0x8023_A200,
        (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32,
        crate::platform::rel(0x80C6_7690),
    )]);
    DaEnBossLudwig::at(actor).set_unk_6a8(secondary[0]);
    platform::call5(
        0x8016_6BD0,
        (actor + DaEnBossLudwig::OFFSET_TEX_PAT_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        secondary.as_mut_ptr() as u32,
        0,
        1,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_8824)) as f64,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossLudwig::OFFSET_TEX_PAT_ANIM) as u32,
    );
    call_f64_2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x80C5_8820)) as f64,
        (actor + DaEnBossLudwig::OFFSET_TEX_PAT_ANIM) as u32,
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
pub unsafe fn da_en_boss_ludwig_initialize_state_demo_escape_ready(actor: usize) {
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
            platform::read_f32(crate::platform::rel(0x80C5_882C)) as f64,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
        call_f64_1(
            0x8016_80E0,
            DEnTorideKokoopa::at(actor).anim_rate() as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        );
    }

    let speed = platform::read_u32(crate::platform::rel(0x80C5_8824));
    DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(speed));
    DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(speed));
    DActor::at(actor as usize).set_facing(0);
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
pub unsafe fn da_en_boss_ludwig_initialize_state_air_stomp(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_7670));
    platform::call4(
        0x8016_51F0,
        (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        handle.as_ptr() as u32,
        0,
    );
    call_f64_2(0x8016_9F80, 3.0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
    call_f64_1(0x8016_80E0, 0.0, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);

    DBaseActor::at(actor as usize).set_accel(0.0);
    DBaseActor::at(actor as usize).set_gravity(f32::from_bits(0xBE80_0000)); // -0.25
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
pub unsafe fn da_en_boss_ludwig_initialize_state_quick_attack_st(actor: usize) {
    if platform::read_u32(DEnTorideKokoopa::at(actor).unk_758() as usize) != 0 {
        let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
        handle[0] = platform::call2(0x8023_A0B0, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, platform::read_u32(DEnTorideKokoopa::at(actor).unk_758() as usize));
        platform::call4(
            0x8016_51F0,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
            (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
            handle.as_ptr() as u32,
            1,
        );
        call_f64_2(0x8016_9F80, 3.0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32);
        call_f64_1(
            0x8016_80E0,
            DEnTorideKokoopa::at(actor).anim_rate() as f64,
            (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32,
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
pub unsafe fn da_en_boss_ludwig_initialize_state_attack(this: usize) {
    platform::call1(0x800A_C7A0, this as u32);
    DActor::at(this as usize).set_action_state(1);
}


/// Initializes a Ludwig-family boss actor.
///
/// Ludwig's model link uses `+0xEBC` instead of `+0xE74`. The constructor also
/// snapshots the spawn position into `+0xE98..+0xEA0`, uses the clip table at
/// `0x80C671D8..0x80C67370`, the four-word block at `+0x164..+0x170`, and the
/// effect name `Wm_lu_shelltail` (`0x80C587D4`).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c3d730`, address `0x80C3D730`, size 428 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d730_FUN_80c3d730.c`.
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
pub unsafe fn init_ludwig_actor_80c3d730(actor: usize) -> u32 {
    platform::call2(0x8016_A000, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DaEnBossLudwig::OFFSET_MODEL_CALLBACK) as u32);

    let light = platform::read_u32(crate::platform::rel(0x80C5_8820));
    let base = platform::read_u32(crate::platform::rel(0x80C5_8824));
    let mid = platform::read_u32(crate::platform::rel(0x80C5_8828));
    let other = platform::read_u32(crate::platform::rel(0x80C5_882C));
    let table_a = platform::read_u32(0x8042_BB08);
    let table_b = platform::read_u32(0x8042_BB0C);

    DBaseActor::at(actor).scale().set_x(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_y(f32::from_bits(light));
    DBaseActor::at(actor).scale().set_z(f32::from_bits(light));
    DActor::at(actor).visible_offset().set_x(f32::from_bits(base));
    DActor::at(actor).visible_offset().set_y(f32::from_bits(mid));
    DActor::at(actor).visible_size().set_x(f32::from_bits(other));
    DActor::at(actor).visible_size().set_y(f32::from_bits(mid));
    DActor::at(actor).unk_328().set_x(f32::from_bits(table_a));
    DActor::at(actor).unk_328().set_y(f32::from_bits(table_b));
    DBaseActor::at(actor).center_offset().set_x(f32::from_bits(base));
    DBaseActor::at(actor).center_offset().set_y(f32::from_bits(mid));
    DBaseActor::at(actor).center_offset().set_z(f32::from_bits(base));

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor).set_facing(facing);

    let scale = vcall1(actor + DaEnBossLudwig::OFFSET_VPTR, 0x520, actor as u32) as u16 as i16;
    let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
    DBaseActor::at(actor).angle().set_y(((side * scale as i32) as u16) as i16);

    platform::call0(0x800B_30C0);

    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT, platform::read_u32(crate::platform::rel(0x80C5_8830)));
    platform::write_u32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT + 0x4, platform::read_u32(crate::platform::rel(0x80C5_8834)));
    DaEnBossLudwig::at(actor).set_unk_750(crate::platform::rel(0x80C6_71D8)); // &PTR_DAT_80c671d8
    DEnTorideKokoopa::at(actor).set_unk_754(crate::platform::rel(0x80C6_7200)); // &PTR_s_jump_st_80c67200
    DEnTorideKokoopa::at(actor).set_unk_758(crate::platform::rel(0x80C6_7274)); // &PTR_s_throw_st_80c67274
    DEnTorideKokoopa::at(actor).set_unk_75c(crate::platform::rel(0x80C6_72D8)); // &PTR_s_damage_80c672d8
    DaEnBossLudwig::at(actor).set_unk_760(crate::platform::rel(0x80C6_7370)); // &PTR_DAT_80c67370

    DaEnBossLudwig::at(actor).set_start_x(DBaseActor::at(actor).pos().x().to_bits());
    DaEnBossLudwig::at(actor).set_start_y(DBaseActor::at(actor).pos().y().to_bits());
    DaEnBossLudwig::at(actor).set_start_z(DBaseActor::at(actor).pos().z().to_bits());

    platform::call3(
        0x8008_C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_87AC),
    );
    platform::write_u32(actor + DActor::OFFSET_CC + 0x1c, platform::read_u32(crate::platform::rel(0x80C6_75AC)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x20, platform::read_u32(crate::platform::rel(0x80C6_75B0)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x24, platform::read_u32(crate::platform::rel(0x80C6_75B4)));
    platform::write_u32(actor + DActor::OFFSET_CC + 0x28, platform::read_u32(crate::platform::rel(0x80C6_75B8)));
    platform::call1(0x8008_C330, (actor + DActor::OFFSET_CC) as u32);

    platform::call5(
        0x8006_D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(0x80C5_8758),
        crate::platform::rel(0x80C5_8748),
        crate::platform::rel(0x80C5_8770),
    );

    DEnTorideKokoopa::at(actor).set_effect_names(crate::platform::rel(0x80C5_87D4)); // s_Wm_lu_shelltail
    DaEnBossLudwig::at(actor).set_unk_e6c(crate::platform::rel(0x80C6_74D8));
    DEnTorideKokoopa::at(actor).set_shell_node(0);
    DEnTorideKokoopa::at(actor).set_root_node(0);
    1
}

/// Allocates `0x1118` bytes and constructs the second `0x1118` boss actor.
///
/// Installs the class vtable `0x80C676C8`, stores back-pointers at `+0xE8C`
/// and `+0xEC0`, installs the secondary vtable `0x80C67D78` at `+0xEBC`, and
/// registers one `0x128`-element controller with two slots at `+0xEC4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3d5a0`, address `0x80C3D5A0`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3d5a0_FUN_80c3d5a0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocation, one base-object call and one controller registration.
///
/// # Safety
/// The allocator and controller helper must be valid.
///
/// # Confidence
/// high - both back-pointers and the registration are literal.
pub unsafe fn da_en_boss_ludwig_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x1118) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossLudwig::OFFSET_VPTR, crate::platform::rel(0x80C6_76C8));
        DaEnBossLudwig::at(this).set_self_ptr(this as u32);
        platform::write_u32(this + DaEnBossLudwig::OFFSET_MODEL_CALLBACK, crate::platform::rel(0x80C6_7D78));
        DaEnBossLudwig::at(this).set_self_ptr_b(this as u32);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossLudwig::OFFSET_UNK_EC4) as u32,
            crate::platform::rel(0x80C0_A250usize) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            2,
        );
    }
    this
}

/// Emits the two `Wm_lu_*` jump effects at the model matrix.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e1a0`, address `0x80C3E1A0`, size 144 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e1a0_FUN_80c3e1a0.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604` and the two effect controllers at
///   `+0xFEC` and `+0xEC4`.
///
/// # Side effects
/// Fills a 20-byte matrix buffer with `0x80168230` and sends
/// `Wm_lu_jumpsmoke` (`0x80C67628`) and `Wm_lu_sweat` (`0x80C67638`)
/// through effect slot `+0xA0`.
///
/// # Safety
/// The model and both effect controllers must be initialized.
///
/// # Confidence
/// high - both strings and all six slot arguments are literal.
pub unsafe fn emit_jump_effects_80c3e1a0(actor: usize) {
    let mut effect = crate::platform::GuestLocal::new( [0u32; 5]);
    platform::call3(
        0x8016_8230,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        0,
        effect.as_mut_ptr() as u32,
    );
    vcall6(
        actor + DaEnBossLudwig::OFFSET_UNK_FEC,
        0xA0,
        (actor + DaEnBossLudwig::OFFSET_UNK_FEC) as u32,
        crate::platform::rel(0x80C6_7628), // s_Wm_lu_jumpsmoke
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );
    vcall6(
        actor + DaEnBossLudwig::OFFSET_UNK_EC4,
        0xA0,
        (actor + DaEnBossLudwig::OFFSET_UNK_EC4) as u32,
        crate::platform::rel(0x80C6_7638), // s_Wm_lu_sweat
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Probes the water column around the actor and returns whether it is inside.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e270`, address `0x80C3E270`, size 228 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e270_FUN_80c3e270.c`.
///
/// # Arguments
/// * `actor` - object with position `+0xAC..+0xB4` and the two random margins
///   `+0x840`/`+0x844`.
/// * `out_byte` - optional pointer that receives the first byte of the name
///   returned by class slot `+0x6C`.
///
/// # Returns
/// `1` when the actor's x lies strictly between the two jittered bounds, else
/// `0`.
///
/// # Side effects
/// Calls the position probe `0x80064790`, two `0x800B30C0` random samples and,
/// on success, writes `*out_byte`.
///
/// # Safety
/// `actor` must be live; `out_byte` must be null or writable.
///
/// # Confidence
/// medium - the probe and random roles are inferred from their call shape; the
/// arithmetic and the 2.0 margin at `0x80C58844` are exact.
pub unsafe fn search_player_and_check_x_range_80c3e270(actor: usize, out_byte: usize) -> u32 {
    let mut probe = crate::platform::GuestLocal::new( [0u32; 5]);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    point[0] = DBaseActor::at(actor).pos().x().to_bits();
    point[1] = DBaseActor::at(actor).pos().y().to_bits();

    let hit = platform::call2(0x8006_4790, probe.as_mut_ptr() as u32, point.as_ptr() as u32)
        as usize;
    if hit != 0 {
        let first = call_f32_0(0x800B_30C0);
        let upper = (platform::read_f32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT) as f64 + first as f64) as f32;

        let second = call_f32_0(0x800B_30C0);
        let lower = (2.0f64
            + (((platform::read_f32(actor + DEnTorideKokoopa::OFFSET_MOVE_LIMIT + 0x4) as f64 + second as f64) as f32) as f64))
            as f32;
        let margin = platform::read_f32(crate::platform::rel(0x80C5_8844)); // 2.0

        if lower < DBaseActor::at(actor).pos().x()
            && DBaseActor::at(actor).pos().x() < (upper as f64 - margin as f64) as f32
        {
            if out_byte != 0 {
                let name = class_call1(hit, 0x6C, hit as u32) as usize;
                platform::write_u32(
                    out_byte,
                    platform::read_u8(name) as i8 as i32 as u32,
                );
            }
            return 1;
        }
    }
    0
}

/// Probes a water column one side-step away from the actor.
///
/// The x probe is `+0xAC + table[side]`, where the two-entry table at
/// `0x80C58848` holds `10.0` and `-10.0`. The y probe is `+0xB0 + 8.0`
/// (`0x80C5882C`) and z is copied from `+0xB4`. The origin word is `0.0`
/// (`0x80C58824`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e370`, address `0x80C3E370`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e370_FUN_80c3e370.c`.
///
/// # Arguments
/// * `actor` - actor with the position `+0xAC..+0xB4`, the side byte `+0x348`
///   and the layer byte `+0x38F`.
///
/// # Returns
/// `1` when the probe call `0x800757B0` reports a hit, else `0`.
///
/// # Side effects
/// One five-argument collision probe; no writes.
///
/// # Safety
/// `actor` must be live; the probe expects two readable three-float vectors.
///
/// # Confidence
/// medium - the probe role is inferred from its call shape, while the offsets,
/// table stride and boolean conversion are exact.
pub unsafe fn probe_side_step_column_80c3e370(actor: usize) -> u32 {
    let side = DActor::at(actor).facing() as usize;
    let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
    probe[0] = (DBaseActor::at(actor).pos().x()
        + platform::read_f32(crate::platform::rel(0x80C5_8848) + side * 4))
    .to_bits();
    probe[1] = (platform::read_f32(crate::platform::rel(0x80C5_882C)) + DBaseActor::at(actor).pos().y()).to_bits();
    probe[2] = DBaseActor::at(actor).pos().z().to_bits();

    let mut origin = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x80C5_8824))]); // 0.0
    let hit = platform::call5(
        0x8007_57B0,
        probe.as_ptr() as u32,
        origin.as_mut_ptr() as u32,
        DActor::at(actor).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    (hit.wrapping_neg() | hit) >> 31
}

/// Advances a growth value and then a vertical speed, clamping each one.
///
/// `+0xE90` grows by `0.15 * 0.0625` per frame and saturates at `0.15`
/// (`0x80C67558`). The clamped value is added to the vertical speed `+0xEC`,
/// which saturates at `2.0` (`0x80C67554`).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e400`, address `0x80C3E400`, size 84 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e400_FUN_80c3e400.c`.
///
/// # Arguments
/// * `actor` - actor with the growth accumulator `+0xE90` and vertical speed
///   `+0xEC`.
///
/// # Side effects
/// Up to four `f32` stores: the growth update plus one clamp write, then the
/// speed update plus one clamp write.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both clamps and all three constants are literal.
pub unsafe fn advance_lift_speed_80c3e400(actor: usize) {
    let ceiling = platform::read_f32(crate::platform::rel(0x80C6_7558)); // 0.15
    let max_speed = platform::read_f32(crate::platform::rel(0x80C6_7554)); // 2.0
    let growth = platform::read_f32(crate::platform::rel(0x80C5_8854)); // 0.0625

    let mut grown = DaEnBossLudwig::at(actor).lift_ramp() + ceiling * growth;
    DaEnBossLudwig::at(actor).set_lift_ramp(grown);
    if ceiling < grown {
        grown = ceiling;
        DaEnBossLudwig::at(actor).set_lift_ramp(ceiling);
    }

    let speed = DBaseActor::at(actor).speed().y() + grown;
    DBaseActor::at(actor).speed().set_y(speed);
    if max_speed < speed {
        DBaseActor::at(actor).speed().set_y(max_speed);
    }
}

/// Selects one of two class notifications from the `0x803585C4` query.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e4c0`, address `0x80C3E4C0`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e4c0_FUN_80c3e4c0.c`.
///
/// # Arguments
/// * `actor` - actor with the controller chain `+0x394` and the class vtable
///   at `+0x60`.
///
/// # Side effects
/// Queries controller slot `+0x28` then `+0x14`; a non-zero result sends
/// `0x80C702BC` through class slot `+0xD4`, otherwise `0x80C6FF7C`.
///
/// # Safety
/// Both vtable objects must be valid.
///
/// # Confidence
/// high - the query, the branch and both descriptors are literal.
pub unsafe fn change_state_by_state_query_80c3e4c0(actor: usize) {
    let controller = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
    let found = vcall2(controller, 0x14, controller as u32, 0x8035_85C4);

    if found != 0 {
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C7_02BC));
    } else {
        class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_FF7C));
    }
}

/// Adds a heading offset to the `face_1` joint of a model.
///
/// This is the wave-16 [`add_joint_heading_80c36f60`] body with the joint and the resource
/// handed in directly instead of being reached through `+4` and `+0x790`
/// alone. It converts the signed controller angle at `+0x790` with
/// `angle * 90 / 0x4000`, adds it to the third rotation component, and writes
/// the rotation back.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c41490`, address `0x80C41490`, size 208 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c41490_FUN_80c41490.c`.
///
/// # Arguments
/// * `owner` - object whose `+4` points at the controller holding the signed
///   angle at `+0x790`.
/// * `_unused` - printed as `param_2` but never read.
/// * `joint` - the `face_1` joint object.
/// * `resource` - resource/animation handle searched with `0x8023B300`.
///
/// # Side effects
/// When the resource name suffix equals `face_1`, reads the rotation with
/// `0x80241710`, adds the converted angle to its third `f32`, and writes it
/// back with `0x80241AA0`.
///
/// # Safety
/// `owner`, `joint` and `resource` must be live; the rotation buffer must hold
/// three floats.
///
/// # Confidence
/// medium - the joint/rotation roles are inferred from the `face_1` string and
/// the 90-degree scale; the arithmetic and calls are literal.
pub unsafe fn add_joint_heading_80c41490(owner: usize, _unused: u32, joint: u32, resource: u32) {
    let entry = platform::call1(0x8023_B300, resource) as usize;
    let name = if platform::read_i32(entry + 8) == 0 {
        0
    } else {
        entry + platform::read_i32(entry + 8) as usize
    };

    if platform::call2(0x802E_1AB4, name as u32, crate::platform::rel(0x80C6_76C0)) == 0 {
        // observed: 0x5A is 90 and 0x4000 is a quarter turn of the 16-bit
        // angle unit, so the signed product is truncated to degrees.
        let raw = read_i16(platform::read_u32(owner + 4) as usize + 0x790) as i32;
        let degrees = ((raw * 0x5A) / 0x4000) as f32;

        let mut rotation = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(0x8024_1710, joint, rotation.as_mut_ptr() as u32);
        rotation[2] =
            ((f32::from_bits(rotation[2]) as f64 + degrees as f64) as f32).to_bits();
        platform::call2(0x8024_1AA0, joint, rotation.as_ptr() as u32);
    }
}

/// Binds the shared `damage_s` clip to the `+0x67C` damage animation.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e560`, address `0x80C3E560`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e560_FUN_80c3e560.c`.
///
/// # Arguments
/// * `actor` - actor with resource `+0x600`, model `+0x604` and damage
///   animation `+0x67C`.
///
/// # Side effects
/// Looks up `damage_s`, installs it on `+0x67C`, then calls animation slot
/// `+0x18` on `+0x604`.
///
/// # Safety
/// The resource, model and animation objects must be live.
///
/// # Confidence
/// high - the clip name, offsets and call order are literal.
pub unsafe fn bind_damage_clip_80c3e560(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [0u32; 1]);
    handle[0] = platform::call2(0x8023_A190, (actor + DEnTorideKokoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_7644));
    platform::call5(
        0x8016_5FD0,
        (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32,
        (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32,
        handle.as_ptr() as u32,
        0,
        0,
    );
    vcall2(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x18, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DEnTorideKokoopa::OFFSET_MAT_CLR_ANIM) as u32);
}

/// Steps the `+0x394` controller, clears the actor, and reports success.
///
/// Slot `+0x10` of the controller at `+0x394` receives the controller; then
/// `0x80064F50(this, 0)` clears the actor. The return value is always `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3dab0`, address `0x80C3DAB0`, size 76 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3dab0_FUN_80c3dab0.c`.
///
/// # Arguments
/// * `this` - actor with the `+0x394` controller.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call and one ordinary call.
///
/// # Safety
/// The controller at `+0x394` must be live.
///
/// # Confidence
/// high - byte-identical to the already-translated [`update_state_and_check_offscreen_80c350e0`].
pub unsafe fn update_state_and_check_offscreen_80c3dab0(this: usize) -> u32 {
    vcall1(this + DActorMultiState::OFFSET_STATE_MGR, 0x10, (this + DActorMultiState::OFFSET_STATE_MGR) as u32);
    platform::call2(0x8006_4F50, this as u32, 0);
    1
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42a80`, address `0x80C42A80`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42a80_FUN_80c42a80.c`.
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
pub unsafe fn find_chain_node_before_flagged_80c42a80(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = platform::read_u32(current + 0x30) as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C4_2A80u32), || find_chain_node_before_flagged_80c42a80(platform::read_u32(current + 0x30) as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Same shape as [`compare_name_suffix_80c18470`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42b60`, address `0x80C42B60`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42b60_FUN_80c42b60.c`.
///
/// # Confidence
/// medium - byte-identical to [`compare_name_suffix_80c37b90`] after relocation; the two string
/// helpers are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c42b60(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Destroys one state object through `0x8015F800`, then releases it if asked.
///
/// Same shape as [`destroy_state_object_80c09d20`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c428f0`, address `0x80C428F0`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c428f0_FUN_80c428f0.c`.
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
pub unsafe fn destroy_state_object_80c428f0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Reports success without touching any state.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c3e360`, address `0x80C3E360`, size 8 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c3e360_FUN_80c3e360.c`.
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
pub unsafe fn return_1_80c3e360() -> i32 {
    1
}

// --- `0x802DCBFC` destructor adapters: the Morton, Roy and Wendy pairs ------
//
// Each body is 48 bytes and has the same shape as the Castle Roy and Larry
// pairs above. The raw text is `stwu r1,-0x10(r1)` / `mflr r0` /
// `mr r5,r3` / `mr r3,r4` / `stw r0,0x14(r1)` / `addi r12,r5,0x18` or
// `0x24` / `bl 0x802DCBFC` / `nop` / epilogue, so the hidden register is
// `param_1 + 0x18` in the first body of each pair and `param_1 + 0x24` in the
// second. `platform::call3` cannot load `r12`, so all six bodies stay
// `partial`; the observed adjustment is recorded per entry.
//
// No C function references these adapters directly. The family assignment is
// `// inferred:` from address neighborhood and data layout: the two words of
// each pair are adjacent in the REL data section (ELF offsets
// `0x694B0`/`0x694B4` and `0x694E4`/`0x694E8` for Morton,
// `0x6A4CC`/`0x6A4D0` and `0x6A500`/`0x6A504` for Roy,
// `0x6B6B0`/`0x6B6B4` and `0x6B6E4`/`0x6B6E8` for Wendy), next to the
// matching actor factory and constructor bodies.

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Morton teardown pair; the sibling
/// [`call_interface_slot_24_80c42c50`] differs only in the hidden `r12` adjustment (`+0x18` here,
/// `+0x24` there). The pair sits immediately before the `0xEA0`-byte Morton
/// factory [`da_en_boss_morton_c_class_init`] and the Morton constructor [`init_morton_actor_80c42d70`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42c20`, address `0x80C42C20`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42c20_FUN_80c42c20.c`.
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
pub unsafe fn call_interface_slot_18_80c42c20(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of the Morton teardown pair; byte-identical to
/// [`call_interface_slot_18_80c42c20`] except for the hidden `r12` adjustment, which is `+0x24`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c42c50`, address `0x80C42C50`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c42c50_FUN_80c42c50.c`.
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
pub unsafe fn call_interface_slot_24_80c42c50(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first of the 17-entry 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720`; the previous inventory entry is `FUN_80c3d5a0`
/// at `0x80C3D5A0` (128 bytes); the next is `FUN_80c3d630` at `0x80C3D630`
/// (12 bytes).
///
/// # Original
/// - Ghidra: `FUN_80c3d620` at `0x80C3D620` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d620_FUN_80c3d620.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d620() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 2 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d630` at `0x80C3D630` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d630_FUN_80c3d630.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d630() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 3 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d640` at `0x80C3D640` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d640_FUN_80c3d640.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d640() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 4 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d650` at `0x80C3D650` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d650_FUN_80c3d650.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d650() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 5 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d660` at `0x80C3D660` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d660_FUN_80c3d660.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d660() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 6 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d670` at `0x80C3D670` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d670_FUN_80c3d670.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d670() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 7 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d680` at `0x80C3D680` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d680_FUN_80c3d680.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d680() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 8 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d690` at `0x80C3D690` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d690_FUN_80c3d690.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d690() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 9 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6a0` at `0x80C3D6A0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6a0_FUN_80c3d6a0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6a0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 10 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6b0` at `0x80C3D6B0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6b0_FUN_80c3d6b0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6b0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 11 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6c0` at `0x80C3D6C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6c0_FUN_80c3d6c0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6c0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 12 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6d0` at `0x80C3D6D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6d0_FUN_80c3d6d0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6d0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 13 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6e0` at `0x80C3D6E0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6e0_FUN_80c3d6e0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6e0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 14 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d6f0` at `0x80C3D6F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d6f0_FUN_80c3d6f0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d6f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 15 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d700` at `0x80C3D700` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d700_FUN_80c3d700.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d700() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 16 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d710` at `0x80C3D710` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d710_FUN_80c3d710.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d710() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` entry 17 of 17 in the 12-byte constant-return run at
/// `0x80C3D620..0x80C3D720` (head: [`return_data_80377a04_80c3d620`]).
///
/// # Original
/// - Ghidra: `FUN_80c3d720` at `0x80C3D720` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3d720_FUN_80c3d720.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 105 single-return exports in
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
pub unsafe fn return_data_80377a04_80c3d720() -> u32 {
    0x8037_7A04
}

// --- Wave 34: the 0x80C40000 bucket factory runs (5 bodies, 0x80C42950..0x80C42990) ---
//
// Every body below is a 12-byte `lis`/`addi`/`blr` factory: the export is
// one literal return, either an opaque state word or the fixed address of a
// module-image data word. Runs are grouped by adjacent inventory entries;
// the per-body notes give the run extent and the neighbouring entries, so
// each block can be checked against `functions.tsv` without guessing.
// The owner registrar of each run is not named by any decompiled caller or
// data-section relocation in this module, so the entries are reported
// body-for-body only.

/// Returns the opaque state word `0x80358584`.
///
/// `// inferred:` first of the 5-entry 12-byte constant-return run at
/// `0x80C42950..0x80C42990`; the previous inventory entry is `FUN_80c428f0`
/// at `0x80C428F0` (92 bytes); the next is `FUN_80c42960` at `0x80C42960` (12
/// bytes).
///
/// # Original
/// - Ghidra: `FUN_80c42950` at `0x80C42950` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c42950_FUN_80c42950.c`
///
/// # Returns
/// `0x80358584`, an opaque `main.dol`-range word stored in an object field,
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
pub unsafe fn return_data_80358584_80c42950() -> u32 {
    0x8035_8584
}

/// Returns the opaque state word `0x80358344`.
///
/// `// inferred:` entry 2 of 5 in the 12-byte constant-return run at
/// `0x80C42950..0x80C42990` (head: [`return_data_80358584_80c42950`]).
///
/// # Original
/// - Ghidra: `FUN_80c42960` at `0x80C42960` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c42960_FUN_80c42960.c`
///
/// # Returns
/// `0x80358344`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 6 single-return exports in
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
pub unsafe fn return_data_80358344_80c42960() -> u32 {
    0x8035_8344
}

/// Returns the opaque state word `0x80358304`.
///
/// `// inferred:` entry 3 of 5 in the 12-byte constant-return run at
/// `0x80C42950..0x80C42990` (head: [`return_data_80358584_80c42950`]).
///
/// # Original
/// - Ghidra: `FUN_80c42970` at `0x80C42970` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c42970_FUN_80c42970.c`
///
/// # Returns
/// `0x80358304`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 5 single-return exports in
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
pub unsafe fn return_data_80358304_80c42970() -> u32 {
    0x8035_8304
}

/// Returns the opaque state word `0x803576F4`.
///
/// `// inferred:` entry 4 of 5 in the 12-byte constant-return run at
/// `0x80C42950..0x80C42990` (head: [`return_data_80358584_80c42950`]).
///
/// # Original
/// - Ghidra: `FUN_80c42980` at `0x80C42980` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c42980_FUN_80c42980.c`
///
/// # Returns
/// `0x803576F4`, an opaque `main.dol`-range word stored in an object field,
/// never called or dereferenced by the exports. 10 single-return exports in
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
pub unsafe fn return_data_803576f4_80c42980() -> u32 {
    0x8035_76F4
}

/// Returns the opaque state word `0x80358244`.
///
/// `// inferred:` entry 5 of 5 in the 12-byte constant-return run at
/// `0x80C42950..0x80C42990` (head: [`return_data_80358584_80c42950`]).
///
/// # Original
/// - Ghidra: `FUN_80c42990` at `0x80C42990` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c42990_FUN_80c42990.c`
///
/// # Returns
/// `0x80358244`, an opaque `main.dol`-range word stored in an object field,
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
pub unsafe fn return_data_80358244_80c42990() -> u32 {
    0x8035_8244
}

/// Copies four floats into `+0x164..+0x170`, then binds three descriptors.
///
/// Sibling of [`copy_floats_and_bind_80c389b0`] for the second descriptor block: the floats come
/// from `0x80C675AC..0x80C675B8` and the three bound words are
/// `0x80C68758`, `0x80C68748` and `0x80C68770` (base `0x80C68748` with
/// `+0x10`, `+0x00` and `+0x28`).
///
/// # Original
/// - Ghidra: `FUN_80c3dfe0` at `0x80C3DFE0` (72 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3dfe0_FUN_80c3dfe0.c`
///
/// # Arguments
/// * `this` - owner actor; `+0x164..+0x170` and `+0x1EC` are written.
///
/// # Returns
/// Nothing. The tail branch leaves the callee's `r3` in place.
///
/// # Side effects
/// Four float stores, then
/// `0x8006D090(this + 0x1EC, this, 0x80C68758, 0x80C68748, 0x80C68770)`.
///
/// # Safety
/// Same requirements as [`copy_floats_and_bind_80c389b0`].
///
/// # Confidence
/// high - every instruction of the 72-byte slab decodes; the export already
/// confirms the four float stores.
pub unsafe fn copy_floats_and_bind_80c3dfe0(this: usize) {
    // observed: r8 = 0x80C67550; lfs 0x5C/0x60/0x64/0x68(r8).
    platform::write_f32(this + DActor::OFFSET_CC + 0x1c, platform::read_f32(crate::platform::rel(0x80C6_75AC)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x20, platform::read_f32(crate::platform::rel(0x80C6_75B0)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x24, platform::read_f32(crate::platform::rel(0x80C6_75B4)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x28, platform::read_f32(crate::platform::rel(0x80C6_75B8)));

    // observed: `lis r7,0x80c6; addi r7,r7,-0x78B8` = 0x80C58748; r5 = +0x10,
    // r6 = +0x00, r7 = +0x28.
    platform::call5(
        0x8006_D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        crate::platform::rel(0x80C5_8758),
        crate::platform::rel(0x80C5_8748),
        crate::platform::rel(0x80C5_8770),
    );
}

/// Copies four floats into `+0x164..+0x170`, then binds three descriptors.
///
/// Last sibling of [`copy_floats_and_bind_80c389b0`]: the floats come from
/// `0x80C675BC..0x80C675C8` and the three bound words are `0x80C68788`,
/// `0x80C6877C` and `0x80C687A0` (base `0x80C68748` with `+0x40`, `+0x34`
/// and `+0x58`).
///
/// # Original
/// - Ghidra: `FUN_80c3e030` at `0x80C3E030` (72 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c3e030_FUN_80c3e030.c`
///
/// # Arguments
/// * `this` - owner actor; `+0x164..+0x170` and `+0x1EC` are written.
///
/// # Returns
/// Nothing. The tail branch leaves the callee's `r3` in place.
///
/// # Side effects
/// Four float stores, then
/// `0x8006D090(this + 0x1EC, this, 0x80C68788, 0x80C6877C, 0x80C687A0)`.
///
/// # Safety
/// Same requirements as [`copy_floats_and_bind_80c389b0`].
///
/// # Confidence
/// high - every instruction of the 72-byte slab decodes; the export already
/// confirms the four float stores.
pub unsafe fn copy_floats_and_bind_80c3e030(this: usize) {
    // observed: r8 = 0x80C67550; lfs 0x6C/0x70/0x74/0x78(r8).
    platform::write_f32(this + DActor::OFFSET_CC + 0x1c, platform::read_f32(crate::platform::rel(0x80C6_75BC)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x20, platform::read_f32(crate::platform::rel(0x80C6_75C0)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x24, platform::read_f32(crate::platform::rel(0x80C6_75C4)));
    platform::write_f32(this + DActor::OFFSET_CC + 0x28, platform::read_f32(crate::platform::rel(0x80C6_75C8)));

    // observed: r7 base 0x80C58748 (`addi r7,r7,-0x78B8`); r5 = +0x40,
    // r6 = +0x34, r7 = +0x58.
    platform::call5(
        0x8006_D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        crate::platform::rel(0x80C5_8788),
        crate::platform::rel(0x80C5_877C),
        crate::platform::rel(0x80C5_87A0),
    );
}
