//! `daRemoLineLift_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase};
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaRemoLineLift};
use crate::game::layouts::{DBgParameter, DaRemoLineLiftActor, DaRemoLineLiftChildren};
use crate::game::layouts::{DaRemoLineLiftLink};


/// Refreshes the actor position from the `+0x4F4` driver and re-checks the owner.
///
/// # Original
/// - Ghidra: `FUN_807293f0` at `0x807293F0` (156 bytes)
/// - Symbol: `daRemoLineLift_c::executeState_Fall()`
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
pub unsafe fn execute_state_fall_807293f0(actor: usize) {
    abi_call1!(0x800C_1230, actor + 0x4F4);

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x800C_12B0, scratch.as_mut_ptr() as u32, actor + 0x4F4);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(scratch[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(scratch[1]));

    let owner = vmethod0(actor + 0x560, 0x28);
    let found = vmethod1(owner as usize, 0x10, 0x8035_8E50);
    if found == 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_07D8));
    }
}

/// Binds the `change_mark_A` animation and seeds the follow animation.
///
/// # Original
/// - Ghidra: `FUN_80729490` at `0x80729490` (288 bytes)
/// - Symbol: `daRemoLineLift_c::initializeState_ChangePlayer()`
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
pub unsafe fn initialize_state_change_player(actor: usize) {
    let player = DaRemoLineLift::at(actor).player();

    if player == 0 {
        // observed: 0x807CD31C holds the `change_mark_A` pane-name pointer.
        let animation = abi_call2!(
            0x8023_A0B0,
            actor + DaRemoLineLift::OFFSET_BRRES_RESOURCE,
            platform::read_u32(crate::platform::rel(0x807C_D31C))
        );
        let mut clip = crate::platform::GuestLocal::new( [animation]);
        abi_call4!(0x8016_51F0, actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM, actor + 0x3F0, clip.as_mut_ptr() as u32, 1);
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_D338)),
            (actor + 0x3F0) as u32,
            (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_D33C)),
            (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
        );
        DaRemoLineLift::at(actor).set_mark_flag_a(0);
    } else if (DaRemoLineLift::at(actor).prev_player()) < 0 {
        let animation = abi_call2!(
            0x8023_A0B0,
            actor + DaRemoLineLift::OFFSET_BRRES_RESOURCE,
            platform::read_u32(crate::platform::rel(0x807C_D31C))
        );
        let mut clip = crate::platform::GuestLocal::new( [animation]);
        abi_call4!(0x8016_51F0, actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM, actor + 0x3F0, clip.as_mut_ptr() as u32, 1);
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_D338)),
            (actor + 0x3F0) as u32,
            (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
        );
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(0x807C_D33C)),
            (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
        );
        DaRemoLineLift::at(actor).set_mark_flag_a(1);
        DaRemoLineLift::at(actor).set_mark_flag_b(1);
    }

    // observed: the C converts the signed player byte to double with the
    // `^ 0x80000000` / `0x43300000` idiom, so the argument is the index as f32.
    call_f32_u32x2(0x8016_6EF0, player as f32, (actor + DaRemoLineLift::OFFSET_FOLLOW_ANIM) as u32, 0);
    DaRemoLineLift::at(actor).set_countdown(0x10);
}

/// Runs the `+0x5F1` countdown and re-enters descriptor `0x808307D8` at zero.
///
/// # Original
/// - Ghidra: `FUN_807295c0` at `0x807295C0` (104 bytes)
/// - Symbol: `daRemoLineLift_c::executeState_ChangePlayer()`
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
/// Calls [`update_remo_line_lift_player_80728f50`]; when no player change was reported it decrements the
/// byte at `+0x5F1` and, at zero, dispatches descriptor `0x808307D8`.
///
/// # Safety
/// `actor` must be live and `+0x394` a live interface object.
///
/// # Confidence
/// high - the shared-change guard, the decrement and the dispatch are literal.
pub unsafe fn execute_state_change_player(actor: usize) {
    let mut player = crate::platform::GuestLocal::<u32>::new( 0u32);
    let changed = crate::platform::in_frame(crate::platform::rel(0x8072_8F50u32), || update_remo_line_lift_player_80728f50(actor, (player.as_mut_ptr() as *mut u32) as usize));
    if changed == 0 {
        let next = (DaRemoLineLift::at(actor).countdown()).wrapping_sub(1);
        DaRemoLineLift::at(actor).set_countdown((next as u8) as i8);
        if next == 0 {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_07D8));
        }
    }
}

