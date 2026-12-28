//! daKazanMgr_c: the Kazan spawner manager (unit kazan_mgr, file d_basesNP). It is not an enemy: it places one fixed actor kind from record tables at the stage origin, gated by the players' positions.
//! Its states are Ready (da_kazan_mgr_execute_state_ready), Wait (da_kazan_mgr_initialize_state_wait entry, da_kazan_mgr_execute_state_wait step), Make (da_kazan_mgr_initialize_state_make entry, da_kazan_mgr_execute_state_make step), UsualWait (da_kazan_mgr_initialize_state_usual_wait entry, da_kazan_mgr_execute_state_usual_wait step) and UsualMake (da_kazan_mgr_initialize_state_usual_make entry, da_kazan_mgr_execute_state_usual_make step).
//! The gates are kazan_mgr_is_any_player_in_stage_rect_806b05a0 (players inside the stage rectangle) and kazan_mgr_is_spawn_x_allowed_806b06b0 (free spawn point); the spawn itself is kazan_mgr_spawn_actor_if_gate_accepts_806b04e0.
//! The draw entries are s_f_state_id_da_kazan_mgr_execute_state and s_f_state_id_da_kazan_mgr_finalize_state; the deleting destructor is s_f_state_virtual_id_da_kazan_mgr_destruct.
//! Start at kazan_mgr_spawn_actor_if_gate_accepts_806b04e0 and da_kazan_mgr_execute_state_usual_make for the spawn cycle.

#![allow(unused_imports)]

use crate::game::layouts::{PlayerSlotRec};
use crate::game::layouts::{GlobalW22Scene80429e00};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DaKazanMgr, KazanGlobalMgr, KazanSpawnEntry, KazanStateIface};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Ready step: when the stage gate accepts the players, it clears the global manager's pending
/// timer if one is set and moves the actor on to the next state.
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
    if platform::in_frame(rel(0x806B_05A0u32), || kazan_mgr_is_any_player_in_stage_rect_806b05a0(actor)) != 0 {
        let manager = platform::read_u32(platform::read_u32(0x8042_9D40) as usize + 0x1C) as usize;
        if manager != 0 && KazanGlobalMgr::at(manager).unk_3e8() != 0 {
            KazanGlobalMgr::at(manager).set_unk_3e8(0 as i32);
        }
        set_actor_state(actor, rel(0x8082_BF48));
        actor_state_leave(actor);
    }
}

/// Wait entry: draws a random countdown for the wait, and if the state machine reports its check as
/// passed it shortens the countdown to ten frames.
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
    let kazan = DaKazanMgr::at(actor);
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    let pick = abi_call1!(0x800B_2EE0, 4) as i32;
    kazan.set_unk_3d0(pick * 0x20 + 0x1A4);

    let interface = kazan.unk_394() as usize;
    let machine = abi_call1!(KazanStateIface::at(interface).get_machine() as usize, actor + 0x394) as usize;
    let vtable = platform::read_u32(machine) as usize;
    if abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        machine,
        rel(0x8082_C008u32)
    ) != 0
    {
        kazan.set_unk_3d0(10 as i32);
    }
}

/// Wait step: when the players are not inside the stage gate the actor leaves the state at once;
/// otherwise it counts the wait down and moves on when it runs out.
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
    let kazan = DaKazanMgr::at(actor);
    if platform::in_frame(rel(0x806B_05A0u32), || kazan_mgr_is_any_player_in_stage_rect_806b05a0(actor)) == 0 {
        set_actor_state(actor, rel(0x8082_BF08));
        actor_state_leave(actor);
        return;
    }

    let timer = kazan.unk_3d0() - 1;
    kazan.set_unk_3d0(timer);
    if timer < 1 {
        set_actor_state(actor, rel(0x8082_BF88));
        actor_state_leave(actor);
    }
}

/// Make entry: picks one of three spawn rows at random, clears the column and loads the first delay
/// of that row.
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
    let kazan = DaKazanMgr::at(actor);
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    let row = abi_call1!(0x800B_2EE0, 3) as i32;
    kazan.set_unk_3d8(0 as i32);
    kazan.set_unk_3d4(row);
    kazan.set_unk_3dc((platform::read_u32((rel(0x807C_A69Cusize) as isize + row as isize * 0x78) as usize)) as i32);
}

