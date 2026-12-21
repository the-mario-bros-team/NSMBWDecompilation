//! `daEnWanWan_c`: 41 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the idle state with the default clip.
///
/// # Original
/// - Ghidra: `FUN_80b1ddb0` at `0x80B1DDB0` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ddb0_FUN_80b1ddb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x348` the side byte, `+0xEC` the vertical speed.
///
/// # Side effects
/// Binds the default clip, calls `0x800A16A0`, writes `+0x694`'s vtable
/// `+0x18`, clears `+0x5EC`, sets the facing angle and scales `+0xEC`.
///
/// # Safety
/// `actor` must be fully constructed.
///
/// # Confidence
/// medium - all calls and stores are literal; the `+0x694` state descriptor
/// role is inferred.
pub unsafe fn fn_80b1ddb0(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B1_DC00u32), || fn_80b1dc00(
        read_f32(crate::platform::rel(EN113_DAT_80B32558)) as f64,
        actor,
        crate::platform::rel(EN113_CLIP_DEFAULT),
        0,
    ));
    platform::in_frame(crate::platform::rel(0x80B1_DC70u32), || fn_80b1dc70(actor, crate::platform::rel(EN113_CLIP_DEFAULT), 0));
    call1(EN113_FN_800A16A0, actor as u32);

    let vtable = platform::read_u32(actor + 0x694) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x694) as u32,
        EN113_DESC_80371C08 as u32,
    );

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let angle = platform::read_u16(crate::platform::rel(EN113_DAT_80B32584) + side * 2);
    let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().y() * read_f32(crate::platform::rel(EN113_DAT_80B326A0));
    platform::write_u32(actor + 0x5EC, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(speed);
}

/// Arms the head actor: seeds both speed words and chooses the timer source
/// from the territory check.
///
/// # Original
/// - Ghidra: `FUN_80b1ded0` at `0x80B1DED0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ded0_FUN_80b1ded0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x348` the side byte, `+0x394` the state owner.
///
/// # Side effects
/// Writes `+0xE8`..`+0xF4`, `+0x11C`, `+0x5F4` and `+0x60C`, and binds the
/// default clip when the territory check fails.
///
/// # Safety
/// `actor` must be fully constructed.
///
/// # Confidence
/// medium - the timer source is inferred from the `0x78` bias; every call and
/// store is literal.
pub unsafe fn fn_80b1ded0(actor: usize) {
    let zero = read_f32(crate::platform::rel(EN113_DAT_80B32558));
    let side = platform::read_u8(actor + 0x348) as usize;
    let speed = read_f32(crate::platform::rel(EN113_DAT_80B32590) + side * 4);
    platform::write_f32(actor + 0xEC, zero);
    platform::write_f32(actor + 0xE8, speed);
    platform::write_f32(actor + 0xF0, zero);

    let owner = platform::read_u32(actor + 0x394) as usize;
    let holder = call1(platform::read_u32(owner + 0x2C) as usize, (actor + 0x394) as u32) as usize;
    let same = call2(
        platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
        holder as u32,
        crate::platform::rel(EN113_NAME_80B79378) as u32,
    );
    if same == 0 {
        platform::in_frame(crate::platform::rel(0x80B1_DC00u32), || fn_80b1dc00(zero as f64, actor, crate::platform::rel(EN113_CLIP_DEFAULT), 0));
        platform::in_frame(crate::platform::rel(0x80B1_DC70u32), || fn_80b1dc70(actor, crate::platform::rel(EN113_CLIP_DEFAULT), 0));
        platform::write_i32(actor + 0x60C, 0x14);
    } else {
        let value = call1(EN113_FN_800B2EE0, 0x3C) as i32;
        platform::write_i32(actor + 0x60C, value + 0x78);
    }

    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(EN113_DAT_80B326A4)));
    platform::write_f32(actor + 0xF4, speed);
    platform::write_u32(actor + 0x5F4, 0);
}

/// Chooses the next mode from the `+0x65C` ring and updates the side byte.
///
/// # Original
/// - Ghidra: `FUN_80b1e200` at `0x80B1E200` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e200_FUN_80b1e200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x65C` the ring index, `+0x658` the mode word,
///   `+0x348` the side byte.
///
/// # Side effects
/// Updates the two animation holders, calls the chase-vector step
/// `0x80B1D520`, advances the ring, and either switches state (`+0x360 = 1`)
/// or keeps the current one (`+0x360 = 2`).
///
/// # Safety
/// `actor` must be fully constructed.
///
/// # Confidence
/// medium - the ring arithmetic is literal; the two tables' lengths and the
/// random helper's contract are not established.
pub unsafe fn fn_80b1e200(actor: usize) {
    call2_f64(
        EN113_FN_80168FE0,
        read_f32(crate::platform::rel(EN113_DAT_80B32694)) as f64,
        (actor + 0x584) as u32,
    );
    call2_f64(
        EN113_FN_801680E0,
        read_f32(crate::platform::rel(EN113_DAT_80B32558)) as f64,
        (actor + 0x584) as u32,
    );
    call3_f64(
        EN113_FN_80166F10,
        read_f32(crate::platform::rel(EN113_DAT_80B326B0)) as f64,
        (actor + 0x5C0) as u32,
        0,
    );

    let ring = platform::read_u32(actor + 0x65C) as usize;
    if platform::read_u32(crate::platform::rel(EN113_DAT_80B32598) + ring * 4) == 0 {
        platform::write_i32(actor + 0x658, platform::in_frame(crate::platform::rel(0x80B1_DCF0u32), || fn_80b1dcf0(actor)));
    } else {
        let index = call1(EN113_FN_800B2EE0, 0x10) as usize;
        platform::write_u32(
            actor + 0x658,
            platform::read_u32(crate::platform::rel(EN113_DAT_80B325B8) + index * 4),
        );
    }
    call1(crate::platform::rel(EN113_FN_80B1D520), actor as u32);

    let mode = platform::read_u32(actor + 0x658);
    let side = ((mode as i32 >> 31) as u32).wrapping_add((mode > 2) as u32);
    platform::write_u32(actor + 0x610, 1);
    platform::write_u32(
        actor + 0x65C,
        (platform::read_u32(actor + 0x65C) + 1) & 7,
    );
    platform::write_f32(actor + 0xE8, read_f32(crate::platform::rel(EN113_DAT_80B32558)));
    if side == platform::read_u8(actor + 0x348) as u32 {
        platform::write_u32(actor + 0x360, 2);
    } else {
        platform::write_u8(actor + 0x348, side as u8);
        platform::write_u32(actor + 0x5EC, 1);
        platform::write_u32(actor + 0x360, 1);
    }
}

