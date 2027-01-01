//! `daEnWhiteBlock_c`: 33 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaEnWhiteBlock};
use crate::game::layouts::{DaEnWhiteBlockCurrent, DaEnWhiteBlockSlot};


/// Clears the twelve per-player record bytes at `+0x744..+0x74F` and the two
/// flag bytes `+0x732`/`+0x737`.
///
/// # Original
/// - Ghidra: `FUN_80b25de0` at `0x80B25DE0` (64 bytes)
/// - Symbol: `daEnWhiteBlock_c::clear()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25de0_FUN_80b25de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Writes fourteen bytes.
///
/// # Safety
/// The actor must be live.
///
/// # Confidence
/// high - the fourteen stores are literal.
pub unsafe fn clear_80b25de0(actor: usize) {
    for offset in 0x744..0x750 {
        platform::write_u8(actor + offset, 0);
    }
    DaEnWhiteBlock::at(actor).set_mounted_mask(0);
    DaEnWhiteBlock::at(actor).set_unk_737(0);
}

/// Marks the slots of players that have a mounted object.
///
/// For each of four indices the body resolves a player through `0x8005F900`,
/// falls back to `0x8005FA60`, and sets bit `i` of `+0x732` when the
/// `0x8005E6F0` query on `player + 0xEA4` returns non-zero.
///
/// # Original
/// - Ghidra: `FUN_80b25e20` at `0x80B25E20` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25e20_FUN_80b25e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Sets up to four bits of `+0x732`.
///
/// # Safety
/// Every resolved player object must be live.
///
/// # Confidence
/// high - the loop, the fallback and the bit write are literal; the mounted
/// query's name is inferred from its single caller.
pub unsafe fn mark_mounted_players_80b25e20(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let mut player = call1(FN_8005F900, index as u32) as usize;
        if player == 0 {
            player = call1(FN_8005FA60, index as u32) as usize;
        }
        if player != 0 && call1(W110_FN_8005E6F0, (player + 0xEA4) as u32) != 0 {
            let bit = 1u8.wrapping_shl(index as u32);
            DaEnWhiteBlock::at(actor).set_mounted_mask(DaEnWhiteBlock::at(actor).mounted_mask() | bit);
        }
        index += 1;
    }
}

/// Selects the bounce/flatten rate for a player from the fall-height band.
///
/// The index is `|+0x724 - +0xB0|` truncated to an integer. Mode `0` chooses
/// between the `0x80B32AF0` and `0x80B32AB0` tables depending on the per-player
/// "held" byte at `+0x74C`; mode `1` uses `0x80B32B30` and every other mode
/// `0x80B32B70`.
///
/// # Original
/// - Ghidra: `FUN_80b25eb0` at `0x80B25EB0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25eb0_FUN_80b25eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `mode` - `0`, `1` or "other"; selects the table.
/// - `slot` - player index, used for the `+0x74C` byte.
///
/// # Returns
/// The selected `f32` rate, widened to `f64` as the export does.
///
/// # Safety
/// `+0x74C + slot` must be a readable byte and the band index must stay inside
/// the four tables (the retail data guarantees this).
///
/// # Confidence
/// high - the four table addresses and the byte test are literal.
pub unsafe fn pick_white_bounce_rate_80b25eb0(actor: usize, mode: i32, slot: i32) -> f64 {
    let band = (DaEnWhiteBlock::at(actor).target_y() - crate::game::layouts::DBaseActor::at(actor as usize).pos().y()).abs() as i32;
    let band = band as usize;

    let value = if mode == 0 {
        if platform::read_u8(actor + slot as usize + 0x74C) == 0 {
            read_f32(crate::platform::rel(W110_FALL_A) + band * 4)
        } else {
            read_f32(crate::platform::rel(W110_FALL_SLOW) + band * 4)
        }
    } else if mode == 1 {
        read_f32(crate::platform::rel(W110_FALL_B) + band * 4)
    } else {
        read_f32(crate::platform::rel(W110_FALL_C) + band * 4)
    };

    value as f64
}

/// Flattens one player with the `0x279` effect and the `+0x3FC` blend.
///
/// The `0x279` effect is emitted at the *actor* position, then the `+0x3FC`
/// virtual of the *player* receives the rate from [`pick_white_bounce_rate_80b25eb0`] and the
/// player's `+0x10C` forward speed with the `1, 1` flags.
///
/// # Original
/// - Ghidra: `FUN_80b25f40` at `0x80B25F40` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25f40_FUN_80b25f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor; its position anchors the effect.
/// - `player` - the player that receives the blend.
/// - `mode` - table selector passed to [`pick_white_bounce_rate_80b25eb0`].
/// - `slot` - player index passed to [`pick_white_bounce_rate_80b25eb0`].
///
/// # Side effects
/// Emits one effect and calls the player's `+0x3FC` blend slot.
///
/// # Safety
/// Both objects must be live with valid `+0x060` vtables.
///
/// # Confidence
/// high - the effect block and the blend are literal. The `0x802DCD74` /
/// `0x802DCDC0` calls in the export are the compiler's `r27..r31`
/// save/restore fragments, so the two "result halves" it appears to return are
/// simply the incoming `r3` (actor) and `r4` (player) arguments.
pub unsafe fn launch_mounted_player_80b25f40(actor: usize, player: usize, mode: u32, slot: u32) {
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    call4(FN_80198C30, sound, 0x279, point.as_ptr() as u32, 0);

    let rate = pick_white_bounce_rate_80b25eb0(actor, mode as i32, slot as i32);
    let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
    let blend = platform::read_u32(vtable + 0x3FC) as usize;
    call6_f64x2(
        blend,
        rate,
        DBaseActor::at(player).forward_speed() as f64,
        player as u32,
        1,
        1,
        0,
    );
}

