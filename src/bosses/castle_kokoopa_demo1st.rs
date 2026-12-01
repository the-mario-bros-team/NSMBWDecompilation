//! `daCastleKokoopaDemo1st_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Tests one bit of the global player mask.
///
/// # Original
/// - Ghidra: `FUN_8066E2A0` at `0x8066E2A0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e2a0_FUN_8066e2a0.c`
///
/// # Arguments
/// * `_owner` - unused; the C takes it but never reads it.
/// * `index` - player slot, taken modulo 32 by the 32-bit shift.
///
/// # Returns
/// `1` when bit `index` of `0x80429CA8` is set, `0` otherwise.
///
/// # Safety
/// None; the global word is always mapped.
///
/// # Confidence
/// high - the mask constant and the shift are literal.
pub unsafe fn fn_8066e2a0(_owner: u32, index: u32) -> u32 {
    // observed: the powerpc shift uses the low five bits of the count.
    (platform::read_u32(0x8042_9CA8) >> ((index & 0xFF) & 31)) & 1
}

/// Applies the sound `0x73` cue to every player selected by the global mask.
///
/// # Original
/// - Ghidra: `FUN_8066E2D0` at `0x8066E2D0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e2d0_FUN_8066e2d0.c`
///
/// # Arguments
/// * `owner` - forwarded to [`fn_8066e2a0`]; otherwise unused.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four player slots, fetches the player with `0x8005F900` and,
/// when the mask bit is set, calls `0x80056C70(player, 0x73)`.
///
/// # Safety
/// The main.dol player table must be initialised.
///
/// # Confidence
/// high - the loop bound, the mask test and both calls are literal.
pub unsafe fn fn_8066e2d0(owner: u32) {
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if fn_8066e2a0(owner, index) != 0 {
            abi_call2!(0x8005_6C70, player, 0x73);
        }
    }
}

/// Returns the per-variant height offset used when the middle object is spawned.
///
/// # Original
/// - Ghidra: `FUN_8066E350` at `0x8066E350` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e350_FUN_8066e350.c`
///
/// # Arguments
/// * `actor` - key-gate actor; variant `+0x3E0`.
///
/// # Returns
/// The 0x1C-stride table word at `0x807E97E0` when the global flag bit 4 is
/// set, otherwise the word at `0x807E97DC`.
///
/// # Safety
/// `+0x3E0` must index the parameter table.
///
/// # Confidence
/// high - both bases, the stride and the flag test are literal.
pub unsafe fn fn_8066e350(actor: usize) -> f32 {
    let base = if (platform::read_u32(0x8042_9F80) & 0x10) != 0 {
        crate::platform::rel(0x807E_97E0)
    } else {
        crate::platform::rel(0x807E_97DC)
    };
    platform::read_f32(base + platform::read_u32(actor + 0x3E0) as usize * 0x1C)
}

/// Advances every spawned key (`0x69`) and key piece (`0x68`) actor.
///
/// # Original
/// - Ghidra: `FUN_8066E3A0` at `0x8066E3A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e3a0_FUN_8066e3a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the `0x69` and `0x68` actor lists with `0x80162D50`, and for each
/// actor whose state word (`+0x408` / `+0x3D4`) is still zero and whose
/// `+0x1EC` query is non-zero, runs `0x80040EC0` (type `0x69`) or `0x80123A00`
/// plus a `+0x3D4 = 1` latch (type `0x68`).
///
/// # Safety
/// The actor lists and every walked actor must be live.
///
/// # Confidence
/// high - both list walks, the state words and all four callees are literal.
pub unsafe fn fn_8066e3a0() {
    let mut current = abi_call2!(0x8016_2D50, 0x69, 0) as usize;
    while current != 0 {
        if platform::read_i32(current + 0x408) == 0
            && abi_call1!(0x8007_0CB0, current + 0x1EC) != 0
        {
            abi_call1!(0x8004_0EC0, current);
        }
        current = abi_call2!(0x8016_2D50, 0x69, current) as usize;
    }

    let mut current = abi_call2!(0x8016_2D50, 0x68, 0) as usize;
    while current != 0 {
        if platform::read_i32(current + 0x3D4) == 0
            && abi_call1!(0x8007_0CB0, current + 0x1EC) != 0
        {
            abi_call1!(0x8012_3A00, current);
            platform::write_u32(current + 0x3D4, 1);
        }
        current = abi_call2!(0x8016_2D50, 0x68, current) as usize;
    }
}

