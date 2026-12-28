//! `dPreGame_c`: 6 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{PreGameArrayArray, PreGameRelArray};
use crate::game::bosses::*;
use crate::game::layouts::{DPreGame};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{PreGamePart};
use crate::game::layouts::{PreGameState};
use crate::game::layouts::{UirPreGameWing};
use crate::game::layouts::{UirPreGameController};
use crate::game::layouts::{PreGameRow4, PreGameRow8};


/// Module-global gameplay setup that runs after the boss registration cluster.
///
/// It snapshots the positions of four actor slots (`+0x294`) and four wing
/// slots (`+0x2C8`), clears their `+0xBB` visibility bits, then (when the mode
/// flag at `0x80315B98` is not `1`) restores a selected subset, rebuilds the
/// manager's actor list, and copies the selected slots into the two launch
/// objects at `+0x2B4`/`+0x2D8`. In mode `1` it spawns/configures the two
/// objects at `+0x1F8`/`+0x1FC` through `0x800C9A60` and offsets their x
/// positions by a value derived from `0x802AE3D0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c4ff10`, address `0x80C4FF10`, size 1,284 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4ff10_FUN_80c4ff10.c`.
/// - Removed: the modelled `_savegpr_19` prologue call (`0x802DCD54`) and the
///   `_restgpr_19` epilogue call (`0x802DCDA0`); the image reads the manager
///   from the incoming `r3` (`mr r20,r3`) and has no return value.
///
/// # Arguments
/// * `manager` - the manager object; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Position stores on up to sixteen actor/object slots, two byte flags at
/// `+0x2E1/+0x2E3`, the mode word at `+0x2E4`, `0x800C93D0`/`0x800C92F0`/
/// `0x800C9560` scene-graph calls, a vtable call at `(manager+8)->vtable[+0x10]`,
/// and the tail returns.
///
/// # Safety
/// The manager and every actor slot must be live. The four saved positions are
/// read as raw words so the exact bit patterns are preserved.
///
/// # Confidence
/// medium - control flow, tables and all stores are exact; the manager field
/// roles and the scene-graph callees are inferred from call shape.
pub unsafe fn pre_game_phase0_init(manager: usize) {
    let pre_game = DPreGame::at(manager);
    let a = manager as u32;

    // observed: snapshot 4 actor slots and 4 wing slots (x/y/z words each).
    let mut saved_a = [0u32; 12];
    let mut saved_b = [0u32; 12];
    for index in 0..4 {
        let actor_a = PreGameRow4::at(manager + index * 4).unk_294() as usize;
        let actor_b = PreGameRow4::at(manager + index * 4).unk_2c8() as usize;
        for component in 0..3 {
            saved_a[index * 3 + component] =
                PreGameRow4::at(actor_a + component * 4).unk_2c();
            saved_b[index * 3 + component] =
                PreGameRow4::at(actor_b + component * 4).unk_2c();
        }
        LytPane::at(actor_a as usize).set_flags_bb(LytPane::at(actor_a as usize).flags_bb() & 0xFE);
        LytPane::at(actor_b as usize).set_flags_bb(LytPane::at(actor_b as usize).flags_bb() & 0xFE);
    }

    if platform::read_u32(0x8031_5B98) != 1 {
        let mut count_a = 0usize;
        let mut count_b = 0usize;
        for slot in 0..4 {
            let id = PreGameRelArray::at(crate::platform::rel(0x80C5_9108)).unk_0(slot as usize);
            let actor_index = platform::call1(0x8006_0110, id) as usize;
            if platform::read_u32(0x8035_4E50 + actor_index * 4) != 0 {
                let table_index = PreGameRelArray::at(crate::platform::rel(0x80C5_9248)).unk_0(id as usize) as usize;
                let target =
                    PreGameRow4::at(manager + table_index * 4).unk_294() as usize;
                for component in 0..3 {
                    PreGameRow4::at(target + component * 4).set_unk_2c(saved_a[count_a * 3 + component]);
                }
                count_a += 1;
                LytPane::at(target as usize).set_flags_bb((LytPane::at(target as usize).flags_bb() & 0xFE) | 1);
            }
            if platform::read_u32(0x8035_4E50 + slot * 4) != 0 {
                let target = PreGameRow4::at(manager + slot * 4).unk_2c8() as usize;
                for component in 0..3 {
                    PreGameRow4::at(target + component * 4).set_unk_2c(saved_b[count_b * 3 + component]);
                }
                count_b += 1;
                LytPane::at(target as usize).set_flags_bb((LytPane::at(target as usize).flags_bb() & 0xFE) | 1);
            }
        }

        // observed: 0x80C59258 indexes the count of restored actors.
        let table_index = PreGameRelArray::at(crate::platform::rel(0x80C5_9258)).unk_0(count_a as usize) as usize;
        pre_game.set_unk_2f0(count_a as u32);
        let selected = PreGameRow4::at(manager + table_index * 4).unk_294() as usize;
        let launch_a = pre_game.unk_2b4() as usize;
        for component in 0..3 {
            PreGameRow4::at(launch_a + component * 4).set_unk_2c(PreGameRow4::at(selected + component * 4).unk_2c());
        }

        let launch_b = pre_game.unk_2d8() as usize;
        let part_launch = PreGamePart::at(launch_b);
        let launch_b_y = part_launch.unk_30();
        let launch_b_z = part_launch.unk_34();
        // observed: 0x80C5926C indexes the count of restored wing slots.
        let wing_index = PreGameRelArray::at(crate::platform::rel(0x80C5_926C)).unk_0(count_b as usize) as usize;
        let wing = PreGameRow4::at(manager + wing_index * 4).unk_294() as usize;
        let wing_fields = UirPreGameWing::at(wing);
        part_launch.set_unk_2c(f32::from_bits(wing_fields.unk_2c()));
        part_launch.set_unk_30(launch_b_y);
        part_launch.set_unk_34(launch_b_z);
    }

    platform::call3(0x800C_93D0, a, 1, 0);
    platform::call3(0x800C_93D0, a, 3, 0);
    for node in 4..8 {
        platform::call3(0x800C_93D0, a, node, 0);
    }
    platform::call3(0x800C_92F0, a, 0, 0);
    pre_game.set_unk_2e1(1);

    if platform::read_u32(0x8031_5B98) == 1 {
        let value = call0_ret(0x800C_DC60);
        let object_a = pre_game.unk_1f8() as usize;
        let part_a = PreGamePart::at(object_a);
        platform::call5(0x800C_9A60, object_a as u32, value, 0x66, 0x2D, 0);
        let object_b = pre_game.unk_1fc() as usize;
        let part_b = PreGamePart::at(object_b);
        platform::call5(0x800C_9A60, object_b as u32, value, 0x66, 0x2D, 0);

        let base = part_a.unk_4c();
        let mut offset = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(0x802A_E3D0, offset.as_mut_ptr() as u32, object_a as u32);
        let delta = (base - (offset[2] - offset[0]))
            * platform::read_f32(crate::platform::rel(0x80C5_9280));

        let object_a_y = part_a.unk_30();
        let object_a_z = part_a.unk_34();
        let object_a_x = part_a.unk_2c() + delta;
        part_a.set_unk_2c(object_a_x);
        part_a.set_unk_30(object_a_y);
        part_a.set_unk_34(object_a_z);

        part_b.set_unk_2c(object_a_x);
        part_b.set_unk_30(object_a_y);
        part_b.set_unk_34(object_a_z);

        let object_c = pre_game.unk_288() as usize;
        let part_c = PreGamePart::at(object_c);
        let object_c_y = part_c.unk_30();
        let object_c_z = part_c.unk_34();
        let object_c_x = part_c.unk_2c() + delta;
        part_c.set_unk_2c(object_c_x);
        part_c.set_unk_30(object_c_y);
        part_c.set_unk_34(object_c_z);

        let object_d = pre_game.unk_28c() as usize;
        let part_d = PreGamePart::at(object_d);
        part_d.set_unk_2c(object_c_x);
        part_d.set_unk_30(object_c_y);
        part_d.set_unk_34(object_c_z);

        platform::call3(0x800C_92F0, a, 1, 0);
        pre_game.set_unk_2e3(0);
        pre_game.set_unk_2e4(1);
    } else {
        pre_game.set_unk_2e4(2);
    }

    // observed: two groups of ten slot pointers; clear bit 0 of each +0xBB.
    for group in 0..2 {
        let base = manager + 0x2C + group * 0x28;
        for item in 0..10 {
            let object = PreGameRow4::at(base + item * 4).unk_20c() as usize;
            LytPane::at(object as usize).set_flags_bb(LytPane::at(object as usize).flags_bb() & 0xFE);
        }
    }

    platform::call1(0x800C_9560, a);
    vcall1(manager + 8, 0x10, a);
}

