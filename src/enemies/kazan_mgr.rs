//! `daKazanMgr_c`: 12 functions.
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
pub unsafe fn fn_806b07e0(actor: usize) {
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
pub unsafe fn fn_806b0870(actor: usize) {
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
pub unsafe fn fn_806b0900(actor: usize) {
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
pub unsafe fn fn_806b0a60(actor: usize) {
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
pub unsafe fn fn_806b0ad0(actor: usize) {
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
pub unsafe fn fn_806b0b90(actor: usize) {
    platform::write_u32(actor + 0x3D0, 0x1E);
}

/// Decrements the spawner wait counter and leaves the state at zero.
///
/// The `+0x3E8` guard re-arms the counter through [`fn_806b0b90`] the first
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
pub unsafe fn fn_806b0bb0(actor: usize) {
    if platform::read_i32(actor + 0x3E8) == 0 {
        fn_806b0b90(actor);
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
/// pairs form two rings is inferred from their use in [`fn_806b0c90`].
pub unsafe fn fn_806b0c20(actor: usize) {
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
pub unsafe fn fn_806b0c90(actor: usize) {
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
    interface_call(interface, object, 0x18)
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
    interface_call(interface, object, 0x24)
}