/// Bounces one player with the direct `0x80146D00` call.
///
/// # Original
/// - Ghidra: `FUN_80b25fe0` at `0x80B25FE0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25fe0_FUN_80b25fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `player` - the player being bounced.
/// - `mode` - table selector passed to [`pick_white_bounce_rate_80b25eb0`].
/// - `slot` - player index passed to [`pick_white_bounce_rate_80b25eb0`].
///
/// # Side effects
/// Calls `0x80146D00(rate, player.forward_speed, player, 1)`.
///
/// # Safety
/// The player must be live.
///
/// # Confidence
/// high - the four arguments and the rate lookup are literal.
pub unsafe fn bounce_white_player_80b25fe0(actor: usize, player: usize, mode: u32, slot: u32) {
    let rate = pick_white_bounce_rate_80b25eb0(actor, mode as i32, slot as i32);
    call4_f64x2(
        W110_FN_80146D00,
        rate,
        DBaseActor::at(player).forward_speed() as f64,
        player as u32,
        1,
    );
}

/// Flattens one player with the `0x278` effect and the `+0x3FC` blend.
///
/// # Original
/// - Ghidra: `FUN_80b26030` at `0x80B26030` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26030_FUN_80b26030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `player` - the player being flattened.
/// - `mode` - index into the five-word `0x80B32BB0` rate table, masked to a
///   byte.
///
/// # Side effects
/// Emits one effect and calls the player's `+0x3FC` blend slot with the
/// `1, 2` flags.
///
/// # Safety
/// The player and the effect manager must be live.
///
/// # Confidence
/// high - the effect id, the masked table index and the virtual slot are
/// literal.
pub unsafe fn launch_white_player_80b26030(actor: usize, player: usize, mode: u32) {
    let sound = platform::read_u32(DAT_80429D60);
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    call4(FN_80198C30, sound, 0x278, point.as_ptr() as u32, 0);

    let rate = read_f32(crate::platform::rel(W110_FLATTEN_RATE) + (mode & 0xFF) as usize * 4);
    let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
    let blend = platform::read_u32(vtable + 0x3FC) as usize;
    call6_f64x2(
        blend,
        rate as f64,
        DBaseActor::at(player).forward_speed() as f64,
        player as u32,
        1,
        2,
        0,
    );
}

/// Per-player pass that arms new contacts, then bounces or flattens them.
///
/// For each of four slots the body requires the "candidate" bit at `+0x735`
/// to be set and the "done" bit at `+0x734` to be clear, and the record state
/// at `+0x748` to be 0. It then classifies the player (`1`/`2` from the
/// `+0x72F` branch, `3` from `+0x730`), raises the `0x278` effect and finally
/// either bounces (when `+0x736` and the mode allow it), flattens (the normal
/// path, which also latches `+0x74C` and starts the `9`-frame timer at
/// `+0x73C`), or flattens with the `0x279` variant.
///
/// # Original
/// - Ghidra: `FUN_80b260d0` at `0x80B260D0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b260d0_FUN_80b260d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Emits effects, writes the per-player record bytes and the `+0x73C` timer.
///
/// # Safety
/// The actor and every resolved player must be live.
///
/// # Confidence
/// high - every mask test and store is literal. The export prints the function
/// as `void` because its `0x802DCD5C` prologue is only the `r21..r31` save
/// fragment; the actor is the incoming `r3`, as its sole caller
/// (`0x80B26A10`) passes it.
pub unsafe fn launch_contact_players_80b260d0(actor: usize) {
    // The helpers are Rust bodies whose player calls keep stack addresses:
    // `in_frame` runs their guest calls one original frame lower.
    let mut index = 0usize;

    while index < 4 {
        let bit = 1u8.wrapping_shl(index as u32);
        if (DaEnWhiteBlock::at(actor).candidate_mask() & bit) != 0
            && (DaEnWhiteBlock::at(actor).done_mask() & bit) == 0
        {
            let slot = actor + index;
            if DaEnWhiteBlockSlot::at(slot as usize).unk_748() == 0 {
                let mut kind = 0u8;
                let mut player = 0usize;

                if (DaEnWhiteBlock::at(actor).contact_primary_mask() & bit) != 0 {
                    player = call1(FN_8005F900, index as u32) as usize;
                    kind = 1;
                    if player != 0 && call1(FN_80056BD0, player as u32) != 0 {
                        kind = 2;
                    }
                }
                if (DaEnWhiteBlock::at(actor).contact_secondary_mask() & bit) != 0 {
                    player = call1(FN_8005FA60, index as u32) as usize;
                    kind = 3;
                }

                if player != 0 {
                    if kind == 0 {
                        kind = 1;
                    }

                    let sound = platform::read_u32(DAT_80429D60);
                    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
                    call2(FN_8006A4B0, point.as_mut_ptr() as u32, (actor + DBaseActor::OFFSET_POS) as u32);
                    call4(FN_80198C30, sound, 0x278, point.as_ptr() as u32, 0);

                    let mode = kind.wrapping_sub(1);
                    let bounce = mode < 2 && (DaEnWhiteBlock::at(actor).bounce_ability_mask() & bit) != 0;

                    if bounce {
                        platform::in_frame(crate::platform::rel(0x80B2_5FE0u32), || bounce_white_player_80b25fe0(actor, player, mode as u32, index as u32));
                        DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(2);
                    } else if (DaEnWhiteBlock::at(actor).mounted_mask() & bit) == 0 {
                        platform::in_frame(crate::platform::rel(0x80B2_6030u32), || launch_white_player_80b26030(actor, player, mode as u32));
                        DaEnWhiteBlockSlot::at(slot as usize).set_unk_744(kind);
                        DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(1);
                        DaEnWhiteBlockSlot::at(slot as usize).set_unk_74c(1);
                        DaEnWhiteBlock::at(actor).set_flatten_timer(9);
                    } else {
                        platform::in_frame(crate::platform::rel(0x80B2_5F40u32), || launch_mounted_player_80b25f40(actor, player, mode as u32, index as u32));
                        DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(2);
                    }
                }
            }
        }
        index += 1;
    }
}