/// Turns a vertical pad deflection into one of the two jump states.
///
/// # Original
/// - Ghidra: `FUN_80729650` at `0x80729650` (276 bytes)
/// - Symbol: `daRemoLineLift_c::executeState_Wait()`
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
pub unsafe fn execute_state_wait_80729650(actor: usize) {
    let mut player = crate::platform::GuestLocal::<u32>::new( 0u32);
    let changed = crate::platform::in_frame(crate::platform::rel(0x8072_8F50u32), || update_remo_line_lift_player_80728f50(actor, (player.as_mut_ptr() as *mut u32) as usize));
    if changed != 0 || *player >= 4 {
        return;
    }

    // `lwz r3,-0x60B0(0x8043)`: `0x80429F50` holds a pointer to the pad table.
    let pad = platform::read_u32(platform::read_u32(0x8042_9F50) as usize + *player as usize * 4 + 4);
    // observed: 0x800B5C50 returns its halfword in the high half (`rlwinm r3,r0,16,0,15`);
    // the caller takes it back with `rlwinm r0,r3,16,16,31; extsh`.
    let value = (abi_call1!(0x800B_5C50, pad) >> 16) as i16;
    let mask = DaRemoLineLift::at(actor).rider_mask();
    // `lwz r5,-0x62C0(0x8043)`: `0x80429D40` holds a pointer to the switch block.
    let player_slot = platform::read_u32(0x8042_9D40) as usize + *player as usize * 3 + 1;

    if value < 0x2000 {
        if value < -0x1FFF && mask & 2 == 0 {
            platform::write_u8(player_slot as usize + FBase::OFFSET_ID, 1);
            crate::game::layouts::DActor::at(actor as usize).set_facing(1);
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0818));
        }
    } else if mask & 1 == 0 {
        platform::write_u8(player_slot as usize + FBase::OFFSET_ID, 1);
        crate::game::layouts::DActor::at(actor as usize).set_facing(0);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0818));
    }
}

/// Seeds the height accumulator, the per-player speed and the sound gate.
///
/// # Original
/// - Ghidra: `FUN_80729770` at `0x80729770` (148 bytes)
/// - Symbol: `daRemoLineLift_c::initializeState_Move()`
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
/// [`test_remo_line_lift_in_view_80728ed0`] reports the actor is on screen queues sound cue `0x2AC`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the four stores, the table index and the cue id are literal.
pub unsafe fn initialize_state_move_80729770(actor: usize) {
    let variant = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    DaRemoLineLift::at(actor).set_speed_accumulator(platform::read_f32(crate::platform::rel(0x807C_D338)));
    DaRemoLineLift::at(actor).set_speed_step(crate::game::layouts::Rel807CD368Record::at(crate::platform::rel(0x807C_D368)).entry(variant));
    DaRemoLineLift::at(actor).set_height_accumulator(platform::read_f32(crate::platform::rel(0x807C_D338)));
    DaRemoLineLift::at(actor).set_rider_mask(0);

    // observed: the export prints `FUN_80728ed0()` without the `this` argument.
    if test_remo_line_lift_in_view_80728ed0(actor) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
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
/// - Symbol: `daRemoLineLift_c::executeState_Move()`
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
pub unsafe fn execute_state_move_80729820(actor: usize) {
    let player = crate::platform::GuestLocal::<u32>::at_frame_unwritten(8, 0u32);
    let player_ptr = player.as_mut_ptr() as usize;
    let changed = crate::platform::in_frame(crate::platform::rel(0x8072_8F50u32), || {
        update_remo_line_lift_player_80728f50(actor, player_ptr)
    });
    if changed != 0 {
        return;
    }

    // clamp(+0x5E4 + step, 0x807CD370, 0x807CD340)
    let upper = platform::read_f32(crate::platform::rel(0x807C_D340));
    let candidate = DaRemoLineLift::at(actor).speed_accumulator() + DaRemoLineLift::at(actor).speed_step();
    let mut step = candidate;
    if candidate >= upper {
        step = upper;
    } else {
        let floor = platform::read_f32(crate::platform::rel(0x807C_D370));
        if candidate <= floor {
            step = floor;
        }
    }

    // clamp(+0x5E8 + step, 0x807CD378, 0x807CD374)
    let height_cap = platform::read_f32(crate::platform::rel(0x807C_D374));
    let combined = DaRemoLineLift::at(actor).height_accumulator() + step;
    DaRemoLineLift::at(actor).set_speed_accumulator(step);
    let mut height = combined;
    if combined >= height_cap {
        height = height_cap;
    } else {
        let floor = platform::read_f32(crate::platform::rel(0x807C_D378));
        if combined <= floor {
            height = floor;
        }
    }
    DaRemoLineLift::at(actor).set_height_accumulator(height);

    crate::platform::guest_fn!(0x800C_1510usize, fn(u32, f32) -> u32)((actor + 0x4F4) as u32, height);
    abi_call1!(0x800C_1230, actor + 0x4F4);
    let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u32; 2]);
    abi_call2!(0x800C_12B0, scratch.as_mut_ptr() as u32, actor + 0x4F4);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(scratch[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(scratch[1]));

    if DaRemoLineLift::at(actor).ride_latch() != 0 {
        DaRemoLineLift::at(actor).set_ride_latch(0);

        let mut riding = DaRemoLineLift::at(actor).riding_players() as u32;
        // observed: the mask is 1 << variant, not 1 << player.
        let variant = crate::game::layouts::DActor::at(actor as usize).facing();
        DaRemoLineLift::at(actor).set_rider_mask(1u8.checked_shl(variant as u32 & 63).unwrap_or(0));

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
        if test_remo_line_lift_in_view_80728ed0(actor) != 0 {
            let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
            abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2AD,
                position.as_ptr() as u32,
                0
            );
        }

        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_07D8));
    }
}


