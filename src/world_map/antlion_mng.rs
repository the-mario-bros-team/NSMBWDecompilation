//! `daWmAntlionMng_c`: the manager that spawns and times the world-map
//! antlions, 11 functions.
//!
//! Start at [`da_wm_antlion_mng_ctor`] (the constructor). The fields are typed by the
//! [`DaWmAntlionMng`] view of guest memory
//! (`layouts/worldmap/daWmAntlionMng_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DaWmAntlionMng, Rec8075bd20Entry, Rec8075be90Part, SceneA18C};
use super::engine::*;


/// Initialises the shared `+0x188` sub-object and installs the class vtable.
///
/// # Original
/// - Ghidra: `FUN_8075b6b0` at `0x8075B6B0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b6b0_FUN_8075b6b0.c`
///
/// # Arguments
/// * `this` - the object being constructed; `+0x60` class vtable, `+0x188`
///   sub-object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x800F5FD0(this)`, stores `0x80814568` at `+0x60` and constructs the
/// `+0x188` sub-object through `0x80069020`.
///
/// # Safety
/// `this` must be a writable object of at least `0x18C` bytes.
///
/// # Confidence
/// medium - the vtable word, both offsets and both calls are literal; the class
/// identity behind `0x80814568` and the role of `0x800F5FD0` are not claimed.
pub unsafe fn da_wm_antlion_mng_ctor(this: usize) -> u32 {
    let antlion_mng = DaWmAntlionMng::at(this);
    // unknown: 0x800F5FD0 is the shared base hook; it is called with `this`.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmAntlionMng::OFFSET_VPTR, crate::platform::rel(0x8081_4568));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x188);
    this as u32
}


/// Clears the pending word at `+0x1A8`.
///
/// # Original
/// - Ghidra: `FUN_8075b8b0` at `0x8075B8B0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b8b0_FUN_8075b8b0.c`
///
/// # Arguments
/// * `this` - the owner of the `+0x1A8` word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x1A8`.
///
/// # Safety
/// `this + 0x1A8` must be writable.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn set_unk_1a8_8075b8b0(this: usize) {
    let antlion_mng = DaWmAntlionMng::at(this);
    antlion_mng.set_unk_1a8(0);
}

/// Raises both words at `+0x1A4` and `+0x1A8` to `1`.
///
/// # Original
/// - Ghidra: `FUN_8075b8d0` at `0x8075B8D0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b8d0_FUN_8075b8d0.c`
///
/// # Arguments
/// * `this` - the owner of the two words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `+0x1A4` and `+0x1A8`.
///
/// # Safety
/// Both words must be writable.
///
/// # Confidence
/// high - two literal stores.
pub unsafe fn set_unk_1a4_and_1a8_8075b8d0(this: usize) {
    let antlion_mng = DaWmAntlionMng::at(this);
    antlion_mng.set_unk_1a4(1);
    antlion_mng.set_unk_1a8(1);
}

/// Runs `0x8075B8B0(this)` when `0x8075C070(this)` reports non-zero.
///
/// # Original
/// - Ghidra: `FUN_8075b8e0` at `0x8075B8E0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075b8e0_FUN_8075b8e0.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Conditionally calls `0x8075B8B0(this)`.
///
/// # Safety
/// `this` must be valid for both callees.
///
/// # Confidence
/// high - `cmpi`/`bc 12,2` guard the second call, and both targets are direct
/// branches.
pub unsafe fn run_action_if_check_passes_8075b8e0(this: usize) {
    if abi_call1!(crate::platform::rel(0x8075_C070), this) != 0 {
        abi_call1!(crate::platform::rel(0x8075_B8B0), this);
    }
}

