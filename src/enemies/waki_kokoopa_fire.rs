//! daWakiKokoopaFire_c: the owner object (its block is allocated by da_waki_kokoopa_fire_c_class_init) that repeatedly spawns the fixed fire actor (id 0x118) at a point chosen from the players.
//! Its per-frame state function is executeState_Waki (da_waki_kokoopa_fire_execute_state_waki). While the view gate is on, a wait timer runs only if every active player is inside the cached view rectangle; otherwise the timer is reloaded.
//! When the timer expires, the players are ranked (waki_kokoopa_fire_rank_players_80749750), a mode 0-7 is drawn while avoiding modes used three or more times in the recent history (waki_kokoopa_fire_draw_mode_807498c0), the spawn point is chosen for that mode (waki_kokoopa_fire_write_point_by_mode_807499d0), and the actor is spawned.
//! The wait timer is reloaded from the spawn parameter nibble (waki_kokoopa_fire_reload_wait_from_nibble_807496e0, waki_kokoopa_fire_reload_wait_timer_80749710); the state manager sub-object is driven by da_waki_kokoopa_fire_execute.
//! Start at da_waki_kokoopa_fire_execute_state_waki, then waki_kokoopa_fire_write_point_by_mode_807499d0 for the target choice and its helpers waki_kokoopa_fire_nearest_axis_player_80749d00, waki_kokoopa_fire_max_axis_player_80749de0, waki_kokoopa_fire_min_axis_player_80749e90, waki_kokoopa_fire_blend_two_players_80749c50.

#![allow(unused_imports)]

use crate::game::layouts::{AgSlotOwner, DBaseActor, DaWakiKokoopaFire, FBase, WakiFireSpawn, WakiPlayerPos};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


use super::common_ag::*;

/// If the view gate is on and an active player is outside the cached view rectangle, this only
/// reloads the wait timer. Otherwise it counts the wait timer down, and when it runs out it ranks
/// the players, draws a mode, computes a spawn point, spawns the fixed fire actor there, records
/// the mode in the history and reloads the wait timer.
///
/// # Original
/// - Ghidra: `FUN_80749f60` at `0x80749F60` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749f60_FUN_80749f60.c`
///
/// # Arguments
/// * `actor` - the owning object; gate `+0x404`, timer `+0x3D0`, list `+0x3D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the chosen position into the spawned object at `+0x460..+0x468`.
///
/// # Safety
/// `actor` must be live and the cached rectangle populated.
///
/// # Confidence
/// medium - every guard, store and call site is literal; `0x80749750` and
/// `0x807492B0` are left untranslated and are called by address, and
/// `0x807498C0` is declared `void` in its own export although this caller
/// consumes its `r3` result as the chosen mode.
pub unsafe fn da_waki_kokoopa_fire_execute_state_waki(actor: usize) {
    let wk = DaWakiKokoopaFire::at(actor);
    if wk.unk_404() > 0 && platform::in_frame(rel(0x8074_95B0u32), || waki_kokoopa_fire_all_players_in_rect_807495b0(actor)) == 0 {
        waki_kokoopa_fire_reload_wait_from_nibble_807496e0(actor);
        return;
    }

    let timer = wk.unk_3d0() - 1;
    wk.set_unk_3d0(timer);
    if timer < 1 {
        // unknown: 0x80749750 sorts the four active players and stores their
        // order; its export is a mangled paired-single block.
        let count = abi_call1!(rel(0x8074_9750), actor);
        wk.set_unk_3d4(count as i32);

        // observed: the callee is declared `void`, yet this caller uses its
        // `r3` as the selection mode, so the address call preserves that.
        let mode = abi_call1!(rel(0x8074_98C0), actor);
        let mut position = GuestLocal::new([0f32; 3]);
        platform::in_frame(rel(0x8074_99D0u32), || waki_kokoopa_fire_write_point_by_mode_807499d0(position.as_mut_ptr() as usize, actor, mode));

        // unknown: 0x807492B0 assembles the `0x118` spawn position; declared
        // `void`, but this caller uses `r3` as the spawned object.
        let spawned =
            abi_call2!(rel(0x8074_92B0), actor, position.as_mut_ptr() as u32) as usize;
        if spawned != 0 {
            WakiFireSpawn::at(spawned).set_pos_x(position[0]);
            WakiFireSpawn::at(spawned).set_pos_y(position[1]);
            WakiFireSpawn::at(spawned).set_pos_z(position[2]);
        }

        waki_kokoopa_fire_push_mode_history_807496b0(actor, mode);
        waki_kokoopa_fire_reload_wait_timer_80749710(actor);
    }
}


