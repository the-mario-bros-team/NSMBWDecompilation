//! `daKazanMgr_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the actor when every player stands inside its rectangle.
///
/// [`fn_806b05a0`] runs first. On success the global manager at
/// `0x80429D40 + 0x1C` has its `+0x3E8` timer cleared, the interface at
/// `+0x394` is switched to state `0x8082BF48` and its `+0x1C` slot is run.
///
/// # Original
/// - Ghidra: `FUN_806b07e0` at `0x806B07E0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b07e0_FUN_806b07e0.c`
///
/// # Arguments
/// * `actor` - owner; state interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one global timer word and performs three virtual calls.
///
/// # Safety
/// The manager pointer, the interface and its vtable must be live.
///
/// # Confidence
/// medium - the gate, the clear and both slots are literal; the manager
/// identity behind `0x80429D40` is unknown.
pub unsafe fn da_kazan_mgr_execute_state_ready(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x806B_05A0u32), || fn_806b05a0(actor)) != 0 {
        let manager = platform::read_u32(platform::read_u32(0x8042_9D40) as usize + 0x1C) as usize;
        if manager != 0 && platform::read_i32(manager + 0x3E8) != 0 {
            platform::write_u32(manager + 0x3E8, 0);
        }
        set_actor_state(actor, crate::platform::rel(0x8082_BF48));
        actor_state_leave(actor);
    }
}

/// Seeds the countdown that gates the next spawn attempt.
///
/// The random bound is `4` (`0x800B2EE0`), and the countdown is
/// `pick * 0x20 + 0x1A4` frames. The state machine is then asked through its
/// `+0x2C` accessor whether it already reports `0x8082C008`; if it does, the
/// countdown is cut to ten frames.
///
/// # Original
/// - Ghidra: `FUN_806b0870` at `0x806B0870` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0870_FUN_806b0870.c`
///
/// # Arguments
/// * `actor` - owner; countdown at `+0x3D0`, interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One random draw, one store and two virtual calls.
///
/// # Safety
/// The interface must expose a valid `+0x2C` accessor and a vtable.
///
/// # Confidence
/// medium - the arithmetic and the reduced constant are literal; the accessor's
/// return type is printed as `int *` and its meaning is inferred.
pub unsafe fn da_kazan_mgr_initialize_state_wait(actor: usize) {
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    let pick = abi_call1!(0x800B_2EE0, 4) as i32;
    platform::write_i32(actor + 0x3D0, pick * 0x20 + 0x1A4);

    let interface = platform::read_u32(actor + 0x394) as usize;
    let machine = abi_call1!(platform::read_u32(interface + 0x2C) as usize, actor + 0x394) as usize;
    let vtable = platform::read_u32(machine) as usize;
    if abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        machine,
        crate::platform::rel(0x8082_C008u32)
    ) != 0
    {
        platform::write_u32(actor + 0x3D0, 10);
    }
}

/// Counts the wait down and leaves the state when the players are not ready.
///
/// [`fn_806b05a0`] decides the branch: outside every rectangle the actor
/// switches to `0x8082BF08` and leaves the state at once; inside, the `+0x3D0`
/// countdown is decremented and reaching zero switches to `0x8082BF88`.
///
/// # Original
/// - Ghidra: `FUN_806b0900` at `0x806B0900` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0900_FUN_806b0900.c`
///
/// # Arguments
/// * `actor` - owner; countdown at `+0x3D0`, state interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One rectangle scan, one counter write and up to four virtual calls.
///
/// # Safety
/// The state interface and its vtable must be live.
///
/// # Confidence
/// medium - the branch tree, the states and the decrement are literal; only the
/// meaning of the two state descriptors is inferred.
pub unsafe fn da_kazan_mgr_execute_state_wait(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x806B_05A0u32), || fn_806b05a0(actor)) == 0 {
        set_actor_state(actor, crate::platform::rel(0x8082_BF08));
        actor_state_leave(actor);
        return;
    }

    let timer = platform::read_i32(actor + 0x3D0) - 1;
    platform::write_i32(actor + 0x3D0, timer);
    if timer < 1 {
        set_actor_state(actor, crate::platform::rel(0x8082_BF88));
        actor_state_leave(actor);
    }
}