/// Drives the seven-state `+0x1A4` timer that plays the `0xBF8`-strided world
/// effect and reports completion.
///
/// # Original
/// - Ghidra: `FUN_8075c070` at `0x8075C070` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c070_FUN_8075c070.c`
///
/// # Arguments
/// * `this` - owner of the `+0x1A4` state and the `+0x1AC` timer.
///
/// # Returns
/// `1` once the state reaches `7`, otherwise `0`.
///
/// # Safety
/// `this` must be live; the `0x8042A18C` world must be initialised before
/// state `5` expires.
///
/// # Side effects
/// Calls `0x8075BE90(this, 0, 1)` in states `3`/`4`, plays the world effect
/// through `0x800EF700` in state `5`, and rewrites `+0x1A4`/`+0x1AC`.
///
/// # Confidence
/// high - the `0x3C`/`0x14`/`0x1E` timers, the `3064`/`0x1A0` world record
/// layout and the signed `addic.`/`< 1` tests are literal.
pub unsafe fn run_effect_state_machine_8075c070(this: usize) -> u32 {
    let antlion_mng = DaWmAntlionMng::at(this);
    let mut finished = 0u32;
    let state = antlion_mng.unk_1a4() as i32;
    if state == 1 {
        antlion_mng.set_unk_1ac(0x3C);
        antlion_mng.set_unk_1a4(2);
    } else if state == 2 {
        let timer = (antlion_mng.unk_1ac() as i32) - 1;
        antlion_mng.set_unk_1ac((timer) as u32);
        if timer < 0 {
            antlion_mng.set_unk_1a4(3);
        }
    } else if state == 3 {
        crate::platform::in_frame(crate::platform::rel(0x8075_BE90u32), || set_antlion_models_per_occupied_slot_8075be90(this, 0, 1));
        antlion_mng.set_unk_1a4(4);
    } else if state == 4 {
        crate::platform::in_frame(crate::platform::rel(0x8075_BE90u32), || set_antlion_models_per_occupied_slot_8075be90(this, 0, 1));
        antlion_mng.set_unk_1a4(5);
        antlion_mng.set_unk_1ac(0x14);
    } else if state == 5 {
        if (antlion_mng.unk_1ac() as i32) < 1 {
            let world = platform::read_u32(0x8042_A18C) as usize;
            let world_scene = SceneA18C::at(world);
            let record = (world_scene.unk_338c() as u32) as usize;
            abi_call1!(0x800E_F700, world + record * 0xBF8 + 0x1A0);
            antlion_mng.set_unk_1ac(0x1E);
            antlion_mng.set_unk_1a4(6);
        } else {
            let timer = (antlion_mng.unk_1ac() as i32) - 1;
            antlion_mng.set_unk_1ac((timer) as u32);
        }
    } else if state == 6 {
        if (antlion_mng.unk_1ac() as i32) < 1 {
            antlion_mng.set_unk_1a4(7);
        } else {
            let timer = (antlion_mng.unk_1ac() as i32) - 1;
            antlion_mng.set_unk_1ac((timer) as u32);
        }
    } else if state == 7 {
        finished = 1;
    }
    finished
}

/// Emits the two pair entries for the two `id`-filtered actor lists.
///
/// Each pass asks `0x8075BB60` for two ids of one layer class (kind `0` then
/// kind `1`) and, when the request succeeds, clears the pending byte at
/// `0x80814560`, queues cue `0x28E` and, for every non-negative id, writes the
/// id name/count through `0x800BBDD0`, sets its decimal label, projects it with
/// `0x80100200` and posts the resulting position through `0x80105240`.
///
/// # Original
/// - Ghidra: `FUN_8075bd20` at `0x8075BD20` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075bd20_FUN_8075bd20.c`
///
/// # Arguments
/// * `this` - manager forwarded as the `r3` argument of `0x8075BB60`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr_20` artefact; `r3` survives.
///
/// # Side effects
/// Writes `0x80814560`, two pending id words, the label/name caches behind
/// `0x8042A18C` and posts up to four position cues.
///
/// # Safety
/// The actor table at `0x8042A18C`, the name table at `0x80429F7C` and the cue
/// manager at `0x8042A27C` must be live.
///
/// # Confidence
/// medium - every register, the `0..2` loop bounds, the two ids `0`/`1`
/// (`0x807CEBF0`/`0x807CEBF4`) and the `0x58` cue type are literal; the roles of
/// `0x800BBDD0`, `0x800EF570` and `0x80100200` are unknown beyond their argument
/// shapes.
pub unsafe fn emit_enemy_pair_entries_8075bd20(this: usize) {
    // observed: 0x807CEBF0 = 0, 0x807CEBF4 = 1 - the two layer classes.
    let ids = [
        platform::read_u32(crate::platform::rel(0x807C_EBF0)),
        platform::read_u32(crate::platform::rel(0x807C_EBF4)),
    ];
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let names = platform::read_u32(0x8042_9F7C);

    for pass in 0..2usize {
        let mut found = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
        let out = found.as_mut_ptr() as usize;
        // unknown: 0x8075BB60 fills up to two ids of one class and returns 1
        // when it found the requested count.
        if crate::platform::in_frame(crate::platform::rel(0x8075_BB60u32), || collect_random_point_ids_8075bb60(
            this,
            out,
            2u32,
            ids[pass],
            platform::read_u8(crate::platform::rel(0x8081_4560)) as u32,
        )) == 0
        {
            continue;
        }

        platform::write_u8(crate::platform::rel(0x8081_4560), 0);
        // unknown: 0x8006C500 queues an effect/sound by id; 0x28E is literal.
        abi_call2!(D_BASE_SEARCH_BASE_BY_PROF_NAME, 0x28Eu32, 0u32);

        for slot in 0..2usize {
            let id = found[slot];
            if (id as i32) < 0 {
                continue;
            }
            // unknown: 0x800F56B0 resolves the current element of the actor
            // table; its `+3` byte is a decimal digit.
            // observed: r4 = the slot's id (`lwz r4,0(r26)`), the element index.
            let entry = abi_call2!(D_CSV_DATA_GET_POINT_NAME, scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394, id);
            let digit = Rec8075bd20Entry::at(entry as usize).unk_3() as i8;

            // observed: `bl 0x800BBBD0` (dInfo_c::SetMapEnemyInfo).
            abi_call5!(
                D_INFO_SET_MAP_ENEMY_INFO,
                names,
                world_scene.unk_3388(),
                (slot + pass * 2) as u32,
                (world_scene.unk_338c() as u32),
                id
            );
            // unknown: 0x800EF570 sets one decimal label from `digit - '0'`.
            abi_call4!(
                D_WM_MAP_MODEL_SET_ANTLION,
                scene + (world_scene.unk_338c() as u32) as usize * 0xBF8 + 0x1A0,
                1u32,
                (digit - 0x30) as u32,
                1u32
            );

            // observed: 0x80100200 projects one id into a three-float point
            // ([`crate::engine::globals::get_point_pos_80100200`]).
            let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call3!(0x8010_0200, point.as_mut_ptr() as u32, scene, id);
            // observed: the body copies the three words to a second stack slot
            // before the cue; the copy has no other reader.
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x58u32,
                point.as_ptr() as u32,
                1u32
            );
        }
    }
}

