//! `daWakiKiller_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DActor, DBaseActor, DaWakiKiller, SpawnerGlobal};

/// The float written to +0x3DC when the proximity cue fires (da_waki_killer_execute_state_move).
const CUE_OFFSET: usize = 0x807C_E4D0;
/// The float added to the camera-relative height for the cue (da_waki_killer_execute_state_move).
const CUE_BASE: usize = 0x807C_E4F8;
/// Four-entry float table of quad x offsets, indexed by the mode byte at +0x3EC (bullet_bill_spawner_construct_actor_127_series_80748b20).
const MODE_X_OFFSET_TABLE: usize = 0x807C_E4C0;
/// The float 8.0 added to the anchor height (z) and subtracted from the x base in placement mode 2 and up (bullet_bill_spawner_construct_actor_127_series_80748b20).
const EIGHT: usize = 0x807C_E4D8;
/// The float 1500.0 used as the y of every score-popup quad (bullet_bill_spawner_construct_actor_127_series_80748b20).
const QUAD_Y: usize = 0x807C_E4D4;
/// The float 32.0 that the mode-0 x offset starts from (bullet_bill_spawner_construct_actor_127_series_80748b20).
const OFFSET_32: usize = 0x807C_E4DC;
/// The float 16.0 that the sub-index multiplies into the copy span (bullet_bill_spawner_construct_actor_127_series_80748b20).
const SPAN_UNIT: usize = 0x807C_E4E0;
/// The float 0.5 that scales the span in the odd modes (bullet_bill_spawner_construct_actor_127_series_80748b20).
const HALF: usize = 0x807C_E4E4;
/// The float 14.0 added to the span to form the step between copies (bullet_bill_spawner_construct_actor_127_series_80748b20).
const STEP_BASE: usize = 0x807C_E4E8;

/// Runs the proximity cue of the character-matched spawner.
///
/// While any player is inside the rectangle at `+0x3D8`, the frame counter at
/// `+0x3E8` counts down. At `0x1E` the body records the nearest player's
/// height at `+0x3D8`, the constant `0x807CE4D0` at `+0x3DC`, the
/// camera-relative height at `+0x3D4` and queues sound `0x1BD` through
/// `0x80198C30`. At zero it reseeds the counter with `0xF0 + RNG(0x40)` and
/// calls the burst spawn at `0x80748B20`.
///
/// # Original
/// - Ghidra: `FUN_80748d50` at `0x80748D50` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748d50_FUN_80748d50.c`
///
/// # Arguments
/// * `actor` - the owning object; counter `+0x3E8`, cue state `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three cue words, calls `0x8006A4B0`, queues sound `0x1BD` and may
/// call `0x80748B20`.
///
/// # Safety
/// `actor` must be live; the sound manager `0x80429D60` must exist.
///
/// # Confidence
/// medium - every guard and store is literal; the export splits
/// `0x80748A50`'s result across a 64-bit temporary, which is written here as
/// the plain boolean it is, and `0x80748B20` is left untranslated (mangled
/// paired-single export) and called by address.
pub unsafe fn da_waki_killer_execute_state_move(actor: usize) {
    let spawner = DaWakiKiller::at(actor);
    let mut inside = false;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && platform::in_frame(crate::platform::rel(0x8074_8A50u32), || bullet_bill_spawner_player_in_view_rect_80748a50(actor, player)) != 0 {
            inside = true;
            break;
        }
    }

    if !inside {
        return;
    }

    let counter = spawner.counter();
    if counter != 0 {
        spawner.set_counter(counter - 1);
    }

    if spawner.counter() == 0x1E {
        // observed: the C reserves 20 bytes of stack for `0x80064740`'s output.
        let mut probe = crate::platform::GuestLocal::new( [0u32; 5]);
        let nearest = abi_call2!(0x8006_4740, actor, probe.as_mut_ptr() as u32) as usize;
        let nearest_body = DBaseActor::at(nearest as usize);
        if nearest == 0 {
            return;
        }

        // observed: the three words are contiguous at +0x3D8..+0x3E0.
        spawner.set_nearest_height(nearest_body.pos().y().to_bits());
        spawner.set_cue_offset(platform::read_f32(crate::platform::rel(CUE_OFFSET)));
        // observed 0x80748DF0..0x80748E20: `lwz r4,-0x6200(r4)` loads the camera
        // pointer from 0x80429E00 and the two terms are its +0x38/+0x40 floats,
        // added together before the 64.0 constant.
        let camera = platform::read_u32(0x8042_9E00) as usize;
        let camera_global = SpawnerGlobal::at(camera as usize);
        spawner.set_cue_height(platform::read_f32(crate::platform::rel(CUE_BASE))
                + (camera_global.unk_38()
                    + camera_global.unk_40()));

        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let sound = platform::read_u32(0x8042_9D60); // 80748E2C, before the conversion
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DaWakiKiller::OFFSET_CUE_HEIGHT);
        abi_call4!(
            0x8019_8C30,
            sound,
            0x1BD,
            position.as_mut_ptr() as u32,
            0
        );
    }

    if spawner.counter() == 0 {
        let jitter = abi_call1!(0x800B_2EE0, 0x40) as u16;
        spawner.set_counter(jitter.wrapping_add(0xF0));
        // unknown: 0x80748B20 spawns the `0x7F` effect burst; its export is a
        // mangled paired-single block, so only the call is modelled.
        abi_call1!(crate::platform::rel(0x8074_8B20), actor);
    }
}


