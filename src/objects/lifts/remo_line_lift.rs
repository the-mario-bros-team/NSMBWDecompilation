//! `daRemoLineLift_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Refreshes the actor position from the `+0x4F4` driver and re-checks the owner.
///
/// # Original
/// - Ghidra: `FUN_807293f0` at `0x807293F0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807293f0_FUN_807293f0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; driver at `+0x4F4`, interface at
///   `+0x560`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two-word result of `0x800C12B0` to `+0xAC`/`+0xB0` and, when the
/// owner lookup `0x80358E50` on virtual `+0x10` yields zero, dispatches
/// descriptor `0x808307D8`.
///
/// # Safety
/// `+0x4F4` and `+0x560` must be constructed and their vtables valid.
///
/// # Confidence
/// high - both virtual calls, the store pair and the descriptor are literal; the
/// owner string at `0x80358E50` is not interpreted.
pub unsafe fn fn_807293f0(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4F4);

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, scratch.as_mut_ptr() as u32, actor + 0x4F4);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(scratch[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(scratch[1]));

    let owner = vmethod0(actor + 0x560, 0x28);
    let found = vmethod1(owner as usize, 0x10, 0x8035_8E50);
    if found == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_07D8));
    }
}

/// Binds the `change_mark_A` animation and seeds the follow animation.
///
/// # Original
/// - Ghidra: `FUN_80729490` at `0x80729490` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729490_FUN_80729490.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; player cache `+0x5EE`/`+0x5EF`, flags
///   `+0x5EC`/`+0x5ED`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For player `0` binds the `change_mark_A` model into the clip at `+0x430` and
/// clears `+0x5EC`; for a player with the `+0x5EF` "negative" mark it binds the
/// same model and sets `+0x5EC`/`+0x5ED`. Always seeds the animation at `+0x468`
/// with the player index and stores `0x10` into the `+0x5F1` countdown.
///
/// # Safety
/// `+0x3EC`, `+0x3F0` and `+0x430` must be constructed.
///
/// # Confidence
/// medium - the branches, the clip calls and the stores are literal; the
/// `CONCAT44(0x43300000, ...)` block is the compiler's signed-byte-to-double
/// conversion and is modelled as the player index as `f32`.
pub unsafe fn fn_80729490(actor: usize) {
    let player = platform::read_u8(actor + 0x5EE) as i8;

    if player == 0 {
        // observed: 0x807CD31C holds the `change_mark_A` pane-name pointer.
        let animation = abi_call2!(
            0x8023_A0B0,
            actor + 0x3EC,
            platform::read_u32(crate::platform::rel(0x807C_D31C))
        );
        let mut clip = crate::platform::GuestLocal::new( [animation]);
        abi_call4!(0x8016_51F0, actor + 0x430, actor + 0x3F0, clip.as_mut_ptr() as u32, 1);
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_D338)),
            (actor + 0x3F0) as u32,
            (actor + 0x430) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_D33C)),
            (actor + 0x430) as u32,
        );
        platform::write_u8(actor + 0x5EC, 0);
    } else if (platform::read_u8(actor + 0x5EF) as i8) < 0 {
        let animation = abi_call2!(
            0x8023_A0B0,
            actor + 0x3EC,
            platform::read_u32(crate::platform::rel(0x807C_D31C))
        );
        let mut clip = crate::platform::GuestLocal::new( [animation]);
        abi_call4!(0x8016_51F0, actor + 0x430, actor + 0x3F0, clip.as_mut_ptr() as u32, 1);
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_D338)),
            (actor + 0x3F0) as u32,
            (actor + 0x430) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_D33C)),
            (actor + 0x430) as u32,
        );
        platform::write_u8(actor + 0x5EC, 1);
        platform::write_u8(actor + 0x5ED, 1);
    }

    // observed: the C converts the signed player byte to double with the
    // `^ 0x80000000` / `0x43300000` idiom, so the argument is the index as f32.
    call_f32_u32x2(0x8016_6EF0, player as f32, (actor + 0x468) as u32, 0);
    platform::write_u8(actor + 0x5F1, 0x10);
}