/// Allocates and constructs the `0x5F8`-byte `remo_lift_soroban` actor.
///
/// The constructor chain builds the base object at `+0x60`, an `0x80069020`
/// sub-object at `+0x3D0`, the model holder `+0x3F0`, the animation object
/// `+0x430` (vtable `0x807E3E98`), a callback block at `+0x468`/`+0x474`
/// (vtable `0x80329548`, replacing the `0x803295D8` table stored first), a
/// helper at `+0x494` and the position driver at `+0x4F4`.
///
/// # Original
/// - Ghidra: `FUN_80728bf0` at `0x80728BF0` (200 bytes)
/// - Symbol: `daRemoLineLift_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728bf0_FUN_80728bf0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes `+0x60`, `+0x3EC`, `+0x430`, `+0x468..+0x470`, `+0x490` and calls the
/// seven constructors named above.
///
/// # Safety
/// The allocator and the NW4R/serializer constructors must be initialised.
///
/// # Confidence
/// high - the allocation size, the vtable addresses and every store are
/// explicit; the class name is `// inferred:` from the model loaded by
/// [`load_remo_line_lift_soroban_80728cc0`].
pub unsafe fn class_init_80728bf0() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5F8) as usize;
    if object != 0 {
        // observed: Ghidra prints `func_0x80066fc0()` with no argument; the
        // sibling constructors pass the new object as `this`.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_B5C8));
        abi_call1!(0x8006_9020, object + 0x3D0);
        DaRemoLineLift::at(object).set_brres_resource(0);
        abi_call1!(0x8016_9CD0, object + 0x3F0);
        abi_call1!(0x8016_8D10, object + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM);
        // unknown: 0x807E3E98 is the vtable installed over the fresh +0x430.
        DaRemoLineLift::at(object).set_change_mark_anim(crate::platform::rel(0x807E_3E98));
        DaRemoLineLift::at(object).set_follow_anim(0x8032_95D8);
        DaRemoLineLift::at(object).set_unk_46c(0);
        DaRemoLineLift::at(object).set_unk_470(0);
        abi_call1!(0x8016_A5E0, object + 0x474);
        // observed: the second store replaces the table written above.
        DaRemoLineLift::at(object).set_follow_anim(0x8032_9548);
        DaRemoLineLift::at(object).set_unk_490(0);
        abi_call1!(0x800D_B130, object + 0x494);
        abi_call1!(0x800C_0D70, object + 0x4F4);
    }
    object
}