/// Second per-player pass: the classification of [`launch_contact_players_80b260d0`] read from the arm
/// masks `+0x72D`/`+0x72E` instead of `+0x72F`/`+0x730`, without the candidate/done
/// mask and without the effect or timer.
///
/// # Original
/// - Ghidra: `FUN_80b26280` at `0x80B26280` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26280_FUN_80b26280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Bounces or flattens up to four players and writes the record bytes.
///
/// # Safety
/// The actor and every resolved player must be live.
///
/// # Confidence
/// high - every mask test and store is literal. As in [`launch_contact_players_80b260d0`], the
/// actor is the incoming `r3` and the `0x802DCD6C` call is the `r25..r31` save
/// fragment.
pub unsafe fn launch_armed_players_80b26280(actor: usize) {
    let mut index = 0usize;

    while index < 4 {
        let bit = 1u8.wrapping_shl(index as u32);
        let slot = actor + index;
        let mut kind = 0u8;
        let mut player = 0usize;

        if (DaEnWhiteBlock::at(actor).arm_primary_mask() & bit) != 0 {
            player = call1(FN_8005F900, index as u32) as usize;
            kind = 1;
            if player != 0 && call1(FN_80056BD0, player as u32) != 0 {
                kind = 2;
            }
        }
        if (DaEnWhiteBlock::at(actor).arm_secondary_mask() & bit) != 0 {
            player = call1(FN_8005FA60, index as u32) as usize;
            kind = 3;
        }

        if player != 0 {
            if kind == 0 {
                kind = 1;
            }
            let mode = kind.wrapping_sub(1);
            let bounce = mode < 2 && (DaEnWhiteBlock::at(actor).bounce_ability_mask() & bit) != 0;

            if bounce {
                crate::platform::in_frame(crate::platform::rel(0x80B2_5FE0u32), || {
                    bounce_white_player_80b25fe0(actor, player, mode as u32, index as u32)
                });
                DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(2);
            } else if (DaEnWhiteBlock::at(actor).mounted_mask() & bit) == 0 {
                crate::platform::in_frame(crate::platform::rel(0x80B2_6030u32), || {
                    launch_white_player_80b26030(actor, player, mode as u32)
                });
                DaEnWhiteBlockSlot::at(slot as usize).set_unk_744(kind);
                DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(1);
            } else {
                crate::platform::call4(
                    crate::platform::rel(0x80B2_5F40usize),
                    actor as u32,
                    player as u32,
                    mode as u32,
                    index as u32,
                );
                DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(2);
            }
        }
        index += 1;
    }
}

