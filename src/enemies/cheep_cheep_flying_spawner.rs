//! `daWakiTobiPuku_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{CheepCameraView, CheepCeiling, DActor, DBaseActor, DaWakiTobiPuku};

/// The float 4500.0 that the cycle height starts from before the step is subtracted (cheep_cheep_flying_spawner_next_cycle_value_8074db30).
const CYCLE_BASE: usize = 0x807C_E668;
/// The float 16.0: the cycle step factor and the y offset of the sprite (cheep_cheep_flying_spawner_next_cycle_value_8074db30, cheep_cheep_flying_spawner_construct_actor_184_8074dba0).
const SIXTEEN: usize = 0x807C_E66C;
/// The float 0.5 that scales the camera half-height in the sprite x (cheep_cheep_flying_spawner_construct_actor_184_8074dba0).
const HALF: usize = 0x807C_E67C;
/// The float 1.0 that the camera-relative height is compared against (cheep_cheep_flying_spawner_construct_actor_184_8074dba0).
const ONE: usize = 0x807C_E680;
/// The float -8000.0 compared with the ceiling height to detect no ceiling (cheep_cheep_flying_spawner_construct_actor_184_8074dba0).
const CEILING_SENTINEL: usize = 0x807C_E684;
/// The float 128.0 subtracted from the ceiling height before the x comparison (cheep_cheep_flying_spawner_construct_actor_184_8074dba0).
const CEILING_MARGIN: usize = 0x807C_E688;

/// Runs the `+0x3D4` countdown and, when it expires, counts overlapping players
/// before advancing the `+0x3D8` chain.
///
/// # Original
/// - Ghidra: `FUN_8074dd30` at `0x8074DD30` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074dd30_FUN_8074dd30.c`
///
/// # Arguments
/// * `this` - owning actor; timer `+0x3D4`, chain index `+0x3D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D4` (when non-zero) and returns while it stays non-zero. At
/// zero it scans four `0x8005F900` slots with `cheep_cheep_flying_spawner_player_in_view_rect_8074da00`; if any overlaps,
/// `cheep_cheep_flying_spawner_is_query_0x184_below_8_8074dad0` accepts, and the `0x80429D48` byte at `+0xBCA` is clear, it
/// calls `cheep_cheep_flying_spawner_construct_actor_184_8074dba0`, increments `+0x3D8`, and re-arms `+0x3D4` to `0x50`
/// (`0xB4` with `+0x3D8` reset to `0` once the chain reaches five).
///
/// # Safety
/// `this` must be live and the player slots valid.
///
/// # Confidence
/// high - the countdown, the four-slot scan, the `0x80429D48 + 0xBCA` gate and
/// the `0x50`/`0xB4`/`5` literals are all in the raw words. The export's 64-bit
/// `uVar5` return from `cheep_cheep_flying_spawner_player_in_view_rect_8074da00` is the decompiler mis-typing a plain `r3`
/// word (the body returns `0`/`1`).
pub unsafe fn da_waki_tobi_puku_execute_state_normal_waki(this: usize) {
    let spawner = DaWakiTobiPuku::at(this);
    let timer = spawner.countdown();
    if timer != 0 {
        spawner.set_countdown(timer - 1);
    }
    if spawner.countdown() != 0 {
        return;
    }

    let mut hit = false;
    for index in 0..4u32 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && platform::in_frame(crate::platform::rel(0x8074_DA00u32), || cheep_cheep_flying_spawner_player_in_view_rect_8074da00(this, player)) != 0 {
            hit = true;
        }
    }
    if !hit {
        return;
    }
    if platform::in_frame(crate::platform::rel(0x8074_DAD0u32), || cheep_cheep_flying_spawner_is_query_0x184_below_8_8074dad0(this)) == 0 {
        return;
    }
    if platform::read_u8(platform::read_u32(0x8042_9D48) as usize + 0xBCA) != 0 {
        return;
    }

    platform::in_frame(crate::platform::rel(0x8074_DBA0u32), || cheep_cheep_flying_spawner_construct_actor_184_8074dba0(this));
    let count = spawner.chain_index() + 1;
    spawner.set_chain_index(count);
    if count < 5 {
        spawner.set_countdown(0x50);
    } else {
        spawner.set_chain_index(0);
        spawner.set_countdown(0xB4);
    }
}