/// Places the castle-boss key over each active player slot.
///
/// For every one of the `0x80429CA0` player slots the body reads the slot's
/// player from `+0x42C`, asks the player's model interface for its character
/// byte (vtable slot `+0x6C`, first byte), and writes the key's per-character
/// height into `this + 0x3F0 + id*4`, spaced by `96 / (1 + count)`. When the
/// player's `+0x10D4` bit 0 marks the key as reachable it hands the height to
/// the player through `0x80052080` and advances the slot state `+0x40C` from 1
/// to 2 once the smoothed value reaches `2.5`; in state 2 it forces the catch
/// state with `0x80051F30`/`0x80052170`.
///
/// # Original
/// - Ghidra: `FUN_8066ddc0` at `0x8066DDC0` (764 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066ddc0_FUN_8066ddc0.c`
///
/// # Arguments
/// * `this` - `daCastleBossKey_c` object; base height `+0x3EC`, per-character
///   heights `+0x3F0`, per-slot states `+0x40C`, key mode `+0x410`, player
///   pointers `+0x42C`, neighbour pointers `+0x430`.
///
/// # Returns
/// Always `1` (the body sets `r3 = 1` at `0x8066E06C`).
///
/// # Side effects
/// Writes one `f32` per slot into the per-character table and advances the
/// per-slot state words; calls `0x80052080`, `0x80051F30` and `0x80052170`.
///
/// # Safety
/// `this` must be a live key object whose `+0x42C` slots hold live players, and
/// each player's `+0x60` model must expose a valid vtable slot `+0x6C`.
///
/// # Confidence
/// high - the spacing (`96 / (1 + count)`), the `48` base offset, `24.0`,
/// `2.5`, its `0.5` half and the `0.1` smoothing rate are all literal; the
/// character id is the sign-extended first byte of the vtable result.
pub unsafe fn fn_8066ddc0(this: usize) -> u32 {
    let count = platform::read_u32(0x8042_9CA0);
    let slots = count as usize;
    let step = platform::read_f32(crate::platform::rel(0x807C_8F58))
        / (platform::read_f32(crate::platform::rel(0x807C_8FA0)) + count as f32);
    let base = crate::game::layouts::DaCastleKokoopaDemo1st::at(this as usize).unk_3ec()
        - platform::read_f32(crate::platform::rel(0x807C_8F58)) * platform::read_f32(crate::platform::rel(0x807C_8F94));
    let near = platform::read_f32(crate::platform::rel(0x807C_8F54)); // 24.0
    let target = platform::read_f32(crate::platform::rel(0x807C_8F60)); // 2.5
    let rate = platform::read_f32(crate::platform::rel(0x807C_8F64)); // 0.1

    let mut slot = 0usize;
    while slot < slots {
        let player = platform::read_u32(this + 0x42C + slot * 4) as usize;
        let model = platform::read_u32(player + 0x60) as usize;
        let character = abi_call1!(platform::read_u32(model + 0x6C) as usize, player) as usize;
        let id = platform::read_u8(character) as i8;
        let state = this + 0x40C + slot * 4;
        // observed: `stfsu f0,0x3F0(r22)` leaves `r22` on the per-character
        // slot, which is also the pointer handed to `0x80052080`.
        let cell = (this as isize + 0x3F0 + (id as isize) * 4) as usize;

        match platform::read_i32(state) {
            1 => {
                platform::write_f32(cell, step * (slot + 1) as f32 + base);
                if (platform::read_u32(player + 0x10D4) & 1) != 0 {
                    let mut value = crate::platform::GuestLocal::new( platform::read_f32(player + 0xE8));
                    // observed: `fcmpo`/`fneg` pair, i.e. `if x <= 0.0 { -x }`.
                    if *value <= 0.0 {
                        *value = -*value;
                    }
                    if slot == slots - 1 {
                        let smoothed = crate::platform::GuestLocal::new( fn_8065c210(
                            rate,
                            (value.as_mut_ptr() as *mut f32) as usize,
                            crate::platform::rel(0x807C_8F60),
                        ));
                        abi_call3!(
                            0x8005_2080,
                            player,
                            cell,
                            (smoothed.as_ptr() as *const f32) as u32
                        );
                        if *smoothed == target {
                            platform::write_i32(state, platform::read_i32(state) + 1);
                        }
                    } else {
                        let neighbour = platform::read_u32(this + 0x430 + slot * 4) as usize;
                        if platform::read_f32(neighbour + 0xAC)
                            - platform::read_f32(player + 0xAC)
                            <= near
                        {
                            let mut half = crate::platform::GuestLocal::new( target * platform::read_f32(crate::platform::rel(0x807C_8F94)));
                            let smoothed = crate::platform::GuestLocal::new( fn_8065c210(
                                rate,
                                (value.as_mut_ptr() as *mut f32) as usize,
                                (half.as_mut_ptr() as *mut f32) as usize,
                            ));
                            abi_call3!(
                                0x8005_2080,
                                player,
                                cell,
                                (smoothed.as_ptr() as *const f32) as u32
                            );
                        } else {
                            let smoothed = crate::platform::GuestLocal::new( fn_8065c210(
                                rate,
                                (value.as_mut_ptr() as *mut f32) as usize,
                                crate::platform::rel(0x807C_8F60),
                            ));
                            abi_call3!(
                                0x8005_2080,
                                player,
                                cell,
                                (smoothed.as_ptr() as *const f32) as u32
                            );
                            if crate::game::layouts::DaCastleKokoopaDemo1st::at(this as usize).unk_410() == 2 && *smoothed == target {
                                platform::write_i32(state, platform::read_i32(state) + 1);
                            }
                        }
                    }
                }
            }
            2 => {
                if abi_call1!(0x8005_2030, player) != 0 {
                    abi_call2!(0x8005_1F30, player, 0u32);
                    abi_call2!(0x8005_2170, player, 0x91u32);
                    platform::write_i32(state, platform::read_i32(state) + 1);
                }
            }
            _ => {}
        }

        slot += 1;
    }

    1
}