/// Sets the visible bit on the effect-slot objects selected by the four
/// controller counts.
///
/// `// observed:` the original loops twice. Each iteration reads the pair of
/// flags at `0x80354E50 + 8*i` and `0x80354E54 + 8*i`; a non-zero flag selects
/// the counts at `+0x2F4/+0x2F8` (plus `8*i`) and the matching ten-word slice
/// of the table at `0x80C591F8`. [`mark_effect_slots`] performs the slot walk.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4fdf0`, address `0x80C4FDF0`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4fdf0_FUN_80c4fdf0.c`.
///
/// # Arguments
/// * `actor` - `+0x2E4` phase actor with the counts and the slot table at
///   `+0x20C`.
///
/// # Side effects
/// Writes bit 0 of the `+0xBB` byte of each selected slot object.
///
/// # Safety
/// The flags gate the reads, but every selected slot must still be a valid
/// object.
///
/// # Confidence
/// high - the two iterations, the flag addresses and the table strides are
/// literal.
pub unsafe fn mark_pre_game_effect_slots_80c4fdf0(actor: usize) {
    for group in 0..2 {
        let count_offset = group * 8;
        let table_base = group * 0x28;
        if platform::read_u32(0x8035_4E50 + group * 8) != 0 {
            mark_effect_slots(
                actor,
                platform::read_i32(actor + 0x2F4 + count_offset),
                table_base,
            );
        }
        if PreGameRow8::at(0x8035_4E50 + group * 8).unk_4() != 0 {
            mark_effect_slots(
                actor,
                platform::read_i32(actor + 0x2F8 + count_offset),
                table_base + 0x14,
            );
        }
    }
}