/// Make step: when the delay expires it spawns the current record of the row and advances the
/// column, loading the next record's delay; after the tenth column it moves to the next state.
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
    let kazan = DaKazanMgr::at(actor);
    let timer = kazan.unk_3dc() - 1;
    kazan.set_unk_3dc(timer);
    if timer >= 1 {
        return;
    }

    let row = kazan.unk_3d4();
    let column = kazan.unk_3d8();
    // observed: `column * 0xc + row * 0x78 - 0x7F835968`, i.e. the base
    // 0x807CA698 plus the entry offset.
    let record = (rel(0x807C_A698usize) as isize
        + column as isize * 0xC
        + row as isize * 0x78) as usize;
    platform::in_frame(rel(0x806B_04E0u32), || kazan_mgr_spawn_actor_if_gate_accepts_806b04e0(actor, record));

    let next = kazan.unk_3d8() + 1;
    kazan.set_unk_3d8(next);
    if next < 10 {
        // 0x806B0B50 loads the row again after the spawn.
        let row = kazan.unk_3d4();
        kazan.set_unk_3dc((platform::read_u32((rel(0x807C_A69Cusize) as isize + row as isize * 0x78 + next as isize * 0xC) as usize)) as i32);
    } else {
        set_actor_state(actor, rel(0x8082_BF48));
    }
}

/// Usual-wait entry: sets the wait countdown to thirty frames.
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
    let kazan = DaKazanMgr::at(actor);
    kazan.set_unk_3d0(0x1E as i32);
}

/// Usual-wait step: when the armed flag is clear it re-arms the countdown first, then counts it
/// down and moves on when it runs out.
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
    let kazan = DaKazanMgr::at(actor);
    if kazan.unk_3e8() == 0 {
        da_kazan_mgr_initialize_state_usual_wait(actor);
    }

    let timer = kazan.unk_3d0() - 1;
    kazan.set_unk_3d0(timer);
    if timer < 1 {
        set_actor_state(actor, rel(0x8082_C088));
    }
}

/// Usual-make entry: draws the spawn row and the ring start at random and clears the column and the
/// delay.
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
    let kazan = DaKazanMgr::at(actor);
    // unknown: 0x800B2EE0 takes a literal bound and returns an index.
    kazan.set_unk_3d4((abi_call1!(0x800B_2EE0, 1)) as i32);
    kazan.set_unk_3d8(0 as i32);
    kazan.set_unk_3e4((abi_call1!(0x800B_2EE0, 0x10)) as i32);
    kazan.set_unk_3dc(0 as i32);
}

/// Usual-make step: when the armed flag is clear it moves to the next state; otherwise on each
/// expiry it spawns the next record of the ring and advances, loading the next delay, and after the
/// sixteenth record it moves on.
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
/// and the record roles are inferred from [`kazan_mgr_spawn_actor_if_gate_accepts_806b04e0`].
pub unsafe fn da_kazan_mgr_execute_state_usual_make(actor: usize) {
    let kazan = DaKazanMgr::at(actor);
    if kazan.unk_3e8() == 0 {
        set_actor_state(actor, rel(0x8082_C048));
        return;
    }

    let timer = kazan.unk_3dc() - 1;
    kazan.set_unk_3dc(timer);
    if timer >= 1 {
        return;
    }

    let row = kazan.unk_3d4();
    let column = kazan.unk_3d8();
    let sum = kazan.unk_3e4().wrapping_add(column);
    // observed: Ghidra's signed modulo-by-16 sequence,
    // `((sign * 0x10 | (uint)(sum * 0x10000000 + sign) >> 0x1c) - sign)`.
    let sign = sum >> 31;
    let index = ((sign.wrapping_mul(0x10)
        | ((sum.wrapping_mul(0x1000_0000).wrapping_add(sign) as u32) >> 0x1C) as i32)
        - sign) as isize;

    let record = (rel(0x807C_A800usize) as isize + row as isize * 0xC0 + index * 0xC) as usize;
    platform::in_frame(rel(0x806B_04E0u32), || kazan_mgr_spawn_actor_if_gate_accepts_806b04e0(actor, record));

    let next = kazan.unk_3d8() + 1;
    kazan.set_unk_3d8(next);
    if next < 0x10 {
        let sum = kazan.unk_3e4().wrapping_add(next);
        let sign = sum >> 31;
        let index = ((sign.wrapping_mul(0x10)
            | ((sum.wrapping_mul(0x1000_0000).wrapping_add(sign) as u32) >> 0x1C) as i32)
            - sign) as isize;
        // 0x806B0D58 loads the row again after the spawn.
        let row = kazan.unk_3d4();
        let next_record = (rel(0x807C_A800usize) as isize + row as isize * 0xC0 + index * 0xC) as usize;
        kazan.set_unk_3dc((KazanSpawnEntry::at(next_record).delay()) as i32);
    } else {
        set_actor_state(actor, rel(0x8082_C048));
    }
}


