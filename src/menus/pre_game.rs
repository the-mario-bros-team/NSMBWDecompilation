//! `dPreGame_c`: 6 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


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
pub unsafe fn fn_80c4ff10(manager: usize) {
    let a = manager as u32;

    // observed: snapshot 4 actor slots and 4 wing slots (x/y/z words each).
    let mut saved_a = [0u32; 12];
    let mut saved_b = [0u32; 12];
    for index in 0..4 {
        let actor_a = platform::read_u32(manager + 0x294 + index * 4) as usize;
        let actor_b = platform::read_u32(manager + 0x2C8 + index * 4) as usize;
        for component in 0..3 {
            saved_a[index * 3 + component] =
                platform::read_u32(actor_a + 0x2C + component * 4);
            saved_b[index * 3 + component] =
                platform::read_u32(actor_b + 0x2C + component * 4);
        }
        platform::write_u8(actor_a + 0xBB, platform::read_u8(actor_a + 0xBB) & 0xFE);
        platform::write_u8(actor_b + 0xBB, platform::read_u8(actor_b + 0xBB) & 0xFE);
    }

    if platform::read_u32(0x8031_5B98) != 1 {
        let mut count_a = 0usize;
        let mut count_b = 0usize;
        for slot in 0..4 {
            let id = platform::read_u32(crate::platform::rel(0x80C5_9108) + slot * 4);
            let actor_index = platform::call1(0x8006_0110, id) as usize;
            if platform::read_u32(0x8035_4E50 + actor_index * 4) != 0 {
                let table_index = platform::read_u32(crate::platform::rel(0x80C5_9248) + id as usize * 4) as usize;
                let target =
                    platform::read_u32(manager + table_index * 4 + 0x294) as usize;
                for component in 0..3 {
                    platform::write_u32(
                        target + 0x2C + component * 4,
                        saved_a[count_a * 3 + component],
                    );
                }
                count_a += 1;
                platform::write_u8(
                    target + 0xBB,
                    (platform::read_u8(target + 0xBB) & 0xFE) | 1,
                );
            }
            if platform::read_u32(0x8035_4E50 + slot * 4) != 0 {
                let target = platform::read_u32(manager + 0x2C8 + slot * 4) as usize;
                for component in 0..3 {
                    platform::write_u32(
                        target + 0x2C + component * 4,
                        saved_b[count_b * 3 + component],
                    );
                }
                count_b += 1;
                platform::write_u8(
                    target + 0xBB,
                    (platform::read_u8(target + 0xBB) & 0xFE) | 1,
                );
            }
        }

        // observed: 0x80C59258 indexes the count of restored actors.
        let table_index = platform::read_u32(crate::platform::rel(0x80C5_9258) + count_a * 4) as usize;
        platform::write_u32(manager + 0x2F0, count_a as u32);
        let selected = platform::read_u32(manager + table_index * 4 + 0x294) as usize;
        let launch_a = platform::read_u32(manager + 0x2B4) as usize;
        for component in 0..3 {
            platform::write_u32(
                launch_a + 0x2C + component * 4,
                platform::read_u32(selected + 0x2C + component * 4),
            );
        }

        let launch_b = platform::read_u32(manager + 0x2D8) as usize;
        let launch_b_y = platform::read_u32(launch_b + 0x30);
        let launch_b_z = platform::read_u32(launch_b + 0x34);
        // observed: 0x80C5926C indexes the count of restored wing slots.
        let wing_index = platform::read_u32(crate::platform::rel(0x80C5_926C) + count_b * 4) as usize;
        let wing = platform::read_u32(manager + wing_index * 4 + 0x294) as usize;
        platform::write_u32(launch_b + 0x2C, platform::read_u32(wing + 0x2C));
        platform::write_u32(launch_b + 0x30, launch_b_y);
        platform::write_u32(launch_b + 0x34, launch_b_z);
    }

    platform::call3(0x800C_93D0, a, 1, 0);
    platform::call3(0x800C_93D0, a, 3, 0);
    for node in 4..8 {
        platform::call3(0x800C_93D0, a, node, 0);
    }
    platform::call3(0x800C_92F0, a, 0, 0);
    platform::write_u8(manager + 0x2E1, 1);

    if platform::read_u32(0x8031_5B98) == 1 {
        let value = call0_ret(0x800C_DC60);
        let object_a = platform::read_u32(manager + 0x1F8) as usize;
        platform::call5(0x800C_9A60, object_a as u32, value, 0x66, 0x2D, 0);
        let object_b = platform::read_u32(manager + 0x1FC) as usize;
        platform::call5(0x800C_9A60, object_b as u32, value, 0x66, 0x2D, 0);

        let base = platform::read_f32(object_a + 0x4C);
        let mut offset = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call1(0x802A_E3D0, offset.as_mut_ptr() as u32);
        let delta = (base - (offset[2] - offset[0]))
            * platform::read_f32(crate::platform::rel(0x80C5_9280));

        let object_a_y = platform::read_u32(object_a + 0x30);
        let object_a_z = platform::read_u32(object_a + 0x34);
        let object_a_x = platform::read_f32(object_a + 0x2C) + delta;
        platform::write_f32(object_a + 0x2C, object_a_x);
        platform::write_u32(object_a + 0x30, object_a_y);
        platform::write_u32(object_a + 0x34, object_a_z);

        platform::write_f32(object_b + 0x2C, object_a_x);
        platform::write_u32(object_b + 0x30, object_a_y);
        platform::write_u32(object_b + 0x34, object_a_z);

        let object_c = platform::read_u32(manager + 0x288) as usize;
        let object_c_y = platform::read_u32(object_c + 0x30);
        let object_c_z = platform::read_u32(object_c + 0x34);
        let object_c_x = platform::read_f32(object_c + 0x2C) + delta;
        platform::write_f32(object_c + 0x2C, object_c_x);
        platform::write_u32(object_c + 0x30, object_c_y);
        platform::write_u32(object_c + 0x34, object_c_z);

        let object_d = platform::read_u32(manager + 0x28C) as usize;
        platform::write_f32(object_d + 0x2C, object_c_x);
        platform::write_u32(object_d + 0x30, object_c_y);
        platform::write_u32(object_d + 0x34, object_c_z);

        platform::call3(0x800C_92F0, a, 1, 0);
        platform::write_u8(manager + 0x2E3, 0);
        platform::write_u32(manager + 0x2E4, 1);
    } else {
        platform::write_u32(manager + 0x2E4, 2);
    }

    // observed: two groups of ten slot pointers; clear bit 0 of each +0xBB.
    for group in 0..2 {
        let base = manager + 0x2C + group * 0x28;
        for item in 0..10 {
            let object = platform::read_u32(base + 0x20C + item * 4) as usize;
            platform::write_u8(object + 0xBB, platform::read_u8(object + 0xBB) & 0xFE);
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
pub unsafe fn fn_80c4fdf0(actor: usize) {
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
        if platform::read_u32(0x8035_4E50 + group * 8 + 4) != 0 {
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
pub unsafe fn fn_80c4f3a0(actor: usize) {
    platform::call0(0x800C_DC60);

    let mut index = 0usize;
    while index < 4 {
        let key = platform::read_u32(crate::platform::rel(0x80C5_9108) + index * 4);

        // 0x80354E60 maps the slot key to a row, 0x80354E90 holds the model
        // handle for that row.
        let row = platform::call1(0x8006_0110, key) as usize;
        let column = platform::read_u32(0x8035_4E60 + row * 4) as usize;
        let mut handle = crate::platform::GuestLocal::new( [platform::read_u32(0x8035_4E90 + column * 4)]);

        let second = platform::read_u32(crate::platform::rel(0x80C5_9118) + index * 4);
        let third = platform::read_u32(crate::platform::rel(0x80C5_9128) + index * 4);
        platform::call4(
            0x800B_3B60,
            handle.as_mut_ptr() as u32,
            0x8042_DBB0,
            platform::read_u32(actor + second as usize * 4 + 0x19C),
            1,
        );
        platform::call4(
            0x800B_3B60,
            handle.as_mut_ptr() as u32,
            0x8042_DBB0,
            platform::read_u32(actor + third as usize * 4 + 0x19C),
            1,
        );

        if key == 0 {
            platform::call4(
                0x800B_3B60,
                handle.as_mut_ptr() as u32,
                0x8042_DBB0,
                platform::read_u32(actor + 0x204),
                1,
            );
            platform::call4(
                0x800B_3B60,
                handle.as_mut_ptr() as u32,
                0x8042_DBB0,
                platform::read_u32(actor + 0x208),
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
pub unsafe fn fn_80c4f4b0(manager: usize) {
    let sound = call0_ret(0x800C_DC60);
    let state = platform::read_u32(0x8042_9F7C) as usize;

    let mut studio = platform::read_u8(0x8031_5B9C) as u32;
    let event = platform::read_u8(0x8031_5B9D) as u32;
    if 8 < studio {
        studio = 9;
    }

    let actor = platform::read_u32(manager + studio as usize * 4 + 0x20C) as usize;
    platform::write_u8(actor + 0xBB, (platform::read_u8(actor + 0xBB) & 0xFE) | 1);

    platform::call5(
        0x800C_9A60,
        platform::read_u32(manager + 0x1A0),
        sound,
        0x66,
        0x1F,
        0,
    );
    platform::write_u32(state + 0x3B4, studio + 1);
    platform::call5(
        0x800C_9A60,
        platform::read_u32(manager + 0x1A4),
        sound,
        0x66,
        0x20,
        0,
    );
    platform::call5(
        0x800C_9A60,
        platform::read_u32(manager + 0x19C),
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
            platform::write_u32(state + 0x3B8, event + 1);
            let first = platform::read_u32(manager + 0x1AC) as usize;
            platform::write_u8(
                first + 0xBB,
                (platform::read_u8(first + 0xBB) & 0xFE) | 1,
            );
            platform::call5(
                0x800C_9A60,
                platform::read_u32(manager + 0x1AC),
                sound,
                0x66,
                0x21,
                0,
            );
            let second = platform::read_u32(manager + 0x1A8) as usize;
            platform::write_u8(second + 0xBB, platform::read_u8(second + 0xBB) & 0xFE);
            return;
        }
    }

    let first = platform::read_u32(manager + 0x1AC) as usize;
    platform::write_u8(first + 0xBB, platform::read_u8(first + 0xBB) & 0xFE);
    let second = platform::read_u32(manager + 0x1A8) as usize;
    platform::write_u8(second + 0xBB, (platform::read_u8(second + 0xBB) & 0xFE) | 1);
    platform::call5(
        0x800C_9A60,
        platform::read_u32(manager + 0x1A8),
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
pub unsafe fn fn_80c4fc70(actor: usize) -> u32 {
    if platform::read_u8(0x8031_5B98) == 1 || platform::read_i32(actor + 0x2E4) == 0 {
        return 0;
    }

    let player = vcall0(platform::read_u32(0x8042_A440) as usize, 0x10) as u32;
    let live = (player.wrapping_sub(1).leading_zeros() >> 5) != 0;

    if live
        && platform::read_u16(0x8042_8730) as u32 == 0x2EE
        && (platform::read_u32(0x8042_9F80) & 0x4000_0000) == 0
        && (platform::read_u32(0x8042_9F80) & 0x8000_0000) == 0
        && platform::read_u8(0x8031_5B98) == 0
        && platform::read_u8(0x8031_5B9D) != 0x29
    {
        let array = platform::read_u32(0x8042_A028) as usize;
        let mut index = 0i32;
        let mut offset = 0usize;
        while index < 4 {
            let owner = platform::read_u32(array + offset + 4) as usize;
            // The field at `+0x5C` is the controller vtable; the receiver is
            // the owner object (dropped by the export).
            let vtable = platform::read_u32(owner + 0x5C) as usize;
            let function = platform::read_u32(vtable + 0x28) as usize;
            let object = platform::call1(function, owner as u32) as usize;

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
/// while the sibling [`fn_80c4ff10`] sets the same `+0x2E1` byte to one when it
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
pub unsafe fn fn_80c4fde0(actor: usize) {
    // observed: li r0,0 ; stb r0,0x2E1(r3)
    platform::write_u8(actor + 0x2E1, 0);
    // observed: li r3,0 ; b 0x8016F640 - the actor pointer is discarded.
    platform::call1(0x8016_F640, 0);
}