/// Refreshes the cached view rectangle from the view query for the view player, storing the left
/// and top edges, the right edge (left plus width) and the bottom edge (top minus height).
///
/// # Original
/// - Ghidra: `FUN_80749510` at `0x80749510` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749510_FUN_80749510.c`
///
/// # Arguments
/// * `actor` - the owning actor; player index word at `+0x404`, rectangle at
///   `+0x408..+0x414`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four floats; calls `0x8008E890` once.
///
/// # Safety
/// The view object and the stack rectangle must be valid; the actor must be
/// live.
///
/// # Confidence
/// high - the call, the four stores and their arithmetic are literal.
pub unsafe fn waki_kokoopa_fire_refresh_rect_80749510(actor: usize) {
    let wk = DaWakiKokoopaFire::at(actor);
    let mut rect = GuestLocal::new([0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        (wk.unk_404() as u32) & 0xFF,
        rect.as_mut_ptr() as u32
    );
    wk.set_unk_408(rect[0]);
    wk.set_unk_40c(rect[1]);
    wk.set_unk_410(rect[0] + rect[2]);
    wk.set_unk_414(rect[1] - rect[3]);
}

/// Checks each player slot that is present and set in the active-player mask, returning 0 as soon
/// as one of them is outside the cached rectangle and 1 when all of them are inside.
///
/// # Original
/// - Ghidra: `FUN_807495b0` at `0x807495B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807495b0_FUN_807495b0.c`
///
/// # Arguments
/// * `actor` - the owning actor whose rectangle is tested.
///
/// # Returns
/// `0` when an active player is outside the rectangle, `1` otherwise.
///
/// # Side effects
/// Calls `0x8005F900` at most four times and [`waki_kokoopa_fire_point_in_rect_80749650`] per active player.
///
/// # Safety
/// The player table behind `0x8005F900` and the actor must be valid.
///
/// # Confidence
/// medium - the mask test and the loop are literal; `0x8005F900` is typed
/// `void` by its own export but its result is used as a pointer here.
pub unsafe fn waki_kokoopa_fire_all_players_in_rect_807495b0(actor: usize) -> u32 {
    let mut index = 0u32;
    loop {
        // unknown: 0x8005F900 resolves a player index to an actor pointer; the
        // export loses the return type, the callers use r3.
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0
            && ((platform::read_u8(0x8042_9CA8) as u32) & ((1u64 << ((index & 0xFF) & 63)) as u32)) != 0
            && waki_kokoopa_fire_point_in_rect_80749650(actor, DBaseActor::at(player).pos().addr as usize) == 0
        {
            return 0;
        }

        index += 1;
        if index > 3 {
            return 1;
        }
    }
}

/// Tests a point, given as two floats, against the cached rectangle and returns 1 when it lies
/// inside the rectangle and 0 when it lies outside.
///
/// # Original
/// - Ghidra: `FUN_80749650` at `0x80749650` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749650_FUN_80749650.c`
///
/// # Arguments
/// * `actor` - the owning actor; rectangle at `+0x408..+0x414`.
/// * `point` - pointer to two floats (`x`, `y`).
///
/// # Returns
/// `1` when the point is inside the closed rectangle, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `point..point+8` must be readable and the actor live.
///
/// # Confidence
/// high - the four comparisons and the `countLeadingZeros` shape are literal.
pub unsafe fn waki_kokoopa_fire_point_in_rect_80749650(actor: usize, point: usize) -> u32 {
    let wk = DaWakiKokoopaFire::at(actor);
    let x = WakiPlayerPos::at(point).x();
    let y = WakiPlayerPos::at(point).y();
    if x < wk.unk_408() {
        return 0;
    }
    if wk.unk_410() < x {
        return 0;
    }
    if wk.unk_40c() < y {
        return 0;
    }

    // observed: `countLeadingZeros(y < bottom) >> 5` is 1 when `y >= bottom`.
    if y < wk.unk_414() {
        0
    } else {
        1
    }
}

/// Pushes a new mode into the mode history, shifting the existing entries down and dropping the
/// oldest one.
///
/// # Original
/// - Ghidra: `FUN_807496b0` at `0x807496B0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807496b0_FUN_807496b0.c`
///
/// # Arguments
/// * `actor` - the owning actor.
/// * `value` - the slot index to record as the newest entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five words.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every copy and the final store are literal.
pub unsafe fn waki_kokoopa_fire_push_mode_history_807496b0(actor: usize, value: u32) {
    let wk = DaWakiKokoopaFire::at(actor);
    let second = wk.unk_3f8();
    let third = wk.unk_3f4();
    let fourth = wk.unk_3f0();
    let fifth = wk.unk_3ec();
    wk.set_unk_3fc(second);
    wk.set_unk_3f8(third);
    wk.set_unk_3f4(fourth);
    wk.set_unk_3f0(fifth);
    wk.set_unk_3ec(value);
}

/// Reloads the wait timer from the four-bit nibble of the spawn parameter: a non-zero nibble gives
/// that many 60-tick units, and a zero nibble gives the default 140 ticks, halved.
///
/// # Original
/// - Ghidra: `FUN_807496e0` at `0x807496E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807496e0_FUN_807496e0.c`
///
/// # Arguments
/// * `actor` - the owning actor; spawn parameter word at `+4`, timer at
///   `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer word.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the nibble extraction, both constants and the shift are literal.
pub unsafe fn waki_kokoopa_fire_reload_wait_from_nibble_807496e0(actor: usize) {
    let wk = DaWakiKokoopaFire::at(actor);
    let fbase = FBase::at(actor);
    let nibble = (fbase.params() >> 12) & 0xF;
    let ticks = if nibble == 0 { 0x8C } else { nibble * 0x3C };
    wk.set_unk_3d0((ticks as i32) >> 1);
}

/// Reloads the wait timer from the spawn parameter nibble: nibble times 60 when it is non-zero,
/// otherwise 140 plus a random value from 0 to 127.
///
/// # Original
/// - Ghidra: `FUN_80749710` at `0x80749710` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749710_FUN_80749710.c`
///
/// # Arguments
/// * `actor` - the owning actor; parameter word at `+4`, timer at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer word; reads the RNG state.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch, the mask and both stores are literal.
pub unsafe fn waki_kokoopa_fire_reload_wait_timer_80749710(actor: usize) {
    let wk = DaWakiKokoopaFire::at(actor);
    let fbase = FBase::at(actor);
    let nibble = (fbase.params() >> 12) & 0xF;
    if nibble != 0 {
        wk.set_unk_3d0((nibble * 0x3C) as i32);
        return;
    }

    wk.set_unk_3d0(0x8C as i32);
    // observed: the first store is overwritten immediately; both are kept
    // because the C emits both.
    wk.set_unk_3d0(((platform::read_u32(0x8042_A200) & 0x7F) + 0x8C) as i32);
}

/// Draws a mode from 0 to 7. It counts how often each mode appears in the mode history, then draws
/// entries from a table until it gets a mode used fewer than three times, giving up after 30 draws
/// and returning the last one drawn.
///
/// # Original
/// - Ghidra: `FUN_807498c0` at `0x807498C0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807498c0_FUN_807498c0.c`
///
/// # Arguments
/// * `actor` - the owning actor; history at `+0x3EC..+0x3FC`.
///
/// # Returns
/// Nothing (the C declares `void`; no result is consumed here).
///
/// # Side effects
/// Calls `0x800B2EE0` up to 30 times.
///
/// # Safety
/// `actor` must be live and the RNG table readable.
///
/// # Confidence
/// medium - the counting loop and the 30-attempt bound are literal; the
/// shuffle table's contents are `// unknown:`, so the index is bounds-checked
/// instead of reading stack garbage as the C would.
pub unsafe fn waki_kokoopa_fire_draw_mode_807498c0(actor: usize) -> u32 {
    let mut counts = [0i32; 11];
    for slot in 0..8i32 {
        let mut count = 0i32;
        for offset in [0x3ECusize, 0x3F0, 0x3F4, 0x3F8, 0x3FC] {
            if slot == platform::read_i32(actor + offset) {
                count += 1;
            }
        }
        counts[slot as usize] = count;
    }

    let mut attempt = 0;
    loop {
        let roll = abi_call1!(0x800B_2EE0, 0x10) as usize;
        let entry = platform::read_i32(rel(0x807C_E540) + roll * 4);
        // observed: `lwzx r3,r30,r0` leaves the drawn entry in `r3` at both
        // exits; the caller (0x80749F60) uses it as the mode.
        if (entry as usize) < counts.len() && counts[entry as usize] < 3 {
            return entry as u32;
        }

        attempt += 1;
        if attempt >= 0x1E {
            return entry as u32;
        }
    }
}

/// Copies a player's position (x, y, z) into a three-float output buffer. Its second argument is
/// not used.
///
/// # Original
/// - Ghidra: `FUN_80749c00` at `0x80749C00` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749c00_FUN_80749c00.c`
///
/// # Arguments
/// * `out` - destination for three words.
/// * `_unused` - the C's second argument, never read by the body.
/// * `player_index` - forwarded to `0x8005F900`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words.
///
/// # Safety
/// `out..out+12` must be writable; the resolved player must be non-null.
///
/// # Confidence
/// high - the three copies are literal; the second argument is provably dead.
pub unsafe fn waki_kokoopa_fire_copy_player_pos_80749c00(out: usize, _unused: u32, player_index: u32) {
    let player = abi_call1!(0x8005_F900, player_index) as usize;
    platform::write_u32(out, DBaseActor::at(player).pos().x().to_bits());
    platform::write_u32(out + 4, DBaseActor::at(player).pos().y().to_bits());
    platform::write_u32(out + 8, DBaseActor::at(player).pos().z().to_bits());
}

/// Destroys a state object and also frees its storage when the free flag is positive, then returns
/// the state it was given.
///
/// # Original
/// - Ghidra: `FUN_8074a1b0` at `0x8074A1B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a1b0_FUN_8074a1b0.c`
///
/// # Arguments
/// * `state` - state object pointer, possibly null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_waki_kokoopa_fire_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates the object's memory block, runs the base class constructor on it and installs this
/// class's vtable, then returns the new object or null if the allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80749180` at `0x80749180` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749180_FUN_80749180.c`
///
/// # Arguments
/// None; the allocation size `0x420` is a literal in the export.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Takes `0x420` bytes from the game heap, runs the base constructor
/// `0x80066FC0` and writes the vtable pointer at `+0x60`.
///
/// # Safety
/// The heap allocator must be initialised.
///
/// # Confidence
/// high - the size, the vtable store and the allocation call are literal.
pub unsafe fn da_waki_kokoopa_fire_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x420) as usize;
    if object != 0 {
        // unknown: 0x80066FC0 is the class base constructor; Ghidra drops the
        // receiver, which is the freshly allocated object.
        platform::call1(D_ACTOR_STATE_CT, object as u32);
        platform::write_u32(object + VPTR, rel(0x8081_1358));
    }
    object
}

