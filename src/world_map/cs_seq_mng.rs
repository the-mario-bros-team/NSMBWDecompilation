//! `dCsSeqMng_c`: the manager that plays the map's scripted cutscenes, 17
//! functions.
//!
//! Start at [`d_cs_seq_mng_ctor`] (its first function). The fields are typed by the
//! [`DCsSeqMng`] view of guest memory (`layouts/worldmap/dCsSeqMng_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::WmWordCell;
use crate::game::bases::*;
use crate::game::layouts::RecResetScreenChildObjectCrateRel0x80834470;
use crate::game::layouts::{DCsSeqMng, DInfo, DWCamera, Rec807a7220Save};
use super::engine::*;

/// `"cameraA"`
const STR_CAMERAA: usize = 0x8081_D358;
/// `dCsSeqMng_c`'s vtable.
const VTABLE: u32 = 0x8081_D360;


/// Constructs the screen object in place and publishes it globally.
///
/// # Original
/// - Ghidra: `FUN_807a7030` at `0x807A7030` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7030_FUN_807a7030.c`
///
/// # Arguments
/// * `actor` - writable object storage; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs the shared base constructor `0x800F2710`, installs vtable
/// `0x8081D360` at `+0x60`, constructs the sub-object at `+0x138` with
/// `0x80069020`, and stores `actor` in the global `0x8042A1AC`.
///
/// # Safety
/// `actor` must be large enough for the class, and the base and sub-object
/// constructors must be initialised.
///
/// # Confidence
/// medium - the vtable, the sub-object call and the global store are literal;
/// the C prints `func_0x800f2710()` without the `this` argument and the class
/// name is `// unknown:`.
pub unsafe fn d_cs_seq_mng_ctor(actor: usize) -> usize {
    let seq = DCsSeqMng::at(actor);
    // observed: Ghidra prints `func_0x800f2710()` with the `this` argument
    // dropped; the sibling in-place constructors pass it explicitly.
    abi_call1!(D_WM_ACTOR_CT, actor);
    platform::write_u32(actor + DCsSeqMng::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, seq.allocator_addr());
    platform::write_u32(0x8042_A1AC, actor as u32);
    actor
}

/// Resets the screen's child object when both global flags are clear.
///
/// # Original
/// - Ghidra: `FUN_807a7a20` at `0x807A7A20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7a20_FUN_807a7a20.c`
///
/// # Arguments
/// * `actor` - screen object; child pointer at `+0x1CC`, mode word `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the bytes `0x80834470 + 0x53E` and `+0x53F` are both zero, passes the
/// child pointer to `0x8078E690` (which clears its byte `+0x1A8` and the global
/// `0x80429F7C + 0x394`) and then calls `0x807A7550`, which writes `0` to
/// `actor + 0x154`.
///
/// # Safety
/// The child pointer must be zero or a live object of the `0x8078E690` shape.
///
/// # Confidence
/// medium - both guards and the two calls are literal; the meaning of the two
/// global bytes is `// unknown:`.
pub unsafe fn clear_effect_flags_when_idle_807a7a20(actor: usize) {
    let seq = DCsSeqMng::at(actor);
    if RecResetScreenChildObjectCrateRel0x80834470::at(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize).unk_53e() == 0
        && RecResetScreenChildObjectCrateRel0x80834470::at(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize).unk_53f() == 0
    {
        abi_call1!(crate::platform::rel(0x8078_E690), seq.unk_1cc());
        // unknown: 0x807A7550 is the one-instruction setter that writes 0 to
        // `actor + 0x154`; it is not part of this pass.
        abi_call1!(crate::platform::rel(0x807A_7550), actor);
    }
}