/// Three-state head step: idle, turn, then the shared ground-tracking tail.
///
/// # Original
/// - Ghidra: `FUN_80b1e320` at `0x80B1E320` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e320_FUN_80b1e320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x360` the state, `+0x5EC` the latch, `+0x500`
///   the state timer.
///
/// # Side effects
/// Advances the angle pair, may enter `0x80B79338`, may restore the bounce
/// speed and flips the `+0x5F4` pose word on a landing.
///
/// # Safety
/// `actor` must be live for the whole step.
///
/// # Confidence
/// medium - the branch structure is literal; the counters' roles are inferred
/// from the sibling steps.
pub unsafe fn fn_80b1e320(actor: usize) {
    let state = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;
    if state == 1 {
        if platform::read_u32(actor + 0x5EC) == 0 {
            crate::game::layouts::DActor::at(actor as usize).set_action_state((2) as u32);
        }
    } else {
        if state == 2 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(EN113_DAT_80B32558)));
            platform::write_u16(actor + 0x500, 0x3C);
            crate::game::layouts::DActor::at(actor as usize).set_action_state((3) as u32);
        }
        if state == 2 || state == 3 {
            let step = call3(
                EN113_FN_8015F4F0,
                (actor + 0x100) as u32,
                platform::read_u16(actor + 0x608) as i16 as i32 as u32,
                0x180,
            );
            if platform::read_u16(actor + 0x500) == 0 && step != 0 {
                let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
                call2(
                    platform::read_u32(vtable + 0xD4) as usize,
                    actor as u32,
                    crate::platform::rel(EN113_NAME_80B79338) as u32,
                );
                return;
            }
        }
    }

    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    call1(EN113_FN_8006CDE0, actor as u32);
    call1(EN113_FN_8006CD40, actor as u32);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(EN113_DAT_80B32558)) && platform::in_frame(crate::platform::rel(0x80B1_D440u32), || fn_80b1d440(actor)) {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B3268C))));
        platform::write_u32(actor + 0x5F4, platform::read_u32(actor + 0x5F4) ^ 1);
    }
    // observed 0x80B1E440: the index is the `+0x5F4` word that was just
    // toggled at 0x80B1E42C, not the actor's facing byte.
    let side = platform::read_u32(actor + 0x5F4) as usize;
    call3(
        EN113_FN_8015F4F0,
        (actor + 0x104) as u32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B32588) + side * 2) as i16 as i32 as u32,
        0x300,
    );
}

/// Enters the attack state and plays its sound event.
///
/// # Original
/// - Ghidra: `FUN_80b1e480` at `0x80B1E480` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e480_FUN_80b1e480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x654` is the height restored to `+0xB4`.
///
/// # Side effects
/// Binds the `attack` clip, plays event `0x1C6`, clears `+0x10C`/`+0x104`,
/// restores `+0xB4`, clears `+0x610` and sets `+0x360 = 1`.
///
/// # Safety
/// `actor` must be fully bound and the sound manager live.
///
/// # Confidence
/// high - the clip name, the event id and every store are literal.
pub unsafe fn fn_80b1e480(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B1_DC00u32), || fn_80b1dc00(
        read_f32(crate::platform::rel(EN113_DAT_80B32558)) as f64,
        actor,
        crate::platform::rel(EN113_CLIP_ATTACK),
        0,
    ));
    platform::in_frame(crate::platform::rel(0x80B1_DC70u32), || fn_80b1dc70(actor, crate::platform::rel(EN113_CLIP_ATTACK), 0));

    let mut sound = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        EN113_FN_8006A4B0,
        sound.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        EN113_FN_80197F00,
        platform::read_u32(EN113_SOUND_MANAGER),
        0x1C6,
        sound.as_mut_ptr() as u32,
        0,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).set_forward_speed(read_f32(crate::platform::rel(EN113_DAT_80B32558)));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x654)));
    platform::write_u32(actor + 0x610, 0);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Hop entry: seeds the horizontal speed from the side and the `+0x658` mode.
///
/// # Original
/// - Ghidra: `FUN_80b1e6c0` at `0x80B1E6C0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e6c0_FUN_80b1e6c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x348` the side byte, `+0x658` the mode index.
///
/// # Side effects
/// Binds the default clip, clears the vertical speed, sets `+0x664 = 5` and
/// writes the signed speed into `+0xE8`.
///
/// # Safety
/// `actor` must be fully bound.
///
/// # Confidence
/// medium - the `0x43300000` pair is the compiler's signed-int conversion; the
/// table's four values and the `+0x658` bound are observed, not documented.
pub unsafe fn fn_80b1e6c0(actor: usize) {
    // observed 0x80B1E704..0x80B1E718: six stores, mirror-symmetric
    // `{1.5, 0.25, 0.2, 0.2, 0.25, 1.5}`.
    let mut steps = [0u32; 6];
    steps[0] = platform::read_u32(crate::platform::rel(EN113_DAT_80B3262C));
    steps[1] = platform::read_u32(crate::platform::rel(EN113_DAT_80B32630));
    steps[2] = platform::read_u32(crate::platform::rel(EN113_DAT_80B32634));
    steps[3] = steps[2];
    steps[4] = steps[1];
    steps[5] = steps[0];

    platform::in_frame(crate::platform::rel(0x80B1_DC00u32), || fn_80b1dc00(
        read_f32(crate::platform::rel(EN113_DAT_80B32558)) as f64,
        actor,
        crate::platform::rel(EN113_CLIP_DEFAULT),
        0,
    ));
    platform::in_frame(crate::platform::rel(0x80B1_DC70u32), || fn_80b1dc70(actor, crate::platform::rel(EN113_CLIP_DEFAULT), 0));

    let side = platform::read_u8(actor + 0x348) as usize;
    let signed = platform::read_u8(EN113_DAT_8042C1A0 + (side ^ 1)) as i8 as i32;
    let bits = (signed ^ i32::MIN) as u32;
    let magic = f64::from_bits((0x4330_0000u64 << 32) | bits as u64);
    let value = magic - read_f64(crate::platform::rel(EN113_DAT_80B32648));

    // observed 0x80B1E768/0x80B1E778: `rlwinm r4,r3,2,0,29` + `lfsx`, no clamp.
    let index = platform::read_u32(actor + 0x658) as usize;
    let scale = f32::from_bits(steps[index]);
    platform::write_f32(actor + 0xEC, read_f32(crate::platform::rel(EN113_DAT_80B32558)));
    platform::write_f32(actor + 0xF0, read_f32(crate::platform::rel(EN113_DAT_80B32558)));
    platform::write_u32(actor + 0x664, 5);
    platform::write_f32(actor + 0xE8, value as f32 * scale);
}

/// Run-away gate: stores the target distance and mirrors the side byte.
///
/// # Original
/// - Ghidra: `FUN_80b1e7b0` at `0x80B1E7B0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e7b0_FUN_80b1e7b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x628`/`+0x61C` are the two X positions.
///
/// # Side effects
/// Writes `+0x5F8`, `+0x604`, `+0x5EC` and flips `+0x348`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the absolute-value test and all four stores are literal.
pub unsafe fn fn_80b1e7b0(actor: usize) {
    let distance = read_f32(actor + 0x628) - read_f32(actor + 0x61C);
    platform::write_f32(actor + 0x5F8, distance);
    if read_f32(crate::platform::rel(EN113_DAT_80B326B4)) <= distance.abs() {
        platform::write_u32(actor + 0x604, 1);
    } else {
        platform::write_u32(actor + 0x604, 2);
    }
    platform::write_u32(actor + 0x5EC, 1);
    crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
}

/// Air step: holds the pose while the hop counter runs down.
///
/// # Original
/// - Ghidra: `FUN_80b1e820` at `0x80B1E820` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e820_FUN_80b1e820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x664` is the hop counter.
///
/// # Side effects
/// Advances both animation holders, and on a landing decrements `+0x664`,
/// clears `+0xE8`, restores `+0xEC` and enters `0x80B792B8` when the counter
/// reaches zero.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard, the counter and the state entry are literal.
pub unsafe fn fn_80b1e820(actor: usize) {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    call1(EN113_FN_8006CDE0, actor as u32);
    call1(EN113_FN_8006CD40, actor as u32);
    call3(EN113_FN_8015F4F0, (actor + 0x100) as u32, 0x800, 0x180);

    if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() < read_f32(crate::platform::rel(EN113_DAT_80B32558)) && platform::in_frame(crate::platform::rel(0x80B1_D440u32), || fn_80b1d440(actor)) {
        let count = platform::read_i32(actor + 0x664) - 1;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(EN113_DAT_80B32558)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B326A0))));
        platform::write_i32(actor + 0x664, count);
        if count < 1 {
            let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(EN113_NAME_80B792B8) as u32,
            );
        }
    }
}

