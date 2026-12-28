//! `daEnWakiIgaPuku_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{DActor, DBaseActor, DaEnWakiIgaPuku, DaEnWakiIgaPukuShot, WakiIgaPukuWindowRec};


/// Releases the live projectile held at `+0x524`.
///
/// The object is resolved through `0x80162D00`; on success its release flag at
/// `+0x5EC` is set and the slot is cleared.
///
/// # Original
/// - Ghidra: `FUN_80b194b0` at `0x80B194B0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b194b0_FUN_80b194b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes the projectile's `+0x5EC` and clears `+0x524`.
///
/// # Safety
/// A non-zero `+0x524` must be a live object.
///
/// # Confidence
/// medium - the three steps are literal; the resolver's "still alive" result
/// is inferred from the null check.
pub unsafe fn da_en_waki_iga_puku_initialize_state_wait(this: usize) {
    let puku = DaEnWakiIgaPuku::at(this);
    let projectile = call1(F_MANAGER_SEARCH_BASE_BY_ID, puku.projectile_handle()) as usize;
    let projectile_shot = DaEnWakiIgaPukuShot::at(projectile as usize);
    if projectile != 0 {
        projectile_shot.set_release_flag(1);
        puku.set_projectile_handle(0);
    }
}

/// Chooses the next state from the player-window search.
///
/// When [`waki_iga_puku_any_player_in_window_80b19250`] reports a player inside the window, the actor either
/// enters the "projectile alive" state `0x80B790B8` (when `+0x524` is set) or
/// the "launch" state `0x80B79078`. Otherwise it enters the idle state
/// `0x80B79038`.
///
/// # Original
/// - Ghidra: `FUN_80b19510` at `0x80B19510` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19510_FUN_80b19510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// May enter one of the three states through vtable slot `+0xD4`.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the state descriptors are literal; which name each descriptor
/// carries is inferred from the slot role.
pub unsafe fn da_en_waki_iga_puku_execute_state_wait(this: usize) {
    let puku = DaEnWakiIgaPuku::at(this);
    if platform::in_frame(crate::platform::rel(0x80B1_9250u32), || waki_iga_puku_any_player_in_window_80b19250(this, 0)) != 0 {
        if puku.projectile_handle() == 0 {
            switch_state(this, crate::platform::rel(DAT_80B79078));
        } else {
            switch_state(this, crate::platform::rel(DAT_80B790B8));
        }
    }
}

/// Fires the projectile on a countdown whenever a player is in range.
///
/// With a player inside the window and no active effect-manager entry, the
/// `u16` at `+0x528` decrements; at zero the actor spawns the projectile via
/// [`waki_iga_puku_spawn_projectile_80b193a0`], reloads the delay from the low byte of the spawn word at
/// `+0x04` (`(byte + 1) * 30`) and enters the "projectile alive" state. On the
/// early-out paths the delay is reloaded and the launch/idle state entered.
///
/// # Original
/// - Ghidra: `FUN_80b195b0` at `0x80B195B0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b195b0_FUN_80b195b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes `+0x524` and `+0x528`; spawns effect `0xC0`; may change state.
///
/// # Safety
/// The effect manager global and the class vtable must be valid.
///
/// # Confidence
/// medium - the countdown and the reload formula are literal; the role of the
/// `0x80429D40 + 0x24` gate and the despawn path is inferred.
pub unsafe fn da_en_waki_iga_puku_execute_state_waki(this: usize) {
    let puku = DaEnWakiIgaPuku::at(this);
    if platform::in_frame(crate::platform::rel(0x80B1_9250u32), || waki_iga_puku_any_player_in_window_80b19250(this, 0)) != 0
        && platform::read_u32(platform::read_u32(DAT_80429D40) as usize + 0x24) == 0
    {
        let remaining = (puku.launch_timer() as i16) - 1;
        puku.set_launch_timer(remaining as u16);
        if remaining != 0 {
            return;
        }
        let projectile = platform::in_frame(crate::platform::rel(0x80B1_93A0u32), || waki_iga_puku_spawn_projectile_80b193a0(this));
        puku.set_projectile_handle(projectile);
        let delay = ((puku.unk_4() >> 8) & 0xFF) as u16;
        puku.set_launch_timer(delay.wrapping_add(1).wrapping_mul(0x1E));
        switch_state(this, crate::platform::rel(DAT_80B790B8));
        return;
    }

    let delay = ((puku.unk_4() >> 8) & 0xFF) as u16;
    puku.set_launch_timer(delay.wrapping_add(1).wrapping_mul(0x1E));
    switch_state(this, crate::platform::rel(DAT_80B79038));
}