/// Copies the actor's `+0xAC` position into the `+0x3F0` model holder.
///
/// # Original
/// - Ghidra: `FUN_80728e70` at `0x80728E70` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728e70_FUN_80728e70.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the matrix at `+0x7C` from `+0xAC..+0xB4`, then sets the position,
/// scale and frame on the model holder `+0x3F0`.
///
/// # Safety
/// `actor` must be live and `+0x3F0` a constructed model holder.
///
/// # Confidence
/// high - the four calls and their argument order are literal.
pub unsafe fn update_remo_line_lift_transform_80728e70(actor: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Reports whether the actor is still inside the camera's horizontal range.
///
/// # Original
/// - Ghidra: `FUN_80728ed0` at `0x80728ED0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728ed0_FUN_80728ed0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; world x at `+0xAC`.
///
/// # Returns
/// `0` when the actor is left of `camera+0x38 - margin` (`0x807CD340`) or right
/// of `camera+0x38 + camera+0x40 + margin`; `1` in between.
///
/// # Side effects
/// None; the two `0x807CD340` loads are the only observable reads.
///
/// # Safety
/// The camera object `0x80429E00` must be live.
///
/// # Confidence
/// medium - the bounds arithmetic is literal; `0x80429E00` is inferred to be the
/// camera view record and the Ghidra `countLeadingZeros(...) >> 5` idiom means
/// "1 when the comparison is false".
pub unsafe fn test_remo_line_lift_in_view_80728ed0(actor: usize) -> u32 {
    // inferred: 0x80429E00 holds the camera view; +0x38 is its left edge and
    // +0x40 its width.
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let margin = platform::read_f32(crate::platform::rel(0x807C_D340));
    let x = DBaseActor::at(actor).pos().x();

    if x < DBgParameter::at(camera).x() - margin {
        return 0;
    }

    let beyond_right = margin
        + DBgParameter::at(camera).x()
        + DBgParameter::at(camera).width()
        < x;
    if beyond_right {
        0
    } else {
        1
    }
}

/// Reads the active player index from the global switch block and caches it.
///
/// # Original
/// - Ghidra: `FUN_80728f20` at `0x80728F20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728f20_FUN_80728f20.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; cached index at `+0x5EE`.
///
/// # Returns
/// The player index from `0x80429D40 + 0xE`, or `-1` when the "active" byte at
/// `0x80429D40 + 0xD` is zero.
///
/// # Side effects
/// Always stores the "active" byte into `+0x5EE`.
///
/// # Safety
/// The global switch block `0x80429D40` must be readable.
///
/// # Confidence
/// medium - the reads and the store are literal; the block layout is inferred
/// from the `+0xD`/`+0xE` pair.
pub unsafe fn read_remo_line_lift_player_80728f20(actor: usize) -> i32 {
    // `lwz r4,-0x62C0(r5)`: `0x80429D40` holds a pointer; the bytes are at
    // `+0xD`/`+0xE` of what it points to (re-read for the second).
    let active = platform::read_u8(platform::read_u32(0x8042_9D40) as usize + 0xD) as i8;
    DaRemoLineLift::at(actor).set_player((active as u8) as i8);
    if active != 0 {
        platform::read_u8(platform::read_u32(0x8042_9D40) as usize + 0xE) as i8 as i32
    } else {
        -1
    }
}

/// Re-reads the active player and enters descriptor `0x80830798` when it changed.
///
/// # Original
/// - Ghidra: `FUN_80728f50` at `0x80728F50` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728f50_FUN_80728f50.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; previous index at `+0x5EF`.
/// * `out` - address of a word that receives the new player index.
///
/// # Returns
/// `1` when the index differs from the cached one, `0` otherwise.
///
/// # Side effects
/// Writes `*out`, stores the new index into `+0x5EF`, and on a change dispatches
/// descriptor `0x80830798` on `+0x394`.
///
/// # Safety
/// `out` must be a writable 4-byte word.
///
/// # Confidence
/// high - the `-(a-b|b-a)>>31` inequality idiom and the dispatch are literal.
pub unsafe fn update_remo_line_lift_player_80728f50(actor: usize, out: usize) -> i32 {
    // observed: the export prints `FUN_80728f20()` without the `this` argument
    // it forwards to `+0x5EE`.
    let current = read_remo_line_lift_player_80728f20(actor);
    platform::write_i32(out, current);

    let previous = DaRemoLineLift::at(actor).prev_player() as i32;
    let changed = if previous != current { 1 } else { 0 };
    if changed != 0 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0798));
    }
    DaRemoLineLift::at(actor).set_prev_player((current as u8) as i8);
    changed
}