// ---------------------------------------------------------------------------
// 0x420-byte owner (0x80749000..0x80749250)
// ---------------------------------------------------------------------------

/// Destroys the `0x420`-byte owner and optionally releases its storage.
///
/// # Original
/// - Ghidra: `FUN_80749000` at `0x80749000` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749000_FUN_80749000.c`
///
/// # Arguments
/// * `state` - object pointer; may be null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, both calls and the sign test are literal.
pub unsafe fn s_f_state_id_da_waki_killer_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80749120` at `0x80749120` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749120_FUN_80749120.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80749120` at `0x80749120` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749120_FUN_80749120.c`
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
pub unsafe fn s_f_state_id_da_waki_killer_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80749150` at `0x80749150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749150_FUN_80749150.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80749150` at `0x80749150` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749150_FUN_80749150.c`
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
pub unsafe fn s_f_state_id_da_waki_killer_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Releases the actor when no live player carries its character byte.
///
/// All four player slots are scanned; any match keeps the actor alive, and the
/// absence of a match calls `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_807489c0` at `0x807489C0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807489c0_FUN_807489c0.c`
///
/// # Arguments
/// * `actor` - the owning object; character byte at `+0x349`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May queue the actor's removal through `0x80064D10`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four-slot scan and the single conditional call are literal.
pub unsafe fn bullet_bill_spawner_delete_if_no_player_matches_byte_349_807489c0(actor: usize) {
    let act = DActor::at(actor);
    let character = act.unk_349() as i8;
    let mut present = false;
    for index in 0..4 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        let player_act = DActor::at(player as usize);
        if player != 0 && player_act.unk_349() as i8 == character {
            present = true;
        }
    }

    if !present {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Tests one player against the rectangle stored at `+0x3D8..+0x3E4`.
///
/// The rectangle is rebuilt through `0x8008E890` from the view selected by the
/// byte at `+0x3EB`; the player's `+0xAC`/`+0xB0` position must lie inside the
/// closed bounds.
///
/// # Original
/// - Ghidra: `FUN_80748a50` at `0x80748A50` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748a50_FUN_80748a50.c`
///
/// # Arguments
/// * `actor` - the owning object; view byte at `+0x3EB`.
/// * `player` - the player to test; position at `+0xAC`/`+0xB0`.
///
/// # Returns
/// `1` when the player is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// Calls `0x8008E890` once.
///
/// # Safety
/// The stage view must be live and `player` must be a real actor.
///
/// # Confidence
/// high - the view index, the four comparisons and both results are literal.
pub unsafe fn bullet_bill_spawner_player_in_view_rect_80748a50(actor: usize, player: usize) -> u32 {
    let player_body = DBaseActor::at(player);
    let spawner = DaWakiKiller::at(actor);
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        spawner.view_index() as u32,
        rect.as_mut_ptr() as u32
    );

    let x = player_body.pos().x();
    let y = player_body.pos().y();
    // observed 0x80748AB4..0x80748AF0: four `fcmpo` + `cror` + `bne`, so a NaN is outside.
    u32::from(rect[0] <= x && x <= rect[0] + rect[2] && y <= rect[1] && rect[1] - rect[3] <= y)
}