/// Refreshes the animation object when its cached counter is stale.
///
/// # Original
/// - Ghidra: `FUN_807a7170` at `0x807a7170` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7170_FUN_807a7170.c`
///
/// # Arguments
/// * `actor` - live actor; cached counter `+0x14C`, animation object `+0x138`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Compares `+0x14C` with the value reported by `0x8016A5D0` and calls
/// `0x8016A880(+0x138)` when they differ.
///
/// # Safety
/// `actor` must be live for the `+0x138..+0x14C` block.
///
/// # Confidence
/// medium - the comparison and the refresh call are literal; both callees are
/// known only by address, so the counter's meaning is `// unknown:`.
pub unsafe fn destroy_heap_on_scene_change_807a7170(actor: usize) -> u32 {
    let seq = DCsSeqMng::at(actor);
    // unknown: the export prints no argument for 0x8016A5D0, so the call is
    // emitted without one.
    let current = call0_ret(0x8016_A5D0) as i32;
    if seq.unk_14c() != current {
        abi_call1!(M_HEAP_ALLOCATOR_DESTROY_HEAP, seq.allocator_addr());
    }
    1
}

/// Reports success unconditionally.
///
/// # Original
/// - Ghidra: `FUN_807a71c0` at `0x807a71c0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a71c0_FUN_807a71c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function touches no memory.
///
/// # Confidence
/// high - the body is `return 1`.
pub unsafe fn return_1_807a71c0() -> u32 {
    1
}

/// Selects state `0` of the owner by clearing its state word.
///
/// # Original
/// - Ghidra: `FUN_807a7550` at `0x807a7550` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7550_FUN_807a7550.c`
///
/// # Arguments
/// * `owner` - object whose state word is `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0` at `+0x154`.
///
/// # Safety
/// `owner` must be a writable, aligned object.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn set_unk_154_807a7550(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    seq.set_unk_154(0);
}

// ---------------------------------------------------------------------------
// Camera/player-scan helper tail (0x807A7860..0x807A80D0)
//
// The owner at `+0x154..+0x168` walks the player list through `0x800F6020`
// and counts how many players are still active; the wrapper objects come from
// the main.dol globals `0x8042A18C`/`0x8042A1A0`/`0x8042A284`.
// ---------------------------------------------------------------------------

/// Enters state `1` and re-runs the camera set-up when all globals are ready.
///
/// # Original
/// - Ghidra: `FUN_807a7860` at `0x807a7860` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7860_FUN_807a7860.c`
///
/// # Arguments
/// * `owner` - screen object; state word `+0x154`, flags `+0x164`/`+0x165`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x165`, stores state `1` at `+0x154`, then calls [`reset_player_scan_and_enter_state_6_807a7cf0`]
/// only when `0x8042A1A0`, `0x8042A18C` and `0x8042A284` are all non-zero.
///
/// # Safety
/// `owner` must be live; the three globals are only read.
///
/// # Confidence
/// high - the three guards and the state store are literal.
pub unsafe fn enter_camera_setup_state_807a7860(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    seq.set_unk_165(0);
    seq.set_unk_154(1);
    if platform::read_u32(0x8042_A1A0) == 0 {
        return;
    }
    if platform::read_u32(0x8042_A18C) == 0 {
        return;
    }
    if platform::read_u32(0x8042_A284) == 0 {
        return;
    }
    reset_player_scan_and_enter_state_6_807a7cf0(owner);
}

/// Enters state `2`.
///
/// # Original
/// - Ghidra: `FUN_807a78c0` at `0x807a78c0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a78c0_FUN_807a78c0.c`
///
/// # Arguments
/// * `owner` - screen object; state word `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `2` at `+0x154`.
///
/// # Safety
/// `owner` must be a writable, aligned object.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn set_unk_154_807a78c0(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    seq.set_unk_154(2);
}

/// Resets the player scan and enters state `6`.
///
/// # Original
/// - Ghidra: `FUN_807a7cf0` at `0x807a7cf0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7cf0_FUN_807a7cf0.c`
///
/// # Arguments
/// * `owner` - screen object; player-scan block `+0x158..+0x165`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`reset_player_scan_807a7e60`] and stores state `6` at `+0x154`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - the argument-less call keeps `r3 = owner`, which the callee uses.
pub unsafe fn reset_player_scan_and_enter_state_6_807a7cf0(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    // observed: FUN_807a7e60() is printed without arguments; r3 still holds
    // the owner.
    crate::platform::in_frame(crate::platform::rel(0x807A_7E60u32), || reset_player_scan_807a7e60(owner));
    seq.set_unk_154(6);
}