/// Deleting destructor: tears down the object when one is given and frees its storage when the
/// caller owns it, then returns the object.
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
/// translated [`destruct_and_free_when_flagged_806511d0`], only the registration differs.
pub unsafe fn s_f_state_virtual_id_da_kazan_mgr_destruct(this: usize, free: i32) -> usize {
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

/// Draw entry: forwards its two arguments to the draw dispatch of the state object and returns that
/// result.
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
pub unsafe fn s_f_state_id_da_kazan_mgr_execute_state(interface: usize, object: u32) -> u32 {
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

/// Pre-draw entry: forwards its two arguments to the pre-draw dispatch of the state object and
/// returns that result.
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
pub unsafe fn s_f_state_id_da_kazan_mgr_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Spawns one actor of the fixed kind for a table record, placed at the stage origin offset by the
/// record's horizontal factor, once the position passes the spawn gate; returns the factory result,
/// or 0 when the gate rejects the position.
///
/// # Original
/// - Ghidra: `FUN_806b04e0` at `0x806B04E0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b04e0_FUN_806b04e0.c`
///
/// # Arguments
/// * `actor` - owner used by the rectangle gate [`kazan_mgr_is_spawn_x_allowed_806b06b0`].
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
pub unsafe fn kazan_mgr_spawn_actor_if_gate_accepts_806b04e0(actor: usize, record: usize) -> u32 {
    // observed: the record is mixed - `*param_2` is a float, `param_2[2]` is an
    // integer index, so the index load is a word read at `+8`.
    let index = (KazanSpawnEntry::at(record).table_index() as i32) as isize;

    let table = rel(0x807C_A668u32) as isize;
    let packed = (platform::read_u32((table + 4 + index * 8) as usize) << 4)
        | platform::read_u32((table + index * 8) as usize);

    // observed: the position is the original's `r1 + 0x10`; 0x80064610 keeps
    // its address in a global (`0x80429D98`), so it must be the same slot.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    // observed: the stage origin is the object `0x80429E00` points to
    // (`lwz r8,-0x6200(r5)`): `+0x38` (x), `+0x3C` (y) and `+0x40` (an x scale).
    let origin = platform::read_u32(0x8042_9E00) as usize;
    position[0] = platform::read_f32(origin + 0x38)
        + KazanSpawnEntry::at(record).x_factor() * GlobalW22Scene80429e00::at(origin).unk_40();
    position[1] = platform::read_f32(rel(0x807C_A8C8)) + platform::read_f32(origin + 0x3C);
    position[2] = platform::read_f32(rel(0x807C_A8CC));

    let position_addr = position.as_mut_ptr() as usize;
    if platform::in_frame(rel(0x806B_06B0u32), || kazan_mgr_is_spawn_x_allowed_806b06b0(actor, position_addr)) == 0 {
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

/// Returns 1 when any of the four players stands inside the stage rectangle built for the actor's
/// player mask, and 0 when none does.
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
pub unsafe fn kazan_mgr_is_any_player_in_stage_rect_806b05a0(actor: usize) -> u32 {
    let kazan = DaKazanMgr::at(actor);
    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if PlayerSlotRec::at(stage).unk_2c() == 0 {
        0
    } else {
        stage
    };

    let mut rect = GuestLocal::new([0f32; 4]);
    // unknown: 0x8008E890 fills a 16-byte rectangle (x, y, width, height) from
    // the stage object and a player-mask byte.
    abi_call3!(
        0x8008_E890,
        stage,
        kazan.unk_3e0() & 0xFF,
        rect.as_mut_ptr() as usize
    );

    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 {
            let x = DBaseActor::at(player).pos().x();
            let y = DBaseActor::at(player).pos().y();
            if rect[0] <= x
                && x < rect[0] + rect[2]
                // 0x806B0668: `y <= top`; the rectangle extends downwards.
                && y <= rect[1]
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

/// Decides whether a new actor may spawn at the given x: it rejects points outside the stage extent
/// of the actor's character class, and otherwise accepts unless the one active actor of a fixed
/// type is too close to the point.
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
pub unsafe fn kazan_mgr_is_spawn_x_allowed_806b06b0(actor: usize, position: usize) -> u32 {
    let act = DActor::at(actor);
    let stage_index =
        platform::read_u8(platform::read_u32(0x8042_A1C8) as usize + 0x120E) as usize;
    let stage = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if PlayerSlotRec::at(stage).unk_2c() == 0 {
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
        act.unk_349(),
        extent.as_mut_ptr() as usize
    );

    let x = platform::read_f32(position);
    let margin = platform::read_f32(rel(0x807C_A8C8));
    if x < margin + extent[0] || (extent[0] + extent[2]) - margin < x {
        return 0;
    }

    // unknown: 0x80162D50 walks the active-actor list by type id; type 0x97 is
    // the one actor that can veto the spawn.
    let other = abi_call2!(0x8016_2D50, 0x97, 0) as usize;
    if other == 0 || !(x > DBaseActor::at(other).pos().x() - platform::read_f32(rel(0x807C_A8D0))) {
        1
    } else {
        0
    }
}