/// Selects one of three record rows and arms its first delay.
///
/// The row is `0x800B2EE0(3)`; the column index at `+0x3D8` is cleared and the
/// countdown at `+0x3DC` is taken from the word at `0x807CA69C + row * 0x78`.
/// Each row is ten 12-byte entries, so `0x78` is exactly ten entries.
///
/// # Original
/// - Ghidra: `FUN_806b0a60` at `0x806B0A60` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0a60_FUN_806b0a60.c`
///
/// # Arguments
/// * `actor` - owner; row `+0x3D4`, column `+0x3D8`, delay `+0x3DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One random draw and three stores.
///
/// # Safety
/// The record table at `0x807CA698` must be readable.
///
/// # Confidence
/// high - the random bound, the row stride and the table base are literal.
pub unsafe fn da_kazan_mgr_initialize_state_make(actor: usize) {
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    let row = abi_call1!(0x800B_2EE0, 3) as i32;
    platform::write_u32(actor + 0x3D8, 0);
    platform::write_i32(actor + 0x3D4, row);
    platform::write_u32(
        actor + 0x3DC,
        platform::read_u32((crate::platform::rel(0x807C_A69Cusize) as isize + row as isize * 0x78) as usize),
    );
}

/// Walks the ten-entry spawn table one record per countdown expiry.
///
/// When the `+0x3DC` delay reaches zero the current record is handed to
/// [`fn_806b04e0`], the column advances and the next record's delay is loaded
/// from `+4`. After the tenth column the state machine is switched to
/// `0x8082BF48`.
///
/// # Original
/// - Ghidra: `FUN_806b0ad0` at `0x806B0AD0` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0ad0_FUN_806b0ad0.c`
///
/// # Arguments
/// * `actor` - owner; row `+0x3D4`, column `+0x3D8`, delay `+0x3DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One spawn attempt per expiry and up to three stores.
///
/// # Safety
/// The record table at `0x807CA698` and the state interface must be live.
///
/// # Confidence
/// medium - the strides, the ten-entry bound and the state are literal; the C
/// folds the table base into a negative constant (`-0x7F835968`), which is
/// written here as `0x807CA698`.
pub unsafe fn da_kazan_mgr_execute_state_make(actor: usize) {
    let timer = platform::read_i32(actor + 0x3DC) - 1;
    platform::write_i32(actor + 0x3DC, timer);
    if timer >= 1 {
        return;
    }

    let row = platform::read_i32(actor + 0x3D4);
    let column = platform::read_i32(actor + 0x3D8);
    // observed: `column * 0xc + row * 0x78 - 0x7F835968`, i.e. the base
    // 0x807CA698 plus the entry offset.
    let record = (crate::platform::rel(0x807C_A698usize) as isize
        + column as isize * 0xC
        + row as isize * 0x78) as usize;
    platform::in_frame(crate::platform::rel(0x806B_04E0u32), || fn_806b04e0(actor, record));

    let next = platform::read_i32(actor + 0x3D8) + 1;
    platform::write_i32(actor + 0x3D8, next);
    if next < 10 {
        platform::write_u32(
            actor + 0x3DC,
            platform::read_u32((crate::platform::rel(0x807C_A69Cusize) as isize + row as isize * 0x78 + next as isize * 0xC) as usize),
        );
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_BF48));
    }
}

/// Reloads the spawner wait counter to thirty frames.
///
/// # Original
/// - Ghidra: `FUN_806b0b90` at `0x806B0B90` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0b90_FUN_806b0b90.c`
///
/// # Arguments
/// * `actor` - owner; counter at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `actor + 0x3D0` must be writable.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn da_kazan_mgr_initialize_state_usual_wait(actor: usize) {
    platform::write_u32(actor + 0x3D0, 0x1E);
}

/// Decrements the spawner wait counter and leaves the state at zero.
///
/// The `+0x3E8` guard re-arms the counter through [`da_kazan_mgr_initialize_state_usual_wait`] the first
/// time the frame body runs. When the counter drops below one the interface at
/// `+0x394` is switched to `0x8082C088`.
///
/// # Original
/// - Ghidra: `FUN_806b0bb0` at `0x806B0BB0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0bb0_FUN_806b0bb0.c`
///
/// # Arguments
/// * `actor` - owner; counter `+0x3D0`, armed flag `+0x3E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One counter write and one virtual call.
///
/// # Safety
/// The state interface must be live.
///
/// # Confidence
/// high - the guard, the decrement and the state change are literal.
pub unsafe fn da_kazan_mgr_execute_state_usual_wait(actor: usize) {
    if platform::read_i32(actor + 0x3E8) == 0 {
        da_kazan_mgr_initialize_state_usual_wait(actor);
    }

    let timer = platform::read_i32(actor + 0x3D0) - 1;
    platform::write_i32(actor + 0x3D0, timer);
    if timer < 1 {
        set_actor_state(actor, crate::platform::rel(0x8082_C088));
    }
}

