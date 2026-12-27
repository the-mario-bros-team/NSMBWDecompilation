//! `daCastleKokoopaDemo1st_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec8066d800Table, Rec8066f500Current, RecDaCastleKokoopaDemo1stCalcBattleStDemoControlModel, RecDaCastleKokoopaDemo1stCalcBattleStDemoControlNeighbour, RecDaCastleKokoopaDemo1stLeftActor, RecResultOf80162d50CastleKokoopaDemo1st};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DaPlBase};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor, DaCastleKokoopaDemo1st};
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
pub unsafe fn da_castle_kokoopa_demo1st_is_player_entry(_owner: u32, index: u32) -> u32 {
    // observed: `lbz` of the byte at `0x80429CA8`, `slw r0,1,(index & 0xFF)`
    // (six-bit count: 32..63 give 0), `and`, then `(-x | x) >> 31`.
    let bit = (1u64 << ((index & 0xFF) & 63)) as u32;
    u32::from(platform::read_u8(0x8042_9CA8) as u32 & bit != 0)
}

/// Applies the sound `0x73` cue to every player selected by the global mask.
///
/// # Original
/// - Ghidra: `FUN_8066E2D0` at `0x8066E2D0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066e2d0_FUN_8066e2d0.c`
///
/// # Arguments
/// * `owner` - forwarded to [`da_castle_kokoopa_demo1st_is_player_entry`]; otherwise unused.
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
pub unsafe fn da_castle_kokoopa_demo1st_set_flag115(owner: u32) {
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if da_castle_kokoopa_demo1st_is_player_entry(owner, index) != 0 {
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
pub unsafe fn get_height_offset_8066e350(actor: usize) -> f32 {
    let base = if (platform::read_u32(0x8042_9F80) & 0x10) != 0 {
        crate::platform::rel(0x807E_97E0)
    } else {
        crate::platform::rel(0x807E_97DC)
    };
    platform::read_f32(base + (DaCastleKokoopaDemo1st::at(actor).variant() as u32) as usize * 0x1C)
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
pub unsafe fn da_castle_kokoopa_demo1st_kill_player_fireball() {
    let mut current = abi_call2!(0x8016_2D50, 0x69, 0) as usize;
    while current != 0 {
        if RecResultOf80162d50CastleKokoopaDemo1st::at(current).unk_408() == 0
            && abi_call1!(0x8007_0CB0, current + RecResultOf80162d50CastleKokoopaDemo1st::OFFSET_UNK_1EC) != 0
        {
            abi_call1!(0x8004_0EC0, current);
        }
        current = abi_call2!(0x8016_2D50, 0x69, current) as usize;
    }

    let mut current = abi_call2!(0x8016_2D50, 0x68, 0) as usize;
    while current != 0 {
        if RecResultOf80162d50CastleKokoopaDemo1st::at(current).unk_3d4() == 0
            && abi_call1!(0x8007_0CB0, current + RecResultOf80162d50CastleKokoopaDemo1st::OFFSET_UNK_1EC) != 0
        {
            abi_call1!(0x8012_3A00, current);
            RecResultOf80162d50CastleKokoopaDemo1st::at(current).set_unk_3d4(1);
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
pub unsafe fn da_castle_kokoopa_demo1st_calc_battle_st_demo_control(this: usize) -> u32 {
    let count = platform::read_u32(0x8042_9CA0);
    let slots = (count as i32).max(0) as usize;
    let step = platform::read_f32(crate::platform::rel(0x807C_8F58))
        / (platform::read_f32(crate::platform::rel(0x807C_8FA0)) + count as i32 as f32);

    let near = platform::read_f32(crate::platform::rel(0x807C_8F54)); // 24.0
    let target = platform::read_f32(crate::platform::rel(0x807C_8F60)); // 2.5
    let rate = platform::read_f32(crate::platform::rel(0x807C_8F64)); // 0.1

    let mut slot = 0usize;
    while slot < slots {
        let player = platform::read_u32(this + DaCastleKokoopaDemo1st::OFFSET_SLOT_PLAYER + slot * 4) as usize;
        let model = platform::read_u32(player + DActor::OFFSET_VPTR) as usize;
        let character = abi_call1!(RecDaCastleKokoopaDemo1stCalcBattleStDemoControlModel::at(model).unk_6c() as usize, player) as usize;
        let id = platform::read_u8(character) as i8;
        let state = this + DaCastleKokoopaDemo1st::OFFSET_SLOT_STATE + slot * 4;
        // observed: `stfsu f0,0x3F0(r22)` leaves `r22` on the per-character
        // slot, which is also the pointer handed to `0x80052080`.
        let cell = (this as isize + 0x3F0 + (id as isize) * 4) as usize;

        match platform::read_i32(state) {
            1 => {
                let base = DaCastleKokoopaDemo1st::at(this).ramp_base()
                    - platform::read_f32(crate::platform::rel(0x807C_8F58)) * platform::read_f32(crate::platform::rel(0x807C_8F94));
                platform::write_f32(cell, step * (slot + 1) as f32 + base);
                if (DBaseActor::at(player).unk_10d4() & 1) != 0 {
                    let speed = DBaseActor::at(player).speed().x();
                    let magnitude = if speed > 0.0 { speed } else { -speed };
                    if slot == slots - 1 {
                        let mut value = crate::platform::GuestLocal::at_frame(0x14, magnitude);
                        let smoothed = crate::platform::GuestLocal::at_frame(0x20, clamp_and_lerp_floats_8065c210(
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
                        let neighbour = platform::read_u32(this + DaCastleKokoopaDemo1st::OFFSET_SLOT_NEIGHBOUR + slot * 4) as usize;
                        if RecDaCastleKokoopaDemo1stCalcBattleStDemoControlNeighbour::at(neighbour).unk_ac()
                            - DBaseActor::at(player).pos().x()
                            <= near
                        {
                            let mut value = crate::platform::GuestLocal::at_frame(0xc, magnitude);
                            let mut half = crate::platform::GuestLocal::at_frame(8, target * platform::read_f32(crate::platform::rel(0x807C_8F94)));
                            let smoothed = crate::platform::GuestLocal::at_frame(0x18, clamp_and_lerp_floats_8065c210(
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
                            let mut value = crate::platform::GuestLocal::at_frame(0x10, magnitude);
                            let smoothed = crate::platform::GuestLocal::at_frame(0x1c, clamp_and_lerp_floats_8065c210(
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
                            if DaCastleKokoopaDemo1st::at(this as usize).phase() == 2 && *smoothed == target {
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
/// For every slot whose bit is set in [`da_castle_kokoopa_demo1st_is_player_entry`]'s global mask, the body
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
pub unsafe fn da_castle_kokoopa_demo1st_calc_iggy_demo_scroll(this: usize) -> u32 {
    let plane = platform::read_f32(crate::platform::rel(0x807C_8FD0)); // 168.0
    let reach = platform::read_f32(crate::platform::rel(0x807C_8FD4)); // 112.0
    let weight = platform::read_f32(crate::platform::rel(0x807C_8FD8)); // 1.5
    let low_reach = platform::read_f32(crate::platform::rel(0x807C_8FDC)); // 48.0

    let mut keep = 1u32;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if da_castle_kokoopa_demo1st_is_player_entry(this as u32, index) == 0 {
            continue;
        }

        let mut alive = 0u32;
        let left_limit = DaCastleKokoopaDemo1st::at(this as usize).center_x() - plane;
        let height = DBaseActor::at(this as usize).pos().y();
        let state_address = this + DaCastleKokoopaDemo1st::OFFSET_INDEX_STATE + index as usize * 4;
        let state = platform::read_u32(state_address);

        if state == 1 {
            if DBaseActor::at(player).pos().x() >= left_limit {
                abi_call2!(0x8005_E910, player + DaPlBase::OFFSET_UNK_EA4, 0x104);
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
            if DaPlBase::at(player).powerup() == 3 {
                limit = low_reach + height;
            }
            let mut touched = DBaseActor::at(player).pos().y() > limit;
            if !touched {
                let selector =
                    platform::read_u8(actor_method0(player, 0x6C) as usize) as i8 as i32;
                let address = (this as u32)
                    .wrapping_add(0x3F0)
                    .wrapping_add((selector as u32).wrapping_mul(4)) as usize;
                touched = platform::read_f32(address) <= DBaseActor::at(player).pos().x();
            }
            if touched {
                abi_call2!(0x8005_E930, player + DaPlBase::OFFSET_UNK_EA4, 0x104);
                platform::write_u32(state_address, state + 1);
            }
        } else if state == 3 {
            alive = 1;
        }

        keep &= alive;
    }
    keep
}


// ---------------------------------------------------------------------------
// Wave 11: castle-demo, Lemmy-ball, clown, collection-coin and wire-mesh actors
// (0x8066F000..0x806FF900)
// ---------------------------------------------------------------------------

// The five clusters below were selected from the remaining exported state
// tables: the four class-named `da*` tables plus the `dCollectionCoin_c` menu
// table. Each table uses the shared 0x30-byte descriptor template implemented
// by [`register_state_desc`]; the per-state handler word at `descriptor + 0x30`
// comes from the little constant getters translated beside each table.
// The compiler save/restore thunks 0x802DCD68/70/74 and 0x802DCDB4/BC/C0 are
// omitted; they only spill and restore registers and have no Rust-visible
// effect.

/// Registers the three `daCastleKokoopaDemo1st_c` states.
///
/// The class-name node is registered first, then three state descriptors are
/// built. The state strings are `..._c__State_...` (truncated), `...StateI...`
/// and `...StateI...`; the export does not expose enough characters to name the
/// suffixes, so only the string addresses are recorded. All three descriptors
/// use the state vtable `0x807E9B44` and the destructor `0x8066F390`.
///
/// # Original
/// `FUN_8066f000`, `0x8066F000`, 776 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f000_FUN_8066f000.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the configuration words, builds three state descriptors at
/// `0x80829904`/`0x80829944`/`0x80829984`, installs their handler words, and
/// pushes three registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the class string, three names, parameter blocks, vtable and
/// destructor are explicit in the export.
pub unsafe fn register_demo1st_states_8066f000() {
    platform::write_u32(crate::platform::rel(0x807E_97B4), platform::read_u32(0x8042_CF6C));
    // observed: three configuration words copied from main.dol data.
    platform::write_u32(crate::platform::rel(0x807E_97C0), platform::read_u32(crate::platform::rel(0x807C_8FE4)));
    platform::write_u32(crate::platform::rel(0x807E_97C4), platform::read_u32(crate::platform::rel(0x807C_8FE8)));
    platform::write_u32(crate::platform::rel(0x807E_97C8), platform::read_u32(crate::platform::rel(0x807C_8FEC)));

    // unknown: 0x8066F310 has no exported body; it is stored as the callback
    // of the class-name node and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8066_F310), crate::platform::rel(0x8082_98E8));
    platform::write_u32(crate::platform::rel(0x8082_98F4), platform::read_u32(0x8042_CF84));

    // observed: each getter is called before the descriptor is constructed and
    // its return value is stored at descriptor + 0x30.
    let handler0 = return_data_803526b0_8066f410();
    register_state_desc(
        crate::platform::rel(0x8082_9904),
        crate::platform::rel(0x807E_9AB8),
        crate::platform::rel(0x807E_9B44),
        crate::platform::rel(0x807E_9A4C),
        crate::platform::rel(0x8066_F390),
        crate::platform::rel(0x8082_98F8),
    );
    platform::write_u32(crate::platform::rel(0x8082_9904) + 0x30, handler0);

    let handler1 = return_data_803526f0_8066f400();
    register_state_desc(
        crate::platform::rel(0x8082_9944),
        crate::platform::rel(0x807E_9AE8),
        crate::platform::rel(0x807E_9B44),
        crate::platform::rel(0x807E_9A70),
        crate::platform::rel(0x8066_F390),
        crate::platform::rel(0x8082_9938),
    );
    platform::write_u32(crate::platform::rel(0x8082_9944) + 0x30, handler1);

    let handler2 = return_data_80352730_8066f3f0();
    register_state_desc(
        crate::platform::rel(0x8082_9984),
        crate::platform::rel(0x807E_9B14),
        crate::platform::rel(0x807E_9B44),
        crate::platform::rel(0x807E_9A94),
        crate::platform::rel(0x8066_F390),
        crate::platform::rel(0x8082_9978),
    );
    platform::write_u32(crate::platform::rel(0x8082_9984) + 0x30, handler2);
}

/// Destroys one registered `daCastleKokoopaDemo1st_c` state object.
///
/// # Original
/// `FUN_8066f390`, `0x8066F390`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f390_FUN_8066f390.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_state_object_8066f390(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the constant handler object `0x80352730` for a Kokoopa demo state.
///
/// # Original
/// `FUN_8066f3f0`, `0x8066F3F0`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f3f0_FUN_8066f3f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80352730` (a main.dol handler object).
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80352730_8066f3f0() -> u32 {
    0x8035_2730
}

/// Returns the constant handler object `0x803526F0` for a Kokoopa demo state.
///
/// # Original
/// `FUN_8066f400`, `0x8066F400`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f400_FUN_8066f400.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x803526F0` (a main.dol handler object).
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_803526f0_8066f400() -> u32 {
    0x8035_26F0
}

/// Returns the constant handler object `0x803526B0` for a Kokoopa demo state.
///
/// # Original
/// `FUN_8066f410`, `0x8066F410`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066f410_FUN_8066f410.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x803526B0` (a main.dol handler object).
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_803526b0_8066f410() -> u32 {
    0x8035_26B0
}

/// Allocates and constructs the `0x590`-byte key-gate actor.
///
/// # Original
/// - Ghidra: `FUN_8066D590` at `0x8066D590` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d590_FUN_8066d590.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates 0x590 bytes, runs the base constructor `0x80066FC0`, installs
/// class vtable `0x807E9910`, initialises the message/string object at `+0x460`
/// (then overwrites its vtable with `0x80310ED8`), and clears `+0x3D8`,
/// `+0x574`/`+0x578`, the two bytes `+0x57C`/`+0x57D` and `+0x580`/`+0x584`.
///
/// # Safety
/// The heap and the base constructor must be ready.
///
/// # Confidence
/// high - the allocation size, vtable and every store are literal.
pub unsafe fn da_castle_kokoopa_demo1st_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x590) as usize;
    if actor != 0 {
        // observed: the export drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        DaCastleKokoopaDemo1st::at(actor).set_unk_3d8(0);
        platform::write_u32(actor + DaCastleKokoopaDemo1st::OFFSET_VPTR, crate::platform::rel(0x807E_9910));
        abi_call1!(0x802D_7AA0, actor + DaCastleKokoopaDemo1st::OFFSET_EFFECT);
        DaCastleKokoopaDemo1st::at(actor).set_unk_574(0);
        DaCastleKokoopaDemo1st::at(actor).set_unk_578(0);
        DaCastleKokoopaDemo1st::at(actor).set_unk_57c(0);
        DaCastleKokoopaDemo1st::at(actor).set_unk_57d(0);
        DaCastleKokoopaDemo1st::at(actor).set_unk_580(0);
        DaCastleKokoopaDemo1st::at(actor).set_unk_584(0);
        DaCastleKokoopaDemo1st::at(actor).set_effect(0x8031_0ED8);
    }
    actor
}

/// Starts the key-gate actor: places the four spawned objects and arms them.
///
/// The variant word at `+0x04` (masked to four bits) selects one row of the
/// 0x1C-stride table at `0x807E97D8`. The row supplies the height offset, the
/// gap to the second object and the two vertical lanes.
///
/// # Original
/// - Ghidra: `FUN_8066D800` at `0x8066D800` (668 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066d800_FUN_8066d800.c`
///
/// # Arguments
/// * `actor` - live key-gate actor. Ghidra loses this argument after the
///   `0x802DCD74` register-save thunk; it is the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform fields `+0x3E8`/`+0x3EC`/`+0x3F0`/`+0x400`/`+0x440`,
/// the four spawn results at `+0x444`/`+0x448`/`+0x44C`/`+0x450` (types `0x1E`,
/// `0x21`, `0x21`, `0x22` through `0x80064680`), patches the first spawn's
/// position, publishes `DAT_80829888` to the type-`0x22` object, and sets the
/// thirteen state words at `+0x408..+0x438`.
///
/// # Safety
/// The actor must be live, the table readable, and the object factory working.
///
/// # Confidence
/// high - every table offset, constant, store and spawn call is literal; the
/// lost `this` is reconstructed from the `0x802DCD74` save thunk.
pub unsafe fn init_demo_and_spawn_actors_8066d800(actor: usize) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    let variant = platform::read_u32(actor + 4) & 0xF;
    DaCastleKokoopaDemo1st::at(actor as usize).set_variant((variant) as i32);

    let table = crate::platform::rel(0x807E_97D8) + variant as usize * 0x1C;
    let step = platform::read_f32(crate::platform::rel(0x807C_8F8C));
    let bias = platform::read_f32(crate::platform::rel(0x807C_8F90));
    let scale = platform::read_f32(crate::platform::rel(0x807C_8F94));
    let three = platform::read_u32(crate::platform::rel(0x807C_8F98));
    let above = platform::read_f32(crate::platform::rel(0x807C_8F9C));
    let near = platform::read_f32(crate::platform::rel(0x807C_8FA0));
    let plane = platform::read_u32(crate::platform::rel(0x807C_8FA4));
    let lift = platform::read_f32(crate::platform::rel(0x807C_8FA8));
    let extra = platform::read_f32(crate::platform::rel(0x807C_8FAC));
    let pad = platform::read_u32(crate::platform::rel(0x807C_8FB0));

    let base_x = DBaseActor::at(actor as usize).pos().x();
    let base_y = DBaseActor::at(actor as usize).pos().y();

    let center = base_x + step * ((bias + Rec8066d800Table::at(table).unk_0()) * scale);
    DaCastleKokoopaDemo1st::at(actor as usize).set_center_x(center);

    let depth = Rec8066d800Table::at(table).unk_c();
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_3f0(three);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_3f4(three);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_3f8(three);
    DaCastleKokoopaDemo1st::at(actor as usize).set_ramp_base(center + step * depth);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_3fc(three);

    let ceiling = platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x40);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_400(above + center);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_404(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_43c(three);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_440(center - ceiling * scale);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_454(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_458(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_45c(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_3e4(0);

    let lane_a = base_y + step * Rec8066d800Table::at(table).unk_14();
    let lane_b = base_y + step * platform::read_f32(table + 0x18);
    let half_gap = step * (near + Rec8066d800Table::at(table).unk_0() * scale);
    let left_x = center - half_gap;
    let right_x = center + half_gap;

    // observed: the four spawns pass `r1 + 0x20`, `0x2C`, `0x14` and `8`;
    // 0x80064680 keeps each slot's address in `0x80429D98`.
    let mut left = crate::platform::GuestLocal::at_frame(0x20, [left_x.to_bits(), lane_a.to_bits(), plane]);
    let first = abi_call6!(
        0x8006_4680,
        0x21,
        actor,
        0,
        left.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    DaCastleKokoopaDemo1st::at(actor as usize).set_left_actor(first as u32);

    let mut right = crate::platform::GuestLocal::at_frame(0x2C, [right_x.to_bits(), lane_b.to_bits(), plane]);
    let second = abi_call6!(
        0x8006_4680,
        0x21,
        actor,
        0,
        right.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    DaCastleKokoopaDemo1st::at(actor as usize).set_right_actor(second as u32);

    left[1] = (f32::from_bits(left[1]) + lift).to_bits();
    let first = DaCastleKokoopaDemo1st::at(actor).left_actor() as usize;
    if first != 0 {
        DBaseActor::at(first).pos().set_x(f32::from_bits(left[0]));
        DBaseActor::at(first).pos().set_y(f32::from_bits(left[1]));
        DBaseActor::at(first).pos().set_z(f32::from_bits(left[2]));
    }

    let offset = get_height_offset_8066e350(actor);
    let mut middle = crate::platform::GuestLocal::at_frame(0x14, [
        DaCastleKokoopaDemo1st::at(actor as usize).center_x().to_bits(),
        (DBaseActor::at(actor).pos().y() + step * (extra + offset)).to_bits(),
        three,
    ]);
    let third = abi_call6!(
        0x8006_4680,
        0x22,
        actor,
        0,
        middle.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    DaCastleKokoopaDemo1st::at(actor as usize).set_middle_actor(third as u32);
    if third != 0 {
        // observed: the class vtable at +0x60 supplies slot +0xD4.
        let function = actor_method(third, 0xD4);
        let publish = crate::platform::guest_fn!(function, fn(u32, u32) -> u32);
        publish(third as u32, crate::platform::rel(0x8082_9888));
    }

    let variant = DaCastleKokoopaDemo1st::at(actor).variant() as u32;
    let table = crate::platform::rel(0x807E_97D8u32).wrapping_add(variant.wrapping_mul(0x1C)) as usize;
    let mut low = crate::platform::GuestLocal::at_frame(8, [
        DaCastleKokoopaDemo1st::at(actor as usize).center_x().to_bits(),
        (DBaseActor::at(actor).pos().y() + step * Rec8066d800Table::at(table).unk_10()).to_bits(),
        pad,
    ]);
    let fourth = abi_call6!(
        0x8006_4680,
        0x1E,
        actor,
        0,
        low.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    DaCastleKokoopaDemo1st::at(actor as usize).set_low_actor(fourth as u32);

    DaCastleKokoopaDemo1st::at(actor as usize).set_slot_state(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_phase((1) as i32);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_414(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_418(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_index_state(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_420(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_424(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_428(1);
    DaCastleKokoopaDemo1st::at(actor as usize).set_slot_player(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_slot_neighbour(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_434(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_438(0);
    DaCastleKokoopaDemo1st::at(actor as usize).set_unk_408(1);
}

/// Gate that keeps the key-gate actor active while a player is present.
///
/// # Original
/// - Ghidra: `FUN_8066DAF0` at `0x8066DAF0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066daf0_FUN_8066daf0.c`
///
/// # Arguments
/// * `actor` - live key-gate actor; variant `+0x3E0`.
///
/// # Returns
/// `0` only when a player controller exists, the variant is not in state
/// `0x17`, and the global flag word `0x80429F80` bit 4 is clear; `1` otherwise.
///
/// # Safety
/// The player-manager globals must be initialised.
///
/// # Confidence
/// high - the three conditions and the two returns are literal.
pub unsafe fn check_query_and_flag_gate_8066daf0(actor: usize) -> u32 {
    let variant = (DaCastleKokoopaDemo1st::at(actor).variant() as u32);
    if call0_ret(0x800F_BFB0) != 0 {
        if abi_call2!(0x800F_AE40, variant, 0x17) == 0
            && (platform::read_u32(0x8042_9F80) & 0x10) == 0
        {
            return 0;
        }
    }
    1
}

/// Pushes the running second count into the number-sprite slot for the variant.
///
/// # Original
/// - Ghidra: `FUN_8066DCF0` at `0x8066DCF0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066dcf0_FUN_8066dcf0.c`
///
/// # Arguments
/// * `actor` - live key-gate actor; first spawn `+0x448`, variant `+0x3E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects sprite id `0x314 + variant`, subtracts the first spawn's `x` from the
/// scene clock (`0x800B30C0`) and pushes the truncated difference through the
/// sprite manager's virtual `+0x2C` at `0x80429D64`.
///
/// # Safety
/// The sprite manager must be live and `+0x3E0` must index the seven ids.
///
/// # Confidence
/// medium - the ids, the subtraction and the virtual call are literal; the
/// manager's role is `// inferred:` from the `0x2C` slot.
pub unsafe fn send_variant_id_value_8066dcf0(actor: usize) {
    const IDS: [u32; 7] = [0x314, 0x315, 0x316, 0x317, 0x318, 0x319, 0x31A];

    let clock = call0_f32(0x800B_30C0) as f64;
    let first = DaCastleKokoopaDemo1st::at(actor).left_actor() as usize;
    let origin = RecDaCastleKokoopaDemo1stLeftActor::at(first).unk_ac() as f64;
    // observed 0x8066DD5C `fsubs f0,f1,f0` then 0x8066DD6C `fctiwz`: the difference is
    // rounded to single before the truncation.
    let value = (clock as f32 - origin as f32) as i32;

    let index = (DaCastleKokoopaDemo1st::at(actor).variant() as u32) as usize;
    // observed: the original places the seven-word array on the guest stack and
    // indexes it via `lwzx`; keep it in GuestLocal so out-of-range synthetic
    // variants never fault the host process.
    let ids = crate::platform::GuestLocal::at_frame(8, IDS);
    let sprite = if let Some(&id) = IDS.get(index) {
        id
    } else {
        let addr = (ids.as_ptr() as u32).wrapping_add((index as u32).wrapping_mul(4)) as usize;
        platform::read_u32(addr)
    };

    let manager = platform::read_u32(0x8042_9D64) as usize;
    let function = ptr_at(ptr_at(manager) + 0x2C);
    let push = crate::platform::guest_fn!(function, fn(u32, u32, u32, u32) -> u32);
    push(manager as u32, sprite, (value as i16) as i32 as u32, 0);
}

/// Compares the part of `name` after the first `:` with the object's own name.
///
/// Same body as [`compare_name_suffix_806628d0`]; this is the fifth of five copies in the
/// `0x8066` block.
///
/// # Original
/// - Ghidra: `FUN_8066f5e0` at `0x8066F5E0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f5e0_FUN_8066f5e0.c`
///
/// # Arguments
/// * `object` - object whose vtable provides the name through slot `+0x20`.
/// * `name` - NUL-terminated string to compare.
///
/// # Returns
/// `true` when both strings match after the first `:` of each.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable.
///
/// # Confidence
/// high - the instruction words are identical to `0x806628d0` except for the
/// three branch displacements, which land on the same relative targets.
pub unsafe fn compare_name_suffix_8066f5e0(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let own_name = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_8066f500` at `0x8066f500` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f500_FUN_8066f500.c`
///
/// # Arguments
/// * `node` - head of a chain linked through `+0x30`.
///
/// # Returns
/// The node whose child answers the virtual query `+0xC` with a non-zero value,
/// after five unrolled steps and one self-recursive continuation.
///
/// # Side effects
/// Only the virtual query calls; nothing is written.
///
/// # Safety
/// Every object on the chain must be live and expose vtable slot `+0xC`.
///
/// # Confidence
/// medium - identical byte pattern to `0x806627F0`; the query's `this` argument
/// is dropped by Ghidra and inferred to be the child object.
pub unsafe fn find_ancestor_with_child_8066f500(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec8066f500Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x8066_F500u32), || find_ancestor_with_child_8066f500(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8066f6a0` at `0x8066F6A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f6a0_FUN_8066f6a0.c`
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
/// - Ghidra: `FUN_8066f6a0` at `0x8066F6A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f6a0_FUN_8066f6a0.c`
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
pub unsafe fn call_interface_slot_18_8066f6a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8066f6d0` at `0x8066F6D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f6d0_FUN_8066f6d0.c`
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
/// - Ghidra: `FUN_8066f6d0` at `0x8066F6D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8066f6d0_FUN_8066f6d0.c`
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
pub unsafe fn call_interface_slot_24_8066f6d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