/// Hands the frame to the state manager's virtual method and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80749250` at `0x80749250` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749250_FUN_80749250.c`
///
/// # Arguments
/// * `actor` - the owning object; sub-object pointer at `+0x394`.
///
/// # Returns
/// The constant `1`, not the virtual's result.
///
/// # Side effects
/// Calls one indirect function pointer.
///
/// # Safety
/// The sub-object and its slot `+0x10` must hold a valid code pointer.
///
/// # Confidence
/// medium - the load, the double indirection and the constant result are
/// literal; the export prints no arguments for the virtual, so no receiver is
/// assumed here.
pub unsafe fn da_waki_kokoopa_fire_execute(actor: usize) -> u32 {
    let wk = DaWakiKokoopaFire::at(actor);
    vmethod0(wk.unk_394_addr() as usize, 0x10);
    1
}

// ---------------------------------------------------------------------------
// Eight-way player-selection switch (0x807499D0..0x80749F60)
// ---------------------------------------------------------------------------

/// Writes the spawn point for the chosen mode. Modes 0 and 1 use the first and second player in the
/// id list, modes 2 and 3 use the second-to-last and last entries, modes 4, 5 and 6 use the
/// nearest, highest and lowest player on the axis set by the axis mode, and mode 7 blends the first
/// two players. Fewer than two players forces mode 0, and any mode above 7 writes no point. The y
/// value then gets a fixed offset added.
///
/// # Original
/// - Ghidra: `FUN_807499d0` at `0x807499D0` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807499d0_FUN_807499d0.c`
///
/// # Arguments
/// * `out` - destination for three words (`x`, `y`, `z`).
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`.
/// * `mode` - selection index `0..7`; other values do nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words and may call `0x80749C00`, `0x80749C50`,
/// [`waki_kokoopa_fire_nearest_axis_player_80749d00`], [`waki_kokoopa_fire_max_axis_player_80749de0`] or [`waki_kokoopa_fire_min_axis_player_80749e90`].
///
/// # Safety
/// `out..out+12` must be writable; the player list must be readable.
///
/// # Confidence
/// high - the switch, the clipping and the literal offsets are explicit; mode
/// `7` calls the untranslated `0x80749C50` by address, which is exactly what
/// the export shows.
pub unsafe fn waki_kokoopa_fire_write_point_by_mode_807499d0(out: usize, actor: usize, mode: u32) {
    let waki_kokoopa_fire = DaWakiKokoopaFire::at(actor);
    let count = waki_kokoopa_fire.unk_3d4();
    let mode = if count < 2 { 0 } else { mode };

    match mode {
        0 => {
            crate::platform::call3(
                crate::platform::rel(0x8074_9C00usize),
                out as u32,
                actor as u32,
                waki_kokoopa_fire.unk_3dc() as u32,
            );
        }
        1 => {
            crate::platform::call3(
                crate::platform::rel(0x8074_9C00usize),
                out as u32,
                actor as u32,
                waki_kokoopa_fire.unk_3e0() as u32,
            );
        }
        2 => {
            let mut index = count - 2;
            if index < 0 {
                index = 0;
            }
            let slot = (actor as u32)
                .wrapping_add((index as u32).wrapping_mul(4))
                .wrapping_add(0x3DC) as usize;
            {
                crate::platform::call3(
                    crate::platform::rel(0x8074_9C00usize),
                    out as u32,
                    actor as u32,
                    platform::read_u32(slot) as u32,
                );
            };
        }
        3 => {
            let mut index = count - 1;
            if index < 0 {
                index = 0;
            }
            let slot = (actor as u32)
                .wrapping_add((index as u32).wrapping_mul(4))
                .wrapping_add(0x3DC) as usize;
            {
                crate::platform::call3(
                    crate::platform::rel(0x8074_9C00usize),
                    out as u32,
                    actor as u32,
                    platform::read_u32(slot) as u32,
                );
            };
        }
        4 => {
            let index =
                (crate::platform::call1(crate::platform::rel(0x8074_9D00usize), actor as u32)
                    as i32);
            let slot = (actor as u32)
                .wrapping_add((index as u32).wrapping_mul(4))
                .wrapping_add(0x3DC) as usize;
            {
                crate::platform::call3(
                    crate::platform::rel(0x8074_9C00usize),
                    out as u32,
                    actor as u32,
                    platform::read_u32(slot) as u32,
                );
            };
        }
        5 => {
            let index =
                (crate::platform::call1(crate::platform::rel(0x8074_9DE0usize), actor as u32)
                    as i32);
            let slot = (actor as u32)
                .wrapping_add((index as u32).wrapping_mul(4))
                .wrapping_add(0x3DC) as usize;
            {
                crate::platform::call3(
                    crate::platform::rel(0x8074_9C00usize),
                    out as u32,
                    actor as u32,
                    platform::read_u32(slot) as u32,
                );
            };
        }
        6 => {
            let index =
                (crate::platform::call1(crate::platform::rel(0x8074_9E90usize), actor as u32)
                    as i32);
            let slot = (actor as u32)
                .wrapping_add((index as u32).wrapping_mul(4))
                .wrapping_add(0x3DC) as usize;
            {
                crate::platform::call3(
                    crate::platform::rel(0x8074_9C00usize),
                    out as u32,
                    actor as u32,
                    platform::read_u32(slot) as u32,
                );
            };
        }
        7 => {
            // unknown: 0x80749C50 blends the first two entries; it has no
            // body because its first `0x80749C00` call loses both arguments.
            abi_call4!(
                rel(0x8074_9C50),
                out,
                actor,
                waki_kokoopa_fire.unk_3dc(),
                waki_kokoopa_fire.unk_3e0()
            );
        }
        _ => {}
    }

    platform::write_f32(
        out + 4,
        platform::read_f32(out + 4) + platform::read_f32(rel(0x807C_E580)),
    );
}

/// Returns the index of the listed player whose coordinate on the chosen axis is closest to the
/// camera's coordinate on that axis, or -1 if no player is closer than the starting bound.
///
/// # Original
/// - Ghidra: `FUN_80749d00` at `0x80749D00` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749d00_FUN_80749d00.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The closest list index, or `-1` when every distance is larger than the
/// initial bound.
///
/// # Side effects
/// Calls `0x800B30C0`, `0x800B30E0` and one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// medium - the loop, the axis branch and the `ABS` comparisons are literal;
/// the two probes' float results are modelled with [`call_f32_0`].
pub unsafe fn waki_kokoopa_fire_nearest_axis_player_80749d00(actor: usize) -> i32 {
    let wk = DaWakiKokoopaFire::at(actor);
    let camera_x = call_f32_0(0x800B_30C0);
    let camera_y = call_f32_0(0x800B_30E0);
    let mut best = platform::read_f32(rel(0x807C_E58C)) as f64;
    let mut best_index = -1i32;

    for index in 0..wk.unk_3d4() {
        let player = abi_call1!(
            0x8005_F900,
            crate::game::layouts::DaWakiKokoopaFire::at(actor).unk_3dc_at(index as usize)
        ) as usize;
        let axis = if wk.unk_400() == 1 {
            DBaseActor::at(player).pos().y() - camera_y
        } else {
            DBaseActor::at(player).pos().x() - camera_x
        };
        if (axis.abs() as f64) < best {
            best_index = index;
            best = axis.abs() as f64;
        }
    }

    best_index
}

/// Returns the index of the listed player with the largest coordinate on the chosen axis, or -1 if
/// no player exceeds the starting bound.
///
/// # Original
/// - Ghidra: `FUN_80749de0` at `0x80749DE0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749de0_FUN_80749de0.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The index of the largest coordinate, or `-1` when no entry exceeds the
/// initial bound.
///
/// # Side effects
/// Calls one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// high - the maximum loop and both constants are literal.
pub unsafe fn waki_kokoopa_fire_max_axis_player_80749de0(actor: usize) -> i32 {
    let wk = DaWakiKokoopaFire::at(actor);
    let mut best = platform::read_f32(rel(0x807C_E590)) as f64;
    let mut best_index = -1i32;

    for index in 0..wk.unk_3d4() {
        let player = abi_call1!(
            0x8005_F900,
            crate::game::layouts::DaWakiKokoopaFire::at(actor).unk_3dc_at(index as usize)
        ) as usize;
        let axis = if wk.unk_400() == 1 {
            DBaseActor::at(player).pos().y()
        } else {
            DBaseActor::at(player).pos().x()
        };
        if best < axis as f64 {
            best_index = index;
            best = axis as f64;
        }
    }

    best_index
}