/// Collects the live actor ids of one layer class and returns `count` of them
/// in random order.
///
/// # Original
/// - Ghidra: `FUN_8075bb60` at `0x8075BB60` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075bb60_FUN_8075bb60.c`
///
/// # Arguments
/// * `this` - manager handle. The body never reads it (the entry `r3` is the
///   first register clobbered by a `lis`), but it is kept so the call site in
///   [`emit_enemy_pair_entries_8075bd20`] keeps its `r3 = this` convention.
/// * `out` - caller buffer of at least `count` words; receives the ids.
/// * `count` - how many ids to produce; the body writes exactly `count`.
/// * `class` - layer class: `0` probes the `0x400` bit, `1` probes `0x800`, any
///   other value collects nothing.
/// * `flag` - when non-zero, the id equal to `[0x8042A1A0]+0x22C` is skipped.
///
/// # Returns
/// `1` when `count` ids were written, `0` when fewer than `count` candidates
/// exist (in which case `out` is untouched).
///
/// # Side effects
/// Reads the actor table at `0x8042A18C`, calls the layer-bit probe
/// `0x800F57C0` once per candidate and the random-index generator `0x800B2ED0`
/// once per returned id, and overwrites `out[0..2]` with `-1` for each live
/// layer slot reported by `0x800FC140`.
///
/// # Safety
/// `out` must hold `count` words. The original accumulates its candidates in an
/// 88-byte (`22`-word) frame slot at `r1+8` and would overflow that slot when
/// more than 22 actors match; this translation sizes the buffer for the
/// maximum possible `0xC0` matches so it cannot corrupt its own frame. Results
/// are identical for every run that fits the original 22-word slot.
///
/// # Confidence
/// high - the `0x400`/`0x800` probe bits, the `0xC0` candidate bound, the nine
/// `-1` initialisers, the `>0`/`!=current` acceptance test and the two-slot
/// `0x800FC140` sweep are all literal in the words; only the meaning of the
/// callees is inferred.
pub unsafe fn collect_random_point_ids_8075bb60(this: usize, out: usize, count: u32, class: u32, flag: u32) -> u32 {
    let _ = this;

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);

    // observed: `r1+8..r1+0x28` is cleared to -1 (nine words); every later read
    // is of a slot that was written by the loop below, so only the shape of the
    // buffer matters.
    let mut ids = [0i32; 0xC0];
    for slot in ids.iter_mut().take(9) {
        *slot = -1;
    }

    let mut found = 0usize;
    let mut candidate = 0u32;
    while class <= 1 && candidate < 0xC0 {
        // observed: `scene + scene[0x338C] * 0x16518 + 0x3394` is the actor
        // table of the current level; the third argument is the layer bit.
        let table = scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394;
        let layer = if class == 0 { 0x400u32 } else { 0x800u32 };
        if abi_call3!(0x800F_57C0, table, candidate, layer) != 0 {
            ids[found] = candidate as i32;
            found += 1;
        }
        candidate += 1;
    }

    if (found as i32) < count as i32 {
        return 0;
    }

    // unknown: 0x8042A1A0 is a manager whose `+0x22C` word is the id to skip
    // when `flag` is set.
    let current = platform::read_u32(platform::read_u32(0x8042_A1A0) as usize + 0x22C);

    let mut cursor = out;
    let mut picked = 0u32;
    loop {
        // observed: `0x800B2ED0(found)` returns a draw in `0..found`; the
        // original multiplies it by 4 and masks to 29 bits.
        let index = (abi_call1!(D_GAME_COM_GET_RANDOM, found as u32) & 0x3FFF_FFFF) as usize;
        if index >= ids.len() {
            // unreachable: the generator returns a value below `found`.
            break;
        }
        let value = ids[index];
        // observed: `0 < v && (flag == 0 || current != v)`.
        if value > 0 && (flag == 0 || current != value as u32) {
            platform::write_u32(cursor, value as u32);
            cursor += 4;
            picked += 1;
            ids[index] = -1;
        }
        if picked == count {
            break;
        }
    }

    // observed: both entries of the requested layer pair are blanked with -1
    // when the world probe reports them live (the store targets `out[0..2]`,
    // not the tail of the list).
    let mut cursor = out;
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let mut slot = 0u32;
    while slot < 2 {
        // unknown: 0x800FC140(world, layer slot) reports whether the slot is
        // live; 0x8042A18C+0x3388 is the world handle.
        let probe = abi_call2!(
            D_WM_LIB_GET_ENEMY_REVIVAL_COUNT,
            world_scene.unk_3388(),
            class.wrapping_mul(2).wrapping_add(slot)
        ) as i32;
        if probe > 0 {
            platform::write_u32(cursor, 0xFFFF_FFFF);
        }
        cursor += 4;
        slot += 1;
    }

    1
}