/// Publishes the four effect slots named by the three index tables.
///
/// For each of four entries the function maps `+0x59108` through
/// `0x80060110`, resolves a model handle through the two DOL tables at
/// `0x80354E60`/`0x80354E90`, and publishes the matching `+0x19C` slot pair.
/// The entry whose key is zero also publishes `+0x204` and `+0x208`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f3a0`, address `0x80C4F3A0`, size 264 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f3a0_FUN_80c4f3a0.c`.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the image reads the actor from
///   the incoming `r3` (`mr r26,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Four `0x800B3B60` calls per entry (six for the zero key).
///
/// # Safety
/// The actor's `+0x19C/+0x204/+0x208` slots and the two DOL tables must be
/// readable.
///
/// # Confidence
/// high - all three tables, the two-stage lookup and the four-iteration loop
/// are literal.
pub unsafe fn pre_game_set_player_rest(actor: usize) {
    let pre_game = DPreGame::at(actor);
    platform::call0(0x800C_DC60);

    let mut index = 0usize;
    while index < 4 {
        let key = PreGameRelArray::at(crate::platform::rel(0x80C5_9108)).unk_0(index as usize);

        // 0x80354E60 maps the slot key to a row, 0x80354E90 holds the model
        // handle for that row.
        // observed 0x80C4F3F4..0x80C4F414: `rlwinm rN,rN,2,0,29` / `lwzx`, so
        // the index and the sum stay in 32 bits.
        let entry = |table: u32, index: u32| table.wrapping_add(index << 2) as usize;
        let row = platform::call1(0x8006_0110, key);
        let second = PreGameRelArray::at(crate::platform::rel(0x80C5_9118)).unk_0(index as usize);
        let column = platform::read_u32(entry(0x8035_4E60, row));
        let mut handle = crate::platform::GuestLocal::new( [platform::read_u32(entry(0x8035_4E90, column))]);

        platform::call4(
            0x800B_3B60,
            handle.as_mut_ptr() as u32,
            0x8042_DBB0,
            PreGameRow4::at(actor + second as usize * 4).unk_19c(),
            1,
        );
        // observed 0x80C4F428: read after the first call.
        let third = PreGameRelArray::at(crate::platform::rel(0x80C5_9128)).unk_0(index as usize);
        platform::call4(
            0x800B_3B60,
            handle.as_mut_ptr() as u32,
            0x8042_DBB0,
            PreGameRow4::at(actor + third as usize * 4).unk_19c(),
            1,
        );

        if key == 0 {
            platform::call4(
                0x800B_3B60,
                handle.as_mut_ptr() as u32,
                0x8042_DBB0,
                pre_game.unk_204(),
                1,
            );
            platform::call4(
                0x800B_3B60,
                handle.as_mut_ptr() as u32,
                0x8042_DBB0,
                pre_game.unk_208(),
                1,
            );
        }

        index += 1;
    }
}