/// Returns the index of the listed player with the smallest coordinate on the chosen axis, or -1 if
/// no player is below the starting bound.
///
/// # Original
/// - Ghidra: `FUN_80749e90` at `0x80749E90` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749e90_FUN_80749e90.c`
///
/// # Arguments
/// * `actor` - the owning object; list length `+0x3D4`, list `+0x3DC`, axis
///   selector `+0x400`.
///
/// # Returns
/// The index of the smallest coordinate, or `-1` when no entry is below the
/// initial bound.
///
/// # Side effects
/// Calls one `0x8005F900` per entry.
///
/// # Safety
/// `actor` must be live and the player list readable.
///
/// # Confidence
/// high - the minimum loop and both constants are literal.
pub unsafe fn waki_kokoopa_fire_min_axis_player_80749e90(actor: usize) -> i32 {
    let wk = DaWakiKokoopaFire::at(actor);
    let mut best = platform::read_f32(rel(0x807C_E58C)) as f64;
    let mut best_index = -1i32;

    for index in 0..wk.unk_3d4() {
        let player = abi_call1!(
            0x8005_F900,
            crate::game::layouts::DaWakiKokoopaFire::at(actor).unk_3dc_at(index as usize)
        ) as usize;
        let axis = if wk.unk_400() == 1 {
            DBaseActor::at(player).pos().y()
        } else {
            DBaseActor::at(player).pos().x()
        };
        if (axis as f64) < best {
            best_index = index;
            best = axis as f64;
        }
    }

    best_index
}

