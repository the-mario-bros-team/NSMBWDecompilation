//! `daEnRedcoin_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80af0cf0ClassVtable};
use crate::game::layouts::{ActUnk80af0ef0};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DActorMultiState};
use crate::game::layouts::{DaEnRedcoin};
use crate::game::layouts::{DBgParameter, DaPlBase, FBase};
use crate::game::layouts::{DaEnRedcoinEventRecord};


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
/// - Symbol: `daEnRedcoin_c::selectItems()`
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
pub unsafe fn select_items(owner: usize) {
    for index in 0..4usize {
        crate::game::layouts::DaEnRedcoin::at(owner).set_arr_67c(index, 0);

        let player = call1(FN_8005F900, index as u32);
        if player == 0 {
            continue;
        }
        if (platform::read_u8(DAT_80429CA8) as u32 & (1u32 << index)) == 0 {
            continue;
        }
        if call2(FN_80056CF0, player, 0x53) != 0 {
            continue;
        }
        let player_vtable = platform::read_u32(player as usize + DBase::OFFSET_VPTR) as usize;
        if call1(DBaseActor::at(player_vtable).scale().y().to_bits() as usize, player) != 0 {
            continue;
        }

        crate::game::layouts::DaEnRedcoin::at(owner).set_arr_67c(index, 1);
        let stage = DaPlBase::at(player as usize).powerup();
        let item = if stage.wrapping_sub(2) < 5 {
            7
        } else {
            platform::read_u32(
                crate::platform::rel(0x80B3_1328) + DaEnRedcoin::at(owner).unk_66c() as usize * 4,
            )
        };
        crate::game::layouts::DaEnRedcoin::at(owner).set_arr_68c(index, item);
    }
}