/// Attack entry: seeds both speed words and installs the `+0x1EC` collision
/// block.
///
/// # Original
/// - Ghidra: `FUN_80b1e900` at `0x80B1E900` (316 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e900_FUN_80b1e900.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x102` is the signed facing angle used to pick
///   the side.
///
/// # Side effects
/// Binds the `attack` clip, writes `+0xE8`..`+0xFC`, calls `0x8006D090`, clears
/// `+0x5EC`/`+0x104`, enters `0x80371BC8` and sets `+0x360 = 1`.
///
/// # Safety
/// `actor` must be fully bound.
///
/// # Confidence
/// medium - the per-side speed table and the three installed records are
/// literal; the state descriptor's role is inferred from the table.
pub unsafe fn fn_80b1e900(actor: usize) {
    let owner = platform::read_u32(actor + 0x394) as usize;
    let holder = call1(platform::read_u32(owner + 0x2C) as usize, (actor + 0x394) as u32) as usize;
    let same = call2(
        platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
        holder as u32,
        EN113_DESC_80358004 as u32,
    );
    if same != 0 {
        return;
    }

    platform::in_frame(crate::platform::rel(0x80B1_DC00u32), || fn_80b1dc00(
        read_f32(crate::platform::rel(EN113_DAT_80B32558)) as f64,
        actor,
        crate::platform::rel(EN113_CLIP_ATTACK),
        0,
    ));
    platform::in_frame(crate::platform::rel(0x80B1_DC70u32), || fn_80b1dc70(actor, crate::platform::rel(EN113_CLIP_ATTACK), 0));

    let side = if ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16) < 0 {
        1u8
    } else {
        0u8
    };
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let speed = platform::read_u32(crate::platform::rel(EN113_DAT_80B326B8) + side as usize * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B32694))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(read_f32(crate::platform::rel(EN113_DAT_80B32558)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B326C0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(read_f32(crate::platform::rel(EN113_DAT_80B32558)));

    call5(
        EN113_FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        crate::platform::rel(EN113_DAT_80B325F8) as u32,
        crate::platform::rel(EN113_DAT_80B32608) as u32,
        crate::platform::rel(EN113_DAT_80B32618) as u32,
    );
    platform::write_u32(actor + 0x5EC, 0);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);

    let vtable = platform::read_u32(actor + 0x694) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x694) as u32,
        EN113_DESC_80371BC8 as u32,
    );
    platform::write_u32(actor + 0x610, 1);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Collision responder: either re-arms the ground block or copies the contact
/// record into `+0x414`.
///
/// # Original
/// - Ghidra: `FUN_80b1ea50` at `0x80B1EA50` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ea50_FUN_80b1ea50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x1EC` is the collision block, `+0x274` the
///   status flags, `+0x348` the side byte.
///
/// # Side effects
/// Advances the angle pair, may play event `0x1C8`, and on contact fills
/// `+0x414..+0x432` from the seven-word template.
///
/// # Safety
/// `actor` must be live and its `+0x1EC` block constructed.
///
/// # Confidence
/// medium - the control flow and all stores are literal; the flag bits
/// `0x100`/`0x400000` are not identified.
pub unsafe fn fn_80b1ea50(actor: usize) {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    call3(EN113_FN_8015F4F0, (actor + 0x100) as u32, 0, 0x180);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    call3(
        EN113_FN_8015F4F0,
        (actor + 0x102) as u32,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B32584) + side * 2) as i16 as i32 as u32,
        0x400,
    );
    call1(EN113_FN_8006CDE0, actor as u32);
    call1(EN113_FN_8006CD40, actor as u32);

    let state = call2(EN113_FN_8006FA40, (actor + 0x1EC) as u32, 0);
    if state == 0 || (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x100) != 0 {
        call2(EN113_FN_8006EF40, (actor + 0x1EC) as u32, 0);
        if call1(EN113_FN_8006DB30, (actor + 0x1EC) as u32) != 0
            && (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x0040_0000) == 0
        {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B32694))));
            let mut sound = crate::platform::GuestLocal::new( [0u32; 2]);
            call2(
                EN113_FN_8006A4B0,
                sound.as_mut_ptr() as u32,
                (actor + 0xAC) as u32,
            );
            call4(
                EN113_FN_80197F00,
                platform::read_u32(EN113_SOUND_MANAGER),
                0x1C8,
                sound.as_mut_ptr() as u32,
                0,
            );
        }
    } else {
        platform::write_u8(actor + 0x432, 1);
        platform::write_u32(actor + 0x414, platform::read_u32(crate::platform::rel(EN113_DAT_80B326C8)));
        platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(EN113_DAT_80B326CC)));
        platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(EN113_DAT_80B326D0)));
        platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(EN113_DAT_80B326D4)));
        platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(EN113_DAT_80B326D8)));
        platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(EN113_DAT_80B326DC)));
        platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(EN113_DAT_80B326E0)));
        platform::write_u8(actor + 0x430, crate::game::layouts::DActor::at(actor as usize).facing());
        platform::write_u8(
            actor + 0x431,
            (platform::read_u32(crate::platform::rel(EN113_DAT_80B326E4)) >> 16) as u8,
        );
    }
}

/// Turnaround entry: mirrors the side byte, seeds both speeds and plays event
/// `0x1C8`.
///
/// # Original
/// - Ghidra: `FUN_80b1eeb0` at `0x80B1EEB0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1eeb0_FUN_80b1eeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x348` the side byte.
///
/// # Side effects
/// Writes `+0xE8`..`+0xFC`, plays event `0x1C8`, calls vtable `+0x98` of the
/// class at `+0x60` and clears `+0x5EC`.
///
/// # Safety
/// `actor` must be fully constructed and the sound manager live.
///
/// # Confidence
/// medium - the per-side speed table is literal; the vtable slot's role is
/// inferred from the neighbouring turnaround step.
pub unsafe fn fn_80b1eeb0(actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(EN113_DAT_80B32558));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B32694))));
    let side = crate::game::layouts::DActor::at(actor as usize).facing() ^ 1;
    crate::game::layouts::DActor::at(actor as usize).set_facing(side);
    let speed = platform::read_u32(crate::platform::rel(EN113_DAT_80B32710) + side as usize * 4);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(EN113_DAT_80B326C0))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(zero));

    let mut sound = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        EN113_FN_8006A4B0,
        sound.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        EN113_FN_80197F00,
        platform::read_u32(EN113_SOUND_MANAGER),
        0x1C8,
        sound.as_mut_ptr() as u32,
        0,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, actor as u32);
    platform::write_u32(actor + 0x5EC, 0);
}

/// Facing step: swings the `+0x102` angle towards the side's limit.
///
/// # Original
/// - Ghidra: `FUN_80b1ef80` at `0x80B1EF80` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ef80_FUN_80b1ef80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x348` the side byte, `+0x102` the facing angle.
///
/// # Side effects
/// Advances both animation holders and clamps `+0x102` to `+0x4000` (side 0)
/// or `-0x4000` (side 1).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two clamps and the increments are literal.
pub unsafe fn fn_80b1ef80(actor: usize) {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    let vtable = platform::read_u32(actor + 0x5C0) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x5C0) as u32,
    );
    call1(EN113_FN_8006CDE0, actor as u32);
    call1(EN113_FN_8006CD40, actor as u32);

    if crate::game::layouts::DActor::at(actor as usize).facing() == 0 {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_add(0x400);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
        if angle > 0x4000 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0x4000) as i16);
        }
    } else {
        let angle = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_sub(0x400);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((angle as u16) as i16);
        if angle < -0x4000 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((0xC000 as u16) as i16);
        }
    }
}