/// Arms the two independent spawn rings.
///
/// Each ring owns a random start index and two counters: `0x800B2EE0(1)` seeds
/// `+0x3D4` with `+0x3D8` cleared, and `0x800B2EE0(0x10)` seeds `+0x3E4` with
/// `+0x3DC` cleared. The two draws belong to different rings, which the
/// offsets show: the first ring's index is `+0x3D4`, the second's is `+0x3E4`.
///
/// # Original
/// - Ghidra: `FUN_806b0c20` at `0x806B0C20` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0c20_FUN_806b0c20.c`
///
/// # Arguments
/// * `actor` - owner; ring words at `+0x3D4`/`+0x3D8` and `+0x3E4`/`+0x3DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two random draws and four stores.
///
/// # Safety
/// The four words must be writable.
///
/// # Confidence
/// medium - the draws, the bounds and the store order are literal; that the two
/// pairs form two rings is inferred from their use in [`da_kazan_mgr_execute_state_usual_make`].
pub unsafe fn da_kazan_mgr_initialize_state_usual_make(actor: usize) {
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    platform::write_u32(actor + 0x3D4, abi_call1!(0x800B_2EE0, 1));
    platform::write_u32(actor + 0x3D8, 0);
    platform::write_u32(actor + 0x3E4, abi_call1!(0x800B_2EE0, 0x10));
    platform::write_u32(actor + 0x3DC, 0);
}

/// Walks a sixteen-column spawn table with a rotating row offset.
///
/// With `+0x3E8` clear the actor immediately switches to `0x8082C048`.
/// Otherwise the `+0x3DC` delay is decremented; on expiry the record at
/// `0x807CA800 + row * 0xC0 + index * 0xC` is spawned through
/// [`fn_806b04e0`], where `index` is `(+0x3E4 + column) mod 16`. The column then
/// advances and, until the sixteenth, the next record's `+4` word reloads the
/// delay.
///
/// # Original
/// - Ghidra: `FUN_806b0c90` at `0x806B0C90` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b0c90_FUN_806b0c90.c`
///
/// # Arguments
/// * `actor` - owner; row `+0x3D4`, column `+0x3D8`, delay `+0x3DC`, rotation
///   `+0x3E4`, idle flag `+0x3E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One spawn attempt per expiry, two stores and one virtual call at the end.
///
/// # Safety
/// The record table at `0x807CA800` and the state interface must be live.
///
/// # Confidence
/// medium - the table, the strides and the sixteen-entry bound are literal; the
/// modulo expression is Ghidra's signed `% 16` sequence and is kept verbatim,
/// and the record roles are inferred from [`fn_806b04e0`].
pub unsafe fn da_kazan_mgr_execute_state_usual_make(actor: usize) {
    if platform::read_i32(actor + 0x3E8) == 0 {
        set_actor_state(actor, crate::platform::rel(0x8082_C048));
        return;
    }

    let timer = platform::read_i32(actor + 0x3DC) - 1;
    platform::write_i32(actor + 0x3DC, timer);
    if timer >= 1 {
        return;
    }

    let row = platform::read_i32(actor + 0x3D4);
    let column = platform::read_i32(actor + 0x3D8);
    let sum = platform::read_i32(actor + 0x3E4).wrapping_add(column);
    // observed: Ghidra's signed modulo-by-16 sequence,
    // `((sign * 0x10 | (uint)(sum * 0x10000000 + sign) >> 0x1c) - sign)`.
    let sign = sum >> 31;
    let index = ((sign.wrapping_mul(0x10)
        | ((sum.wrapping_mul(0x1000_0000).wrapping_add(sign) as u32) >> 0x1C) as i32)
        - sign) as isize;

    let record = (crate::platform::rel(0x807C_A800usize) as isize + row as isize * 0xC0 + index * 0xC) as usize;
    platform::in_frame(crate::platform::rel(0x806B_04E0u32), || fn_806b04e0(actor, record));

    let next = platform::read_i32(actor + 0x3D8) + 1;
    platform::write_i32(actor + 0x3D8, next);
    if next < 0x10 {
        let sum = platform::read_i32(actor + 0x3E4).wrapping_add(next);
        let sign = sum >> 31;
        let index = ((sign.wrapping_mul(0x10)
            | ((sum.wrapping_mul(0x1000_0000).wrapping_add(sign) as u32) >> 0x1C) as i32)
            - sign) as isize;
        let next_record = (crate::platform::rel(0x807C_A800usize) as isize + row as isize * 0xC0 + index * 0xC) as usize;
        platform::write_u32(actor + 0x3DC, platform::read_u32(next_record + 4));
    } else {
        set_actor_state(actor, crate::platform::rel(0x8082_C048));
    }
}