/// Ranks up to four active players by the coordinate chosen by the axis mode, stores their ids in
/// the player id list from highest to lowest, and returns the number of active players.
///
/// # Original
/// - Ghidra: `FUN_80749750` at `0x80749750` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749750_FUN_80749750.c`
///
/// # Arguments
/// * `this` - actor: mode `+0x400`, published ids `+0x3DC..+0x3E8`.
///
/// # Returns
/// Nothing (the count is left in `r3` but not consumed).
///
/// # Side effects
/// Calls `0x8005F900` four times and writes the four id words.
///
/// # Safety
/// `this` must be a live actor and `[0x8005F900]`'s player slots valid.
///
/// # Confidence
/// high - both loops are fixed-bound, the sentinel and the mask are literal, and
/// every stack array is fully written before the sort reads it.
pub unsafe fn waki_kokoopa_fire_rank_players_80749750(this: usize) -> u32 {
    let wk = DaWakiKokoopaFire::at(this);
    let sentinel = platform::read_f32(rel(0x807C_E53C)); // -500000.0
    let mut values = [sentinel; 4];
    let mut ids = [0u32; 4];
    let mode = wk.unk_400();
    // observed: `r31` counts the active players and is `mr r3,r31` at the
    // exit; the caller (0x80749F60) stores it at `+0x3D4`.
    let mut count = 0u32;
    let mut slot = 0usize;
    while slot < 4 {
        let player = abi_call1!(0x8005_F900, slot) as usize;
        values[slot] = sentinel;
        ids[slot] = slot as u32;
        if player != 0 && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << slot)) != 0 {
            count += 1;
            values[slot] = if mode == 1 {
                DBaseActor::at(player).pos().x()
            } else {
                DBaseActor::at(player).pos().y()
            };
        }
        slot += 1;
    }

    let mut first = 0usize;
    while first < 3 {
        let mut second = first + 1;
        while second < 4 {
            if values[first] < values[second] {
                values.swap(first, second);
                ids.swap(first, second);
            }
            second += 1;
        }
        first += 1;
    }

    wk.set_unk_3dc(ids[0]);
    wk.set_unk_3e0(ids[1]);
    wk.set_unk_3e4(ids[2]);
    wk.set_unk_3e8(ids[3]);
    count
}