/// Retires armed slots once the player has landed on the platform.
///
/// For each of four slots whose record is in state `1` and whose `+0x732` bit
/// is set, the body resolves the player (id `3` uses `0x8005FA60`, every other
/// id `0x8005F900`) and, unless the `+0x74C` "held" byte keeps it, runs the
/// `0x279` flatten variant (`launch_mounted_player_80b25f40`) and moves the record to state `2`.
///
/// # Original
/// - Ghidra: `FUN_80b263e0` at `0x80B263E0` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b263e0_FUN_80b263e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `allow` - non-zero lets a `+0x74C` "held" slot keep its record.
///
/// # Side effects
/// Emits the `0x279` effect and writes `+0x748`.
///
/// # Safety
/// The actor and every resolved player must be live.
///
/// # Confidence
/// high - the loop and the stores are literal. The `0x802DCD70` call in the
/// export is the compiler's `r26..r31` save fragment; its apparent 64-bit
/// result is the incoming `r3` (actor) and `r4` (`allow`) arguments.
pub unsafe fn retire_white_slots_80b263e0(actor: usize, allow: u32) {
    // The helpers are Rust bodies whose player calls keep stack addresses:
    // `in_frame` runs their guest calls one original frame lower.
    let mut index = 0usize;

    while index < 4 {
        let bit = 1u8.wrapping_shl(index as u32);
        let slot = actor + index;

        if DaEnWhiteBlockSlot::at(slot as usize).unk_748() == 1
            && (DaEnWhiteBlock::at(actor).mounted_mask() & bit) != 0
        {
            let player = if DaEnWhiteBlockSlot::at(slot as usize).unk_744() == 3 {
                call1(FN_8005FA60, index as u32)
            } else {
                call1(FN_8005F900, index as u32)
            } as usize;

            if player != 0 {
                let held = allow != 0 && DaEnWhiteBlockSlot::at(slot as usize).unk_74c() != 0;
                if !held {
                    let mode = (DaEnWhiteBlockSlot::at(slot as usize).unk_744()).wrapping_sub(1);
                    platform::in_frame(crate::platform::rel(0x80B2_5F40u32), || launch_mounted_player_80b25f40(actor, player, mode as u32, index as u32));
                    DaEnWhiteBlockSlot::at(slot as usize).set_unk_748(2);
                }
            }
        }
        index += 1;
    }
}

/// Bounces players armed through `+0x72D` once their mounted state matches.
///
/// For each of four slots the `+0x72D` bit selects the player through
/// `0x8005F900`. When that player is present, has no `0x2B` ability,
/// satisfies `0x8005E780` on `player + 0xEA4` and its record is not already in
/// state `2`, the slot is bounced through [`bounce_white_player_80b25fe0`] and moved to state
/// `2`.
///
/// # Original
/// - Ghidra: `FUN_80b264c0` at `0x80B264C0` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b264c0_FUN_80b264c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the `_restgpr_25` epilogue call (`0x802DCDB8`); the image reads
///   the actor from the incoming `r3` (`mr r25,r3`) and has no return value.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Calls the bounce helper and writes `+0x748`.
///
/// # Safety
/// The actor and every resolved player must be live.
///
/// # Confidence
/// medium - the three-part condition and the store are literal; the two
/// `0x8005Exxx` queries are named from this single call site. The actor is the
/// incoming `r3`, as its caller `0x80B26A10` passes it.
pub unsafe fn bounce_armed_white_players_80b264c0(actor: usize) {
    let mut index = 0usize;

    while index < 4 {
        let bit = 1u8.wrapping_shl(index as u32);
        let mut player = 0u32;
        let mut kind = 0u32;

        if (DaEnWhiteBlock::at(actor).arm_primary_mask() & bit) != 0 {
            player = call1(FN_8005F900, index as u32);
            kind = 1;
            if player != 0 && call1(FN_80056BD0, player as u32) != 0 {
                kind = 2;
            }
        }

        if player != 0
            && call2(FN_80056CF0, player, 0x2B) == 0
            && call1(W110_FN_8005E780, player + 0xEA4) != 0
            && platform::read_u8(actor + index + 0x748) != 2
        {
            crate::platform::in_frame(crate::platform::rel(0x80B2_5FE0u32), || bounce_white_player_80b25fe0(actor, player as usize, kind, index as u32));
            platform::write_u8(actor + index + 0x748, 2);
        }
        index += 1;
    }
}

/// Enters the `0x80B7982C` state unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80b265a0` at `0x80B265A0` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b265a0_FUN_80b265a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the controller actor.
///
/// # Side effects
/// Calls the `+0xD4` class-vtable slot with `(this, 0x80B7982C)`.
///
/// # Safety
/// The `+0x60` class vtable must be live.
///
/// # Confidence
/// high - the single register pair and the tail call are literal.
pub unsafe fn call_virtual_slot_d4_with_state_80b265a0(this: usize) {
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let _ = call2(
        platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        this as u32,
        crate::platform::rel(W129_TOKEN_80B7982C),
    );
}

/// Mirrors the four `+0x74C` flags into the `+0x748` byte array.
///
/// # Original
/// - Ghidra: `FUN_80b265c0` at `0x80B265C0` (84 bytes)
/// - Symbol: `daEnWhiteBlock_c::FUN_80AC9260()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b265c0_FUN_80b265c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the controller actor; `+0x73C` must be `1` for the mirror to
///   run.
///
/// # Side effects
/// Writes `2` at `+0x748`/`+0x749`/`+0x74A`/`+0x74B` for each non-zero
/// `+0x74C`/`+0x74D`/`+0x74E`/`+0x74F` byte respectively.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the guard, the four compares and the four stores are literal.
pub unsafe fn da_en_white_block_fun_80_ac9260(this: usize) {
    if DaEnWhiteBlock::at(this).flatten_timer() != 1 {
        return;
    }
    if DaEnWhiteBlock::at(this).slot_held() != 0 {
        DaEnWhiteBlock::at(this).set_slot_state(2);
    }
    if DaEnWhiteBlock::at(this).unk_74d() != 0 {
        DaEnWhiteBlock::at(this).set_unk_749(2);
    }
    if DaEnWhiteBlock::at(this).unk_74e() != 0 {
        DaEnWhiteBlock::at(this).set_unk_74a(2);
    }
    if DaEnWhiteBlock::at(this).unk_74f() == 0 {
        return;
    }
    DaEnWhiteBlock::at(this).set_unk_74b(2);
}

