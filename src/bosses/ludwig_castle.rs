//! `daEnBossCastleLudwig_c`: 8 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Phase handler at 0x80C0CF60
// ---------------------------------------------------------------------------

/// One-frame phase handler with a three-object vertical rig.
///
/// `// inferred:` the address falls in the Castle Morton code range, between
/// the Iggy registrar `0x80C03880` and the Castle Morton registrar
/// `0x80C10BD0`; the export itself has no boss-name string for this function.
///
/// Every frame the model is updated, the actor's physics helpers run, and the
/// bytes at `+0x580` of the three objects at `+0x1140/+0x1144/+0x1148` are
/// scaled by `0x80C574E0` (each starts as an unsigned byte, converted through
/// the `0x43300000` idiom). The class slot `+0x4C4` supplies a 16-bit selector
/// for `0x800AA620`, and `0x800B30E0` supplies the value stored at `+0x113C`.
///
/// In state 1 the function advances a hand-integrated timer: `+0x112C` grows
/// toward `0x80C574A4`, `+0x1128` accumulates it up to `+0x1124`, and on
/// completion the rig objects are copied, unlinked, and the state advances.
/// The three rig objects then receive `+0x1128 + 0x80C5B870` as their height.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0cf60`, address `0x80C0CF60`, size 636 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0cf60_FUN_80c0cf60.c`.
///
/// # Arguments
/// * `actor` - actor with the rig objects at `+0x1140..+0x1148`.
///
/// # Side effects
/// Per-frame model/physics updates, three byte scales, a list unlink at
/// `+0x119C/+0x11A0`, and height writes on the rig objects.
///
/// # Safety
/// All three rig pointers and the list links must be valid or null.
///
/// # Confidence
/// medium - every read, store and branch is exact; the rig and list roles are
/// inferred from the shapes, and the export prints one store as
/// `x - (fVar1 - fVar1)`, which is preserved.
pub unsafe fn fn_80c0cf60(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    if platform::call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    }

    let rate = platform::read_f32(crate::platform::rel(0x80C5_74E0));
    for offset in [0x1140usize, 0x1144, 0x1148] {
        let object = platform::read_u32(actor + offset) as usize;
        let current = platform::read_u8(object + 0x580);
        let converted = u32_to_f64(current as u32, crate::platform::rel(0x80C5_74E8));
        platform::write_u8(object + 0x580, (rate * (converted as f32)) as i32 as u8);
    }

    let selector = vcall1(actor + 0x60, 0x4C4, actor as u32) as u16 as i16;
    platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);

    let elapsed = f32::from_bits(call0_ret(0x800B_30E0));
    platform::write_f32(actor + 0x113C, elapsed);

    if (crate::game::layouts::DActor::at(actor as usize).action_state() as i32) == 1 {
        fn_80c0ab10(actor);

        let mut limit = platform::read_f32(actor + 0x112C) + platform::read_f32(actor + 0x1130);
        let ceiling = platform::read_f32(crate::platform::rel(0x80C5_74A4));
        if ceiling < limit {
            limit = ceiling;
        }

        let threshold = platform::read_f32(actor + 0x1124);
        platform::write_f32(actor + 0x112C, limit);
        let next = platform::read_f32(actor + 0x1128) + limit;
        platform::write_f32(actor + 0x1128, next);

        if threshold <= next {
            platform::write_f32(actor + 0x1128, threshold);
            platform::write_f32(actor + 0x11B4, limit);
            // observed: the export subtracts (threshold - threshold), i.e. zero;
            // the store is kept because it is an observable write.
            platform::write_f32(
                actor + 0x11AC,
                platform::read_f32(actor + 0x11AC) - (threshold - threshold),
            );

            platform::call2(crate::platform::rel(0x806F_53E0), platform::read_u32(actor + 0x11A4), 0);
            platform::call2(crate::platform::rel(0x806F_53E0), platform::read_u32(actor + 0x1158), 1);

            let source = platform::read_u32(actor + 0x11A4) as usize;
            let dest = platform::read_u32(actor + 0x1158) as usize;
            platform::write_u32(dest + 0xAC, platform::read_u32(source + 0xAC));
            platform::write_u32(dest + 0xB0, platform::read_u32(source + 0xB0));
            platform::write_u32(dest + 0xB4, platform::read_u32(source + 0xB4));

            let previous = platform::read_u32(actor + 0x119C) as usize;
            let following = platform::read_u32(actor + 0x11A0) as usize;
            if previous != 0 {
                platform::write_u32(previous + 8, following as u32);
            }
            if following != 0 {
                platform::write_u32(following + 4, previous as u32);
            }
            platform::write_u32(actor + 0x119C, 0);
            platform::write_u32(actor + 0x11A0, 0);

            platform::write_u32(actor + 0x1194, platform::read_u32(actor + 0x1194) - 1);
            platform::call2(
                0x802B_E800,
                platform::read_u32(actor + 0x1184),
                (actor + 0x114C) as u32,
            );
            platform::write_u32(actor + 0x1194, platform::read_u32(actor + 0x1194) + 1);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }

        let height = platform::read_f32(actor + 0x1128) + platform::read_f32(crate::platform::rel(0x80C5_B870));
        for offset in [0x1140usize, 0x1144, 0x1148] {
            let object = platform::read_u32(actor + offset) as usize;
            platform::write_f32(object + 0x758, height);
        }
    }
}