/// Wall-bounce actor step.
///
/// # Original
/// - Ghidra: `FUN_80b1dfe0` at `0x80B1DFE0` (540 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b1dfe0_FUN_80b1dfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the bounce actor; `+0x5F4` selects the `+0x104` swing entry,
///   `+0x5EC` is the phase, `+0x60C` a contact cooldown, `+0x61C` the wall
///   coordinate, `+0x628` the actor height and `+0x668` the contact scale.
///
/// # Side effects
/// Runs the three base steps, writes the swing angle and the zeroed pitch,
/// and on a wall contact flips `+0x5F4`, sets `+0xEC = 1.75`, sets `+0x610 = 1`
/// and mirrors `+0xE8`/`+0xF4` when the `+0x348` side agrees with the contact
/// delta. It then runs the cooldown or snaps `+0xAC` to the wall and raises the
/// `0x80B792F8` token.
///
/// # Safety
/// The actor, its `+0x544`/`+0x5C0`/`+0x60` vtable owners and the `+0x668`
/// contact object must be live.
///
/// # Confidence
/// high - both bounce arms, the four constants and every call are literal; the
/// `cror eq,lt,eq` + `bne` pairs mean "take when `dy <= Ã‚±0.4 * scale`", which
/// is what the code below expresses.
pub unsafe fn fn_80b1dfe0(this: usize) {
    let vtable = platform::read_u32(this + 0x544) as usize;
    let _ = call1(platform::read_u32(vtable + 0x1C) as usize, (this + 0x544) as u32);
    let vtable = platform::read_u32(this + 0x5C0) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x5C0) as u32);
    call1(W130_FN_8006CD90, this as u32);
    call1(W130_FN_8006CDE0, this as u32);
    call1(W130_FN_8006CD40, this as u32);

    // 0x80B1E064: the swing angle comes from the two-entry table.
    let index = platform::read_u32(this + 0x5F4) as usize;
    let angle = platform::read_u16(crate::platform::rel(W130_TABLE_80B32588) + index * 2) as i16 as i32;
    call3(W130_FN_8015F4F0, (this + 0x104) as u32, angle as u32, 0x300);
    call3(W130_FN_8015F4F0, (this + 0x100) as u32, 0, 0x180);

    // 0x80B1E080: wall contact while falling.
    if crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(W130_DAT_80B32558))
        && call1(crate::platform::rel(W130_FN_80B1D440), this as u32) != 0
    {
        let previous = platform::read_u32(this + 0x5EC);
        let direction = platform::read_u32(this + 0x5F4) ^ 1;
        platform::write_u32(this + 0x5F4, direction);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W130_DAT_80B3268C)));
        platform::write_u32(this + 0x610, 1);
        if previous == 0 {
            let delta = read_f32(this + 0x628) - read_f32(this + 0x61C);
            let scale = call1_ret_f32(W130_FN_800E9020, (this + 0x668) as u32);
            let threshold = if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
                read_f32(crate::platform::rel(W130_DAT_80B326A8)) * scale
            } else {
                read_f32(crate::platform::rel(W130_DAT_80B326AC)) * scale
            };
            if delta <= threshold {
                platform::write_u32(this + 0x5EC, 1);
                crate::game::layouts::DActor::at(this as usize).set_facing(crate::game::layouts::DActor::at(this as usize).facing() ^ 1);
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed().x());
                crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(-crate::game::layouts::DBaseActor::at(this as usize).speed_target().x());
            }
        }
    }

    // 0x80B1E178: cooldown, then the wall snap.
    if (platform::read_u32(this + 0x60C) as i32) > 0 {
        platform::write_u32(this + 0x60C, platform::read_u32(this + 0x60C) - 1);
    } else {
        let wall = read_f32(this + 0x61C);
        let span = (crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x() - wall) * (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - wall);
        if span <= read_f32(crate::platform::rel(W130_DAT_80B32558)) {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(wall);
            w130_state_call(this, crate::platform::rel(W130_TOKEN_80B792F8));
        }
    }
}

/// Two-state `+0x360` machine with a `+0x10C` speed ramp.
///
/// # Original
/// - Ghidra: `FUN_80b1e540` at `0x80B1E540` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1e540_FUN_80b1e540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x360` is the state word, `+0x10C` the ramp,
///   `+0x614/+0x618` the two speed factors, `+0x500` a `u16` countdown,
///   `+0x694` the state controller and `+0x544`/`+0x5C0` two render holders.
///
/// # Side effects
/// Refreshes both holders, and in state 1 ramps the speed toward `8.0`, runs
/// the base update and leaves the state once the elapsed time reaches
/// `4.0 + t`; in state 2 it re-enters when the countdown reaches zero.
///
/// # Safety
/// The two holders and the `+0x694` controller must be live.
///
/// # Confidence
/// medium - all arithmetic and tokens are literal; the unit of the
/// `0x800E9020` return is not established.
pub unsafe fn fn_80b1e540(this: usize) {
    w131_vt(this + 0x544, 0x1C);
    w131_vt(this + 0x5C0, 0x14);

    match crate::game::layouts::DActor::at(this as usize).action_state() {
        // 0x80B1E590: state 1 ramps the speed and watches the timer.
        1 => {
            let mut ramp = crate::game::layouts::DBaseActor::at(this as usize).forward_speed() + read_f32(crate::platform::rel(W131_DAT_80B32640));
            crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(ramp);
            if ramp > read_f32(crate::platform::rel(W131_DAT_80B32684)) {
                ramp = read_f32(crate::platform::rel(W131_DAT_80B32684));
                crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(ramp);
            }
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(ramp * read_f32(this + 0x614));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(ramp * read_f32(this + 0x618));

            // observed: no float argument is prepared for this call.
            call1(W131_FN_8006CD40, this as u32);
            call3(W131_FN_8015F4F0, (this + 0x104) as u32, 0, 0x480);

            let elapsed = call1_ret_f32(W131_FN_800E9020, (this + 0x668) as u32);
            let target = read_f32(crate::platform::rel(W131_DAT_80B32690)) + elapsed;
            if call1_ret_f32(crate::platform::rel(W131_FN_80B1D680), this as u32) >= target {
                call1(crate::platform::rel(W131_FN_80B1DA40), this as u32);
                w131_vt1(this + 0x694, 0x18, W131_TOKEN_80371B88);
                crate::game::layouts::DEn::at(this as usize).set_timer_0(120);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
        // 0x80B1E658: state 2 waits for its countdown.
        2 => {
            if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
                w131_vt1(this + 0x694, 0x18, W131_TOKEN_80371B48);
                w130_state_call(this, crate::platform::rel(W131_TOKEN_80B79378));
            }
        }
        _ => {}
    }
}


// --- The `wanwan` chain actor (`0x80B1F970..0x80B1FF30`). ---

/// Disposal callback of the `wanwan` actor (first copy).
///
/// The shape is the module-wide pair: a non-null state object is cleared
/// through `0x8015F800`, and a positive `mode` additionally runs
/// `0x802B9280`. The 11-slot record list at `0x80B68E94` and the class
/// descriptor page at `0x80B6BC58` do not name this copy, so no table is
/// claimed.
///
/// # Original
/// - Ghidra: `FUN_80b1f970` at `0x80B1F970` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1f970_FUN_80b1f970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be `0`.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, both calls and the returned value are literal.
pub unsafe fn fn_80b1f970(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(W96_FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(W96_FN_802B9280, state as u32);
        }
    }
    state
}