/// Waits out the current projectile and returns to the launch state.
///
/// When [`waki_iga_puku_any_player_in_window_80b19250`] reports no player in range, the delay is reloaded and
/// the actor enters the idle state. Otherwise it resolves the live projectile
/// through `0x80162D00`; only when that object is gone does it enter the
/// launch state.
///
/// # Original
/// - Ghidra: `FUN_80b196a0` at `0x80B196A0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b196a0_FUN_80b196a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes `+0x528`; may change state.
///
/// # Safety
/// `this` and its class vtable must be valid.
///
/// # Confidence
/// medium - the branches are literal; the state roles are inferred from the
/// same descriptors used by [`da_en_waki_iga_puku_execute_state_wait`].
pub unsafe fn da_en_waki_iga_puku_execute_state_watch(this: usize) {
    let puku = DaEnWakiIgaPuku::at(this);
    if platform::in_frame(crate::platform::rel(0x80B1_9250u32), || waki_iga_puku_any_player_in_window_80b19250(this, 0)) == 0 {
        let delay = ((puku.unk_4() >> 8) & 0xFF) as u16;
        puku.set_launch_timer(delay.wrapping_add(1).wrapping_mul(0x1E));
        switch_state(this, crate::platform::rel(DAT_80B79038));
    } else {
        let projectile = call1(F_MANAGER_SEARCH_BASE_BY_ID, puku.projectile_handle()) as usize;
        if projectile == 0 {
            switch_state(this, crate::platform::rel(DAT_80B79078));
        }
    }
}


/// Frees/looks up a `0x530` spawn marker (`main.dol`), or releases it with the
/// shared base teardown when the second argument is positive.
///
/// # Original
/// - Ghidra: `FUN_80b19a20` at `0x80B19A20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19a20_FUN_80b19a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - marker object, may be null.
/// * `mode` - when positive, the object is also released.
///
/// # Returns
/// `this`, so the caller can chain the free.
///
/// # Side effects
/// Runs the base teardown and, for a positive `mode`, the heap release.
///
/// # Safety
/// `this` must be a live marker or null, and both callees must be callable.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn s_f_state_virtual_id_da_en_waki_iga_puku_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80b19b40` at `0x80B19B40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19b40_FUN_80b19b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_waki_iga_puku_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte argument-swapping forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b19b70` at `0x80B19B70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19b70_FUN_80b19b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_waki_iga_puku_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_waki_iga_puku_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


// ---------------------------------------------------------------------------
// 38c. `+0x52C` window actor (`0x80B19140..0x80B196A0`)
// ---------------------------------------------------------------------------
//
// The fields visible in this block are the embedded controller at `+0x394`,
// the x window `[+0x52C, +0x534]` with its y window at `+0x530/+0x538`, the
// timer `+0x528`, the live projectile at `+0x524` (its release flag is
// `+0x5EC`), the perpendicular byte at `+0x52A`, and the three state
// descriptors `0x80B79038/0x80B79078/0x80B790B8`. The class name is not in
// the export; `// inferred:` this is a world-map enemy that throws a small
// projectile at the nearest player.

/// Per-frame controller step; refreshes the launch timer and returns `1`.
///
/// The embedded controller at `+0x394` is stepped through vtable slot `+0x10`.
/// [`return_0_80b19390`] then decides whether the spawn clock is reset to the current
/// time (`+0x53C`) or the actor is retired through `0x80064D10`.
///
/// # Original
/// - Ghidra: `FUN_80b19140` at `0x80B19140` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19140_FUN_80b19140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Returns
/// `1`, the module's "handled" result.
///
/// # Side effects
/// Steps the controller; may write `+0x53C` or call `0x80064D10`.
///
/// # Safety
/// The `+0x394` controller and its vtable slot `+0x10` must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the controller step is modelled through
/// [`controller_slot`] and the retire call's meaning is inferred.
pub unsafe fn waki_iga_puku_step_controller_80b19140(this: usize) -> u32 {
    let puku = DaEnWakiIgaPuku::at(this);
    controller_slot(this + STATE_MGR, 0x10);
    if return_0_80b19390() == 0 {
        puku.set_spawn_clock(call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X));
    } else {
        call2(D_ACTOR_DELETE_ACTOR, this as u32, 0);
    }
    1
}