/// Reports whether every live player is still in the "walking" sub-state.
///
/// # Original
/// - Ghidra: `FUN_807a7d70` at `0x807a7d70` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7d70_FUN_807a7d70.c`
///
/// # Arguments
/// None; the player list is global.
///
/// # Returns
/// `1` when the iterator ends without finding a player whose virtual `+0x64`
/// query is zero, `0` when such a player is found.
///
/// # Side effects
/// Walks the player list through `0x800F6020` and dispatches the virtual
/// `+0x64` on every non-null entry.
///
/// # Safety
/// The player list must be initialised and every returned object must have a
/// valid vtable.
///
/// # Confidence
/// medium - the loop shape and the `+0x64` slot are literal; the iterator and
/// the virtual query are known only by address.
pub unsafe fn check_all_players_query_807a7d70() -> u32 {
    let mut index = 0u32;
    let mut slot = crate::platform::GuestLocal::new( [0u32; 1]);
    loop {
        index = abi_call2!(0x800F_6020, index, slot.as_mut_ptr() as u32);
        if index == 0 {
            return 1;
        }
        if slot[0] != 0 {
            let vtable = WmWordCell::at(slot[0] as usize + 0x60).value() as usize;
            let query = platform::read_u32(vtable + 0x64) as usize;
            if abi_call1!(query, slot[0]) == 0 {
                return 0;
            }
        }
    }
}

/// Sends the stop message to every live player object.
///
/// # Original
/// - Ghidra: `FUN_807a7df0` at `0x807a7df0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7df0_FUN_807a7df0.c`
///
/// # Arguments
/// * `_owner` - unused by the C; kept so the callers keep `r3 = owner`, as the
///   original calling convention does.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks the player list through `0x800F6020` and dispatches virtual `+0x6C`
/// (no extra arguments) on every non-null player.
///
/// # Safety
/// The player list must be initialised and every returned object must have a
/// valid vtable.
///
/// # Confidence
/// medium - the loop and slot are literal; the virtual is printed without
/// operands and the receiver is `// observed:` from the r3 convention.
pub unsafe fn stop_all_players_807a7df0(_owner: usize) {
    let mut index = 0u32;
    let mut slot = crate::platform::GuestLocal::new( [0u32; 1]);
    loop {
        index = abi_call2!(0x800F_6020, index, slot.as_mut_ptr() as u32);
        if index != 0 && slot[0] != 0 {
            let vtable = WmWordCell::at(slot[0] as usize + 0x60).value() as usize;
            let stop = platform::read_u32(vtable + 0x6C) as usize;
            abi_call1!(stop, slot[0]);
        }
        if index == 0 {
            break;
        }
    }
}

/// Clears the scan counters, resets the flag pair and re-scans the players.
///
/// # Original
/// - Ghidra: `FUN_807a7e60` at `0x807a7e60` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7e60_FUN_807a7e60.c`
///
/// # Arguments
/// * `owner` - screen object; counters `+0x158`/`+0x15C`, flags
///   `+0x164`/`+0x165`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears both counters, sets `+0x164`, calls [`stop_all_players_807a7df0`], then sets
/// `+0x165`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - all four stores and the call are literal; the callee's `r3 = owner`
/// is the same observed convention.
pub unsafe fn reset_player_scan_807a7e60(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    seq.set_unk_158(0);
    seq.set_unk_15c(0);
    seq.set_unk_164(1);
    crate::platform::in_frame(crate::platform::rel(0x807A_7DF0u32), || stop_all_players_807a7df0(owner));
    seq.set_unk_165(1);
}