/// Snaps the actor onto a higher stored position.
///
/// # Original
/// - Ghidra: `FUN_80b26620` at `0x80B26620` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26620_FUN_80b26620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x720`/`+0x724` hold the target position words.
///
/// # Returns
/// `1` when the actor was raised, `0` when it was already above the target.
///
/// # Side effects
/// Copies `+0x720` to `+0xAC`; when `+0xB0 <= +0x724`, also copies `+0x724`
/// over `+0xB0` and writes the shared `1.0` word at `+0xDC`/`+0xE0`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the word copies, the compare direction and the two-result contract
/// are literal.
pub unsafe fn snap_white_block_up_80b26620(this: usize) -> u32 {
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(DaEnWhiteBlock::at(this).target_x().to_bits()));
    if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= DaEnWhiteBlock::at(this).target_y() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(DaEnWhiteBlock::at(this).target_y());
        let one = platform::read_u32(crate::platform::rel(W129_DAT_80B32A9C));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(one));
        return 1;
    }
    0
}

/// Raises the actor and, on success, enters `0x80B7982C`.
///
/// # Original
/// - Ghidra: `FUN_80b26660` at `0x80B26660` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26660_FUN_80b26660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// [`snap_white_block_up_80b26620`] followed by [`call_virtual_slot_d4_with_state_80b265a0`] when the clamp fired.
///
/// # Safety
/// The `+0x60` class vtable must be live when the clamp fires.
///
/// # Confidence
/// high - the conditional tail call is the whole body.
pub unsafe fn clamp_white_block_and_continue_80b26660(this: usize) {
    if call1(crate::platform::rel(W129_FN_80B26620), this as u32) != 0 {
        call1(crate::platform::rel(W129_FN_80B265A0), this as u32);
    }
}

/// Snaps the actor onto a lower stored position.
///
/// # Original
/// - Ghidra: `FUN_80b266a0` at `0x80B266A0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b266a0_FUN_80b266a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x720`/`+0x724` hold the target position words.
///
/// # Returns
/// `1` when the actor was lowered, `0` otherwise.
///
/// # Side effects
/// Copies `+0x720` to `+0xAC`; when `+0x724 <= +0xB0`, also copies `+0x724`
/// over `+0xB0` and writes the shared `1.0` word at `+0xDC`/`+0xE0`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the mirrored compare of [`snap_white_block_up_80b26620`] is literal.
pub unsafe fn snap_white_block_down_80b266a0(this: usize) -> u32 {
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(DaEnWhiteBlock::at(this).target_x().to_bits()));
    if DaEnWhiteBlock::at(this).target_y() <= crate::game::layouts::DBaseActor::at(this as usize).pos().y() {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(DaEnWhiteBlock::at(this).target_y());
        let one = platform::read_u32(crate::platform::rel(W129_DAT_80B32A9C));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(one));
        return 1;
    }
    0
}

/// Lowers the actor and, on success, enters `0x80B798F0`.
///
/// # Original
/// - Ghidra: `FUN_80b266e0` at `0x80B266E0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b266e0_FUN_80b266e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// [`snap_white_block_down_80b266a0`] followed by the `+0xD4` class-vtable call with
/// `(this, 0x80B798F0)` when the clamp fired.
///
/// # Safety
/// The `+0x60` class vtable must be live when the clamp fires.
///
/// # Confidence
/// high - the conditional vtable call is the whole body.
pub unsafe fn clamp_white_block_and_switch_80b266e0(this: usize) {
    if call1(crate::platform::rel(W129_FN_80B266A0), this as u32) != 0 {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W129_TOKEN_80B798F0),
        );
    }
}

/// Per-frame group of the `+0x750` timer actor.
///
/// # Original
/// - Ghidra: `FUN_80b26a10` at `0x80B26A10` (168 bytes)
/// - Symbol: `daEnWhiteBlock_c::executeState_DownWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26a10_FUN_80b26a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the controller actor; `+0x750` is its countdown.
///
/// # Side effects
/// Decrements `+0x750`, runs the four sibling steps, and when the countdown
/// reaches zero clears the `+0x738`/`+0x732`/`+0x72F`/`+0x730`/`+0x736`
/// bytes and enters `0x80B7982C`; finally dispatches `+0x72C`.
///
/// # Safety
/// The `+0x60` class vtable and the four sibling steps must be callable.
///
/// # Confidence
/// high - the decrement guard, the four calls, the five byte clears and the
/// final dispatch are literal.
pub unsafe fn execute_state_down_wait(this: usize) {
    if DaEnWhiteBlock::at(this).countdown() != 0 {
        let value = DaEnWhiteBlock::at(this).countdown().wrapping_sub(1);
        DaEnWhiteBlock::at(this).set_countdown(value);
    }
    call1(crate::platform::rel(W129_FN_80B265C0), this as u32);
    call1(crate::platform::rel(W129_FN_80B25E20), this as u32);
    call2(crate::platform::rel(W129_FN_80B263E0), this as u32, 1);
    call1(crate::platform::rel(W129_FN_80B264C0), this as u32);
    if DaEnWhiteBlock::at(this).countdown() == 0 {
        DaEnWhiteBlock::at(this).set_unk_738(0);
        DaEnWhiteBlock::at(this).set_mounted_mask(0);
        DaEnWhiteBlock::at(this).set_contact_primary_mask(0);
        DaEnWhiteBlock::at(this).set_contact_secondary_mask(0);
        DaEnWhiteBlock::at(this).set_bounce_ability_mask(0);
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            crate::platform::rel(W129_TOKEN_80B7982C),
        );
    }
    call1(crate::platform::rel(W129_FN_80B25D90), this as u32);
}