/// Cancels the three effect objects stored at `+0x1140..+0x1148` and switches
/// to state 1.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0c650`, address `0x80C0C650`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c650_FUN_80c0c650.c`.
///
/// # Arguments
/// * `actor` - owner of the three effect handles.
///
/// # Side effects
/// Writes `0x80C57474` to `+0x112C`; for each of the three handles it calls
/// the object's `+0xD4` class slot with the action address `0x8082FAA0`;
/// then writes state 1.
///
/// # Safety
/// The three handle slots must contain valid effect objects with a class
/// vtable at `+0x60`.
///
/// # Confidence
/// high - the loop bounds, offsets and action address are exact.
pub unsafe fn fn_80c0c650(actor: usize) {
    platform::write_u32(actor + 0x112C, platform::read_u32(crate::platform::rel(0x80C5_7474)));
    let mut index = 0usize;
    while index < 3 {
        let effect = platform::read_u32(actor + 0x1140 + index * 4) as usize;
        vcall2(effect + 0x60, 0xD4, effect as u32, crate::platform::rel(0x8082_FAA0));
        index += 1;
    }
    platform::write_u32(actor + 0x360, 1);
}

/// Plays `jump_HB2` and launches the actor from a randomly chosen rig.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b810`, address `0x80C0B810`, size 220 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b810_FUN_80c0b810.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, animation `+0x644` and rigs
///   `+0x1140..+0x1148`.
///
/// # Side effects
/// Binds the clip, stores the `0x800B2ED0(3)` slot at `+0x1134`, copies the
/// selected rig's x into `+0xAC`, writes the launch height `+0xB0`, zeroes
/// horizontal speed and sets the vertical limit `+0xF8`.
///
/// # Safety
/// The rig array and animation must be initialized.
///
/// # Confidence
/// high - offsets, constants and store order are exact.
pub unsafe fn fn_80c0b810(actor: usize) {
    let clip = platform::call2(0x8023_A0B0, (actor + 0x600) as u32, crate::platform::rel(0x80C5_B964));
    let mut args = crate::platform::GuestLocal::new( [clip]);
    platform::call4(
        0x8016_51F0,
        (actor + 0x644) as u32,
        (actor + 0x604) as u32,
        args.as_mut_ptr() as u32,
        0,
    );
    call_f64_2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x80C5_74A4)) as f64,
        (actor + 0x604) as u32,
        (actor + 0x644) as u32,
    );
    call_f64_1(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x80C5_74B0)) as f64,
        (actor + 0x644) as u32,
    );

    let slot = platform::call1(0x800B_2ED0, 3) as u8;
    platform::write_u8(actor + 0x1134, slot);
    let rig = platform::read_u32(actor + (slot as i8 as usize) * 4 + 0x1140) as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(rig + 0xAC)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(platform::read_f32(actor + 0x113C) + platform::read_f32(crate::platform::rel(0x80C5_B860)));

    let zero = platform::read_u32(crate::platform::rel(0x80C5_7474));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(-platform::read_f32(crate::platform::rel(0x80C5_B854)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_74C0))));
}

/// Per-frame descent handler; leaves when the actor reaches the floor line.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b900`, address `0x80C0B900`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b900_FUN_80c0b900.c`.
///
/// # Arguments
/// * `actor` - actor with model `+0x604`, class `+0x60` and controller
///   `+0x544`.
///
/// # Side effects
/// Updates model/physics, calls `0x800AA620` with class slot `+0x4C4`, plays
/// clip `0x581` through controller slot `+0x28`, and calls class slot `+0xD4`
/// when `+0xB0 <= +0x113C + 0x80C5B858`.
///
/// # Safety
/// Model, class and controller objects must be initialized.
///
/// # Confidence
/// high - the call sequence and comparison are literal.
pub unsafe fn fn_80c0b900(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    let selector = vcall1(actor + 0x60, 0x4C4, actor as u32) as u16 as i16;
    platform::call2(0x800A_A620, actor as u32, selector as i32 as u32);
    vcall1(actor + 0x60, 0x52C, actor as u32);
    vcall3(actor + 0x544, 0x28, (actor + 0x544) as u32, 0x581, 0);
    if platform::read_f32(actor + 0xB0)
        <= platform::read_f32(actor + 0x113C) + platform::read_f32(crate::platform::rel(0x80C5_B858))
    {
        vcall2(actor + 0x60, 0xD4, actor as u32, crate::platform::rel(0x80C6_D2A4));
    }
}