/// Twin of [`s_f_state_virtual_id_da_waki_parabom_destruct`] (separate REL entry).
///
/// # Original
/// - Ghidra: `FUN_8074dfa0` at `0x8074DFA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074dfa0_FUN_8074dfa0.c`
///
/// # Arguments
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Safety
/// Same as [`s_f_state_virtual_id_da_waki_parabom_destruct`].
///
/// # Confidence
/// high - same instruction sequence as [`s_f_state_virtual_id_da_waki_parabom_destruct`] with only the branch
/// displacements differing.
pub unsafe fn s_f_state_id_da_waki_tobi_puku_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8074e0c0` at `0x8074E0C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0c0_FUN_8074e0c0.c`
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
/// - Ghidra: `FUN_8074e0c0` at `0x8074E0C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0c0_FUN_8074e0c0.c`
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
pub unsafe fn s_f_state_id_da_waki_tobi_puku_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8074e0f0` at `0x8074E0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0f0_FUN_8074e0f0.c`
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
/// - Ghidra: `FUN_8074e0f0` at `0x8074E0F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074e0f0_FUN_8074e0f0.c`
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
pub unsafe fn s_f_state_id_da_waki_tobi_puku_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Releases the actor when its character byte is no longer used by a player.
///
/// Twin of [`cheep_cheep_spawner_delete_if_no_player_matches_byte_349_8074c1f0`] for the second family; it compares `+0x349` across
/// the four player slots and calls `0x80064D10(actor, 1)` when none matches.
///
/// # Original
/// - Ghidra: `FUN_8074d940` at `0x8074D940` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d940_FUN_8074d940.c`
///
/// # Arguments
/// * `actor` - the owning actor; character byte at `+0x349`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x8005F900` calls and one `0x80064D10` call.
///
/// # Safety
/// The player table and `actor` must be valid.
///
/// # Confidence
/// high - byte-identical to [`cheep_cheep_spawner_delete_if_no_player_matches_byte_349_8074c1f0`].
pub unsafe fn cheep_cheep_flying_spawner_release_if_no_player_match_8074d940(actor: usize) {
    let act = DActor::at(actor);
    let character = act.unk_349();
    let mut duplicate = false;
    for index in 0..4u32 {
        let other = abi_call1!(0x8005_F900, index) as usize;
        let other_act = DActor::at(other as usize);
        if other != 0 && other_act.unk_349() == character {
            duplicate = true;
        }
    }

    if !duplicate {
        abi_call2!(0x8006_4D10, actor, 1);
    }
}

/// Returns how far the screen's left edge moved: now minus the saved value.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen.
///
/// The C returns a `double`: `scene[+0x38] - camera[+0x8FEA8]`. Both operands
/// are single-precision fields, so the subtraction is done in `f32` and widened
/// for the return.
///
/// # Original
/// - Ghidra: `FUN_8074d9d0` at `0x8074D9D0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074d9d0_FUN_8074d9d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The difference as `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both globals must be readable.
///
/// # Confidence
/// high - the two loads and the subtraction are literal.
pub unsafe fn get_scene_field_38_minus_camera_ref_8074d9d0() -> f64 {
    (platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x38)
        - platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEA8)) as f64
}

/// Tests a player against the rectangle whose player index is at `+0x3DC`.
///
/// Same closed-rectangle test as [`cheep_cheep_spawner_player_in_view_rect_8074c280`], but the index byte lives at
/// `+0x3DC` instead of `+0x433`.
///
/// # Original
/// - Ghidra: `FUN_8074da00` at `0x8074DA00` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074da00_FUN_8074da00.c`
///
/// # Arguments
/// * `actor` - the owning actor; player index byte at `+0x3DC`.
/// * `player` - the player actor whose position is tested.
///
/// # Returns
/// `1` when the player is inside, `0` otherwise.
///
/// # Side effects
/// One `0x8008E890` call.
///
/// # Safety
/// The view object, `actor` and `player` must be valid.
///
/// # Confidence
/// medium - all four comparisons are literal; the rectangle field roles are
/// inferred from the twin bodies.
pub unsafe fn cheep_cheep_flying_spawner_player_in_view_rect_8074da00(actor: usize, player: usize) -> u32 {
    let player_body = DBaseActor::at(player);
    let spawner = DaWakiTobiPuku::at(actor);
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        spawner.view_index() as u32,
        rect.as_mut_ptr() as u32
    );

    let x = player_body.pos().x();
    let y = player_body.pos().y();
    // observed 0x8074DA64..0x8074DA98: four `fcmpo` + `cror` + `bne`, so a NaN is outside.
    u32::from(rect[0] <= x && x <= rect[0] + rect[2] && y <= rect[1] && rect[1] - rect[3] <= y)
}