/// Marks the scan dirty and re-baselines the counter when it changed.
///
/// # Original
/// - Ghidra: `FUN_807a7eb0` at `0x807a7eb0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7eb0_FUN_807a7eb0.c`
///
/// # Arguments
/// * `owner` - screen object; counters `+0x158`/`+0x15C`, flag `+0x164`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the two counters are equal, clears `+0x164`; otherwise queries
/// `0x801015E0`, re-scans with [`stop_all_players_807a7df0`], sets `+0x164` and copies
/// `+0x158` into `+0x15C`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// medium - the comparison and stores are literal; the single call to
/// `0x801015E0` only has its side effect, and its argument list is not printed.
pub unsafe fn sync_player_stop_flag_807a7eb0(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    if seq.unk_158() == seq.unk_15c() {
        seq.set_unk_164(0);
    } else {
        let _ = platform::call1(D_CS_SEQ_MNG_GET_CUT_NAME, owner as u32);
        crate::platform::in_frame(crate::platform::rel(0x807A_7DF0u32), || stop_all_players_807a7df0(owner));
        seq.set_unk_164(1);
        seq.set_unk_15c(seq.unk_158());
    }
}

/// Advances the scan counter on the matching input event.
///
/// # Original
/// - Ghidra: `FUN_807a7f10` at `0x807a7f10` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7f10_FUN_807a7f10.c`
///
/// # Arguments
/// * `owner` - screen object; counter `+0x158`, state word `+0x154`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Event `5` selects state `0` through [`set_unk_154_807a7550`]; any other event except
/// `0x27` re-runs [`check_all_players_query_807a7d70`] and increments `+0x158` when it reports
/// success.
///
/// # Safety
/// `owner` must be live and the player list initialised.
///
/// # Confidence
/// medium - the event ids and the branch are literal; `0x801015E0` is known
/// only by address.
pub unsafe fn advance_player_scan_counter_807a7f10(owner: usize) {
    let seq = DCsSeqMng::at(owner);
    let event = platform::call1(D_CS_SEQ_MNG_GET_CUT_NAME, owner as u32) as i32;
    if event == 5 {
        set_unk_154_807a7550(owner);
    } else if event != 0x27 && crate::platform::in_frame(crate::platform::rel(0x807A_7D70u32), || check_all_players_query_807a7d70()) != 0 {
        seq.set_unk_158(seq.unk_158().wrapping_add(1));
    }
}

/// Reports whether the current event is not the `-1` sentinel.
///
/// # Original
/// - Ghidra: `FUN_807a7f80` at `0x807a7f80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7f80_FUN_807a7f80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` unless `0x801015E0` returns `-1`; the C computes
/// `(-value - 1 | value + 1) >> 31`.
///
/// # Side effects
/// None beyond the query.
///
/// # Safety
/// The event source used by `0x801015E0` must be initialised.
///
/// # Confidence
/// high - the bit expression is reproduced literally.
pub unsafe fn d_cs_seq_mng_fun_80915600(this: u32) -> u32 {
    let value = crate::platform::call1(D_CS_SEQ_MNG_GET_CUT_NAME, this);
    (value.wrapping_neg().wrapping_sub(1) | value.wrapping_add(1)) >> 31
}

/// Reports whether any of the four slot timers is still running.
///
/// # Original
/// - Ghidra: `FUN_807a7fb0` at `0x807a7fb0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7fb0_FUN_807a7fb0.c`
///
/// # Arguments
/// * `owner` - object; slot timers `+0x168`, `+0x178`, `+0x188`, `+0x198`.
///
/// # Returns
/// `1` when any of the four words is non-negative, `0` when all are negative.
///
/// # Side effects
/// None; the function only reads.
///
/// # Safety
/// `owner` must be readable for the four timer words.
///
/// # Confidence
/// high - the four `-1 <` comparisons are literal.
pub unsafe fn d_cs_seq_mng_undef_80915630(owner: usize) -> u32 {
    let seq = DCsSeqMng::at(owner);
    if seq.unk_168() >= 0 {
        return 1;
    }
    if seq.unk_178() >= 0 {
        return 1;
    }
    if seq.unk_188() >= 0 {
        return 1;
    }
    if seq.unk_198() >= 0 {
        return 1;
    }
    0
}