/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806b1380` at `0x806B1380` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b1380_FUN_806b1380.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged (the tail `mr r3,r30`).
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - the guard, the `li r4,0` second argument and the
/// `cmpi cr0,31,r31,0` / `ble` free test are literal; same body as the
/// translated [`fn_806511d0`], only the registration differs.
pub unsafe fn fn_806b1380(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b14a0` at `0x806B14A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b14a0_FUN_806b14a0.c`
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
/// - Ghidra: `FUN_806b14a0` at `0x806B14A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b14a0_FUN_806b14a0.c`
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
pub unsafe fn fn_806b14a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b14d0` at `0x806B14D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b14d0_FUN_806b14d0.c`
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
/// - Ghidra: `FUN_806b14d0` at `0x806B14D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b14d0_FUN_806b14d0.c`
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
pub unsafe fn fn_806b14d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Runs the stage-rectangle gate for one table record and spawns actor `0x15A`.
///
/// The record is a mixed 12-byte entry: a float at `+0`, an unused word at
/// `+4` and an integer table index at `+8`. The index selects two words from the
/// parallel tables at `0x807CA668`/`0x807CA66C` (8 bytes per entry) that are
/// packed as `high << 4 | low` and handed to the factory. The spawn position is
/// the current stage origin (`0x80429E00 + 0x38..+0x40`) offset by the record's
/// float, with the two vertical words taken from `0x807CA8C8`/`0x807CA8CC`.
///
/// # Original
/// - Ghidra: `FUN_806b04e0` at `0x806B04E0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b04e0_FUN_806b04e0.c`
///
/// # Arguments
/// * `actor` - owner used by the rectangle gate [`fn_806b06b0`].
/// * `record` - 12-byte table entry; the third word is the table index.
///
/// # Returns
/// The factory result, or `0` when the gate rejects the position.
///
/// # Side effects
/// Two table loads, one gate call and (on acceptance) actor registration.
///
/// # Safety
/// `record..record+12` and both tables must be readable.
///
/// # Confidence
/// medium - every offset and the packing are literal; the third word is
/// printed as `(int)param_2[2]` because Ghidra typed the record as `float *`,
/// and the two table words are only known to be a packed pair.
pub unsafe fn fn_806b04e0(actor: usize, record: usize) -> u32 {
    // observed: the record is mixed - `*param_2` is a float, `param_2[2]` is an
    // integer index, so the index load is a word read at `+8`.
    let index = platform::read_i32(record + 8) as isize;

    let table = crate::platform::rel(0x807C_A668u32) as isize;
    let packed = (platform::read_u32((table + 4 + index * 8) as usize) << 4)
        | platform::read_u32((table + index * 8) as usize);

    // observed: the position is the original's `r1 + 0x10`; 0x80064610 keeps
    // its address in a global (`0x80429D98`), so it must be the same slot.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    // observed: the stage origin is the object `0x80429E00` points to
    // (`lwz r8,-0x6200(r5)`): `+0x38` (x), `+0x3C` (y) and `+0x40` (an x scale).
    let origin = platform::read_u32(0x8042_9E00) as usize;
    position[0] = platform::read_f32(origin + 0x38)
        + platform::read_f32(record) * platform::read_f32(origin + 0x40);
    position[1] = platform::read_f32(crate::platform::rel(0x807C_A8C8)) + platform::read_f32(origin + 0x3C);
    position[2] = platform::read_f32(crate::platform::rel(0x807C_A8CC));

    let position_addr = position.as_mut_ptr() as usize;
    if platform::in_frame(crate::platform::rel(0x806B_06B0u32), || fn_806b06b0(actor, position_addr)) == 0 {
        return 0;
    }

    // unknown: 0x80064610 registers an actor of type 0x15A from the packed id;
    // the last two arguments are zero in every caller of this helper.
    abi_call5!(
        0x8006_4610,
        0x15A,
        packed,
        position.as_mut_ptr() as usize,
        0,
        0
    )
}

/// Reports whether any of the four players stands inside the actor's rectangle.
///
/// The rectangle is rebuilt every call with `0x8008E890(stage, mask, &rect)`,
/// where `mask` is the low byte of the actor's `+0x3E0`. The four players are
/// then walked with `0x8005F900(index)`; the test is `x` in
/// `[rect.x, rect.x + rect.w)` and `y` in `(rect.y - rect.h, rect.y]`.
///
/// # Original
/// - Ghidra: `FUN_806b05a0` at `0x806B05A0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b05a0_FUN_806b05a0.c`
///
/// # Arguments
/// * `actor` - owner; player mask at `+0x3E0`.
///
/// # Returns
/// `1` for the first player inside the rectangle, `0` when all four miss.
///
/// # Side effects
/// One rectangle refresh and up to four player lookups.
///
/// # Safety
/// The stage object and the player records must be live.
///
/// # Confidence
/// high - the rectangle fill, the four-slot loop and all four comparisons are
/// literal; the stage lookup is the same chain already modelled by
/// [`big_hana_mgr_create_actor_from_sprite`].
pub unsafe fn fn_806b05a0(actor: usize) -> u32 {
    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if platform::read_u32(stage + 0x2C) == 0 {
        0
    } else {
        stage
    };

    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    // unknown: 0x8008E890 fills a 16-byte rectangle (x, y, width, height) from
    // the stage object and a player-mask byte.
    abi_call3!(
        0x8008_E890,
        stage,
        platform::read_u32(actor + 0x3E0) & 0xFF,
        rect.as_mut_ptr() as usize
    );

    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 {
            let x = platform::read_f32(player + 0xAC);
            let y = platform::read_f32(player + 0xB0);
            if rect[0] <= x
                && x < rect[0] + rect[2]
                && rect[1] <= y
                && rect[1] - rect[3] < y
            {
                return 1;
            }
        }
        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Gate used before the spawner drops a new actor: is the point free?
///
/// The horizontal extent of the actor's own class comes from
/// `0x8008E410(stage, character_byte, &extent)`, keyed by the byte at `+0x349`.
/// A point outside `[extent.x + 0x807CA8C8, extent.x + extent.w - 0x807CA8C8]`
/// is accepted immediately; otherwise the single active actor of type `0x97` is
/// consulted and the point is accepted only when it is far enough behind it.
///
/// # Original
/// - Ghidra: `FUN_806b06b0` at `0x806B06B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b06b0_FUN_806b06b0.c`
///
/// # Arguments
/// * `actor` - owner; character byte at `+0x349`.
/// * `position` - three floats; only `x` (the first word) is tested.
///
/// # Returns
/// `1` when the spawn is allowed, `0` when it is blocked.
///
/// # Side effects
/// One extent query and one actor lookup.
///
/// # Safety
/// `position..position+12` must be readable and the stage object live.
///
/// # Confidence
/// medium - both bounds and the comparison direction are literal; the roles of
/// the two `0x807CA8C8`/`0x807CA8D0` floats are inferred from their use as a
/// margin and a clearance.
pub unsafe fn fn_806b06b0(actor: usize, position: usize) -> u32 {
    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if platform::read_u32(stage + 0x2C) == 0 {
        0
    } else {
        stage
    };

    // observed: `addi r5,r1,8` (the only caller runs this in its own frame).
    let mut extent = crate::platform::GuestLocal::at_frame(8, [0f32; 3]);
    // unknown: 0x8008E410 returns the horizontal extent of one character class.
    abi_call3!(
        0x8008_E410,
        stage,
        platform::read_u8(actor + 0x349),
        extent.as_mut_ptr() as usize
    );

    let x = platform::read_f32(position);
    let margin = platform::read_f32(crate::platform::rel(0x807C_A8C8));
    if x < margin + extent[0] || (extent[0] + extent[2]) - margin < x {
        return 0;
    }

    // unknown: 0x80162D50 walks the active-actor list by type id; type 0x97 is
    // the one actor that can veto the spawn.
    let other = abi_call2!(0x8016_2D50, 0x97, 0) as usize;
    if other == 0 || !(x > platform::read_f32(other + 0xAC) - platform::read_f32(crate::platform::rel(0x807C_A8D0))) {
        1
    } else {
        0
    }
}