/// Selects the attack cue from the stage byte and the scene event byte.
///
/// The studio index is `0x80315B9C`, clamped to `9`, and the event index is
/// `0x80315B9D`. The function marks one of the two `+0x1AC`/`+0x1A8` objects,
/// sends the event's cue number through `0x800C9A60`, and stores the next
/// event index at `+0x3B8` for the unhandled cases.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4f4b0`, address `0x80C4F4B0`, size 612 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4f4b0_FUN_80c4f4b0.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and both
///   `_restgpr_27` epilogue calls (`0x802DCDC0`, early return and tail); the
///   image reads the manager from the incoming `r3` (`mr r30,r3`) and has no
///   return value.
///
/// # Arguments
/// * `manager` - the actor manager; the incoming `r3`.
/// * the sound id comes from `0x800CDC60`.
///
/// # Side effects
/// Multiple `0x800C9A60` cue dispatches and two `+0xBB` flag updates.
///
/// # Safety
/// The manager's `+0x19C..+0x20C` objects and the scene globals must be live.
///
/// # Confidence
/// medium - the switch, its fallthrough and all cue numbers are literal; the
/// meaning of the event byte is inferred from the cue table.
pub unsafe fn write_pre_game_messages_80c4f4b0(manager: usize) {
    let pre_game = DPreGame::at(manager);
    let sound = call0_ret(0x800C_DC60);
    let state = platform::read_u32(0x8042_9F7C) as usize;
    let state_view = PreGameState::at(state);

    let mut studio = platform::read_u8(0x8031_5B9C) as u32;
    let event = platform::read_u8(0x8031_5B9D) as u32;
    if 8 < studio {
        studio = 9;
    }

    let actor = PreGameRow4::at(manager + studio as usize * 4).unk_20c() as usize;
    LytPane::at(actor as usize).set_flags_bb((LytPane::at(actor as usize).flags_bb() & 0xFE) | 1);

    platform::call5(
        0x800C_9A60,
        pre_game.unk_1a0(),
        sound,
        0x66,
        0x1F,
        0,
    );
    state_view.set_unk_3b4(studio + 1);
    platform::call5(
        0x800C_9A60,
        pre_game.unk_1a4(),
        sound,
        0x66,
        0x20,
        0,
    );
    platform::call5(
        0x800C_9A60,
        pre_game.unk_19c(),
        sound,
        0x66,
        0x29,
        0,
    );

    let cue;
    match event {
        0x14 => cue = 0x24,
        0x15 | 0x16 => cue = 0x23,
        0x17 | 0x18 => {
            cue = if studio == 7 { 0x1A } else { 0x22 };
        }
        0x19..=0x1F => {
            if platform::call3(0x8010_2750, studio, event, 0x80) != 0 {
                cue = 0x18;
            } else if platform::call3(0x8010_2750, studio, event, 0x200) != 0 {
                cue = 0x19;
            } else {
                cue = 0x27;
            }
        }
        0x20..=0x22 => cue = 0x1B,
        0x23 => cue = 0x25,
        0x24 => cue = 0x26,
        0x25 => {
            cue = if call0_ret(0x800F_BFF0) == 0 { 0x26 } else { 0x1C };
        }
        0x26 => {
            if call0_ret(0x800F_B3C0) != 0 {
                cue = 0x19;
            } else if call0_ret(0x800F_B460) != 0 {
                cue = 0x27;
            } else {
                cue = 0x18;
            }
        }
        0x28 => cue = 0x17,
        _ => {
            state_view.set_unk_3b8(event + 1);
            let first = pre_game.unk_1ac() as usize;
            LytPane::at(first as usize).set_flags_bb((LytPane::at(first as usize).flags_bb() & 0xFE) | 1);
            platform::call5(
                0x800C_9A60,
                pre_game.unk_1ac(),
                sound,
                0x66,
                0x21,
                0,
            );
            let second = pre_game.unk_1a8() as usize;
            LytPane::at(second as usize).set_flags_bb(LytPane::at(second as usize).flags_bb() & 0xFE);
            return;
        }
    }

    let first = pre_game.unk_1ac() as usize;
    LytPane::at(first as usize).set_flags_bb(LytPane::at(first as usize).flags_bb() & 0xFE);
    let second = pre_game.unk_1a8() as usize;
    LytPane::at(second as usize).set_flags_bb((LytPane::at(second as usize).flags_bb() & 0xFE) | 1);
    platform::call5(
        0x800C_9A60,
        pre_game.unk_1a8(),
        sound,
        0x66,
        cue,
        0,
    );
}