/// Runs the `+0x5F1` countdown and re-enters descriptor `0x808307D8` at zero.
///
/// # Original
/// - Ghidra: `FUN_807295c0` at `0x807295C0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807295c0_FUN_807295c0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; countdown at `+0x5F1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80728f50`]; when no player change was reported it decrements the
/// byte at `+0x5F1` and, at zero, dispatches descriptor `0x808307D8`.
///
/// # Safety
/// `actor` must be live and `+0x394` a live interface object.
///
/// # Confidence
/// high - the shared-change guard, the decrement and the dispatch are literal.
pub unsafe fn fn_807295c0(actor: usize) {
    let mut player = crate::platform::GuestLocal::<u32>::new( 0u32);
    let changed = fn_80728f50(actor, (player.as_mut_ptr() as *mut u32) as usize);
    if changed == 0 {
        let next = (platform::read_u8(actor + 0x5F1) as i8).wrapping_sub(1);
        platform::write_u8(actor + 0x5F1, next as u8);
        if next == 0 {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_07D8));
        }
    }
}

/// Turns a vertical pad deflection into one of the two jump states.
///
/// # Original
/// - Ghidra: `FUN_80729650` at `0x80729650` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729650_FUN_80729650.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; per-player mask `+0x5F0`, flag
///   `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the active player changed or the index is out of range nothing happens.
/// Otherwise it reads that player's pad, and for a value below `0x2000` and
/// above `-0x2000` nothing happens; a value at or below `-0x2000` with bit 1 of
/// `+0x5F0` clear, or a value at or above `0x2000` with bit 0 clear, sets the
/// per-player byte at `0x80429D40 + index*3 + 1`, stores `+0x348` and enters
/// descriptor `0x80830818`.
///
/// # Safety
/// The pad table `0x80429F50`, the switch block `0x80429D40` and `+0x394` must
/// be live.
///
/// # Confidence
/// medium - every guard and store is literal; the `0x800B5C50` result and the
/// per-player byte array are inferred.
pub unsafe fn fn_80729650(actor: usize) {
    let mut player = crate::platform::GuestLocal::<u32>::new( 0u32);
    let changed = fn_80728f50(actor, (player.as_mut_ptr() as *mut u32) as usize);
    if changed != 0 || *player >= 4 {
        return;
    }

    let pad = platform::read_u32(0x8042_9F50 + *player as usize * 4 + 4);
    // unknown: 0x800B5C50 leaves a signed halfword that both thresholds test.
    let value = abi_call1!(0x800B_5C50, pad) as i16;
    let mask = platform::read_u8(actor + 0x5F0);
    let player_slot = 0x8042_9D40 + *player as usize * 3 + 1;

    if value < 0x2000 {
        if value < -0x1FFF && mask & 2 == 0 {
            platform::write_u8(player_slot, 1);
            crate::game::layouts::DActor::at(actor as usize).set_facing(1);
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0818));
        }
    } else if mask & 1 == 0 {
        platform::write_u8(player_slot, 1);
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_0818));
    }
}

/// Seeds the height accumulator, the per-player speed and the sound gate.
///
/// # Original
/// - Ghidra: `FUN_80729770` at `0x80729770` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729770_FUN_80729770.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; variant byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x807CD338` into `+0x5E4` and `+0x5E8`, the speed table entry
/// `0x807CD368[variant]` into `+0x5E0`, clears the `+0x5F0` mask, and when
/// [`fn_80728ed0`] reports the actor is on screen queues sound cue `0x2AC`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the four stores, the table index and the cue id are literal.
pub unsafe fn fn_80729770(actor: usize) {
    let variant = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    platform::write_f32(actor + 0x5E4, platform::read_f32(crate::platform::rel(0x807C_D338)));
    platform::write_f32(actor + 0x5E0, platform::read_f32(crate::platform::rel(0x807C_D368) + variant * 4));
    platform::write_f32(actor + 0x5E8, platform::read_f32(crate::platform::rel(0x807C_D338)));
    platform::write_u8(actor + 0x5F0, 0);

    // observed: the export prints `FUN_80728ed0()` without the `this` argument.
    if fn_80728ed0(actor) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x2AC,
            position.as_ptr() as u32,
            0
        );
    }
}