/// One-shot initialiser and cue picker of the world-map message object.
///
/// Spawns child actor `0x298` into `+0x1CC`, resets the four 16-byte message
/// records at `+0x168`, clears the save/course latch, then chooses one cue id
/// from the world byte `0x8042A24D`, the save object's `+0x370` mode, the
/// character group of the current actor and the course node type, and posts it
/// through `0x801016B0` unless the chosen id is `0x35`.
///
/// # Original
/// - Ghidra: `FUN_807a7220` at `0x807A7220` (816 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a7220_FUN_807a7220.c`
///
/// # Arguments
/// * `this` - world-map message object; child `+0x1CC`, records `+0x168`,
///   cleared words `+0x160`/`+0x1A8`/`+0x1AC`/`+0x1B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns up to two actors, resets four records, writes the save byte `+0x394`,
/// and posts one cue through `0x801016B0`.
///
/// # Safety
/// `this` must be live; `0x80429F7C` must hold the save object and the
/// `main.dol` BSS bytes `0x80429045`/`0x8042A248`/`0x8042A24D` must be mapped.
///
/// # Confidence
/// medium - all 204 instructions decode and every cue id is a literal immediate;
/// the `0x800FB2D0`/`0x800FC370` gates and the `[0x80429F7C]+0x54/+0x44`
/// meanings are named by address/role. `who` (r25) and the `0x80429045` flag
/// (r26) are distinct registers - the export conflates them.
pub unsafe fn init_cut_manager_and_pick_cut_807a7220(this: usize) {
    let seq = DCsSeqMng::at(this);
    let save = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(save);

    // observed: spawn `0x298(this, 0, 0, 0)`; the position pointer is the null
    // register, not a vector.
    seq.set_unk_1cc(abi_call5!(0x800F_2A00, 0x298u32, this, 0u32, 0u32, 0u32));
    for i in 0..4usize {
        abi_call1!(0x8010_1670, this + 0x168 + i * 0x10);
    }
    Rec807a7220Save::at(save).set_unk_394(0);
    seq.set_unk_160(0);
    seq.set_unk_1a8(-1);
    seq.set_unk_1ac(0);
    seq.set_unk_1b0(0);

    let world = platform::read_u8(0x8042_A24D);
    let gate = abi_call1!(0x800F_B2D0, world as u32);
    let flag = platform::read_u8(0x8042_9045);
    let mut who = info.unk_54() & 0xFF;
    let mut cue: u32 = 0x26;

    if gate == 0 {
        // observed: 0x807A72D0 `li r25,0` - the local `who` is cleared here.
        who = 0;
        if world == 0 {
            who = spawn_message_actor_284(this);
        } else if call0_ret(0x800F_C370) == 0 {
            // observed: `0x807A72E8 lbz r26,0x8042A24D` overwrites the flag
            // register with the world byte for this comparison; the value is
            // never read again in this arm, so the overwrite is not modelled.
            if (call0_ret(0x800F_BF30) as i32) < world as i32 {
                who = spawn_message_actor_284(this);
            }
        }

        let mode = Rec807a7220Save::at(save).unk_370();
        if who == 0 {
            if mode < 0 || mode > 1 {
                if mode == 3 {
                    cue = 0x2E;
                }
            } else {
                cue = 0x2D;
            }
        } else {
            if mode < 0 || mode > 1 {
                if mode == 2 {
                    cue = 0x17;
                } else if mode == 3 {
                    cue = 0x18;
                }
            } else {
                cue = 0x15;
            }
            if world == 0 {
                cue = 0x34;
            }
        }
    } else {
        let mode = Rec807a7220Save::at(save).unk_370();
        if mode == 3 {
            cue = 0x19;
        } else if mode == 1 {
            cue = 0x16;
        } else if platform::read_u8(0x8042_A248) != 0 {
            cue = 0x26;
        } else if flag == 0xFF || flag != world {
            cue = 0x26;
        } else {
            let group = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, who);
            if group != 0xB {
                let node = info.unk_44();
                let kind = abi_call3!(D_WM_LIB_GET_CURRENT_PLAY_RESULT_STATUS, flag as u32, who, node) as i32;
                cue = 0x26;
                if group == 5 {
                    if (kind.wrapping_sub(2) as u32) <= 3 {
                        cue = 2;
                    } else if kind == 1 || kind == 6 {
                        cue = 3;
                    } else if kind == 7 {
                        cue = 2;
                    }
                } else if group != 7 {
                    let has_flag = abi_call2!(D_WM_LIB_IS_COURSE_URA_OTASUKE_CLEAR_SIMPLE, flag as u32, who) != 0;
                    let has_node =
                        abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, flag as u32, who, node) != 0;
                    if has_flag && has_node {
                        cue = 0;
                    } else if (kind.wrapping_sub(2) as u32) <= 2 {
                        cue = 0;
                    } else if kind == 1 || kind == 6 {
                        cue = 1;
                    } else if kind == 5 || kind == 7 {
                        cue = 0;
                    } else if kind == 0 {
                        cue = 0x26;
                    }
                }
            }
        }
    }

    if cue != 0x35 {
        abi_call5!(0x8010_16B0, this, cue, 0u32, 0u32, 0x80u32);
    }
}