/// Looks up the table entry selected by the object's axis mode and calls its function through the
/// shared dispatcher, passing the first argument, the object, the third argument and the table.
///
/// # Original
/// - Ghidra: `FUN_80749310` at `0x80749310` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749310_FUN_80749310.c`
///
/// # Arguments
/// * `param_1` - forwarded in `r3` to the selected slot.
/// * `param_2` - object whose `+0x400` word selects the 12-byte descriptor.
/// * `param_3` - the caller's `r5`, passed through to the selected slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The indirect dispatcher call.
///
/// # Safety
/// `param_2 + 0x400` must be a valid index into `0x807CE508`, and the selected
/// slot must accept `param_1`.
///
/// # Confidence
/// high - Rust cannot load `r12`, so the dispatcher's own steps are done here:
/// `r4 += descriptor[0]`; a negative `descriptor[4]` means `descriptor[8]` is the
/// function, else `*(*(r4 + descriptor[8]) + descriptor[4])`. The `bctr` leaves
/// `r3`, the adjusted `r4`, the caller's `r5` (both targets `0x80749350` and
/// `0x80749430` read it) and `r6` (the table base) set.
pub unsafe fn waki_kokoopa_fire_dispatch_slot_80749310(param_1: u32, param_2: u32, param_3: u32) {
    let rec_param_2 = AgSlotOwner::at(param_2 as usize);
    // observed: `lis r6,0x807d` / `addi r6,r6,-6904`, `lwz r0,0x400(r4)`,
    // `mulli r0,r0,12`, `add r12,r6,r0`, `bl 0x802DCC24`.
    let table = rel(0x807C_E508u32);
    let desc = table.wrapping_add(rec_param_2.unk_400().wrapping_mul(12)) as usize;
    let delta = platform::read_u32(desc);
    let index = platform::read_i32(desc + 4);
    let mut target = platform::read_u32(desc + 8);
    let object = param_2.wrapping_add(delta);
    if index >= 0 {
        let vtable = platform::read_u32(object.wrapping_add(target) as usize);
        target = platform::read_u32(vtable.wrapping_add(index as u32) as usize);
    }
    platform::call4(target as usize, param_1, object, param_3, table);
}