/// Recomputes the actor's x/y window from the current player-camera slot.
///
/// The object is `0x80429E98 + index * 0x3B0`, where the index is the byte at
/// `0x8042A1C8 + 0x120E`; a zero word at `+0x2C` replaces it with null. The
/// getter `0x8008E890` fills four floats; the code then stores x, y at
/// `+0x52C/+0x530`, `y - height` at `+0x538` and `x + width` at `+0x534`.
///
/// # Original
/// - Ghidra: `FUN_80b191b0` at `0x80B191B0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b191b0_FUN_80b191b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Side effects
/// Writes the four window floats.
///
/// # Safety
/// `this` must be live; the player table and getter must be valid.
///
/// # Confidence
/// medium - the index/store flow is literal; which extent is width and which
/// is height is inferred from the arithmetic.
pub unsafe fn waki_iga_puku_refresh_window_80b191b0(this: usize) {
    let puku = DaEnWakiIgaPuku::at(this);
    let player_index =
        platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(DAT_80429E98) as usize + player_index * 0x3B0;
    if WakiIgaPukuWindowRec::at(player as usize).unk_2c() == 0 {
        player = 0;
    }

    let mut extent = crate::platform::GuestLocal::new( [0u32; 4]);
    call3(
        FN_8008E890,
        player as u32,
        puku.window_player() as u32,
        extent.as_mut_ptr() as u32,
    );

    let x = f32::from_bits(extent[0]);
    let y = f32::from_bits(extent[1]);
    let width = f32::from_bits(extent[2]);
    let height = f32::from_bits(extent[3]);
    puku.set_window_left(x);
    puku.set_window_top(y);
    puku.set_window_bottom(y - height);
    puku.set_window_right(x + width);
}

/// Scans up to four player slots and reports whether any player lies inside
/// the actor's x window.
///
/// `0x8005FB90(index, previous)` returns the next live player or null. Only
/// slots set in the global mask `0x80429CA8` are tested, and each candidate is
/// passed to [`waki_iga_puku_player_in_window_80b192f0`].
///
/// # Original
/// - Ghidra: `FUN_80b19250` at `0x80B19250` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19250_FUN_80b19250.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
/// * `first` - previous player pointer used to seed the iterator; normally `0`.
///
/// # Returns
/// `1` when a live player is inside the window, else `0`.
///
/// # Side effects
/// Calls the player iterator and the pure window test.
///
/// # Safety
/// `this` must be live and every candidate must be a valid player object.
///
/// # Confidence
/// medium - the loop is literal, but the export renders the overlap test's
/// boolean return as a 64-bit value, so the test is modelled as `!= 0`.
pub unsafe fn waki_iga_puku_any_player_in_window_80b19250(this: usize, first: usize) -> u32 {
    // `lbz r3,0x80429CA8`: the player mask is a byte.
    let mask = platform::read_u8(DAT_80429CA8) as u32;
    let mut player = first;
    let mut index = 0u32;
    loop {
        player = call2(DA_PY_MNG_GET_CTRL_PLAYER, index, player as u32) as usize;
        if player != 0 && (mask & (1 << index)) != 0 {
            if platform::in_frame(crate::platform::rel(0x80B1_92F0u32), || waki_iga_puku_player_in_window_80b192f0(this, player)) != 0 {
                return 1;
            }
        }
        index += 1;
        if index >= 4 {
            return 0;
        }
    }
}

/// Tests one player against the actor's x window `[+0x52C, +0x534]`.
///
/// The player x at `+0xAC` is passed through the absolute-value routine
/// `0x80101AA0` before both bounds are compared as doubles.
///
/// # Original
/// - Ghidra: `FUN_80b192f0` at `0x80B192F0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b192f0_FUN_80b192f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
/// * `player` - candidate player object.
///
/// # Returns
/// `1` when the absolute x is inside the window, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must hold a readable `f32` at `+0xAC`.
///
/// # Confidence
/// medium - the comparison is literal; the export prints the second argument
/// of the callers without it, so the player receiver is inferred.
pub unsafe fn waki_iga_puku_player_in_window_80b192f0(this: usize, player: usize) -> u32 {
    let player_body = DBaseActor::at(player);
    let puku = DaEnWakiIgaPuku::at(this);
    let x = call1_f64_ret_f64(D_SC_STAGE_GET_LOOP_POS_X, player_body.pos().x() as f64);
    let low = puku.window_left() as f64;
    let high = puku.window_right() as f64;
    u32::from(low <= x && x <= high)
}