/// Starts a camera animation named after the player slot and arms the camera.
///
/// # Original
/// - Ghidra: `FUN_807a7c40` at `0x807A7C40` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807a7c40_FUN_807a7c40.c`
/// - Raw words: `lis/addi 0x8081D358` ("cameraA") + `bl 0x802E16E8(r1+8,8,name)`;
///   `lwz r0,0x1B8(r29)` + `extsb r0,r0` + `lbz r6,0xE(r1)` + `add` + `stb`;
///   `bl 0x801006E0(scene, r1+8, r29+0x1C0)`; `li r0,4` + `stw` at `+0x604`;
///   `stw r29+0x1C0` at `+0x5F4`; `stw 0` at `+0x5F0`; `stb 0` at `+0x624`;
///   `stw 0` at `+0x608`.
///
/// # Arguments
/// * `this` - object whose `+0x1B8` player index and `+0x1C0` target are used.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats the eight-byte camera name, patches its slot letter with the signed
/// `+0x1B8` index (so `cameraA` becomes `cameraB`, `cameraC`, ...), hands the
/// target to `0x801006E0`, then sets camera fields `+0x604 = 4`, `+0x5F4`,
/// `+0x5F0 = 0`, `+0x624 = 0`, `+0x608 = 0` on `0x8042A284`.
///
/// # Safety
/// `this` must be live and the camera manager initialised.
///
/// # Confidence
/// high - the string, the `extsb`/byte-add patch and all five camera stores
/// are literal.
pub unsafe fn set_camera_focus_to_named_node_807a7c40(this: usize) {
    let seq = DCsSeqMng::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let camera = platform::read_u32(0x8042_A284) as usize;
    let wm_camera = DWCamera::at(camera);
    let name = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
    let buffer = name.as_mut_ptr() as usize;
    // The variadic prologue saves r6, still the high half of the camera global.
    abi_call4!(
        SNPRINTF,
        buffer,
        8,
        crate::platform::rel(STR_CAMERAA),
        0x8043_0000
    );
    let offset = seq.unk_1b8() as u8;
    let letter = platform::read_u8(buffer + 6);
    platform::write_u8(buffer + 6, letter.wrapping_add(offset));
    abi_call3!(DA_WM_MAP_GET_NODE_POS, scene, buffer, this + 0x1C0);
    wm_camera.set_unk_604((4) as i32);
    wm_camera.set_unk_5f4(((this + 0x1C0) as u32) as i32);
    wm_camera.set_unk_5f0((0) as i32);
    wm_camera.set_unk_624(0);
    wm_camera.set_unk_608((0) as i32);
}

pub use crate::stage::md_camera::{md_camera_install_class_table, md_camera_release_object};
