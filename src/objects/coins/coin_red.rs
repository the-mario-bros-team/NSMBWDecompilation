//! `daEnRedcoin_c`: 4 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Scans the four players and selects the red-coin item they should receive.
///
/// For each slot the body clears the active flag at `+0x67C`, then accepts a
/// live player that is active in `0x80429CA8`, is not shielded
/// (`0x80056CF0(player, 0x53) == 0`) and passes the class-vtable test at
/// `+0xE0`. Accepted players get flag `1` and an item id: `7` when the stage
/// at player `+0x1090` is in `2..=6`, otherwise the word selected by the
/// actor's `+0x66C` variant from the four-entry table at `0x80B31328`.
///
/// # Original
/// - Ghidra: `FUN_80af15b0` at `0x80AF15B0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af15b0_FUN_80af15b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the image reads the owner from
///   the incoming `r3` (`mr r30,r3`).
///
/// # Arguments
/// * `owner` - red-coin actor; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four flag words at `+0x67C` and the four item ids at `+0x68C`.
///
/// # Safety
/// `owner`, the player objects and their `+0x60` vtables must be valid.
///
/// # Confidence
/// medium - the masks, the stage window, the table index and the two arrays
/// are literal; the meaning of the item ids is inferred from the drop path.
pub unsafe fn fn_80af15b0(owner: usize) {
    for index in 0..4usize {
        platform::write_u32(owner + 0x67C + index * 4, 0);

        let player = call1(FN_8005F900, index as u32);
        if player == 0 {
            continue;
        }
        if (platform::read_u32(DAT_80429CA8) & (1u32 << index)) == 0 {
            continue;
        }
        if call2(FN_80056CF0, player, 0x53) != 0 {
            continue;
        }
        let player_vtable = platform::read_u32(player as usize + 0x60) as usize;
        if call1(platform::read_u32(player_vtable + 0xE0) as usize, player) != 0 {
            continue;
        }

        platform::write_u32(owner + 0x67C + index * 4, 1);
        let stage = platform::read_u32(player as usize + 0x1090);
        let item = if stage.wrapping_sub(2) < 5 {
            7
        } else {
            platform::read_u32(
                crate::platform::rel(0x80B3_1328) + platform::read_u32(owner + 0x66C) as usize * 16,
            )
        };
        platform::write_u32(owner + 0x68C + index * 4, item);
    }
}

/// Re-tests the collection box after the frame step and re-arms the actor.
///
/// When [`fn_80af1200`] returns `0` and neither mask word at the player-mask
/// table `0x8042A078` intersects the actor's `+0x35C`/`+0x358` words, the body
/// sets `+0x69C = 4`, clears `+0x674` and switches to the `0x80B778D0` state
/// record.
///
/// # Original
/// - Ghidra: `FUN_80af18b0` at `0x80AF18B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af18b0_FUN_80af18b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-coin actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x69C`, `+0x674` and the class state record.
///
/// # Safety
/// The mask table pointer and the class vtable must be valid.
///
/// # Confidence
/// high - both mask tests, the two stores and the state record are literal.
pub unsafe fn fn_80af18b0(actor: usize) {
    if fn_80af1200(actor) == 0 {
        let mask_table = platform::read_u32(DAT_8042A078) as usize;
        if (platform::read_u32(mask_table + 4) & platform::read_u32(actor + 0x35C)) == 0
            && (platform::read_u32(mask_table) & platform::read_u32(actor + 0x358)) == 0
        {
            platform::write_u8(actor + 0x69C, 4);
            platform::write_u16(actor + 0x674, 0);
            let class_vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
            call2(
                platform::read_u32(class_vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_78D0),
            );
        }
    }
}