/// Small state entry that plays clip `0x4C8` and starts a fall.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0b9e0`, address `0x80C0B9E0`, size 112 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0b9e0_FUN_80c0b9e0.c`.
///
/// # Arguments
/// * `actor` - actor with animation controller `+0x544`.
///
/// # Side effects
/// Calls the untranslated helper `0x80C3F840`, plays the clip through
/// controller slot `+0x24`, writes `+0x11C`, `+0xEC` and the gravity at
/// `+0x114`.
///
/// # Safety
/// `+0x544` must be a live animation controller.
///
/// # Confidence
/// medium - every store and call is exact; `0x80C3F840` has no separate
/// export and is called through its raw address.
pub unsafe fn fn_80c0b9e0(actor: usize) {
    platform::call1(crate::platform::rel(0x80C3_F840), actor as u32);
    vcall3(actor + 0x544, 0x24, (actor + 0x544) as u32, 0x4C8, 0);
    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(0x80C5_7474)));
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x80C5_B864)));
    platform::write_f32(actor + 0x114, -platform::read_f32(crate::platform::rel(0x80C5_B868)));
}

/// Recomputes the per-frame deceleration from the current horizontal speed.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0bea0`, address `0x80C0BEA0`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0bea0_FUN_80c0bea0.c`.
///
/// # Arguments
/// * `actor` - actor with speed `+0xE8`.
///
/// # Side effects
/// Clears the timer `+0x104`, writes the deceleration word `+0xF4` and stores
/// `|speed| / int_to_double(0x80C5B8A8)` at `+0x11C`.
///
/// # Safety
/// `actor` must be valid; reads only from its live fields.
///
/// # Confidence
/// high - the abs/divide chain is literal, including the `0x43300000` bias
/// read from `0x80C57490`.
pub unsafe fn fn_80c0bea0(actor: usize) {
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_z((0) as i16);
    let divisor = int_to_double(platform::read_u32(crate::platform::rel(0x80C5_B8A8)), read_f64(crate::platform::rel(0x80C5_7490)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7474))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_accel(crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() / divisor as f32);
}