/// Advances an eight-step cycle counter and wraps it to zero.
///
/// Increments `+0x3D0`; when the new value reaches 8 it is reset to 0.
///
/// # Original
/// - Ghidra: `FUN_8074db10` at `0x8074DB10` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074db10_FUN_8074db10.c`
///
/// # Arguments
/// * `actor` - the owning actor; counter at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the counter word.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the increment, the bound and the reset are literal.
pub unsafe fn cheep_cheep_flying_spawner_advance_cycle_8074db10(actor: usize) {
    let spawner = DaWakiTobiPuku::at(actor);
    let next = spawner.cycle() + 1;
    spawner.set_cycle(next);
    if next >= 8 {
        spawner.set_cycle(0);
    }
}

/// Reduces the `0x8006CF10(this, 0x184)` result to a single flag bit.
///
/// # Original
/// - Ghidra: `FUN_8074dad0` at `0x8074DAD0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074dad0_FUN_8074dad0.c`
///
/// # Arguments
/// * `this` - queried object.
///
/// # Returns
/// The sign bit of `((value ^ 8) >> 1) - ((value ^ 8) & 8)`, i.e. `0` or `1`.
///
/// # Side effects
/// The `0x8006CF10` query.
///
/// # Safety
/// The query target must be initialised.
///
/// # Confidence
/// high - the `xori 8`, `srawi 1`, `and 8` and the final rotate/mask are read
/// from the raw words; the Ghidra expression omits the final mask.
pub unsafe fn cheep_cheep_flying_spawner_is_query_0x184_below_8_8074dad0(this: usize) -> u32 {
    let value = abi_call2!(0x8006_CF10, this, 0x184) ^ 8;
    let delta = ((value as i32) >> 1).wrapping_sub((value & 8) as i32);
    (delta as u32) >> 31
}