/// Advances the height accumulator `+0x5E4`/`+0x5E8` and the riding player mask.
///
/// # Original
/// - Ghidra: `FUN_80729820` at `0x80729820` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729820_FUN_80729820.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; accumulator `+0x5E4`, step `+0x5E0`,
///   height `+0x5E8`, input byte `+0x5F2`, latch `+0x55E`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the player index is unchanged: integrates the step into `+0x5E4`
/// clamped to `0x807CD370..0x807CD340`, integrates the height into `+0x5E8`
/// clamped to `0x807CD378..0x807CD374`, refreshes `+0xAC`/`+0xB0` from the
/// `+0x4F4` driver, and when the `+0x55E` latch is set plays `0x800D8BB0` for
/// each riding player, stores the `+0x5F0` mask, optionally queues sound `0x2AD`
/// and enters descriptor `0x808307D8`.
///
/// # Safety
/// `+0x4F4` must be constructed, the camera `0x80429E00` live and the sound
/// manager `0x80429D60` initialised.
///
/// # Confidence
/// medium - all clamps and stores are literal; the role of the `0x800D8BB0`
/// player-hint call and of `+0x5F2` are inferred.
pub unsafe fn fn_80729820(actor: usize) {
    let mut player = crate::platform::GuestLocal::<u32>::new( 0u32);
    let changed = fn_80728f50(actor, (player.as_mut_ptr() as *mut u32) as usize);
    if changed != 0 {
        return;
    }

    // clamp(+0x5E4 + step, 0x807CD370, 0x807CD340)
    let upper = platform::read_f32(crate::platform::rel(0x807C_D340));
    let candidate = platform::read_f32(actor + 0x5E4) + platform::read_f32(actor + 0x5E0);
    let mut step = upper;
    if candidate < upper {
        step = candidate;
        let floor = platform::read_f32(crate::platform::rel(0x807C_D370));
        if candidate <= floor {
            step = floor;
        }
    }

    // clamp(+0x5E8 + step, 0x807CD378, 0x807CD374)
    let height_cap = platform::read_f32(crate::platform::rel(0x807C_D374));
    let combined = platform::read_f32(actor + 0x5E8) + step;
    platform::write_f32(actor + 0x5E4, step);
    let mut height = height_cap;
    if combined < height_cap {
        height = combined;
        let floor = platform::read_f32(crate::platform::rel(0x807C_D378));
        if combined <= floor {
            height = floor;
        }
    }
    platform::write_f32(actor + 0x5E8, height);

    abi_call1!(0x800C_1510, actor + 0x4F4);
    abi_call1!(0x800C_1230, actor + 0x4F4);
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, scratch.as_mut_ptr() as u32, actor + 0x4F4);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(scratch[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(scratch[1]));

    if platform::read_u8(actor + 0x55E) != 0 {
        platform::write_u8(actor + 0x55E, 0);

        let mut riding = platform::read_u8(actor + 0x5F2) as u32;
        // observed: the mask is 1 << variant, not 1 << player.
        let variant = crate::game::layouts::DActor::at(actor as usize).facing();
        platform::write_u8(actor + 0x5F0, (1u32 << variant) as u8);

        let mut index = 0;
        while index < 4 {
            if riding & 1 != 0 {
                // unknown: 0x800D8BB0 shows a per-player on/off icon (7).
                abi_call5!(
                    0x800D_8BB0,
                    platform::read_u32(0x8042_A008),
                    index,
                    7,
                    0,
                    0
                );
            }
            index += 1;
            riding >>= 1;
        }

        // observed: `FUN_80728ed0(param_1)` here keeps its argument.
        if fn_80728ed0(actor) != 0 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2AD,
                position.as_ptr() as u32,
                0
            );
        }

        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_07D8));
    }
}