/// Probes both entries of the current world mode and reports whether one is
/// unused.
///
/// # Original
/// - Ghidra: `FUN_8075c010` at `0x8075C010` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c010_FUN_8075c010.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` as soon as `0x800F_C140(world, slot)` returns zero, else `0`.
///
/// # Side effects
/// Reads the world-mode byte `0x8042_A24D` twice (once per iteration, as the raw
/// words reload it) and probes slots `0` and `1`.
///
/// # Safety
/// Requires the main.dol world state to be initialised.
///
/// # Confidence
/// high - the two-iteration bound, the `lbz` reload inside the loop and both
/// return constants are literal; `0x800F_C140` is the world-mode predicate
/// already documented for [`recompute_rail_position_807a0090`].
pub unsafe fn check_free_revival_slot_8075c010() -> u32 {
    let mut slot = 0u32;
    while slot < 2 {
        let world = platform::read_u8(0x8042_A24D) as u32;
        if abi_call2!(D_WM_LIB_GET_ENEMY_REVIVAL_COUNT, world, slot) == 0 {
            return 1;
        }
        slot += 1;
    }
    0
}

/// Marks the first unused world-mode entry as state `4`.
///
/// # Original
/// - Ghidra: `FUN_8075c1c0` at `0x8075C1C0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075c1c0_FUN_8075c1c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes slots `0` and `1` with `0x800F_C140(world, slot)`; the first slot that
/// reports zero is written through `0x800F_C190(world, slot, 4)` and the loop
/// stops.
///
/// # Safety
/// Requires the main.dol world state to be initialised.
///
/// # Confidence
/// high - the loop bound, the early return after the setter and the literal
/// state `4` are literal; `0x800F_C140`/`0x800F_C190` are the predicate and
/// setter pair already used together in [`recompute_rail_position_807a0090`]'s neighbours.
pub unsafe fn mark_free_revival_slot_8075c1c0() {
    let mut slot = 0u32;
    while slot < 2 {
        let world = platform::read_u8(0x8042_A24D) as u32;
        if abi_call2!(D_WM_LIB_GET_ENEMY_REVIVAL_COUNT, world, slot) == 0 {
            abi_call3!(D_WM_LIB_SET_ENEMY_REVIVAL_COUNT, world, slot, 4);
            return;
        }
        slot += 1;
    }
}