/// Collects the player mask of an actor and its child chain.
///
/// Actors of kind `0x19B` expose their child list at `+0x460` and kind `0x1A1`
/// at `+0x4CC`; every other actor contributes its own player bit when its `+0x38C`
/// byte is `1`.
///
/// # Original
/// - Ghidra: `FUN_80728fe0` at `0x80728FE0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728fe0_FUN_80728fe0.c`
///
/// # Arguments
/// * `actor` - actor to inspect, or zero.
/// * `mask` - bits already collected.
///
/// # Returns
/// `mask` extended with every player bit found in the subtree.
///
/// # Side effects
/// Recurses into each child (`link + 4`, next at `link + 0x6C`) and into the
/// owner returned by `0x80162D00`.
///
/// # Safety
/// Every visited actor must be live and its vtable slot `+0x6C` must return a
/// readable player-index byte.
///
/// # Confidence
/// medium - the kind tests, the two list offsets and the bit loop are literal;
/// the owner helper `0x80162D00` and the `+0x2A78` field are inferred.
pub unsafe fn collect_remo_line_lift_mask_80728fe0(actor: usize, mask: u32) -> u32 {
    let mut mask = mask;
    if actor == 0 {
        return mask;
    }

    let mut children = 0usize;
    let kind = DaRemoLineLiftActor::at(actor).unk_8();
    if kind == 0x19B {
        children = actor + 0x460;
    } else if kind == 0x1A1 {
        children = actor + 0x4CC;
    }

    if children == 0 {
        if DActor::at(actor).kind() as i8 == 1 {
            // observed: the vtable slot returns a pointer whose first byte is
            // the player index.
            let player = platform::read_u8(actor_method0(actor, 0x6C) as usize) as i8 as i32;
            if (player as u32) < 4 {
                let bit = 1u32 << (player as u32);
                if mask & bit == 0 {
                    let owner = abi_call1!(0x8016_2D00, DaRemoLineLiftActor::at(actor).unk_2a78());
                    return crate::platform::in_frame(crate::platform::rel(0x8072_8FE0u32), || collect_remo_line_lift_mask_80728fe0(owner as usize, mask | bit));
                }
            }
        }
    } else {
        let mut link = DaRemoLineLiftChildren::at(children as usize).unk_c() as usize;
        while link != 0 {
            mask = crate::platform::in_frame(crate::platform::rel(0x8072_8FE0u32), || collect_remo_line_lift_mask_80728fe0(DaRemoLineLiftLink::at(link).unk_4() as usize, mask));
            link = DaRemoLineLiftLink::at(link).unk_6c() as usize;
        }
    }
    mask
}

/// Collects the player mask of every actor in the `+0x4A4` child list.
///
/// # Original
/// - Ghidra: `FUN_807290d0` at `0x807290D0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807290d0_FUN_807290d0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor; child list head at `+0x4A4`.
///
/// # Returns
/// The mask of the last child visited, or `0` for an empty list.
///
/// # Side effects
/// Walks each link's `+4` payload and `+0xC` successor through
/// [`collect_remo_line_lift_mask_80728fe0`].
///
/// # Safety
/// The child list must be well formed.
///
/// # Confidence
/// medium - the loop is literal, but the export prints the recursive call with a
/// single argument, so the accumulator is modelled as `collect_remo_line_lift_mask_80728fe0`'s second
/// parameter.
pub unsafe fn collect_remo_line_lift_children_807290d0(actor: usize) -> u32 {
    let mut mask = 0u32;
    let mut link = DaRemoLineLift::at(actor).child_list_head() as usize;
    while link != 0 {
        mask = crate::platform::in_frame(crate::platform::rel(0x8072_8FE0u32), || collect_remo_line_lift_mask_80728fe0(DaRemoLineLiftLink::at(link).unk_4() as usize, mask));
        link = DaRemoLineLiftLink::at(link).unk_c() as usize;
    }
    mask
}

/// Resets the `+0x494` helper object and reports success.
///
/// # Original
/// - Ghidra: `FUN_807293a0` at `0x807293A0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807293a0_FUN_807293a0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte actor.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x800DAED0` on the helper at `+0x494`.
///
/// # Safety
/// `+0x494` must be the object built by `0x800DB130`.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn forward_to_d_ride_ctr_release_807293a0(actor: usize) -> u32 {
    // unknown: 0x800DAED0 resets the serialiser/stream object at +0x494.
    abi_call1!(0x800D_AED0, actor + 0x494);
    1
}