/// Resets the actor's action counter and rebuilds the foot contact.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c0c9f0`, address `0x80C0C9F0`, size 60 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c9f0_FUN_80c0c9f0.c`.
///
/// # Arguments
/// * `actor` - actor with contact block `+0x148`.
///
/// # Side effects
/// Calls `0x800AE420`, `0x8008C380(+0x148)` and writes `+0x360 = 1`.
///
/// # Safety
/// `actor+0x148` must be a live contact object.
///
/// # Confidence
/// high - the three operations are literal.
pub unsafe fn fn_80c0c9f0(actor: usize) {
    platform::call1(0x800A_E420, actor as u32);
    platform::call1(0x8008_C380, (actor + 0x148) as u32);
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Runs the three landing/attack states stored at `+0x360`.
///
/// State 1 descends and accelerates; state 2 hands the remaining height to the
/// target and starts the sound object; state 3 drains the height into the
/// target, fires the impact sound `0x58B` and sends class notification
/// `0x80C6D328`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c0c6f0`, address `0x80C0C6F0`, size 720 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c0c6f0_FUN_80c0c6f0.c`.
///
/// # Arguments
/// * `actor` - actor with the state at `+0x360`, the height pair
///   `+0x11AC/+0x11B4` and the target at `+0x11A8`.
///
/// # Side effects
/// Virtual calls on `+0x1158/+0x1168`, sound and impact calls, and several
/// `f32` writes in the `0x112C..0x11B4` block.
///
/// # Safety
/// The actor and its target/controller fields must be live whenever the
/// corresponding state runs.
///
/// # Confidence
/// medium - all branches, stores and constants are literal; the two vector
/// samples passed to `0x8006A3F0` are reconstructed from their stack slots.
pub unsafe fn fn_80c0c6f0(actor: usize) {
    vcall1(actor + 0x604, 0x1C, (actor + 0x604) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let zero = platform::read_f32(crate::platform::rel(0x80C5_7474)); // 0.0
    let state = crate::game::layouts::DActor::at(actor as usize).action_state() as i32;

    if state == 1 {
        let mut speed = platform::read_f32(actor + 0x11AC)
            - platform::read_f32(actor + 0x11B4);
        platform::write_f32(actor + 0x11AC, speed);

        if speed - platform::read_f32(actor + 0x11B0) < zero {
            let first = platform::read_u32(actor + 0x1158) as usize;
            let second = platform::read_u32(actor + 0x1168) as usize;
            vcall2(first + 0x60, 0x284, first as u32, second as u32);
            // unknown: the export prints no argument for slot `+0x280`; the
            // receiver is the second object by convention.
            vcall1(second + 0x60, 0x280, second as u32);
            speed += platform::read_f32(crate::platform::rel(0x80C5_7478)); // 256.0
            platform::write_f32(actor + 0x11AC, speed);
        }

        let mut fall = platform::read_f32(actor + 0x11B4)
            * platform::read_f32(crate::platform::rel(0x80C5_B8C0)); // 0.98
        platform::write_f32(actor + 0x11B4, fall);
        if fall < platform::read_f32(crate::platform::rel(0x80C5_B8C4)) {
            // 1.5
            platform::write_f32(actor + 0x11B4, platform::read_f32(crate::platform::rel(0x80C5_B8C4)));
            crate::game::layouts::DActor::at(actor as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 2 {
        let mut speed = platform::read_f32(actor + 0x11AC)
            - platform::read_f32(actor + 0x11B4);
        platform::write_f32(actor + 0x11AC, speed);

        if speed - platform::read_f32(actor + 0x11B0) < zero {
            let target = platform::read_u32(actor + 0x11A8) as usize;
            platform::write_f32(
                target + 0xB0,
                platform::read_f32(crate::platform::rel(0x80C5_7478)) + speed, // 256.0
            );
            platform::write_u32(actor + 0x112C, platform::read_u32(actor + 0x11B4));
            platform::call2(crate::platform::rel(0x806F_53E0), platform::read_u32(actor + 0x1178), 0);
            crate::game::layouts::DActor::at(actor as usize).set_action_state((state + 1) as u32);
        }
    } else if state == 3 {
        let drop = (platform::read_f32(actor + 0x11B0)
            - platform::read_f32(crate::platform::rel(0x80C5_74D8))) as f64; // 11.0
        let trigger = ((platform::read_f32(crate::platform::rel(0x80C5_7498)) as f64 + drop) as f32) as f64;
        // 64.0

        let target = platform::read_u32(actor + 0x11A8) as usize;
        let mut rate = (((platform::read_f32(target + 0xB0) as f64) - drop) as f32)
            / platform::read_f32(crate::platform::rel(0x80C5_74DC)); // 1000.0
        let context = platform::read_u32(
            platform::read_u32(0x8042_9D40) as usize + 0x18,
        ) as usize;

        platform::write_f32(actor + 0x1130, rate);
        rate += platform::read_f32(actor + 0x112C);
        if platform::read_f32(actor + 0x11B4) < rate {
            rate = platform::read_f32(actor + 0x11B4);
        }
        platform::write_f32(actor + 0x112C, rate);

        let mut target_y = platform::read_f32(target + 0xB0) - rate;
        platform::write_f32(target + 0xB0, target_y);
        platform::write_f32(
            actor + 0x11AC,
            platform::read_f32(actor + 0x11AC) - platform::read_f32(actor + 0x112C),
        );

        platform::call1(crate::platform::rel(0x8074_3080), target as u32);
        platform::call1(crate::platform::rel(0x8066_DAA0), context as u32);

        target_y = platform::read_f32(target + 0xB0);
        if (target_y as f64) <= trigger {
            platform::write_i32(context + 0x45C, 1);
        }

        if (target_y as f64) <= drop {
            let sample_e0 = call_f32_0(0x800B_30E0) as f64;
            let sample_c0 = call_f32_0(0x800B_30C0) as f64;
            let sound = platform::read_u32(0x8042_9D60);

            let mut space = crate::platform::GuestLocal::new( [0u32; 2]);
            let point = crate::platform::GuestLocal::new( [sample_c0 as f32, sample_e0 as f32]);
            platform::call2(
                0x8006_A3F0,
                space.as_mut_ptr() as u32,
                point.as_ptr() as u32,
            );
            platform::call4(0x8019_8C30, sound, 0x58B, space.as_ptr() as u32, 0);

            let target_again = platform::read_u32(actor + 0x11A8) as usize;
            platform::write_f32(target_again + 0xB0, drop as f32);
            platform::write_f32(
                actor + 0x11AC,
                (drop - platform::read_f32(crate::platform::rel(0x80C5_7478)) as f64) as f32,
            );
            platform::call1(crate::platform::rel(0x8074_3080), target_again as u32);
            platform::call1(crate::platform::rel(0x8066_DAA0), context as u32);
            class_call2(actor, 0xD4, actor as u32, crate::platform::rel(0x80C6_D328));
        }
    }
}