/// Reports whether the current player can trigger the `+0x2E4` action.
///
/// The function requires a normal in-level state, at least one live player, a
/// scene id of `0x2EE`, the two global mode bits clear, and the earlier
/// "press start" byte clear. It then scans four controller slots for the
/// `0x80371870` interface and, when `0x800B4710(index)` accepts the index,
/// forwards it to `0x8010E600` and returns `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c4fc70`, address `0x80C4FC70`, size 360 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c4fc70_FUN_80c4fc70.c`.
///
/// # Arguments
/// * `actor` - actor with the action flag `+0x2E4`.
///
/// # Returns
/// `1` when a slot accepted the action, `0` otherwise.
///
/// # Safety
/// The scene globals, the controller array at `0x8042A028` and every slot
/// object must be readable.
///
/// # Confidence
/// medium - the gate chain and the four-slot scan are literal; the slot
/// objects' class role is inferred.
pub unsafe fn try_trigger_pre_game_action_80c4fc70(actor: usize) -> u32 {
    let pre_game = DPreGame::at(actor);
    if platform::read_u32(0x8031_5B98) == 1 || (pre_game.unk_2e4() as i32) == 0 {
        return 0;
    }

    let player = vcall0(platform::read_u32(0x8042_A440) as usize, 0x10) as u32;
    let live = (player.wrapping_sub(1).leading_zeros() >> 5) != 0;

    if live
        && platform::read_u16(0x8042_8730) as u32 == 0x2EE
        && (platform::read_u32(0x8042_9F80) & 0x4000_0000) == 0
        && (platform::read_u32(0x8042_9F80) & 0x8000_0000) == 0
        && platform::read_u32(0x8031_5B98) == 0
        && platform::read_u8(0x8031_5B9D) != 0x29
    {
        let array = platform::read_u32(0x8042_A028) as usize;
        let mut index = 0i32;
        let mut offset = 0usize;
        while index < 4 {
            let owner = PreGameArrayArray::at(array).unk_4(offset as usize) as usize;
            let object = vcall0(owner + 0x5C, 0x28) as usize;

            if vcall2(object, 0x10, object as u32, 0x8037_1870) == 0
                && platform::call1(0x800B_4710, index as u32) != 0
            {
                platform::call2(
                    0x8010_E600,
                    platform::read_u32(0x8042_A2D8),
                    index as u32,
                );
                return 1;
            }

            index += 1;
            offset += 4;
        }
    }

    0
}

/// Clears the `+0x2E1` phase flag and resets the global mode word to zero.
///
/// `// observed:` the raw REL text is exactly four instructions: `li r0,0`,
/// `stb r0,0x2E1(r3)`, `li r3,0` and `b 0x8016F640`. The third instruction
/// overwrites the incoming actor pointer, so the tail call always receives
/// zero. The `main.dol` export of `0x8016F640` stores its argument in the
/// `r13 - 0x5208` mode word (`0x8042A478`) and, when the value is zero, also
/// runs `0x8016F550`, which clears the four `0x18`-byte records at `0x80377D08`.
///
/// `// inferred:` this is the not-ready fallback of the phase selector
/// `0x80C504E0`, whose export stores phase `7` after calling `0x80C4FDE0`,
/// while the sibling [`pre_game_phase0_init`] sets the same `+0x2E1` byte to one when it
/// arms the phase.
///
/// # Original
/// - Ghidra: `FUN_80c4fde0` at `0x80C4FDE0` (16 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c4fde0_FUN_80c4fde0.c`
///
/// # Arguments
/// * `actor` - phase actor whose `+0x2E1` byte is cleared.
///
/// # Returns
/// Nothing modelled; the tail branch leaves the callee's value in `r3`.
///
/// # Side effects
/// Writes `0` to `actor + 0x2E1`, then calls `0x8016F640(0)`, which writes the
/// `0x8042A478` mode word and resets the four channel records.
///
/// # Safety
/// `actor + 0x2E1` must be writable.
///
/// # Confidence
/// high - all four instructions decode, and both the target and its zero-value
/// branch are printed by the `main.dol` exports.
pub unsafe fn reset_pre_game_phase_80c4fde0(actor: usize) {
    let pre_game = DPreGame::at(actor);
    // observed: li r0,0 ; stb r0,0x2E1(r3)
    pre_game.set_unk_2e1(0);
    // observed: li r3,0 ; b 0x8016F640 - the actor pointer is discarded.
    platform::call1(0x8016_F640, 0);
}