/// Builds a five-word spawn record through the selector helper and submits the spawn of the fire
/// actor, using two bits of the spawn parameter as the spawn flags.
///
/// # Original
/// - Ghidra: `FUN_807492b0` at `0x8074_92B0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807492b0_FUN_807492b0.c`
///
/// # Arguments
/// * `this` - object; selector word `+0x400`, flags word `+4`.
/// * `param` - forwarded to `0x80749310` unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uses a 20-byte stack block, writes it through `0x80749310`, and calls
/// `0x80064610` with the derived flags.
///
/// # Safety
/// `this` must be live and its `+0x400` selector must index the
/// `0x807DE508` table.
///
/// # Confidence
/// high - `rlwinm r4,r0,20,26,27` folds to `(x >> 12) & 0x30`; the `0x118` id and
/// the zero arguments are literal.
pub unsafe fn waki_kokoopa_fire_spawn_actor_0x118_807492b0(this: usize, param: u32) -> u32 {
    let fbase = FBase::at(this);
    // observed: Ghidra sizes the block as 20 bytes (`auStack_18[20]`).
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    abi_call3!(
        rel(0x8074_9310),
        record.as_mut_ptr() as u32,
        this as u32,
        param,
    );
    let flags = (fbase.params() >> 12) & 0x30;
    abi_call5!(
        0x8006_4610,
        0x118u32,
        flags,
        record.as_mut_ptr() as u32,
        0u32,
        0u32,
    )
}