/// Disposal callback of the `wanwan` actor (second copy).
///
/// Byte-identical to [`fn_80b1f970`], including the returned `state`.
///
/// # Original
/// - Ghidra: `FUN_80b1f9d0` at `0x80B1F9D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1f9d0_FUN_80b1f9d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be `0`.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the same four-instruction shape as [`fn_80b1f970`].
pub unsafe fn fn_80b1f9d0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(W96_FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(W96_FN_802B9280, state as u32);
        }
    }
    state
}

/// Constant producer: returns the fixed data pointer `0x80357BF4`.
///
/// # Original
/// - Ghidra: `FUN_80b1fa30` at `0x80B1FA30` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fa30_FUN_80b1fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b1fa30() -> u32 {
    0x8035_7BF4
}

/// Constant producer: returns the fixed data pointer `0x80358104`.
///
/// # Original
/// - Ghidra: `FUN_80b1fa40` at `0x80B1FA40` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fa40_FUN_80b1fa40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358104`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80b1fa40() -> u32 {
    0x8035_8104
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready", and returns the parent of the first ready child.
///
/// The export unrolls five checks and then recurses on the next link; that is
/// the compiler's form of the loop below.
///
/// # Original
/// - Ghidra: `FUN_80b1fb30` at `0x80B1FB30` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fb30_FUN_80b1fb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` word links to the next object.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80b1fb30(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this object's name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// The engine stores names as `Class::StateID_<Name>`; comparing the tail after
/// the final colon makes the predicate independent of the class prefix.
///
/// # Original
/// - Ghidra: `FUN_80b1fc10` at `0x80B1FC10` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fc10_FUN_80b1fc10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `name` - candidate name string.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// `name` must be a readable NUL-terminated string and the `+0x20` slot must
/// return one.
///
/// # Confidence
/// high - the two `0x3A` scans, the `+1` and the `== 0` compare are literal.
pub unsafe fn fn_80b1fc10(object: usize, name: usize) -> bool {
    let mut other = name;
    let colon = call2(W96_FN_802E1C40, other as u32, 0x3A) as usize;
    if colon != 0 {
        other = colon + 1;
    }
    let own = invoke_slot(object, 0x20) as usize;
    let own_colon = call2(W96_FN_802E1C40, own as u32, 0x3A) as usize;
    call2(
        W96_FN_802E1AB4,
        (own_colon + 1) as u32,
        other as u32,
    ) == 0
}