/// Releases the `0x438`-byte `obj_door` actor.
///
/// # Original
/// - Ghidra: `FUN_80729e30` at `0x80729E30` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729e30_FUN_80729e30.c`
///
/// # Arguments
/// * `object` - actor to release, or zero.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Runs `0x8015F800` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be zero or a live actor.
///
/// # Confidence
/// high - same registered-destructor shape as [`remo_lift_soroban_destruct`]; this one closes
/// the actor built by [`da_remo_slide_door_c_class_init`].
pub unsafe fn destroy_state_object_80729e30(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Loads the `remo_lift_soroban` model, both of its panes and the follow clip.
///
/// Builds the `0x800690C0` sub-object at `+0x3D0`, loads
/// `g3d/remo_lift_soroban.brres` through `0x800DF180` into `+0x3EC`, binds the
/// `remo_lift_soroban` resource at `+0x3F0` (size `0x23`), then binds
/// `change_mark_A` into the clip at `+0x430`, applies the `0.0`/`1.0` panes,
/// binds `remo_mark` into the follow clip at `+0x468`, dispatches the `+0x3F0`
/// vtable slot `+0x18`, seeds the follow animation with the incoming float and
/// releases `+0x3D0`.
///
/// # Original
/// - Ghidra: `FUN_80728cc0` at `0x80728CC0` (424 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80728cc0_FUN_80728cc0.c`
///
/// # Arguments
/// * `actor` - live `0x5F8`-byte `remo_lift_soroban` actor (built by
///   [`class_init_80728bf0`]).
/// * `value` - `f1` (`fmr f31,f1`), seeded into the follow animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3EC`, `+0x430`, `+0x468`; calls `0x800690C0`, `0x800DF180`,
/// `0x80239E30`, `0x80169D90`, `0x80064BF0`, `0x8023A0B0`, `0x801650D0`,
/// `0x801651F0`, `0x80169F80`, `0x801680E0`, `0x8023A200`, `0x80166830`,
/// `0x80166BD0`, the `+0x3F0` slot `+0x18`, `0x80166EF0` and `0x800690E0`.
///
/// # Safety
/// `actor` must be a constructed `remo_lift_soroban` actor and the resource
/// manager at `0x8042A038` must be live.
///
/// # Confidence
/// high - every offset, string (`0x8080B57C`/`0x8080B598`/`0x8080B5AC`), vtable
/// slot and call target is literal, and the `0x807CD31C` `change_mark_A` pane
/// slot plus the `0x807CD338`/`0x807CD33C` constants (`0.0`/`1.0`) match the
/// translated [`initialize_state_change_player`]. Only the role of the incoming `f1` is
/// `// inferred:` from `initialize_state_change_player`'s identical `0x80166EF0` tail.
pub unsafe fn load_remo_line_lift_soroban_80728cc0(actor: usize, value: f32) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_B598u32),
        crate::platform::rel(0x8080_B57Cu32)
    );
    DaRemoLineLift::at(actor).set_brres_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaRemoLineLift::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_B598u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    // observed: 0x807CD31C holds the `change_mark_A` pane-name pointer.
    let pane = abi_call2!(
        0x8023_A0B0,
        actor + DaRemoLineLift::OFFSET_BRRES_RESOURCE,
        platform::read_u32(crate::platform::rel(0x807C_D31C))
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    let mut pane_word = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_50D0,
        actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM,
        model_word.as_mut_ptr() as u32,
        pane_word.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );

    let mut clip = crate::platform::GuestLocal::new( [pane]);
    abi_call4!(
        0x8016_51F0,
        actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM,
        actor + 0x3F0,
        clip.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D338)),
        (actor + 0x3F0) as u32,
        (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D33C)),
        (actor + DaRemoLineLift::OFFSET_CHANGE_MARK_ANIM) as u32,
    );

    let mark = abi_call2!(0x8023_A200, actor + DaRemoLineLift::OFFSET_BRRES_RESOURCE, crate::platform::rel(0x8080_B5ACu32));
    let mut model_word2 = crate::platform::GuestLocal::new( [model]);
    let mut mark_word = crate::platform::GuestLocal::new( [mark]);
    abi_call6!(
        0x8016_6830,
        actor + DaRemoLineLift::OFFSET_FOLLOW_ANIM,
        model_word2.as_mut_ptr() as u32,
        mark_word.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut mark_clip = crate::platform::GuestLocal::new( [mark]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaRemoLineLift::OFFSET_FOLLOW_ANIM,
        actor + 0x3F0,
        mark_clip.as_mut_ptr() as u32,
        0,
        1
    );

    vmethod1(actor + 0x3F0, 0x18, (actor + DaRemoLineLift::OFFSET_FOLLOW_ANIM) as u32);
    call_f32_u32x2(0x8016_6EF0, value, (actor + DaRemoLineLift::OFFSET_FOLLOW_ANIM) as u32, 0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80729f50` at `0x80729F50` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729f50_FUN_80729f50.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_80729f50(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80729f80` at `0x80729F80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80729f80_FUN_80729f80.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_80729f80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