/// Drives the four wall segments of the key gate from the four player slots.
///
/// For every slot whose bit is set in [`fn_8066e2a0`]'s global mask, the body
/// classifies the segment word at `+0x41C + index * 4`:
///
/// * state `1` - the player is past the gate plane `+0x3E8 - 168.0` on the left
///   (`+0xAC`) axis: add move-state `0x104` to the player, publish
///   `1.5` at `this + player_selector * 4 + 0x3F0` through `0x80052080`, and
///   advance the segment to state `2`;
/// * state `2` - the player is below `(+0xB0 + 112.0)`, or below
///   `(+0xB0 + 48.0)` for character `+0x1090 == 3`, or at or left of the
///   segment plane: clear move-state `0x104` and advance to state `3`;
/// * state `3` - the segment reports "present" and keeps the result at `1`.
///
/// # Original
/// - Ghidra: `FUN_8066e0c0` at `0x8066E0C0` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e0c0_FUN_8066e0c0.c`
///
/// # Arguments
/// * `this` - gate actor; plane `+0x3E8`, height `+0xB0`, four segment planes
///   `+0x3F0..+0x3FC`, four segment states `+0x41C..+0x428`.
///
/// # Returns
/// `1` when every masked-in player left its segment in state `3`, `0` as soon
/// as one did not (the accumulator starts at `1` and is `and`ed per player).
///
/// # Side effects
/// Up to four `0x8005E910`/`0x8005E930` move-state edits, up to four
/// `0x80052080` publishes and the segment-state increments.
///
/// # Safety
/// `this` must be a live gate actor and every player returned by `0x8005F900`
/// must be live; the `+0x6C` selector of a player indexes the `+0x3F0` array
/// without a bounds check, as in the shipped body.
///
/// # Confidence
/// high - the four constants (`0x807C8FD0` = 168.0, `0x807C8FD4` = 112.0,
/// `0x807C8FD8` = 1.5, `0x807C8FDC` = 48.0), the three `fcmpo`/`cror` windows
/// and every call target are literal; the Ghidra export's `GQR0`/`ldexpf`
/// blocks are only the `psq_st`/`psq_l` saves of `f28..f31` and were dropped.
pub unsafe fn fn_8066e0c0(this: usize) -> u32 {
    let plane = platform::read_f32(crate::platform::rel(0x807C_8FD0)); // 168.0
    let reach = platform::read_f32(crate::platform::rel(0x807C_8FD4)); // 112.0
    let weight = platform::read_f32(crate::platform::rel(0x807C_8FD8)); // 1.5
    let low_reach = platform::read_f32(crate::platform::rel(0x807C_8FDC)); // 48.0

    let mut keep = 1u32;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if fn_8066e2a0(this as u32, index) == 0 {
            continue;
        }

        let mut alive = 0u32;
        let left_limit = crate::game::layouts::DaCastleKokoopaDemo1st::at(this as usize).unk_3e8() - plane;
        let height = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        let state_address = this + 0x41C + index as usize * 4;
        let state = platform::read_u32(state_address);

        if state == 1 {
            if platform::read_f32(player + 0xAC) >= left_limit {
                abi_call2!(0x8005_E910, player + 0xEA4, 0x104);
                let mut value = crate::platform::GuestLocal::new( [weight]);
                let selector = platform::read_u8(actor_method0(player, 0x6C) as usize) as i8 as i32;
                let address = (this as u32)
                    .wrapping_add(0x3F0)
                    .wrapping_add((selector as u32).wrapping_mul(4)) as usize;
                abi_call3!(0x8005_2080, player, address, value.as_mut_ptr() as u32);
                platform::write_u32(state_address, state + 1);
            }
        } else if state == 2 {
            let mut limit = reach + height;
            if platform::read_u32(player + 0x1090) == 3 {
                limit = low_reach + height;
            }
            let mut touched = platform::read_f32(player + 0xB0) > limit;
            if !touched {
                let selector =
                    platform::read_u8(actor_method0(player, 0x6C) as usize) as i8 as i32;
                let address = (this as u32)
                    .wrapping_add(0x3F0)
                    .wrapping_add((selector as u32).wrapping_mul(4)) as usize;
                touched = platform::read_f32(address) <= platform::read_f32(player + 0xAC);
            }
            if touched {
                abi_call2!(0x8005_E930, player + 0xEA4, 0x104);
                platform::write_u32(state_address, state + 1);
            }
        } else if state == 3 {
            alive = 1;
        }

        keep &= alive;
    }
    keep
}