/// Re-tests the collection box after the frame step and re-arms the actor.
///
/// When [`collect_red_coin_80af1200`] returns `0` and neither mask word at the player-mask
/// table `0x8042A078` intersects the actor's `+0x35C`/`+0x358` words, the body
/// sets `+0x69C = 4`, clears `+0x674` and switches to the `0x80B778D0` state
/// record.
///
/// # Original
/// - Ghidra: `FUN_80af18b0` at `0x80AF18B0` (136 bytes)
/// - Symbol: `daEnRedcoin_c::executeState_Move()`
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
pub unsafe fn execute_state_move_80af18b0(actor: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x80AF_1200u32), || collect_red_coin_80af1200(actor)) == 0 {
        let mask_table = platform::read_u32(DAT_8042A078) as usize;
        let low = platform::read_u32(mask_table) & platform::read_u32(actor + DActor::OFFSET_UNK_358);
        let high = platform::read_u32(mask_table + 4) & DaEnRedcoin::at(actor).unk_35c();
        if low | high == 0 {
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_69c(4);
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_674(0);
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
/// - Symbol: `daEnRedcoin_c::executeState_GetDemo()`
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
pub unsafe fn execute_state_get_demo(actor: usize) {
    let phase = crate::game::layouts::DaEnRedcoin::at(actor as usize).unk_670();
    if phase == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().y() <= read_f32(crate::platform::rel(0x80B3_1348)) {
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_672(8);
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_670(1);
        }
    } else if phase == 1 {
        let mut countdown = crate::game::layouts::DaEnRedcoin::at(actor as usize).unk_672();
        if countdown != 0 {
            countdown -= 1;
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_672(countdown);
        }
        if countdown == 0 {
            if crate::game::layouts::DaEnRedcoin::at(actor as usize).unk_676() == 8 {
                let mask_table = platform::read_u32(DAT_8042A078) as usize;
                if (platform::read_u32(mask_table + 4) & DaEnRedcoin::at(actor).unk_35c()) != 0
                    || (platform::read_u32(mask_table) & platform::read_u32(actor + DActor::OFFSET_UNK_358)) != 0
                {
                    // observed: r4 = mask[0], r5 = mask[0] & +0x358, r6 = mask[1] & +0x35C.
                    let slot = call4(
                        W73_FN_800E4470,
                        mask_table as u32,
                        platform::read_u32(mask_table),
                        platform::read_u32(mask_table) & platform::read_u32(actor + DActor::OFFSET_UNK_358),
                        platform::read_u32(mask_table + 4) & DaEnRedcoin::at(actor).unk_35c(),
                    );
                    if slot != 0xFF {
                        // observed: `1 << (slot & 0xFF)` through the 64-bit shift helper (r5 = count).
                        let mask = crate::platform::guest_fn!(W73_FN_802DD1EC, fn(u32, u32, u32) -> u64)(0, 1, slot & 0xFF);
                        let low = mask as u32;
                        let high = (mask >> 32) as u32;
                        platform::write_u32(
                            mask_table + 4,
                            platform::read_u32(mask_table + 4) & !low,
                        );
                        platform::write_u32(mask_table, platform::read_u32(mask_table) & !high);
                        // observed 0x80AF1AA4 `rlwinm r0,r30,2,22,29`: the slot is
                        // masked to its low byte before the `*4` index.
                        platform::write_u32(mask_table + ((slot & 0xFF) as usize + 0x122) * 4, 0);
                    }
                }
                crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_670(2);
                crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_672(0x14);
            } else {
                call1(FN_80162510, actor as u32);
            }
        }
    } else {
        let mut countdown = crate::game::layouts::DaEnRedcoin::at(actor as usize).unk_672();
        if countdown != 0 {
            countdown -= 1;
            crate::game::layouts::DaEnRedcoin::at(actor as usize).set_unk_672(countdown);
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
/// - Symbol: `daEnRedcoin_c::awardItems()`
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
pub unsafe fn award_items(this: usize) {
    let lift = read_f32(crate::platform::rel(0x80B3_1338));
    let zero = read_f32(crate::platform::rel(0x80B3_12F8));

    for slot in 0..4usize {
        if crate::game::layouts::DaEnRedcoin::at(this).arr_67c_i32(slot) == 0 {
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
        let player_vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
        if call1(
            DBaseActor::at(player_vtable).scale().y().to_bits() as usize,
            player as u32,
        ) != 0
        {
            continue;
        }

        let scene = platform::read_u32(0x8042_9E00) as usize;
        // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
        let mut record = crate::platform::GuestLocal::at_frame(8, [0f32; 6]);
        record[0] = DBaseActor::at(player).pos().x();
        // observed: `fadds f3,f30,f3` - a single-precision add.
        record[1] = lift + DBgParameter::at(scene).y();
        record[2] = zero;
        record[3] = DBaseActor::at(player).pos().x();
        record[4] = DBaseActor::at(player).pos().y();
        record[5] = DBaseActor::at(player).pos().z();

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


/// Registers the four `daEnRedcoin_c` states: `Wait`, `Move`, `GetDemo`
/// (get/demo pickup) and `EatOut`. All share vtable `0x80B62B30` and callback
/// `0x80AF1F70`.
///
/// After the registrations the function copies four class words at
/// `0x80B62744..0x80B62750` from `0x80B3134C` / `0x80B312FC` in the pattern
/// A, B, B, A.
///
/// # Original
/// - Ghidra: `FUN_80af1c00` at `0x80AF1C00` (876 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af1c00_FUN_80af1c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates four `fState` records and writes four class-default words.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - four distinct `daEnRedcoin_c::StateID_*` strings.
pub unsafe fn register_redcoin_states() {
    register_state(
        crate::platform::rel(0x80B7_78C0),
        crate::platform::rel(0x80B7_78D0),
        crate::platform::rel(0x80B6_2AB8), // s__daEnRedcoin_c__StateID_Wait_ + 1
        crate::platform::rel(0x80B6_2B30),
        crate::platform::rel(0x80B6_2A28),
        crate::platform::rel(0x80AF_1F70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7900),
        crate::platform::rel(0x80B7_7910),
        crate::platform::rel(0x80B6_2AD4), // StateID_Move
        crate::platform::rel(0x80B6_2B30),
        crate::platform::rel(0x80B6_2A4C),
        crate::platform::rel(0x80AF_1F70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7940),
        crate::platform::rel(0x80B7_7950),
        crate::platform::rel(0x80B6_2AF0), // StateID_GetDemo
        crate::platform::rel(0x80B6_2B30),
        crate::platform::rel(0x80B6_2A70),
        crate::platform::rel(0x80AF_1F70),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_7980),
        crate::platform::rel(0x80B7_7990),
        crate::platform::rel(0x80B6_2B10), // StateID_EatOut
        crate::platform::rel(0x80B6_2B30),
        crate::platform::rel(0x80B6_2A94),
        crate::platform::rel(0x80AF_1F70),
        None,
    );

    platform::write_u32(crate::platform::rel(0x80B6_2744), platform::read_u32(crate::platform::rel(0x80B3_134C)));
    platform::write_u32(crate::platform::rel(0x80B6_2748), platform::read_u32(crate::platform::rel(0x80B3_12FC)));
    platform::write_u32(crate::platform::rel(0x80B6_274C), platform::read_u32(crate::platform::rel(0x80B3_12FC)));
    platform::write_u32(crate::platform::rel(0x80B6_2750), platform::read_u32(crate::platform::rel(0x80B3_134C)));
}

/// Allocates and constructs the `0x6A8`-byte `obj_coin` red-coin actor.
///
/// The body allocates `0x6A8` bytes, runs the base constructor `0x80094E80`,
/// installs the class vtable `0x80B627A8`, initialises the model holder
/// `+0x524` and the model record `+0x540` (zero), then constructs the two
/// animation holders `+0x544` (`0x80169CD0`) and `+0x584` (`0x8007F7A0`).
///
/// # Original
/// - Ghidra: `FUN_80af0cf0` at `0x80AF0CF0` (108 bytes)
/// - Symbol: `daEnRedcoin_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0cf0_FUN_80af0cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Side effects
/// Allocates `0x6A8` bytes and writes the vtable, the holders and the record.
///
/// # Safety
/// The allocator and the four constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable address and all four constructor calls are
/// literal.
pub unsafe fn class_init_80af0cf0() -> usize {
    let object = call1(FN_801628C0, 0x6A8) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x80B6_27A8)); // class vtable
        call1(FN_80069020, (object + 0x524) as u32);
        DaEnRedcoin::at(object).set_unk_540(0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_8007F7A0, (object + 0x584) as u32);
    }
    object
}

/// Disposes one frame of the red-coin actor and returns `1`.
///
/// Stops the `+0x584` holder, advances the `+0x394` object through slot
/// `+0x10`, releases the actor's engine registration (`0x80064F50(this, 0)`)
/// and, when the landing count at `+0x674` is non-zero, also releases the
/// `+0x584` holder through `0x8007FDA0`.
///
/// # Original
/// - Ghidra: `FUN_80af0ef0` at `0x80AF0EF0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af0ef0_FUN_80af0ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-coin actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Releases holders and possibly the `+0x584` animation.
///
/// # Safety
/// The `+0x394` object must expose slot `+0x10`.
///
/// # Confidence
/// high - every call and the count test are literal.
pub unsafe fn update_red_coin_frame_80af0ef0(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x584) as u32);
    invoke_slot(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    call2(FN_80064F50, actor as u32, 0);
    if crate::game::layouts::DaEnRedcoin::at(actor as usize).unk_674() != 0 {
        call1(FN_8007FDA0, (actor + 0x584) as u32);
    }
    1
}

/// Main per-frame step of the red-coin actor.
///
/// With no owning player (`+0x678 == 0xFF`) the body only stops the `+0x584`
/// holder and returns `0`. Otherwise it advances the per-player event counter
/// in the manager at `0x80429F10`, spawns the `Wm_ob_redcoinkira` effect eight
/// units above the actor, derives the animation index at `+0x676` from that
/// counter (clamped to `8`), and then either:
///
/// - index `8`: drops the large item (`0x800B3510`), finds the matching stage
///   object through `0x80162D50(0x1EF, cursor)`, derives the variant from that
///   object's `+0x04` word (`>> 4 & 3`), flushes the effect context, plays
///   sound `0x243` and runs the per-player pass [`select_items`];
/// - any other index: lazily initialises the item table at `0x80B779C0` with
///   ids `0x23C..0x242`, spawns the matching item (`0x800B3540`) and plays the
///   same sound with that id.
///
/// Both branches then switch the class to the `0x80B77950` state record.
///
/// # Original
/// - Ghidra: `FUN_80af1200` at `0x80AF1200` (764 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af1200_FUN_80af1200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-coin actor.
///
/// # Returns
/// `1` after a normal step, `0` when there is no owning player.
///
/// # Side effects
/// Writes the event counter, the position vectors, `+0x66C`, `+0x676`,
/// `+0x6A0`-dependent player state and the class state record.
///
/// # Safety
/// The event manager, the sound manager, the effect context and every player
/// object must be valid; writing `+0x66C` requires the `0x6A8`-byte layout.
///
/// # Confidence
/// medium - every constant, index and call is literal; the roles of
/// `0x80060250`, `0x80060690` and `0x80162D50`'s `0x1EF` class id are inferred
/// from their position in the flow.
pub unsafe fn collect_red_coin_80af1200(actor: usize) -> u32 {
    let player_byte = DaEnRedcoin::at(actor).unk_678();
    if player_byte == 0xFF {
        call1(FN_8007F900, (actor + 0x584) as u32);
        return 0;
    }
    let player = player_byte as i8 as i32 as u32;
    call1(FN_80060250, player);

    // observed: the per-player event record is four bytes wide.
    let event_record = || {
        let offset = DaEnRedcoin::at(actor).unk_668().wrapping_mul(4);
        DaEnRedcoinEventRecord::at(platform::read_u32(DAT_80429F10).wrapping_add(offset) as usize)
    };
    let record = event_record();
    record.set_unk_114(record.unk_114().wrapping_add(1));

    // 0x80B312FC = 8.0, 0x80B31320 = 5500.0: the effect column.
    let mut sparkle = crate::platform::GuestLocal::at_frame(0x24, [0f32; 3]);
    sparkle[0] = DBaseActor::at(actor).pos().x();
    sparkle[1] = read_f32(crate::platform::rel(0x80B3_12FC)) + DBaseActor::at(actor).pos().y();
    sparkle[2] = read_f32(crate::platform::rel(0x80B3_1320));
    call5(
        FN_8016C890,
        crate::platform::rel(0x80B6_2760), // "Wm_ob_redcoinkira"
        0,
        sparkle.as_mut_ptr() as u32,
        0,
        0,
    );

    let count = (event_record().unk_114() as u16).min(8);
    DaEnRedcoin::at(actor).set_unk_676(count);

    // 0x80B31324 = 32.0: the drop position sits above the actor.
    let mut drop = crate::platform::GuestLocal::at_frame(0x18, [0f32; 3]);
    drop[0] = DBaseActor::at(actor).pos().x();
    drop[1] = DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(0x80B3_1324));
    drop[2] = DBaseActor::at(actor).pos().z();

    let player = DaEnRedcoin::at(actor).unk_678() as i8 as i32 as u32;
    if count == 8 {
        call2(FN_800B3510, drop.as_mut_ptr() as u32, player);
    } else {
        call4(
            FN_800B3540,
            drop.as_mut_ptr() as u32,
            // observed 0x80AF1310: the shipped drop table is 0x80B31300.
            platform::read_u32(crate::platform::rel(0x80B3_1300usize) + count as usize * 4 - 4),
            player,
            0,
        );
    }
    call2(
        W73_FN_80060690,
        100,
        DaEnRedcoin::at(actor).unk_678() as i8 as i32 as u32,
    );

    // 0x80AF135C compares the entire reloaded word with a signed cmpwi.
    let record = event_record();
    if record.unk_114() as i32 >= 8 {
        record.set_unk_114(0);
    }

    let mut sound_manager = platform::read_u32(DAT_80429D60);
    let count = DaEnRedcoin::at(actor).unk_676();
    if count == 8 {
        DaEnRedcoin::at(actor).set_unk_66c(0);
        let mut cursor = 0u32;
        loop {
            cursor = call2(FN_80162D50, 0x1EF, cursor);
            if cursor == 0 {
                break;
            }
            let candidate = cursor as usize;
            if platform::read_u8(candidate + DActor::OFFSET_UNK_354 + 0x1) == ActUnk80af0ef0::at(actor).unk_355() {
                DaEnRedcoin::at(actor).set_unk_66c((FBase::at(candidate).params() >> 4) & 3);
                break;
            }
        }
        call1(W73_FN_800CE8C0, platform::read_u32(DAT_80429FB0));
        sound_manager = platform::read_u32(DAT_80429D60);

        let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            FN_80198C30,
            sound_manager,
            0x243,
            position.as_mut_ptr() as u32,
            0,
        );

        let player = DaEnRedcoin::at(actor).unk_678() as i8 as i32 as u32;
        let found = if DaEnRedcoin::at(actor).unk_6a0() == 0 {
            call1(FN_8005F900, player)
        } else {
            call1(FN_8005FA60, player)
        };
        // r3 = the object the lookup above returned
        call1(W73_FN_80058170, found);
        crate::platform::in_frame(crate::platform::rel(0x80AF_15B0u32), || select_items(actor));
    } else {
        if platform::read_u8(crate::platform::rel(0x80B7_79DC)) == 0 {
            for (index, id) in [0x23Cu32, 0x23D, 0x23E, 0x23F, 0x240, 0x241, 0x242]
                .iter()
                .enumerate()
            {
                platform::write_u32(crate::platform::rel(0x80B7_79C0) + index * 4, *id);
            }
            platform::write_u8(crate::platform::rel(0x80B7_79DC), 1);
        }
        let item_id =
            platform::read_u32(crate::platform::rel(0x80B7_79C0usize) + count as usize * 4 - 4);
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            FN_80198C30,
            sound_manager,
            item_id,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    let class_vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
    call2(
        ActUnk80af0cf0ClassVtable::at(class_vtable).unk_d4() as usize,
        actor as u32,
        crate::platform::rel(0x80B7_7950),
    );
    1
}

/// Binds the `obj_coin` model and its `obj_coin_red` node.
///
/// The model holder `+0x524` is reset with size `0x20` and the heap word
/// `0x80377C48`; `0x800DF180` loads `obj_coin` from
/// `g3d/obj_coin.brres` into the record at `+0x540`; the `obj_coin_red` node is
/// looked up and bound into the `+0x544` holder with element size `0x20`.
///
/// # Original
/// - Ghidra: `FUN_80af1500` at `0x80AF1500` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af1500_FUN_80af1500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: red-coin actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the model record and binds the model into the holder.
///
/// # Safety
/// The archive manager at `0x8042A038` and the holder must be valid.
///
/// # Confidence
/// high - both resource literals, the element size and every call are
/// literal.
pub unsafe fn bind_red_coin_model_80af1500(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(0x80B6_2788), // "obj_coin"
        crate::platform::rel(0x80B6_2774), // "g3d/obj_coin.brres"
    );
    DaEnRedcoin::at(actor).set_unk_540(model);

    let mut node = crate::platform::GuestLocal::new( [0u32; 1]);
    node[0] = call2(FN_80239E30, (actor + DaEnRedcoin::OFFSET_UNK_540) as u32, crate::platform::rel(0x80B6_2794)); // "obj_coin_red"
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        node.as_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Deleting destructor of the second node family at `0x80AF1F70`.
///
/// Byte-for-byte identical to [`destroy_state_id_80af0b70`].
///
/// # Original
/// - Ghidra: `FUN_80af1f70` at `0x80AF1F70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af1f70_FUN_80af1f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to destroy; `0` is accepted.
/// - `mode`: `> 0` also frees the storage.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the engine destructor, maybe frees the object.
///
/// # Safety
/// `this` must be null or a live instance.
///
/// # Confidence
/// high - the guard, both calls and the return are literal.
pub unsafe fn destroy_state_id_80af1f70(this: usize, mode: u32) -> usize {
    if this != 0 {
        call2(FN_8015F800, this as u32, 0);
        if (mode as i32) > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// 48-byte forwarder of the second node family.
///
/// Byte-for-byte identical to [`call_interface_slot_18_80af0c90`].
///
/// # Original
/// - Ghidra: `FUN_80af2090` at `0x80AF2090` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2090_FUN_80af2090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: word passed as its first and second arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does to the object.
///
/// # Safety
/// Both arguments must be valid for `0x802DCBFC`.
///
/// # Confidence
/// high - the call and the argument order are literal.
pub unsafe fn call_interface_slot_18_80af2090(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second 48-byte forwarder of the second node family.
///
/// Byte-for-byte identical to [`call_interface_slot_18_80af2090`].
///
/// # Original
/// - Ghidra: `FUN_80af20c0` at `0x80AF20C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af20c0_FUN_80af20c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: word passed as its first and second arguments.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does to the object.
///
/// # Safety
/// Both arguments must be valid for `0x802DCBFC`.
///
/// # Confidence
/// high - the call and the argument order are literal.
pub unsafe fn call_interface_slot_24_80af20c0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