/// Second `0x802DCBFC` forwarder, byte-identical to [`fn_80b1a310`].
///
/// # Original
/// - Ghidra: `FUN_80b1fcd0` at `0x80B1FCD0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fcd0_FUN_80b1fcd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the `this`-shaped word; the hidden `r12` is `first + 0x24`.
/// - `second`: the payload word.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - same literal shuffle and same modelled `r12` convention as [`fn_80b1a310`].
pub unsafe fn fn_80b1fcd0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Third `0x802DCBFC` forwarder, byte-identical to [`fn_80b1a310`].
///
/// # Original
/// - Ghidra: `FUN_80b1fd00` at `0x80B1FD00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1fd00_FUN_80b1fd00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the `this`-shaped word; the hidden `r12` is `first + 0x24`.
/// - `second`: the payload word.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - same literal shuffle and same modelled `r12` convention as [`fn_80b1a310`].
pub unsafe fn fn_80b1fd00(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Releases an object of the `0x528` family; the two-call variant.
///
/// # Original
/// - Ghidra: `FUN_80b1c970` at `0x80B1C970` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c970_FUN_80b1c970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: object; may be null.
/// - `mode`: positive values run the release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` with the receiver still in `r3` when `mode` is positive.
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// medium - the export prints `0x802B9280()` without arguments; the receiver is
/// inferred from the calling convention.
pub unsafe fn fn_80b1c970(state: usize, mode: i32) -> usize {
    if state != 0 && mode > 0 {
        // observed: the export shows a bare `func_0x802b9280()`; `r3` still
        // holds `state` at that point.
        call1(EN66_FN_802B9280, state as u32);
    }
    state
}

/// Second copy of [`fn_80b1c970`].
///
/// # Original
/// - Ghidra: `FUN_80b1c9b0` at `0x80B1C9B0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c9b0_FUN_80b1c9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: object; may be null.
/// - `mode`: positive values run the release call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Identical to [`fn_80b1c970`].
///
/// # Safety
/// `state` must be null or a live object.
///
/// # Confidence
/// medium - identical instruction sequence, same inferred receiver.
pub unsafe fn fn_80b1c9b0(state: usize, mode: i32) -> usize {
    if state != 0 && mode > 0 {
        call1(EN66_FN_802B9280, state as u32);
    }
    state
}

/// Destructor of the `0x528` family: releases the `+0x18` sub-object, then the
/// whole allocation when `flags` is positive.
///
/// # Original
/// - Ghidra: `FUN_80b1c9f0` at `0x80B1C9F0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1c9f0_FUN_80b1c9f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to tear down; may be null.
/// - `flags`: positive values release the memory.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed `+0x18` member.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn fn_80b1c9f0(this: usize, flags: i32) -> usize {
    if this != 0 {
        // observed: the export tests `this + 0x18`, which is never null.
        if this + 0x18 != 0 {
            call2(EN66_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if flags > 0 {
            call1(EN66_FN_802B9280, this as u32);
        }
    }
    this
}

/// Second copy of [`fn_80b1c9f0`].
///
/// # Original
/// - Ghidra: `FUN_80b1ca50` at `0x80B1CA50` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1ca50_FUN_80b1ca50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to tear down; may be null.
/// - `flags`: positive values release the memory.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Identical to [`fn_80b1c9f0`].
///
/// # Safety
/// `this` must be null or a live object with a constructed `+0x18` member.
///
/// # Confidence
/// high - the instruction sequence matches the sibling exactly.
pub unsafe fn fn_80b1ca50(this: usize, flags: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            call2(EN66_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if flags > 0 {
            call1(EN66_FN_802B9280, this as u32);
        }
    }
    this
}

/// Binds the `g3d/wanwan.brres` head model and both animation holders.
///
/// # Original
/// - Ghidra: `FUN_80b1cc50` at `0x80B1CC50` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1cc50_FUN_80b1cc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x524` is the model block, `+0x540` the model
///   holder, `+0x544` the animation object, `+0x584`/`+0x5C0` the two clip
///   holders.
///
/// # Side effects
/// Fills all five holders, stores the model handle at `+0x540` and the second
/// clip word at `+0x5BC`, then commits the animation through vtable `+0x18`.
///
/// # Safety
/// `actor` must be freshly allocated and not yet bound.
///
/// # Confidence
/// medium - the loader path and the node name are literal; the stack windows
/// the two binders receive overlap in the export, so only their first word is
/// modelled.
pub unsafe fn fn_80b1cc50(actor: usize) {
    call5(
        EN113_FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN113_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        EN113_FN_800DF180,
        platform::read_u32(EN113_DAT_8042A038) + 4,
        crate::platform::rel(EN113_STR_WANWAN) as u32,
        crate::platform::rel(EN113_PATH_WANWAN) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    let node = call2(EN113_FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(EN113_STR_WANWAN) as u32);
    let mut node_pair = crate::platform::GuestLocal::new( [node; 2]);
    call6(
        EN113_FN_80169D90,
        (actor + 0x544) as u32,
        node_pair.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(EN113_FN_80064BD0, (actor + 0x544) as u32);

    let clip = call2(EN113_FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(EN113_CLIP_DEFAULT) as u32);
    let mut first_pair = crate::platform::GuestLocal::new( [node, clip]);
    let mut first_clip = crate::platform::GuestLocal::new( [clip]);
    call5(
        EN113_FN_801650D0,
        (actor + 0x584) as u32,
        first_pair.as_mut_ptr() as u32,
        first_clip.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    let second = call2(EN113_FN_8023A200, (actor + 0x540) as u32, crate::platform::rel(EN113_CLIP_DEFAULT) as u32);
    platform::write_u32(actor + 0x5BC, second);
    let mut second_pair = crate::platform::GuestLocal::new( [node, second]);
    let mut second_clip = crate::platform::GuestLocal::new( [second]);
    call6(
        EN113_FN_80166830,
        (actor + 0x5C0) as u32,
        second_pair.as_mut_ptr() as u32,
        second_clip.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let mut record = crate::platform::GuestLocal::new( [platform::read_u32(actor + 0x5BC)]);
    call5(
        EN113_FN_80166BD0,
        (actor + 0x5C0) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        0,
        0,
    );
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x544) as u32,
        (actor + 0x5C0) as u32,
    );
    call1(EN113_FN_800690E0, (actor + 0x524) as u32);
}

/// Territory step: updates the two ground distances, then retires the actor
/// when none of its state names match.
///
/// # Original
/// - Ghidra: `FUN_80b1cda0` at `0x80B1CDA0` (368 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1cda0_FUN_80b1cda0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x394` and `+0x694` are state-name owners,
///   `+0x640`/`+0x644` its home position.
///
/// # Returns
/// `1`, the export's unconditional success value.
///
/// # Side effects
/// Writes `+0x164`/`+0x168`, may call [`fn_80b1d290`] and may retire the actor
/// through `0x80064F50`.
///
/// # Safety
/// `actor` must be alive for the whole walk.
///
/// # Confidence
/// medium - the calls and the two name tests are literal; the meaning of the
/// `+0x390` gate and of the three names is not identified.
pub unsafe fn fn_80b1cda0(actor: usize) -> u32 {
    let owner = platform::read_u32(actor + 0x394) as usize;
    call1(platform::read_u32(owner + 0x10) as usize, (actor + 0x394) as u32);

    let owner = platform::read_u32(actor + 0x394) as usize;
    let holder = call1(platform::read_u32(owner + 0x28) as usize, (actor + 0x394) as u32) as usize;
    let same = call2(
        platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
        holder as u32,
        EN113_DESC_80358004 as u32,
    );
    if same == 0 {
        platform::in_frame(crate::platform::rel(0x80B1_D290u32), || fn_80b1d290(actor));
    }

    platform::write_f32(
        actor + 0x168,
        read_f32(actor + 0x644) - read_f32(actor + 0xB0),
    );
    platform::write_f32(
        actor + 0x164,
        read_f32(actor + 0x640) - read_f32(actor + 0xAC),
    );

    if platform::read_u8(actor + 0x390) != 0 {
        let owner = platform::read_u32(actor + 0x694) as usize;
        let holder =
            call1(platform::read_u32(owner + 0x28) as usize, (actor + 0x694) as u32) as usize;
        let same = call2(
            platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
            holder as u32,
            EN113_DESC_80371C48 as u32,
        );
        if same != 0 {
            call2(EN113_FN_80064F50, actor as u32, 0);
            return 1;
        }
    }

    let owner = platform::read_u32(actor + 0x394) as usize;
    let holder = call1(platform::read_u32(owner + 0x28) as usize, (actor + 0x394) as u32) as usize;
    let first = call2(
        platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
        holder as u32,
        crate::platform::rel(EN113_NAME_80B793B8) as u32,
    );
    if first == 0 {
        let owner = platform::read_u32(actor + 0x394) as usize;
        let holder =
            call1(platform::read_u32(owner + 0x28) as usize, (actor + 0x394) as u32) as usize;
        let second = call2(
            platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
            holder as u32,
            crate::platform::rel(EN113_NAME_80B79434) as u32,
        );
        if second == 0 {
            return 1;
        }
    }

    call2(EN113_FN_80064F50, actor as u32, 0);
    1
}

/// Resets the `+0x668` timer and releases the animation when the actor is not
/// in its disposed mode.
///
/// # Original
/// - Ghidra: `FUN_80b1cfb0` at `0x80B1CFB0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1cfb0_FUN_80b1cfb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x36C` is a mode byte, `+0x544` the animation
///   object.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x800E8C50(actor + 0x668)` and, outside mode `2`, the animation's
/// vtable `+0x14` release.
///
/// # Safety
/// `actor + 0x668` and `+0x544` must be constructed.
///
/// # Confidence
/// high - the mode test and both calls are literal; the mode value is unknown.
pub unsafe fn fn_80b1cfb0(actor: usize) -> u32 {
    platform::in_frame(0x800E_8C50u32, || crate::engine::dsys::fn_800e8c50((actor + 0x668) as usize));
    if platform::read_u8(actor + 0x36C) != 2 {
        let vtable = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + 0x544) as u32,
        );
    }
    1
}

/// Rebuilds the `+0x7C` matrix and writes the offset position back to `+0x628`.
///
/// # Original
/// - Ghidra: `FUN_80b1d210` at `0x80B1D210` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d210_FUN_80b1d210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x640` is the source translation.
///
/// # Side effects
/// Reads the `+0x544` matrix, offsets it along X and stores the three words at
/// `+0x628`.
///
/// # Safety
/// `+0x544` must be a live animation holder.
///
/// # Confidence
/// medium - the three calls and the vector are literal; the stack object is an
/// engine matrix whose layout is not visible here.
pub unsafe fn fn_80b1d210(actor: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call1(EN113_FN_80168400, (actor + 0x544) as u32);
    call3(
        EN113_FN_80168180,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        EN113_FN_8016F130,
        matrix.as_mut_ptr() as u32,
        (actor + 0x640) as u32,
    );

    let mut offset = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(EN113_DAT_80B32654)),
        platform::read_u32(crate::platform::rel(EN113_DAT_80B32558)),
        platform::read_u32(crate::platform::rel(EN113_DAT_80B32558)),
    ]);
    call3(
        EN113_FN_801C1160,
        matrix.as_mut_ptr() as u32,
        offset.as_mut_ptr() as u32,
        (actor + 0x628) as u32,
    );
}

/// Clears the `+0x5EC` latch once the ground step reports a landing.
///
/// # Original
/// - Ghidra: `FUN_80b1d290` at `0x80B1D290` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d290_FUN_80b1d290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x5EC` is the latch.
///
/// # Side effects
/// Writes `+0x5EC` to zero when [`fn_80b1d2e0`] succeeds.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export prints the callee without arguments; its body reads the
/// actor in `r3`, so the receiver is passed explicitly.
pub unsafe fn fn_80b1d290(actor: usize) {
    if platform::read_u32(actor + 0x5EC) != 0 && platform::in_frame(crate::platform::rel(0x80B1_D2E0u32), || fn_80b1d2e0(actor)) {
        platform::write_u32(actor + 0x5EC, 0);
    }
}