/// Draws the horizontal-sweep sprite `388` beside the camera.
///
/// The X is one of two offset columns, `cam[+0x38] + 0.5*cam[+0x40]` plus or
/// minus `0.5` of that half-height, selected by an `0x800B2EE0(2)` roll taken
/// only while `0x8074D9D0() <= 1.0`. The Y is the camera floor minus `16.0`.
/// The depth is either the panel's `+0x3D0` slot row (`0x8074DB30`) or the
/// global `0x80068BC0(*(0x80429D48))`, gated on the `0x80429D40` ceiling.
///
/// # Original
/// - Ghidra: `FUN_8074dba0` at `0x8074DBA0` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/8074dba0_FUN_8074dba0.c`
///
/// # Arguments
/// * `actor` - the pane actor; forwarded to `0x8074DB30`, which reads its
///   `+0x3D0` word.
///
/// # Returns
/// Nothing; the export's tail returns the leftover `r3` of `0x80064610`.
///
/// # Side effects
/// May consume one `0x800B2EE0(2)`, draws sprite `388` through `0x80064610`
/// with `variant << 28`, and runs `0x8074DB10` inside `0x8074DB30` on the
/// slot-row arm.
///
/// # Safety
/// `actor`, `[0x80429E00]`, `[0x80429D40]` and `[0x80429D48]` must be live.
///
/// # Confidence
/// medium - the geometry (`0.5`/`16.0`/`1.0`/`-8000.0`/`128.0` at
/// `0x807CE66C..0x807CE688`), the `cror`-folded `<= 1.0` and `>= ceiling`
/// tests and the `psq_st`-backed `f31` save are literal; the two helpers
/// `0x8074D9D0` (camera-relative X, no arguments) and `0x80068BC0` (main.dol,
/// returns the depth in `f1`) are address-only.
pub unsafe fn cheep_cheep_flying_spawner_construct_actor_184_8074dba0(actor: usize) {
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let cam = CheepCameraView::at(camera as usize);

    // observed: `fmuls f31,f0,f1` with A-form `FRC = f1` = cam[+0x40], `FRA =
    // 0.5`; the value lives in non-volatile `f31` across the 0x8074D9D0 call.
    let half = platform::read_f32(crate::platform::rel(HALF)) * cam.unk_40();
    let y = (cam.unk_3c() - cam.unk_44())
        - platform::read_f32(crate::platform::rel(SIXTEEN));
    let mut x = cam.unk_38() + half;

    let mut variant = 0u32;
    if call_f32_0(crate::platform::rel(0x8074_D9D0)) <= platform::read_f32(crate::platform::rel(ONE)) {
        variant = abi_call1!(0x800B_2EE0, 2u32);
    }
    if variant == 0 {
        x = x + platform::read_f32(crate::platform::rel(HALF)) * half;
    } else {
        x = x - platform::read_f32(crate::platform::rel(HALF)) * half;
    }

    let bound = platform::read_u32(0x8042_9D40) as usize;
    let ceiling = CheepCeiling::at(bound as usize);
    let height = ceiling.ceiling();
    let use_slot_row = height != platform::read_f32(crate::platform::rel(CEILING_SENTINEL))
        && (height - platform::read_f32(crate::platform::rel(CEILING_MARGIN))) <= x;
    let depth = if use_slot_row {
        call_f32_1(crate::platform::rel(0x8074_DB30), actor as u32)
    } else {
        call_f32_1(D_ACTOR_CREATE_MNG_ADD_ZPOS_COUNT, platform::read_u32(0x8042_9D48))
    };

    // `addi r5,r1,8`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let position = crate::platform::GuestLocal::at_frame(8, [x, y, depth]);
    // observed: `rlwinm r4,r30,28,0,3` keeps the top nibble of the 0/1 roll.
    abi_call5!(
        0x8006_4610,
        0x184u32,
        (variant << 28) & 0xF000_0000,
        position.as_ptr() as u32,
        0u32,
        0u32
    );
}

/// Returns the camera-relative height for the eight-step counter at `+0x3D0`.
///
/// Converts the signed word at `+0x3D0` with the `2^52 + 2^31` magic, multiplies
/// it by `16.0`, steps the counter via [`cheep_cheep_flying_spawner_advance_cycle_8074db10`], and returns
/// `4500.0 - 16.0 * step`.
///
/// # Original
/// - Ghidra: `FUN_8074db30` at `0x8074_DB30` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074db30_FUN_8074db30.c`
///
/// # Arguments
/// * `this` - object with the counter at `+0x3D0`.
///
/// # Returns
/// `4500.0 - 16.0 * (i32)this[+0x3D0]`, the step value observed before the
/// counter advances.
///
/// # Side effects
/// Calls [`cheep_cheep_flying_spawner_advance_cycle_8074db10`], which increments and wraps the `+0x3D0` counter.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the `xoris`/`0x4330` pair plus the `0x807C_E670` magic
/// (`4503601774854144.0`) is the signed-int-to-double idiom; `0x807C_E66C` is
/// `16.0` and `0x807C_E668` is `4500.0`. This is the value
/// [`cheep_cheep_flying_spawner_construct_actor_184_8074dba0`] consumes via `call_f32_1`.
pub unsafe fn cheep_cheep_flying_spawner_next_cycle_value_8074db30(this: usize) -> f32 {
    let spawner = DaWakiTobiPuku::at(this);
    let step = spawner.cycle() as f32;
    let scaled = platform::read_f32(crate::platform::rel(SIXTEEN)) * step;
    let result = platform::read_f32(crate::platform::rel(CYCLE_BASE)) - scaled;
    cheep_cheep_flying_spawner_advance_cycle_8074db10(this);
    result
}