/// Deleting destructor of the first `0x80B26ED0` state skeleton.
///
/// The usual guard: `0x8015F800(object, 0)` and, for a positive mode,
/// `0x802B9280(object)`.
///
/// # Original
/// - Ghidra: `FUN_80b26ed0` at `0x80B26ED0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26ed0_FUN_80b26ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn delete_white_state_80b26ed0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second deleting destructor of the `0x80B26ED0` state skeleton.
///
/// Byte-identical to [`delete_white_state_80b26ed0`]; the 92-byte size is padding.
///
/// # Original
/// - Ghidra: `FUN_80b26f30` at `0x80B26F30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26f30_FUN_80b26f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: the descriptor object being destroyed; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `state`, unchanged.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - same literal guard/call pair as [`delete_white_state_80b26ed0`].
pub unsafe fn delete_white_state_80b26f30(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the fixed state descriptor `0x80352A74`.
///
/// # Original
/// - Ghidra: `FUN_80b26f90` at `0x80B26F90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26f90_FUN_80b26f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352A74`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80352a74_80b26f90() -> u32 {
    0x8035_2A74
}

/// Returns the fixed state descriptor `0x80352A34`.
///
/// The second producer of the same skeleton, four words below
/// [`return_data_80352a74_80b26f90`]'s record; both are shared base-class descriptors.
///
/// # Original
/// - Ghidra: `FUN_80b26fa0` at `0x80B26FA0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b26fa0_FUN_80b26fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80352A34`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80352a34_80b26fa0() -> u32 {
    0x8035_2A34
}

/// Walks the `+0x30` owner chain and returns the object that stops it.
///
/// Identical to [`piranha_plant_water_find_chain_node_80b24960`]: five unrolled `+0xC` owner tests followed by
/// a recursive step.
///
/// # Original
/// - Ghidra: `FUN_80b27090` at `0x80B27090` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27090_FUN_80b27090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: first object of the chain.
///
/// # Returns
/// The first object whose owner's `+0xC` predicate reports non-zero, or the recursive
/// result.
///
/// # Side effects
/// Invokes the `+0xC` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must stay valid until the walk leaves it.
///
/// # Confidence
/// medium - the steps and the recursion are literal; the `+0xC` slot's
/// argument is `// inferred:` from the live `r3`.
pub unsafe fn find_parent_chain_stop_80b27090(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = DaEnWhiteBlockCurrent::at(current as usize).unk_30() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3 with no printed
        // argument.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = DaEnWhiteBlockCurrent::at(current as usize).unk_30() as usize;
        step += 1;
    }
    crate::platform::in_frame(crate::platform::rel(0x80B2_7090u32), || find_parent_chain_stop_80b27090(current))
}

/// Compares the object's `:`-suffixed name with a candidate name.
///
/// Same body as [`s_f_state_id_da_en_water_pakkun_is_same_name`]: `0x802E1C40` finds the `:` separator in both
/// strings and `0x802E1AB4` compares the suffixes.
///
/// # Original
/// - Ghidra: `FUN_80b27170` at `0x80B27170` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27170_FUN_80b27170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object whose `+0x20` vtable slot supplies its name.
/// - `name`: candidate `char*`.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// Two vtable/string calls; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and the object's vtable valid.
///
/// # Confidence
/// medium - the shape is literal; the two `main.dol` callees are named only by
/// their role.
pub unsafe fn compare_name_suffix_80b27170(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A);
    if colon != 0 {
        suffix = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let colon = call2(FN_802E1C40, own as u32, 0x3A);

    call2(FN_802E1AB4, colon.wrapping_add(1), suffix as u32) == 0
}