/// Ground-bound angle step: advances the horizontal offset and the facing
/// angle until the angle reaches its per-side target.
///
/// # Original
/// - Ghidra: `FUN_80b1d2e0` at `0x80B1D2E0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d2e0_FUN_80b1d2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0xB4` is the horizontal offset, `+0x102` the
///   facing angle, `+0x348` the side byte.
///
/// # Returns
/// `true` once the target angle has been reached.
///
/// # Side effects
/// Writes `+0xB4` and `+0x102`, and on arrival restores `+0xB4` from `+0x654`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the two `0x802DE514` calls are angle conversions; their exact
/// normalisation is inside the callee.
pub unsafe fn fn_80b1d2e0(actor: usize) -> bool {
    let side = platform::read_u8(actor + 0x348) as usize;
    let height = read_f32(actor + 0xB4) + read_f32(crate::platform::rel(EN113_DAT_80B32658));
    let angle = (platform::read_u16(actor + 0x102) as i16)
        .wrapping_add(platform::read_u16(crate::platform::rel(EN113_DAT_80B32580) + side * 2) as i16);
    platform::write_u16(actor + 0x102, angle as u16);
    platform::write_f32(actor + 0xB4, height);

    let current = call1(EN113_FN_802DE514, angle as i32 as u32) as u16 as i16;
    let target = call1(
        EN113_FN_802DE514,
        platform::read_u16(crate::platform::rel(EN113_DAT_80B32584) + side * 2) as i16 as i32 as u32,
    ) as u16 as i16;
    if target <= current {
        platform::write_u32(actor + 0xB4, platform::read_u32(actor + 0x654));
        platform::write_u16(
            actor + 0x102,
            platform::read_u16(crate::platform::rel(EN113_DAT_80B32584) + side * 2),
        );
    }
    target <= current
}

/// Ground snap: puts the actor on the target height and emits the landing
/// smoke and sound when the target is reachable.
///
/// # Original
/// - Ghidra: `FUN_80b1d440` at `0x80B1D440` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d440_FUN_80b1d440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x620` is the target height, `+0x644` the current
///   ground height.
///
/// # Returns
/// `true` when the actor landed on this frame.
///
/// # Side effects
/// Writes `+0xB0`, spawns `Wm_en_landsmoke_s` and plays sound event `0x1C7`.
///
/// # Safety
/// The effect spawner requires a live stage manager.
///
/// # Confidence
/// high - the guard, the two spawns and the returned flag are literal.
pub unsafe fn fn_80b1d440(actor: usize) -> bool {
    let offset = read_f32(crate::platform::rel(EN113_DAT_80B32650));
    let target = read_f32(actor + 0x620);
    let landed = read_f32(actor + 0x644) - offset <= target;
    if landed {
        platform::write_f32(actor + 0xB0, target + offset);

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        position[0] = platform::read_u32(actor + 0xAC);
        position[1] = ((target + offset) - offset).to_bits();
        position[2] = platform::read_u32(crate::platform::rel(EN113_DAT_80B3265C));
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(EN113_DAT_80B32660)); 3]);
        call5(
            EN113_FN_8016C890,
            crate::platform::rel(EN113_STR_LANDSMOKE) as u32,
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_mut_ptr() as u32,
        );

        let mut sound = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            EN113_FN_8006A4B0,
            sound.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call4(
            EN113_FN_80197F00,
            platform::read_u32(EN113_SOUND_MANAGER),
            0x1C7,
            sound.as_mut_ptr() as u32,
            0,
        );
    }
    landed
}

/// Chase distance between the actor and its `+0x628` target, in the XZ plane.
///
/// # Original
/// - Ghidra: `FUN_80b1d680` at `0x80B1D680` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d680_FUN_80b1d680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x61C`/`+0x620` are the origin, `+0x628`/`+0x62C`
///   the target.
///
/// # Returns
/// The square root of the squared distance. The export declares the function
/// `void`, but both call sites read the result in `f1`.
///
/// # Side effects
/// None beyond the square-root call.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the arithmetic is literal; the return value is recovered from the
/// two callers, since Ghidra typed the function `void`.
pub unsafe fn fn_80b1d680(actor: usize) -> f32 {
    let dy = read_f32(actor + 0x62C) - read_f32(actor + 0x620);
    let dx = read_f32(actor + 0x628) - read_f32(actor + 0x61C);
    call1_f64_ret_f32(EN113_FN_802BE470, (dx * dx + dy * dy) as f64)
}

/// Spawn gate: arms `+0x5F0` when the actor still owns its territory, and
/// otherwise enters the far state.
///
/// # Original
/// - Ghidra: `FUN_80b1d9b0` at `0x80B1D9B0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d9b0_FUN_80b1d9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x394` is the state-name owner.
///
/// # Side effects
/// Writes `+0x5F0` or calls vtable `+0xD4` with `0x80B793B8`.
///
/// # Safety
/// `actor` must be live and its `+0x394` owner constructed.
///
/// # Confidence
/// medium - the name test is literal; the two branches' roles are inferred
/// from the spawn helper at `0x80B1D9B0` used by wave 79.
pub unsafe fn fn_80b1d9b0(actor: usize) {
    let owner = platform::read_u32(actor + 0x394) as usize;
    let holder = call1(platform::read_u32(owner + 0x28) as usize, (actor + 0x394) as u32) as usize;
    let same = call2(
        platform::read_u32(platform::read_u32(holder) as usize + 0x14) as usize,
        holder as u32,
        EN113_DESC_80358004 as u32,
    );
    if same != 0 {
        platform::write_u32(actor + 0x5F0, 1);
    } else {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(EN113_NAME_80B793B8) as u32,
        );
    }
}

/// Blends a clip into the `+0x584` holder at a fixed rate.
///
/// # Original
/// - Ghidra: `FUN_80b1dc00` at `0x80B1DC00` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1dc00_FUN_80b1dc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rate` - blend rate (`f1` in the export).
/// - `actor` - head actor; `+0x540` the model, `+0x544`/`+0x584` the holders.
/// - `clip` - clip name the model lookup receives.
/// - `param_4` - fourth word forwarded to the binder.
///
/// # Side effects
/// Binds the clip and advances the blend on the `+0x544`/`+0x584` pair.
///
/// # Safety
/// `actor` must be fully bound; `clip` must name a clip in the model.
///
/// # Confidence
/// medium - the export drops the name argument of `0x8023A0B0`; it is passed
/// explicitly here because `r4` still holds `clip` at that point.
pub unsafe fn fn_80b1dc00(rate: f64, actor: usize, clip: usize, param_4: u32) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
    record[0] = call2(EN113_FN_8023A0B0, (actor + 0x540) as u32, clip as u32);
    call4(
        EN113_FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        param_4,
    );
    call3_f64(
        EN113_FN_80169F80,
        rate,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
}

/// Rebinds the `+0x5C0` animation to a clip and commits it.
///
/// # Original
/// - Ghidra: `FUN_80b1dc70` at `0x80B1DC70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1dc70_FUN_80b1dc70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x540` the model, `+0x544`/`+0x5C0` the holders.
/// - `clip` - clip name for the model lookup.
/// - `param_3` - fifth word forwarded to the binder.
///
/// # Side effects
/// Writes `+0x5BC`, binds the word into `+0x5C0` and calls vtable `+0x18`.
///
/// # Safety
/// `actor` must be fully bound.
///
/// # Confidence
/// medium - same dropped-name recovery as [`fn_80b1dc00`].
pub unsafe fn fn_80b1dc70(actor: usize, clip: usize, param_3: u32) {
    let mut word = crate::platform::GuestLocal::new( [0u32; 1]);
    word[0] = call2(EN113_FN_8023A200, (actor + 0x540) as u32, clip as u32);
    platform::write_u32(actor + 0x5BC, word[0]);
    call5(
        EN113_FN_80166BD0,
        (actor + 0x5C0) as u32,
        (actor + 0x544) as u32,
        word.as_mut_ptr() as u32,
        0,
        param_3,
    );
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        (actor + 0x544) as u32,
        (actor + 0x5C0) as u32,
    );
}