/// Writes a blend of two players' x and y positions, each weighted by fixed constants, and copies
/// the actor's z value as the z of the output.
///
/// # Original
/// - Ghidra: `FUN_80749c50` at `0x80749C50` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80749c50_FUN_80749c50.c`
///
/// # Arguments
/// * `out` - destination for three `f32`.
/// * `actor` - actor passed as the dead second argument of `0x80749C00`; its
///   `+0xB4` word becomes the z coordinate.
/// * `first_index` - player index of the first sample (the C's `param_3`).
/// * `second_index` - player index of the second sample (`param_4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 12 bytes at `out`; calls [`waki_kokoopa_fire_copy_player_pos_80749c00`] twice.
///
/// # Safety
/// `out..out+12` must be writable and both indices must resolve to players.
///
/// # Confidence
/// high - Ghidra prints only one argument for each `0x80749C00` call, but the
/// raw words show `r4` still holding `param_2` and `r5` holding `param_3` /
/// `param_4`; the multiply/add order is the `fmuls` chain at `0x80749CA0`.
pub unsafe fn waki_kokoopa_fire_blend_two_players_80749c50(out: usize, actor: usize, first_index: u32, second_index: u32) {
    let body = DBaseActor::at(actor);
    let mut first = GuestLocal::new([0u32; 3]);
    platform::in_frame(rel(0x8074_9C00u32), || waki_kokoopa_fire_copy_player_pos_80749c00(first.as_mut_ptr() as usize, actor as u32, first_index));
    let mut second = GuestLocal::new([0u32; 3]);
    platform::in_frame(rel(0x8074_9C00u32), || waki_kokoopa_fire_copy_player_pos_80749c00(second.as_mut_ptr() as usize, actor as u32, second_index));

    let low = platform::read_f32(rel(0x807C_E584));
    let high = platform::read_f32(rel(0x807C_E588));
    let span = high - low;

    platform::write_f32(
        out,
        span * f32::from_bits(first[0]) + low * f32::from_bits(second[0]),
    );
    platform::write_f32(
        out + 4,
        span * f32::from_bits(first[1]) + low * f32::from_bits(second[1]),
    );
    platform::write_f32(out + 8, body.pos().z());
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074a2d0` at `0x8074A2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a2d0_FUN_8074a2d0.c`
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

/// Forwards a draw call to the embedded interface object and returns the result of its method.
///
/// # Original
/// - Ghidra: `FUN_8074a2d0` at `0x8074A2D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a2d0_FUN_8074a2d0.c`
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
pub unsafe fn s_f_state_id_da_waki_kokoopa_fire_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074a300` at `0x8074A300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a300_FUN_8074a300.c`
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

/// Forwards a pre-draw call to the embedded interface object and returns the result of its method.
///
/// # Original
/// - Ghidra: `FUN_8074a300` at `0x8074A300` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074a300_FUN_8074a300.c`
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
pub unsafe fn s_f_state_id_da_waki_kokoopa_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