/// First argument-swapping forwarder of the `0x80B26ED0` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80b27230` at `0x80B27230` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27230_FUN_80b27230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target and the words' roles are not
/// established.
pub unsafe fn call_interface_slot_18_80b27230(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second argument-swapping forwarder, identical to [`call_interface_slot_18_80b27230`].
///
/// # Original
/// - Ghidra: `FUN_80b27260` at `0x80B27260` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b27260_FUN_80b27260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80b27230`]; only the address differs.
pub unsafe fn call_interface_slot_24_80b27260(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Returns the fixed state descriptor `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80b25650` at `0x80B25650` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25650_FUN_80b25650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn return_data_80377a04_80b25650() -> u32 {
    0x8037_7A04
}

/// Rebuilds the `block_jump` matrix from the actor position and angles.
///
/// The position is rotated by the three `u16` angles (`0x80064AF0`), lifted by
/// `8.0`, turned into a matrix at `+0x7C`, then split into the pitch, yaw and
/// roll components. The matrix and the `+0xDC` scale vector are copied into
/// the `+0x6B8` model record and committed.
///
/// # Original
/// - Ghidra: `FUN_80b25830` at `0x80B25830` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25830_FUN_80b25830.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the `+0x6B8` model record.
///
/// # Safety
/// The actor and its `+0x6B8` holder must be live.
///
/// # Confidence
/// high - the position/angle copy, the `8.0` lift and every call are literal.
pub unsafe fn rebuild_jump_matrix_80b25830(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_ptr() as u32,
        1,
    );
    call4_f64x3(
        FN_801C0BD0,
        position[0] as f64,
        (read_f32(crate::platform::rel(W110_PLACE_LIFT)) + position[1]) as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut pitch = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().y() as u16, 0u16]);
    call2(FN_8016EDD0, (actor + DBaseActor::OFFSET_MATRIX) as u32, pitch.as_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().x() as u16, 0u16]);
    call2(FN_8016ECB0, (actor + DBaseActor::OFFSET_MATRIX) as u32, yaw.as_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().z() as u16, 0u16]);
    call2(FN_8016EEF0, (actor + DBaseActor::OFFSET_MATRIX) as u32, roll.as_ptr() as u32);

    call2(FN_8016A170, (actor + 0x6B8) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (actor + 0x6B8) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (actor + 0x6B8) as u32, 0);
    invoke_slot(actor + 0x6B8, 0x14);
    1
}

/// Resets the `block_jump` object at `+0x534`.
///
/// # Original
/// - Ghidra: `FUN_80b25930` at `0x80B25930` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25930_FUN_80b25930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls `0x8007F950` on the `+0x534` object.
///
/// # Safety
/// The `+0x534` object must be live.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn forward_to_d_bg_ctr_release_80b25930(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x534) as u32);
    1
}

/// Binds `g3d/block_jump.brres` and the variant's `block_jumpA..` clip to a
/// `block_jump` actor.
///
/// The variant at `+0x740` selects one entry of the four-pointer table at
/// `0x80B6D1E8`; the resulting model goes to `+0x6B4`, the record to `+0x6B8`.
///
/// # Original
/// - Ghidra: `FUN_80b25960` at `0x80B25960` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25960_FUN_80b25960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
///
/// # Side effects
/// Loads an archive and writes `+0x6B4`, `+0x6B8`.
///
/// # Safety
/// The actor must be live and `+0x740` must be in `0..4`.
///
/// # Confidence
/// high - the table index and both binders are literal.
pub unsafe fn bind_jump_model_80b25960(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(W110_BLOCK_NAME) as u32,
        crate::platform::rel(W110_BLOCK_BRRES) as u32,
    );
    DaEnWhiteBlock::at(actor).set_model(model);

    let variant = DaEnWhiteBlock::at(actor).variant();
    let clip = crate::game::layouts::W110BlockClipsRecord::at(crate::platform::rel(W110_BLOCK_CLIPS)).entry(variant as usize);
    let mut node = crate::platform::GuestLocal::new( [0u32; 8]);
    node[0] = call2(FN_80239E30, (actor + DaEnWhiteBlock::OFFSET_MODEL) as u32, clip);

    call6(
        FN_80169D90,
        (actor + 0x6B8) as u32,
        node.as_mut_ptr() as u32,
        (actor + 0x698) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x6B8) as u32);
    call1(FN_800690E0, (actor + 0x698) as u32);
}