/// Approach chooser: maps the target's relative height to a mode index
/// `0..5`.
///
/// # Original
/// - Ghidra: `FUN_80b1dcf0` at `0x80B1DCF0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1dcf0_FUN_80b1dcf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - head actor; `+0x61C`/`+0x620` its origin, `+0x660` the approach
///   counter.
///
/// # Returns
/// A mode index in `0..5`, mirrored by `5 - index` when the target is behind
/// the actor.
///
/// # Side effects
/// Increments `+0x660` when the target is above the upper threshold.
///
/// # Safety
/// The 20-byte probe buffer belongs to `0x80064740`; `actor` must be live.
///
/// # Confidence
/// medium - the arithmetic is literal; the probe's output object is used only
/// through its `+0xAC`/`+0xB0` position.
pub unsafe fn fn_80b1dcf0(actor: usize) -> i32 {
    let mut probe = crate::platform::GuestLocal::new( [0u32; 5]);
    let other = call2(EN113_FN_80064740, actor as u32, probe.as_mut_ptr() as u32) as usize;
    if other == 0 {
        return 0;
    }

    let mut mode = 0i32;
    let dy = read_f32(other + 0xB0) - read_f32(actor + 0x620);
    if dy > read_f32(crate::platform::rel(EN113_DAT_80B32698)) || dy <= read_f32(crate::platform::rel(EN113_DAT_80B3269C)) {
        if dy <= read_f32(crate::platform::rel(EN113_DAT_80B3269C)) {
            mode = 2;
            let count = platform::read_i32(actor + 0x660) + 1;
            platform::write_i32(actor + 0x660, count);
            if count <= 0 {
                mode = 1;
            }
        }
    } else {
        mode = 1;
    }
    if read_f32(other + 0xAC) >= read_f32(actor + 0x61C) {
        mode = 5 - mode;
    }
    mode
}

/// Rebuilds the render matrix with `+12`/`-12` z translates around the Y, X
/// and Z rotations.
///
/// # Original
/// - Ghidra: `FUN_80b1d090` at `0x80B1D090` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d090_FUN_80b1d090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..+0xB4` the position, `+0x100..+0x104` the three
///   `s16` angles, `+0x7C` the scratch matrix, `+0x544` the render holder and
///   `+0xDC` the offset vector.
///
/// # Side effects
/// Applies the first translate, yaw, pitch, the second translate and roll, then
/// copies the matrix into `+0x544` with its offset and clears the holder flag.
///
/// # Safety
/// The actor and its render holder must be live.
///
/// # Confidence
/// high - the rotation order, both translates and all twelve calls are literal;
/// the only `psq` pair is the `f31` spill with `qr0`.
pub unsafe fn fn_80b1d090(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(this + 0xAC),
        platform::read_u32(this + 0xB0),
        platform::read_u32(this + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    call3(
        W132_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    let twelve = read_f32(crate::platform::rel(W132_DAT_80B32650));
    let zero = read_f32(crate::platform::rel(W132_DAT_80B32558));

    call4_f64_f64_f64(
        W132_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + 0x7C) as u32,
    );

    let mut forward = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W132_FN_801C0BD0,
        zero as f64,
        zero as f64,
        twelve as f64,
        forward.as_mut_ptr() as u32,
    );
    call3(
        W132_FN_801C0540,
        (this + 0x7C) as u32,
        forward.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W132_FN_8016EDD0, angles[1]);
    w130_rotate(this + 0x7C, W132_FN_8016ECB0, angles[0]);

    let mut backward = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W132_FN_801C0BD0,
        zero as f64,
        zero as f64,
        -twelve as f64,
        backward.as_mut_ptr() as u32,
    );
    call3(
        W132_FN_801C0540,
        (this + 0x7C) as u32,
        backward.as_ptr() as u32,
        (this + 0x7C) as u32,
    );

    w130_rotate(this + 0x7C, W132_FN_8016EEF0, angles[2]);

    call2(W132_FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(W132_FN_8016A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(W132_FN_8016A1A0, (this + 0x544) as u32, 0);
}

/// Builds the horizontal trail normal from the six-entry angle table.
///
/// `+0x658` indexes `0x80B32670`; the negated table angle is written to
/// `+0x608` and also drives the `sin`/`cos` pair. The normal is
/// `(anchor + len*(cos*sign), anchor + len*sin)` minus the current position,
/// normalised into `+0x614`/`+0x618`.
///
/// # Original
/// - Ghidra: `FUN_80b1d520` at `0x80B1D520` (352 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1d520_FUN_80b1d520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x658` is the table index (`0..5`), `+0x668` the
///   length source, `+0x61C`/`+0x620` the y/x anchors and `+0xAC`/`+0xB0` the
///   position.
///
/// # Side effects
/// Writes `+0x608`, `+0x614` and `+0x618`; calls `0x800E9020`.
///
/// # Safety
/// The actor must be live and `+0x658` must index a valid table entry.
///
/// # Confidence
/// medium - the table values, the `1/256` scale, the `14.0` length base and the
/// `(i > 2)` row selector are literal; `0x800E9020` has no export, so only its
/// `r3 = this + 0x668` argument and its `f1` result are established.
pub unsafe fn fn_80b1d520(this: usize) {
    let index = platform::read_u32(this + 0x658);
    let angle = read_i16(crate::platform::rel(W141_TABLE_80B32670) + index as usize * 2);
    platform::write_u16(this + 0x608, (-(angle as i32)) as i16 as u16);

    // observed: `0x80B3267C` = 14.0 added to the `f1` result.
    let len = 14.0 + call1_ret_f32(W141_FN_800E9020, (this + 0x668) as u32);
    let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));
    let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));

    // observed: `(i >> 31) + (i > 2)` selects the `{1.0, -1.0}` x sign.
    let row = ((index as i32) >> 31) + if index > 2 { 1 } else { 0 };
    let sign = read_f32(crate::platform::rel(W141_TABLE_80B32668) + row as usize * 4);

    let dz = (read_f32(this + 0x620) + len * sin) - read_f32(this + 0xB0);
    let dx = (read_f32(this + 0x61C) + len * (cos * sign)) - read_f32(this + 0xAC);
    let d = w141_sqrtf(dx * dx + dz * dz);
    write_f32(this + 0x614, dx / d);
    write_f32(this + 0x618, dz / d);
}

// --- 125o. `0x80B1DA40` lerp toward a cached point ----------------------------

/// Places the actor on the line from `+0x61C/+0x620` toward `+0x628/+0x62C`.
///
/// The scale is `(4.0 + 14.0 + contact_query(+0x668)) / length`, where the
/// length is the distance between the two cached points; x and y are the base
/// point plus the scaled delta. No z is written.
///
/// # Original
/// - Ghidra: `FUN_80b1da40` at `0x80B1DA40` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1da40_FUN_80b1da40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x61C/+0x620` the base point, `+0x628/+0x62C` the
///   target point and `+0x668` the sub-object read by `0x800E9020`.
///
/// # Side effects
/// Writes `+0x0AC` and `+0x0B0`; calls `0x800E9020` and `0x802BE470`.
///
/// # Safety
/// The `+0x668` sub-object must be readable; the two points must not coincide
/// (the raw `fdivs` has no zero test).
///
/// # Confidence
/// high - the two radii, the four field reads and the sqrt call are literal.
pub unsafe fn fn_80b1da40(this: usize) {
    let lift = call1_ret_f32(W141_FN_800E9020, (this + 0x668) as u32);
    let dx = read_f32(this + 0x628) - read_f32(this + 0x61C);
    let dy = read_f32(this + 0x62C) - read_f32(this + 0x620);
    let radius = read_f32(crate::platform::rel(W143_F32_80B32690)) + (read_f32(crate::platform::rel(W143_F32_80B3267C)) + lift);
    let scale = radius / w141_sqrtf(dx * dx + dy * dy);

    write_f32(this + 0xAC, read_f32(this + 0x61C) + scale * dx);
    write_f32(this + 0xB0, read_f32(this + 0x620) + scale * dy);
}