/// Releases the four name entries held by the two `0..2` slot passes.
///
/// For every pass/slot pair it asks `0x800BBC10` for the entry word and, when
/// the second word is non-negative, releases the name through `0x800BBBD0`
/// with count `-1`.
///
/// # Original
/// - Ghidra: `FUN_8075bf70` at `0x8075BF70` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075bf70_FUN_8075bf70.c`
///
/// # Arguments
/// None; the actor table and name table come from globals.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two release calls per non-negative entry; touches the name table at
/// `0x80429F7C` and the scene at `0x8042A18C`.
///
/// # Safety
/// The scene at `0x8042A18C` and the name table at `0x80429F7C` must be live.
///
/// # Confidence
/// high - the sibling [`emit_enemy_pair_entries_8075bd20`] uses the same `0x3388`/`0x338C` fields
/// and the same two call shapes; the `-1` count and the `>= 0` test are literal.
pub unsafe fn clear_map_enemy_info_8075bf70() {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let names = platform::read_u32(0x8042_9F7C);

    for pass in 0..2usize {
        for slot in 0..2usize {
            let index = (slot + pass * 2) as u32;
            let mut entry = crate::platform::GuestLocal::new( [0u32; 2]);
            // unknown: 0x800BBC10 reads one name/entry pair into the buffer.
            abi_call4!(
                D_INFO_GET_MAP_ENEMY_INFO,
                names,
                world_scene.unk_3388(),
                index,
                entry.as_mut_ptr() as u32
            );

            if (entry[1] as i32) >= 0 {
                // unknown: 0x800BBBD0 stores/releases one name with count -1.
                abi_call5!(
                    D_INFO_SET_MAP_ENEMY_INFO,
                    names,
                    world_scene.unk_3388(),
                    index,
                    (world_scene.unk_338c() as u32),
                    0xFFFF_FFFFu32
                );
            }
        }
    }
}

/// Plays one `0x800EF570` cue per occupied slot of the two-by-two
/// `0x800BBC10` grid, at the character offset of the resolved part record.
///
/// # Original
/// - Ghidra: `FUN_8075be90` at `0x8075BE90` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8075be90_FUN_8075be90.c`
///
/// # Arguments
/// * `_this` - the receiver passed by [`run_effect_state_machine_8075c070`]; the body never reads it.
/// * `first` - `r4`, forwarded unchanged as the second `0x800EF570` argument.
/// * `second` - `r5`, forwarded unchanged as the fourth `0x800EF570` argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two nested two-step loops (`slot = outer * 2 + inner`). Each iteration calls
/// `0x800BBC10(course, scene[+0x3388], slot, &record)` and, when
/// `record[1] >= 0`, resolves `scene + scene[+0x338C] * 0x16518 + 0x3394`
/// through `0x800F56B0` and calls
/// `0x800EF570(scene + scene[+0x338C] * 0xBF8 + 0x1A0, first, char - '0', second)`
/// where `char` is the signed byte at `part + 3`.
///
/// # Safety
/// The `0x8042A18C` scene and `0x80429F7C` course globals must be initialised and
/// the resolved records valid.
///
/// # Confidence
/// high - the loop bounds, `2`-step outer offset, `0x16518`/`0xBF8` strides,
/// `+0x3388`/`+0x338C`/`+0x3394`/`+0x1A0` offsets, the `extsb` then `- 0x30`
/// character conversion and the `record[1] >= 0` gate are literal. The
/// export's `extraout_r4` placeholder is `r24` (`first`); `func_0x802dcd64` is
/// the `_savegpr_24` helper. `this` is unused, which is why the exact signature
/// is `set_antlion_models_per_occupied_slot_8075be90(_this: usize, first: u32, second: u32)`.
pub unsafe fn set_antlion_models_per_occupied_slot_8075be90(_this: usize, first: u32, second: u32) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 4]);

    let mut outer = 0u32;
    let mut offset = 0u32;
    while outer < 2 {
        let mut inner = 0u32;
        while inner < 2 {
            abi_call4!(
                D_INFO_GET_MAP_ENEMY_INFO,
                course,
                world_scene.unk_3388(),
                offset + inner,
                record.as_mut_ptr() as u32
            );
            if record[1] as i32 >= 0 {
                let index = (world_scene.unk_338c() as u32) as usize;
                let part = abi_call2!(D_CSV_DATA_GET_POINT_NAME, scene + index * 0x16518 + 0x3394, record[1]);
                let character = (Rec8075be90Part::at(part as usize).unk_3() as i8 as i32) - 0x30;
                abi_call4!(
                    D_WM_MAP_MODEL_SET_ANTLION,
                    scene + index * 0xBF8 + 0x1A0,
                    first,
                    character as u32,
                    second
                );
            }
            inner += 1;
        }
        outer += 1;
        offset += 2;
    }
}