/// Arms one player on a `block_jump` platform.
///
/// The `+0x38C` character id selects the branch. Id `2` sets the bits at
/// `+0x72E`, `+0x730` and `+0x734`; any other id sets `+0x72D`, `+0x72F` and
/// `+0x734`. Both branches then probe the player's ability handle with ids
/// `0x1C` and `0x2B` and set the `+0x731`/`+0x736` flags accordingly. The
/// handle is released at the end of the `mode == 1` path.
///
/// # Original
/// - Ghidra: `FUN_80b25a20` at `0x80B25A20` (640 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25a20_FUN_80b25a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `player` - the player object being armed.
/// - `mode` - `1` arms the ability bits, other values only record the id.
///
/// # Side effects
/// Writes `+0x72C`, `+0x739` and up to five mask bytes, and calls the player
/// ability queries `0x80056CF0`/`0x800568F0`.
///
/// # Safety
/// The actor and player must be live with valid vtables.
///
/// # Confidence
/// high - the id branch, every mask offset and the two probes are literal.
pub unsafe fn arm_jump_player_80b25a20(actor: usize, player: usize, mode: u32) {
    DaEnWhiteBlock::at(actor).set_state(mode as u8);
    DaEnWhiteBlock::at(actor).set_player_index(platform::read_u8(w110_player_index(player)));

    if mode != 1 {
        return;
    }

    // observed: the export reloads the index pointer before every mask write;
    // the getter has no side effects, so one read of each byte is equivalent.
    let secondary = DActor::at(player).kind() == 2;
    let index = || platform::read_u8(w110_player_index(player)) as i8 as i32 as u32;
    let bit = || 1u8.checked_shl(index() & 63).unwrap_or(0);
    let handle: u32;

    if secondary {
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_arm_secondary_mask(DaEnWhiteBlock::at(actor).arm_secondary_mask() | mask);
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_contact_secondary_mask(DaEnWhiteBlock::at(actor).contact_secondary_mask() | mask);
        let mask = bit();
        DaEnWhiteBlock::at(actor).set_done_mask(DaEnWhiteBlock::at(actor).done_mask() | mask);
        handle = call1(FN_8005FA60, index());
    } else {
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_arm_primary_mask(DaEnWhiteBlock::at(actor).arm_primary_mask() | mask);
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_contact_primary_mask(DaEnWhiteBlock::at(actor).contact_primary_mask() | mask);
        let mask = bit();
        DaEnWhiteBlock::at(actor).set_done_mask(DaEnWhiteBlock::at(actor).done_mask() | mask);
        handle = call1(FN_8005F900, index());
    }

    if call2(FN_80056CF0, handle, 0x1C) != 0 {
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_ability_1c_mask(DaEnWhiteBlock::at(actor).ability_1c_mask() | mask);
    }
    if call2(FN_80056CF0, handle, 0x2B) != 0 {
        let mask = bit();
        DaEnWhiteBlock::at(actor)
            .set_bounce_ability_mask(DaEnWhiteBlock::at(actor).bounce_ability_mask() | mask);
    }
    call1(W110_FN_800568F0, handle);
}

/// `block_jump` child-added callback: arms the slot when the child is a player
/// (`+0x38C` is 1 or 2), then forwards to the base handler.
///
/// # Original
/// - Ghidra: `FUN_80b25ca0` at `0x80B25CA0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25ca0_FUN_80b25ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `child` - the object that was added.
///
/// # Side effects
/// May arm a player slot and then calls `0x80020910`.
///
/// # Safety
/// `child` must be a live object with a readable `+0x38C` byte.
///
/// # Confidence
/// high - the two-id guard and the forwarding call are literal.
pub unsafe fn arm_jump_on_child_80b25ca0(actor: usize, child: usize) {
    let id = DActor::at(child).kind();
    if id == 1 || id == 2 {
        crate::platform::call3(
            crate::platform::rel(0x80B2_5A20usize),
            actor as u32,
            child as u32,
            1,
        );
    }
    call2(W110_FN_80020910, actor as u32, child as u32);
}

/// `block_jump` child-removed callback: records the departing player's index
/// and arms mode `2`.
///
/// # Original
/// - Ghidra: `FUN_80b25d10` at `0x80B25D10` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25d10_FUN_80b25d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `block_jump` actor.
/// - `child` - the object that was removed.
///
/// # Side effects
/// Writes `+0x38D`, `+0x67F` and the mode/mask bytes through [`arm_jump_player_80b25a20`].
///
/// # Safety
/// `child` must be a live object with a readable `+0x38C` byte.
///
/// # Confidence
/// high - the guard and the four stores are literal.
pub unsafe fn record_jump_departure_80b25d10(actor: usize, child: usize) {
    let id = DActor::at(child).kind();
    if id == 1 || id == 2 {
        DActor::at(actor).set_owner_player((platform::read_u8(w110_player_index(child))) as i8);
        DaEnWhiteBlock::at(actor).set_unk_67f(1);
        platform::in_frame(crate::platform::rel(0x80B2_5A20u32), || arm_jump_player_80b25a20(actor, child, 2));
    }
}

/// Dispatches the `+0x72C` state byte to one of two state tokens.
///
/// # Original
/// - Ghidra: `FUN_80b25d90` at `0x80B25D90` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25d90_FUN_80b25d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the controller actor; `+0x72C` is its state byte.
///
/// # Side effects
/// Enters `0x80352A34` for state `2`, `0x80352A74` for state `1`, and does
/// nothing for any other value.
///
/// # Safety
/// The `+0x60` class vtable must be live.
///
/// # Confidence
/// high - the two compares and the two tail calls are the whole body; the
/// "unrecovered jumptable" warning is Ghidra refusing to fold a tail call.
pub unsafe fn dispatch_white_state_80b25d90(this: usize) {
    if DaEnWhiteBlock::at(this).state() == 2 {
        let vtable = platform::read_u32(this + DBase::OFFSET_VPTR) as usize;
        let _ = call2(
            platform::read_u32(vtable + 0xD4) as usize,
            this as u32,
            W129_TOKEN_80352A34,
        );
        return;
    }
    if DaEnWhiteBlock::at(this).state() != 1 {
        return;
    }
    let vtable = platform::read_u32(this + DBase::OFFSET_VPTR) as usize;
    let _ = call2(
        platform::read_u32(vtable + 0xD4) as usize,
        this as u32,
        W129_TOKEN_80352A74,
    );
}