/// Landing timer of the red-coin actor.
///
/// Phase `0` waits until the vertical speed at `+0xEC` reaches `-1.5`
/// (`0x80B31348`), then arms an eight-frame countdown and moves to phase `1`.
/// Phase `1` runs the countdown and then either (animation index `8`) clears
/// the collecting player's mask bit through `0x800E4470`/`0x802DD1EC` and
/// moves to phase `2` with a `0x14`-frame countdown, or calls `0x80162510`.
/// Any later phase counts down and then plays sound `0xBA`, runs the
/// `0x80AF16A0` landing helper and calls `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_80af19b0` at `0x80AF19B0` (404 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af19b0_FUN_80af19b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-coin actor with phase `+0x670`, countdown `+0x672` and
///   animation index `+0x676`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the phase/countdown pair, the player-mask words and the class state.
///
/// # Safety
/// The mask table must be valid; `0x80AF16A0` is a GQR-damaged export and is
/// called as an address.
///
/// # Confidence
/// medium - every branch, constant and call is literal; `0x80AF16A0` cannot
/// be reconstructed, and the mask helper `0x802DD1EC` returns a 64-bit clear
/// mask whose two halves clear the two table words.
pub unsafe fn fn_80af19b0(actor: usize) {
    let phase = platform::read_u16(actor + 0x670);
    if phase == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(0x80B3_1348)) {
            platform::write_u16(actor + 0x672, 8);
            platform::write_u16(actor + 0x670, 1);
        }
    } else if phase == 1 {
        let mut countdown = platform::read_u16(actor + 0x672);
        if countdown != 0 {
            countdown -= 1;
            platform::write_u16(actor + 0x672, countdown);
        }
        if countdown == 0 {
            if platform::read_u16(actor + 0x676) == 8 {
                let mask_table = platform::read_u32(DAT_8042A078) as usize;
                if (platform::read_u32(mask_table + 4) & platform::read_u32(actor + 0x35C)) != 0
                    || (platform::read_u32(mask_table) & platform::read_u32(actor + 0x358)) != 0
                {
                    let slot = call1(W73_FN_800E4470, mask_table as u32);
                    if slot != 0xFF {
                        let mask = call2_ret_u64(W73_FN_802DD1EC, 0, 1);
                        let low = mask as u32;
                        let high = (mask >> 32) as u32;
                        platform::write_u32(
                            mask_table + 4,
                            platform::read_u32(mask_table + 4) & !low,
                        );
                        platform::write_u32(mask_table, platform::read_u32(mask_table) & !high);
                        platform::write_u32(mask_table + (slot as usize + 0x122) * 4, 0);
                    }
                }
                platform::write_u16(actor + 0x670, 2);
                platform::write_u16(actor + 0x672, 0x14);
            } else {
                call1(FN_80162510, actor as u32);
            }
        }
    } else {
        let mut countdown = platform::read_u16(actor + 0x672);
        if countdown != 0 {
            countdown -= 1;
            platform::write_u16(actor + 0x672, countdown);
        }
        if countdown == 0 {
            call3(FN_80195380, platform::read_u32(DAT_8042A488), 0xBA, 1);
            // unknown: 0x80AF16A0 is a GQR/unaff export, not translated.
            call1(crate::platform::rel(0x80AF_16A0), actor as u32);
            call1(FN_80162510, actor as u32);
        }
    }
}

// --- 132b.10 `0x80AF16A0` four-player proximity effect spawn ---------------

/// Spawns effect `60` at a two-point record for every eligible player.
///
/// The four `+0x67C..+0x688` enable words are walked with a `+4` stride. A slot
/// is skipped when its word is zero, when `0x8005F900(slot)` returns null, when
/// the per-player bit `i` of the `0x80429CA8` byte is clear, when
/// `0x80056CF0(player, 83)` reports the state, or when the player's `+0xE0`
/// predicate reports "not eligible". The record is
/// `{ p.x, sceneHeight + 2.0, 0.0, p.x, p.y, p.z }` and the effect parameter is
/// `*(u32 *)(this + 0x68C) | (i << 16) | 0x2080`.
///
/// # Original
/// - Ghidra: `FUN_80af16a0` at `0x80AF16A0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af16a0_FUN_80af16a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0x67C` the four enable words, `+0x68C` the shared
///   effect parameter.
///
/// # Side effects
/// May call `0x80064610` up to four times, spawning effect `60`.
///
/// # Safety
/// The player slots, the player manager and `0x80429E00` must be live; the
/// `+0x60` vtable of every returned player is dereferenced.
///
/// # Confidence
/// high - the four-slot stride, the `1 << i` mask, the `(i << 16) | 0x2080`
/// parameter and the six-float record are literal.
pub unsafe fn fn_80af16a0(this: usize) {
    let lift = read_f32(crate::platform::rel(0x80B3_1338));
    let zero = read_f32(crate::platform::rel(0x80B3_12F8));

    for slot in 0..4usize {
        if platform::read_i32(this + slot * 4 + 0x67C) == 0 {
            continue;
        }
        let player = call1(FN_8005F900, slot as u32) as usize;
        if player == 0 {
            continue;
        }
        if platform::read_u8(0x8042_9CA8) & (1 << slot) == 0 {
            continue;
        }
        if call2(FN_80056CF0, player as u32, 83) != 0 {
            continue;
        }
        let player_vtable = platform::read_u32(player + 0x60) as usize;
        if call1(
            platform::read_u32(player_vtable + 0xE0) as usize,
            player as u32,
        ) != 0
        {
            continue;
        }

        let scene = platform::read_u32(0x8042_9E00) as usize;
        let mut record = crate::platform::GuestLocal::new( [0f32; 6]);
        record[0] = read_f32(player + 0xAC);
        record[1] = (read_f32(scene + 0x3C) as f64 + lift as f64) as f32;
        record[2] = zero;
        record[3] = read_f32(player + 0xAC);
        record[4] = read_f32(player + 0xB0);
        record[5] = read_f32(player + 0xB4);

        call5(
            FN_80064610,
            60,
            crate::game::layouts::DaEnRedcoin::at(this as usize).unk_68c() | ((slot as u32) << 16) | 0x2080,
            record.as_ptr() as u32,
            0,
            0,
        );
    }
}