/// Initializes the three-entry `+0x2E4` phase timer when the actor has no
/// active animation.
///
/// The phase is `3` in the normal scene (`0x80315B98 == 0` and the byte at
/// `0x80315B9D` is not `')'`), otherwise `6`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c50460`, address `0x80C50460`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c50460_FUN_80c50460.c`.
///
/// # Arguments
/// * `actor` - actor with the four `+0x2F4..+0x300` words and the phase at
///   `+0x2E4`.
///
/// # Side effects
/// When `0x800C9610(actor, 0)` returns zero, writes four `-1` words and the
/// selected phase.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guard, the scene test and all five stores are literal.
pub unsafe fn init_pre_game_phase_80c50460(actor: usize) {
    let pre_game = DPreGame::at(actor);
    if platform::call2(0x800C_9610, actor as u32, 0) == 0 {
        pre_game.set_unk_2f4(0xFFFF_FFFF);
        pre_game.set_unk_2f8(0xFFFF_FFFF);
        pre_game.set_unk_2fc(0xFFFF_FFFF);
        pre_game.set_unk_300(0xFFFF_FFFF);
        if platform::read_u32(0x8031_5B98) == 0 && platform::read_u8(0x8031_5B9D) != 0x29 {
            pre_game.set_unk_2e4(3);
        } else {
            pre_game.set_unk_2e4(6);
        }
    }
}

/// Reads the four controller slot counts and selects the next phase.
///
/// When neither top bit of `0x80429F80` is set and `+0x304` is non-zero, each
/// enabled controller (`0x80354E50..0x80354E5C`) contributes the signed value
/// at its object's `+0x50`. A negative value returns immediately; otherwise it
/// is stored to `+0x2F4/+0x2F8/+0x2FC/+0x300` and a value below two sets the
/// "ready" flag. Ready runs `0x800C92F0(actor, 3, 0)`, [`mark_pre_game_effect_slots_80c4fdf0`],
/// `0x800C9560(actor)`, class slot `+0x10` and stores phase 4; not ready runs
/// `0x80C4FDE0(actor)` and stores phase 7. The same not-ready path is taken
/// when either top bit of `0x80429F80` is set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c504e0`, address `0x80C504E0`, size 388 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c504e0_FUN_80c504e0.c`.
///
/// # Arguments
/// * `actor` - `+0x2E4` phase actor with the counts, the slot table and the
///   phase word.
///
/// # Side effects
/// Up to four count writes, the flash update, one class call and the phase
/// write.
///
/// # Safety
/// Every enabled controller object must be readable at `+0x50`; the class
/// vtable at `+0x08` must be valid on the ready path.
///
/// # Confidence
/// high - the guard bits, the early return, the four controller reads and both
/// phase values are literal.
pub unsafe fn select_pre_game_next_phase_80c504e0(actor: usize) {
    let pre_game = DPreGame::at(actor);
    let input = platform::read_u32(0x8042_9F80);
    if (input & 0x8000_0000) != 0 || (input & 0x4000_0000) != 0 {
        platform::call1(crate::platform::rel(0x80C4_FDE0), actor as u32);
        pre_game.set_unk_2e4(7);
        return;
    }

    let mut ready = false;
    if pre_game.unk_304() != 0 {
        let controllers = platform::read_u32(0x8042_A028) as usize;
        for index in 0..4 {
            if platform::read_u32(0x8035_4E50 + index * 4) == 0 {
                continue;
            }
            let controller = PreGameRow4::at(controllers + index * 4).unk_4() as usize;
            let controller_fields = UirPreGameController::at(controller);
            let value = controller_fields.unk_50();
            if value < 0 {
                return;
            }
            PreGameRow4::at(actor + index * 4).set_unk_2f4(value);
            if value < 2 {
                ready = true;
            }
        }
    }

    if ready {
        platform::call3(0x800C_92F0, actor as u32, 3, 0);
        mark_pre_game_effect_slots_80c4fdf0(actor);
        platform::call1(0x800C_9560, actor as u32);
        let vtable = pre_game.unk_8() as usize;
        let function = platform::read_u32(vtable + 0x10) as usize;
        platform::call1(function, actor as u32);
        pre_game.set_unk_2e4(4);
    } else {
        platform::call1(crate::platform::rel(0x80C4_FDE0), actor as u32);
        pre_game.set_unk_2e4(7);
    }
}
