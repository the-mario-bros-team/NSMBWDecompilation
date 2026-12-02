//! `dCsSeqMng_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
pub unsafe fn fn_807a7030(actor: usize) -> usize {
    // observed: Ghidra prints `func_0x800f2710()` with the `this` argument
    // dropped; the sibling in-place constructors pass it explicitly.
    abi_call1!(0x800F_2710, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_D360));
    abi_call1!(0x8006_9020, actor + 0x138);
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
pub unsafe fn fn_807a7a20(actor: usize) {
    if platform::read_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x53E) == 0
        && platform::read_u8(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize + 0x53F) == 0
    {
        abi_call1!(crate::platform::rel(0x8078_E690), platform::read_u32(actor + 0x1CC));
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
pub unsafe fn fn_807a7170(actor: usize) -> u32 {
    // unknown: the export prints no argument for 0x8016A5D0, so the call is
    // emitted without one.
    let current = call0_ret(0x8016_A5D0) as i32;
    if platform::read_i32(actor + 0x14C) != current {
        abi_call1!(0x8016_A880, actor + 0x138);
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
pub unsafe fn fn_807a71c0() -> u32 {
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
pub unsafe fn fn_807a7550(owner: usize) {
    platform::write_u32(owner + 0x154, 0);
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
/// Clears `+0x165`, stores state `1` at `+0x154`, then calls [`fn_807a7cf0`]
/// only when `0x8042A1A0`, `0x8042A18C` and `0x8042A284` are all non-zero.
///
/// # Safety
/// `owner` must be live; the three globals are only read.
///
/// # Confidence
/// high - the three guards and the state store are literal.
pub unsafe fn fn_807a7860(owner: usize) {
    platform::write_u8(owner + 0x165, 0);
    platform::write_u32(owner + 0x154, 1);
    if platform::read_u32(0x8042_A1A0) == 0 {
        return;
    }
    if platform::read_u32(0x8042_A18C) == 0 {
        return;
    }
    if platform::read_u32(0x8042_A284) == 0 {
        return;
    }
    fn_807a7cf0(owner);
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
pub unsafe fn fn_807a78c0(owner: usize) {
    platform::write_u32(owner + 0x154, 2);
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
/// Calls [`fn_807a7e60`] and stores state `6` at `+0x154`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - the argument-less call keeps `r3 = owner`, which the callee uses.
pub unsafe fn fn_807a7cf0(owner: usize) {
    // observed: FUN_807a7e60() is printed without arguments; r3 still holds
    // the owner.
    crate::platform::in_frame(crate::platform::rel(0x807A_7E60u32), || fn_807a7e60(owner));
    platform::write_u32(owner + 0x154, 6);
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
pub unsafe fn fn_807a7d70() -> u32 {
    let mut index = 0u32;
    let mut slot = crate::platform::GuestLocal::new( [0u32; 1]);
    loop {
        index = abi_call2!(0x800F_6020, index, slot.as_mut_ptr() as u32);
        if index == 0 {
            return 1;
        }
        if slot[0] != 0 {
            let vtable = platform::read_u32(slot[0] as usize + 0x60) as usize;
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
pub unsafe fn fn_807a7df0(_owner: usize) {
    let mut index = 0u32;
    let mut slot = crate::platform::GuestLocal::new( [0u32; 1]);
    loop {
        index = abi_call2!(0x800F_6020, index, slot.as_mut_ptr() as u32);
        if index != 0 && slot[0] != 0 {
            let vtable = platform::read_u32(slot[0] as usize + 0x60) as usize;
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
/// Clears both counters, sets `+0x164`, calls [`fn_807a7df0`], then sets
/// `+0x165`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// high - all four stores and the call are literal; the callee's `r3 = owner`
/// is the same observed convention.
pub unsafe fn fn_807a7e60(owner: usize) {
    platform::write_u32(owner + 0x158, 0);
    platform::write_u32(owner + 0x15C, 0);
    platform::write_u8(owner + 0x164, 1);
    crate::platform::in_frame(crate::platform::rel(0x807A_7DF0u32), || fn_807a7df0(owner));
    platform::write_u8(owner + 0x165, 1);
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
/// `0x801015E0`, re-scans with [`fn_807a7df0`], sets `+0x164` and copies
/// `+0x158` into `+0x15C`.
///
/// # Safety
/// `owner` must be live.
///
/// # Confidence
/// medium - the comparison and stores are literal; the single call to
/// `0x801015E0` only has its side effect, and its argument list is not printed.
pub unsafe fn fn_807a7eb0(owner: usize) {
    if platform::read_u32(owner + 0x158) == platform::read_u32(owner + 0x15C) {
        platform::write_u8(owner + 0x164, 0);
    } else {
        let _ = platform::call1(0x8010_15E0, owner as u32);
        crate::platform::in_frame(crate::platform::rel(0x807A_7DF0u32), || fn_807a7df0(owner));
        platform::write_u8(owner + 0x164, 1);
        platform::write_u32(owner + 0x15C, platform::read_u32(owner + 0x158));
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
/// Event `5` selects state `0` through [`fn_807a7550`]; any other event except
/// `0x27` re-runs [`fn_807a7d70`] and increments `+0x158` when it reports
/// success.
///
/// # Safety
/// `owner` must be live and the player list initialised.
///
/// # Confidence
/// medium - the event ids and the branch are literal; `0x801015E0` is known
/// only by address.
pub unsafe fn fn_807a7f10(owner: usize) {
    let event = platform::call1(0x8010_15E0, owner as u32) as i32;
    if event == 5 {
        fn_807a7550(owner);
    } else if event != 0x27 && crate::platform::in_frame(crate::platform::rel(0x807A_7D70u32), || fn_807a7d70()) != 0 {
        platform::write_i32(owner + 0x158, platform::read_i32(owner + 0x158) + 1);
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
pub unsafe fn fn_807a7f80(this: u32) -> u32 {
    let value = crate::platform::call1(0x8010_15E0, this);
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
pub unsafe fn fn_807a7fb0(owner: usize) -> u32 {
    if platform::read_i32(owner + 0x168) >= 0 {
        return 1;
    }
    if platform::read_i32(owner + 0x178) >= 0 {
        return 1;
    }
    if platform::read_i32(owner + 0x188) >= 0 {
        return 1;
    }
    if platform::read_i32(owner + 0x198) >= 0 {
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
pub unsafe fn fn_807a7220(this: usize) {
    let save = platform::read_u32(0x8042_9F7C) as usize;

    // observed: spawn `0x298(this, 0, 0, 0)`; the position pointer is the null
    // register, not a vector.
    platform::write_u32(
        this + 0x1CC,
        abi_call5!(0x800F_2A00, 0x298u32, this, 0u32, 0u32, 0u32),
    );
    for i in 0..4usize {
        abi_call1!(0x8010_1670, this + 0x168 + i * 0x10);
    }
    platform::write_u8(save + 0x394, 0);
    platform::write_u32(this + 0x160, 0);
    platform::write_i32(this + 0x1A8, -1);
    platform::write_u32(this + 0x1AC, 0);
    platform::write_u32(this + 0x1B0, 0);

    let world = platform::read_u8(0x8042_A24D);
    let gate = abi_call1!(0x800F_B2D0, world as u32);
    let flag = platform::read_u8(0x8042_9045);
    let mut who = platform::read_u32(save + 0x54) & 0xFF;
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

        let mode = platform::read_i32(save + 0x370);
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
        let mode = platform::read_i32(save + 0x370);
        if mode == 3 {
            cue = 0x19;
        } else if mode == 1 {
            cue = 0x16;
        } else if platform::read_u8(0x8042_A248) != 0 {
            cue = 0x26;
        } else if flag == 0xFF || flag != world {
            cue = 0x26;
        } else {
            let group = abi_call1!(0x800F_9840, who);
            if group != 0xB {
                let node = platform::read_u32(save + 0x44);
                let kind = abi_call3!(0x800F_A9C0, flag as u32, who, node) as i32;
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
                    let has_flag = abi_call2!(0x800F_B1A0, flag as u32, who) != 0;
                    let has_node =
                        abi_call3!(0x800F_AF70, flag as u32, who, node) != 0;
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
pub unsafe fn fn_807a7c40(this: usize) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let camera = platform::read_u32(0x8042_A284) as usize;
    let mut name = crate::platform::GuestLocal::new( [0u8; 8]);
    abi_call3!(0x802E_16E8, name.as_mut_ptr() as u32, 8, crate::platform::rel(0x8081_D358u32));
    name[6] = name[6].wrapping_add(platform::read_i32(this + 0x1B8) as i8 as u8);
    abi_call3!(
        0x8010_06E0,
        scene,
        name.as_mut_ptr() as u32,
        this + 0x1C0
    );
    platform::write_u32(camera + 0x604, 4);
    platform::write_u32(camera + 0x5F4, (this + 0x1C0) as u32);
    platform::write_u32(camera + 0x5F0, 0);
    platform::write_u8(camera + 0x624, 0);
    platform::write_u32(camera + 0x608, 0);
}


/// Allocates `0x29C` bytes and constructs a smaller two-body actor.
///
/// # Original
/// `FUN_807A8110`, `0x807A8110`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8110_FUN_807a8110.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x29C` bytes from `0x801628C0` and calls [`fn_807a8140`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_807a8110() {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x29C) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_8140u32), || fn_807a8140(object));
    }
}

/// Constructs the two-body actor allocated by [`fn_807a8110`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D3D8`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills two frame blocks
/// at `+0xF8` and `+0x1E0`. Each block starts with the tag `0x80350078` and
/// copies the shared words `0x807D0670`, `0x807D0674` and `0x807D0678`; the
/// second block also copies `0x807D067C` into `+0x1CC`.
///
/// # Original
/// `FUN_807A8140`, `0x807A8140`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8140_FUN_807a8140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and `0x802BF3D0`; writes `+0xF8`,
/// `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`, `+0x1E0`, `+0x244..+0x28C`.
///
/// # Safety
/// `actor` must point to at least `0x29C` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807a8140(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_D3D8));
    abi_call1!(0x802D_0CC0, actor + 0x70);

    // observed: shared frame defaults at 0x807D0670..0x807D0678.
    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    platform::write_u32(actor + 0xF8, 0x8035_0078);
    platform::write_u32(actor + 0x15C, first);
    platform::write_u32(actor + 0x160, second);
    platform::write_u32(actor + 0x164, first);
    platform::write_u32(actor + 0x168, first);
    platform::write_u32(actor + 0x16C, first);
    platform::write_u32(actor + 0x170, first);
    platform::write_u32(actor + 0x174, first);
    platform::write_u32(actor + 0x178, third);
    platform::write_u32(actor + 0x17C, first);
    abi_call1!(0x802B_F3D0, actor + 0x180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_067C));
    platform::write_u32(actor + 0x1E0, 0x8035_0078);
    platform::write_u32(actor + 0x244, first);
    platform::write_u32(actor + 0x248, second);
    platform::write_u32(actor + 0x24C, first);
    platform::write_u32(actor + 0x250, first);
    platform::write_u32(actor + 0x254, first);
    platform::write_u32(actor + 0x258, first);
    platform::write_u32(actor + 0x25C, first);
    platform::write_u32(actor + 0x260, third);
    platform::write_u32(actor + 0x264, first);
    platform::write_u32(actor + 0x26C, first);
    platform::write_u32(actor + 0x270, first);
    platform::write_u32(actor + 0x274, third);
    platform::write_u32(actor + 0x284, first);
    platform::write_u32(actor + 0x288, third);
    platform::write_u32(actor + 0x28C, first);
    platform::write_u32(actor + 0x1C8, third);
    platform::write_u32(actor + 0x1CC, fourth);
    actor
}

/// Seeds the two information panes from a player position and a fixed depth.
///
/// # Original
/// - Ghidra: `FUN_807a8440` at `0x807A8440` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8440_FUN_807a8440.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the constant `0x807D0670`.
/// * `object` - writable screen object; the two triples start at `+0x26C` and
///   `+0x278`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x26C..+0x274` and `+0x278..+0x280` from the source object
/// `0x8042A1B8` (`+0x184`/`+0x188`) plus the stage origin `0x8042A008`
/// (`+0x28`/`+0x2C`), with the depth constant at `+0x274`/`+0x280`; also writes
/// the depth into `+0x290`/`+0x294` and the lifted depth into `+0x298`.
///
/// # Safety
/// Both global pointers must be live and `object` must have at least `0x29C`
/// writable bytes.
///
/// # Confidence
/// medium - every load and store is literal; the two globals are `// inferred:`
/// to be the player view and the stage origin from the same arithmetic as
/// [`fn_807a6b20`].
pub unsafe fn fn_807a8440(offset: f32, object: usize) {
    let source = platform::read_u32(0x8042_A1B8) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let depth = platform::read_f32(crate::platform::rel(0x807D_0670));
    let lifted = (depth as f64 + offset as f64) as f32;

    let x = platform::read_f32(source + 0x184) + platform::read_f32(stage + 0x28);
    let y = platform::read_f32(source + 0x188) + platform::read_f32(stage + 0x2C);

    platform::write_f32(object + 0x278, x);
    platform::write_f32(object + 0x27C, y);
    platform::write_f32(object + 0x280, depth);
    platform::write_f32(object + 0x26C, x);
    platform::write_f32(object + 0x270, y);
    platform::write_f32(object + 0x274, lifted);
    platform::write_f32(object + 0x290, depth);
    platform::write_f32(object + 0x294, depth);
    platform::write_f32(object + 0x298, lifted);
}

/// Binds the layout, the two model holders and the textbox animation.
///
/// # Original
/// - Ghidra: `FUN_807a8920` at `0x807A8920` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8920_FUN_807a8920.c`
///
/// # Arguments
/// * `actor` - screen object; layout at `+0x70` (vtable word `+0xA8`), model
///   holders `+0xF8`, `+0x180` and `+0x1E0`, resource id `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x268` and for id `1`, stores the
/// handles at `+0xF8`/`+0x1E0`, and starts the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x268` must hold a valid resource id and the layout must be constructed.
///
/// # Confidence
/// medium - every call and slot is literal; `0x80164B20` is `// unknown:` and
/// the class identity is not recoverable from this body.
pub unsafe fn fn_807a8920(actor: usize) {
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, platform::read_u32(actor + 0x268)));
    abi_call2!(0x802B_E880, actor + 0xF8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout vtable sits at +0xA8 while `this` is +0x70.
    let layout_vtable = platform::read_u32(actor + 0xA8) as usize;
    let set_animation = platform::read_u32(layout_vtable + 0x10) as usize;
    abi_call2!(set_animation, actor + 0x70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + 0x180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + 0x1E0, (second.as_ptr() as *const u32) as u32);
}

/// Releases one `otasukeInfo` sub-object with `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_807a89b0` at `0x807A89B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a89b0_FUN_807a89b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// When non-null runs `0x8006C490(object, 0)` unconditionally; when `free > 0`
/// also runs `0x80162920(object)`.
///
/// # Safety
/// `object` must be zero or a live sub-object whose vtable matches the
/// `0x8006C490` destructor.
///
/// # Confidence
/// high - the comma expression, the two guards and the returned pointer are
/// literal.
pub unsafe fn fn_807a89b0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Installs the class table at `0x8081D3C8` in an object's first word.
///
/// # Original
/// - Ghidra: `FUN_807a80c0` at `0x807a80c0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a80c0_FUN_807a80c0.c`
///
/// # Arguments
/// * `object` - writable object; its first word becomes a vtable/table pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x8081D3C8` at `+0x00`.
///
/// # Safety
/// `object` must be a writable, aligned word.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn fn_807a80c0(object: usize) {
    platform::write_u32(object, crate::platform::rel(0x8081_D3C8));
}

/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_807a80d0` at `0x807a80d0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a80d0_FUN_807a80d0.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when `object != 0` and `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object.
///
/// # Confidence
/// high - the guard and the release call are literal; the callee's argument is
/// supplied by r3.
pub unsafe fn fn_807a80d0(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Rebuilds the `otasukeInfo` help-screen backdrop: samples the two BG colours
/// and the camera depth, snaps the texel counts to a multiple of four in "wide"
/// mode, republishes the transform block and re-runs both layout owners.
///
/// The quad extents are `w = depth * 0.5 * K1` and `h = depth * 0.5 * K2`, where
/// `K1`/`K2` are the two stage BG colours at `0x8042A0F0`/`0x8042A0EC`. The
/// "narrow" arm (`0x800B54B0` returns non-zero) publishes the raw screen
/// rectangle; the "wide" arm divides it down by the frame counter and rounds
/// both counts up to a multiple of four with the `{0, 3, 2, 1}` table.
///
/// # Original
/// - Ghidra: `FUN_807a84b0` at `0x807A84B0` (1,124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a84b0_FUN_807a84b0.c`
///
/// # Arguments
/// * `this` - the backdrop object; transform source `+0x26C..+0x28C`, published
///   copy `+0x15C..+0x17C`, quad `+0x70`, counts `+0x78`/`+0x7C`, UV steps
///   `+0x98..+0xA0`, flags `+0xA4`, top snap `+0xB4`, rect `+0x180`, owners
///   `+0xF8` and `+0x1E0`.
///
/// # Returns
/// Nothing; the export's `void` is accurate.
///
/// # Side effects
/// Writes the quad, the nine-word transform copy, the count/UV block, the five
/// zero slots `+0x244..+0x254`, `-100.0` at `+0x258`, the rect at `+0x180`, and
/// calls the two owner slots `+0xF8[0x14]` / `+0x1E0[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A1B8]` must be live; the quad builder `0x802C6AE0`
/// writes eight floats at `this + 0x70`.
///
/// # Confidence
/// medium - the arithmetic and both arms are literal in the image;
/// `0x802C6AE0` is unclaimed and is described by its six arguments only.
pub unsafe fn fn_807a84b0(this: usize) {
    let camera = platform::read_u32(0x8042_A1B8) as usize;
    let depth = platform::read_f32(camera + 0x18C);
    let half = platform::read_f32(crate::platform::rel(0x807D_06A0)); // 0.5
    let w = depth * (half * platform::read_f32(0x8042_A0F0));
    let h = depth * (half * platform::read_f32(0x8042_A0EC));

    // observed: nine words +0x26C..+0x28C copied verbatim to +0x15C..+0x17C.
    for index in 0..9usize {
        let word = platform::read_u32(this + 0x26C + index * 4);
        platform::write_u32(this + 0x15C + index * 4, word);
    }

    // observed: the +0xF8 owner is ticked before the new extents are published.
    let vtable = platform::read_u32(this + 0xF8) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0xF8);

    // observed: quad builder (w, -w, -h, h, 1.0, 20000.0) writing +0x70.
    // unknown: 0x802C6AE0 is unclaimed; only its six argument slots are known.
    call_f32x6_u32(
        0x802C_6AE0,
        w,
        -w,
        -h,
        h,
        platform::read_f32(crate::platform::rel(0x807D_0678)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_067C)), // 20000.0
        (this + 0x70) as u32,
    );

    // observed: the fixed-point screen rectangle from main.dol BSS, widened with
    // the 0x43300000 unsigned ladder.
    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let settings = call0_ret(0x800B_54B0) as u8;
    let mut s58 = c;
    let mut s5c = d;
    let mut s60 = (2.0 * h).abs() / c;
    let mut s64 = (2.0 * w).abs() / d;
    let mut top = None;
    if settings == 0 {
        // "wide" arm: shrink the rectangle by the frame-counter ratio.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = platform::read_u16(frame + 4) as f32;
        let ratio = e / c;
        let n = (d * ratio) as i32;
        let m = (half * (b - b * ratio)) as i32;
        let n_even = n & !1;
        let round = |value: i32| -> f32 {
            let table = crate::platform::rel(0x807D_0690usize);
            let adjust = platform::read_u32(table + ((value & 3) as usize) * 4) as i32;
            value as f32 + adjust as f32
        };
        s58 = round(a as i32);
        s5c = round(n_even);
        s60 = (2.0 * h).abs() / s58;
        s64 = (2.0 * w).abs() / s5c;
        top = Some(m as f32 + (m & 1) as f32);
    }

    let zero = platform::read_f32(crate::platform::rel(0x807D_0670)); // 0.0
    platform::write_f32(this + 0x78, s58);
    platform::write_f32(this + 0x7C, s5c);
    platform::write_f32(this + 0x98, s60);
    platform::write_f32(this + 0x9C, s64);
    platform::write_f32(this + 0xA0, platform::read_f32(crate::platform::rel(0x807D_0678))); // 1.0
    let flags = platform::read_u16(this + 0xA4);
    platform::write_u16(this + 0xA4, flags | 1);
    if let Some(value) = top {
        platform::write_f32(this + 0xB4, value);
    }

    for index in 0..5usize {
        platform::write_f32(this + 0x244 + index * 4, zero);
    }
    platform::write_f32(
        this + 0x258,
        zero - platform::read_f32(crate::platform::rel(0x807D_06A4)), // 0.0 - 100.0
    );
    for index in 0..3usize {
        let word = platform::read_u32(this + 0x284 + index * 4);
        platform::write_u32(this + 0x25C + index * 4, word);
    }

    // observed: the +0x1E0 owner is ticked last, with the object as `r3`.
    let vtable = platform::read_u32(this + 0x1E0) as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x1E0);

    // observed: four-float rectangle (K1, 0.0, 0.0, K1) at +0x180.
    let k1 = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(0x802B_F420, k1, zero, zero, k1, (this + 0x180) as u32);
}