/// Places one to four score-popup quads at the tracked actor's height.
///
/// The anchor comes from the global prop at `0x80429E00` (`+0x38`/`+0x40`) plus
/// 8.0; the horizontal offset is mode-dependent (`+0x3EA`: 0 random, 1 actor
/// lookup, else a `+0x3E0`/`+0x3E4` table lookup). The quad x is then shifted by
/// the four-entry table at `0x807CE4C0`, the `+0x3ED` sub-index and the
/// `+0x3EC` mode, with a `14.0 + d` step between copies.
///
/// # Original
/// - Ghidra: `FUN_80748b20` at `0x80748B20` (520 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748b20_FUN_80748b20.c`
///
/// # Arguments
/// * `this` - actor: placement mode `+0x3EA`, quad count `+0x3EC`, sub-index
///   `+0x3ED`, x base `+0x3E0`, random bound `+0x3E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B2EE0`, `0x80064740` and `0x80064610` (once per quad).
///
/// # Safety
/// `0x80429E00` and the actor returned by `0x80064740` must be live.
///
/// # Confidence
/// medium - offsets are exact but the three-float layout of the global prop and
/// of the `0x80064740` actor is not visible in this REL.
pub unsafe fn bullet_bill_spawner_construct_actor_127_series_80748b20(this: usize) {
    let spawner = DaWakiKiller::at(this);
    // unknown: the global prop at 0x80429E00 exposes +0x38/+0x3C/+0x40, and the
    // actor returned by 0x80064740 exposes +0xB0/+0xD4; which lane is the anchor
    // height and which two form a bounding box is not visible here.
    let prop = platform::read_u32(0x8042_9E00) as usize;
    let prop_global = SpawnerGlobal::at(prop as usize);
    let height = prop_global.unk_38() + prop_global.unk_40();
    let z = platform::read_f32(crate::platform::rel(EIGHT)) + height; // 8.0 + height
    let y = platform::read_f32(crate::platform::rel(QUAD_Y)); // 1500.0

    let x = match spawner.placement_mode() {
        0 => {
            let jitter = abi_call1!(0x800B_2EE0, 127);
            let offset = platform::read_f32(crate::platform::rel(OFFSET_32)) + jitter as f32; // 32.0
            prop_global.unk_3c() - offset
        }
        1 => {
            let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
            let actor = abi_call2!(
                0x8006_4740,
                this,
                scratch.as_mut_ptr() as usize
            );
            let body = DBaseActor::at(actor as usize);
            if actor == 0 {
                return;
            }
            body.pos().y()
                + body.center_offset().y()
        }
        _ => {
            let jitter = abi_call1!(0x800B_2EE0, spawner.random_bound());
            (spawner.x_base()
                + platform::read_f32(crate::platform::rel(SPAN_UNIT)) * jitter as f32) // 16.0
                - platform::read_f32(crate::platform::rel(EIGHT)) // 8.0
        }
    };

    let mode = spawner.quad_count() as usize;
    let sub = spawner.sub_index() as u32;
    let mut middle = x + platform::read_f32(crate::platform::rel(MODE_X_OFFSET_TABLE) + mode * 4);
    let span = platform::read_f32(crate::platform::rel(SPAN_UNIT)) * sub as f32; // 16.0 * sub
    if (mode & 1) == 0 {
        if mode == 2 {
            middle += span;
        }
    } else {
        middle += platform::read_f32(crate::platform::rel(HALF)) * span; // 0.5
        if mode == 3 {
            middle += span;
        }
    }
    let step = platform::read_f32(crate::platform::rel(STEP_BASE)) + span; // 14.0 + span

    // `addi r5,r1,0x10`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut quad = crate::platform::GuestLocal::at_frame(0x10, [z, middle, y]);
    let mut copy = 0u32;
    while copy < spawner.quad_count() as u32 + 1 {
        abi_call5!(
            0x8006_4610,
            127,
            4,
            ((quad.as_ptr() as *const [f32; 3])) as u32,
            0,
            0
        );
        quad[1] -= step;
        copy += 1;
    }
}