/// Elapsed time since the actor's spawn clock at `+0x53C`.
///
/// # Original
/// - Ghidra: `FUN_80b19350` at `0x80B19350` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19350_FUN_80b19350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Returns
/// `time - +0x53C`, rounded through `f32` exactly as the export does.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the subtraction and the two float conversions are literal.
pub unsafe fn waki_iga_puku_screen_x_since_mark_80b19350(this: usize) -> f64 {
    let puku = DaEnWakiIgaPuku::at(this);
    let now = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X) as f64;
    (now - puku.spawn_clock() as f64) as f32 as f64
}

/// Empty predicate: always reports "not ready".
///
/// # Original
/// - Ghidra: `FUN_80b19390` at `0x80B19390` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19390_FUN_80b19390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; nothing is touched.
///
/// # Confidence
/// high - the export body is a single constant return.
pub unsafe fn return_0_80b19390() -> u32 {
    0
}

/// Spawns the block's projectile effect `0xC0` and tags it with this actor.
///
/// The x coordinate is the spawn clock plus a signed per-actor offset: the
/// byte table at `0x8042C1A0` is indexed by `time >= 0x80B32420` (`0` when the
/// time has passed, `1` otherwise), and the `2^52` double trick in the export
/// is just the signed-byte-to-double conversion. The scale is
/// `0x80B32424 + 0x80B32428 * *(0x80429E00 + 0x40)`. The second and third
/// position words are the actor's y (`+0xB0`) and the constant `0x80B3242C`.
///
/// On success the new object receives this actor's owner word at `+0x5BC` and
/// its direction byte at `+0x349`; the object's first word is returned.
///
/// # Original
/// - Ghidra: `FUN_80b193a0` at `0x80B193A0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b193a0_FUN_80b193a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor in the `+0x52C` block.
///
/// # Returns
/// The new object's first word, or `0` when the spawn fails.
///
/// # Side effects
/// Enqueues effect `0xC0` and writes two words into the new object.
///
/// # Safety
/// `this` must be live and the effect manager must accept the spawn.
///
/// # Confidence
/// medium - the spawn call and the two writes are literal; the signed table and
/// the three scale constants are reconstructed from the `2^52` conversion, and
/// their gameplay meaning is unknown.
pub unsafe fn waki_iga_puku_spawn_projectile_80b193a0(this: usize) -> u32 {
    let puku = DaEnWakiIgaPuku::at(this);
    let elapsed = platform::in_frame(crate::platform::rel(0x80B1_9350u32), || waki_iga_puku_screen_x_since_mark_80b19350(this));
    let table_index = if elapsed >= read_f32(crate::platform::rel(DAT_80B32420)) as f64 {
        0
    } else {
        1
    };
    // 0x80B193E4: this call comes before the loads below.
    let center = call0_ret_f32(D_GAME_COM_GET_DISP_CENTER_X);
    let signed_offset = platform::read_u8(DAT_8042C1A0 + table_index) as i8 as f32;
    let scale = read_f32(crate::platform::rel(DAT_80B32424))
        // `lwz r4,0x80429E00` then `lfs f1,0x40(r4)`: a field of the object.
        + read_f32(crate::platform::rel(DAT_80B32428))
            * read_f32(platform::read_u32(DAT_80429E00) as usize + 0x40);

    // `addi r5,r1,8`: `0x80064610` keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = (center + signed_offset * scale).to_bits();
    position[1] = puku.unk_b0();
    position[2] = platform::read_u32(crate::platform::rel(DAT_80B3242C));

    let spawned = call5(
        D_ACTOR_CONSTRUCT,
        0xC0,
        0x10,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    let spawned_act = DActor::at(spawned as usize);
    let spawned_shot = DaEnWakiIgaPukuShot::at(spawned as usize);
    if spawned == 0 {
        return 0;
    }
    spawned_shot.set_owner(platform::read_u32(this));
    spawned_act.set_unk_349(puku.unk_349());
    platform::read_u32(spawned)
}
