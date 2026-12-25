//! `daWakiKeronpa_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use crate::game::layouts::{DActor, DBaseActor, DaWakiKeronpa, WakiKeronpaChild, WakiKeronpaModeMgr, WakiKeronpaSceneMgr, WakiKeronpaStageRec};

/// Routes the frame update to the per-player handler or to the release path.
///
/// When `0x807486E0` finds a player with the same character byte the two-slot
/// handler [`waki_keronpa_update_child_for_player_80748510`] runs; otherwise the actor is released through
/// `0x80064D10(actor, 0)`.
///
/// # Original
/// - Ghidra: `FUN_807484c0` at `0x807484C0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807484c0_FUN_807484c0.c`
///
/// # Arguments
/// * `actor` - the owning object; character byte at `+0x349`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x807486E0`, then either `0x80064D10` or [`waki_keronpa_update_child_for_player_80748510`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the branch and the literal `0` argument are explicit; the export
/// drops the argument of `0x807486E0`, which is restored as `actor` because
/// that callee compares `+0x349` of its argument with the same field.
pub unsafe fn waki_keronpa_route_frame_807484c0(actor: usize) {
    let player = abi_call1!(crate::platform::rel(0x8074_86E0), actor) as usize;
    if player == 0 {
        abi_call2!(0x8006_4D10, actor, 0);
    } else {
        crate::platform::in_frame(crate::platform::rel(0x8074_8510u32), || waki_keronpa_update_child_for_player_80748510(actor, player));
    }
}

/// Starts or retires the child when the matched player enters or leaves.
///
/// `0x807485D0` tests the matched player against the rectangle at `+0x394`.
/// While the player is outside, a live child handle at `+0x398` is retired by
/// `0x80162D00` (its `+0x438` halfword set to `1`); while the player is inside
/// and no child exists, the `0xE0` spawn [`waki_keronpa_spawn_child_80748750`] runs after the
/// countdown at `+0x39C` reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80748510` at `0x80748510` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748510_FUN_80748510.c`
///
/// # Arguments
/// * `actor` - the owning object; rectangle `+0x394`, child `+0x398`,
///   countdown `+0x39C`, reload value `+0x39E`.
/// * `player` - the player returned by [`waki_keronpa_find_player_with_matching_byte_349_807486e0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn type `0xE0`, clear `+0x398`, or set the child's `+0x438` flag.
///
/// # Safety
/// `actor` and `player` must be live; the child handle must be null or valid.
///
/// # Confidence
/// medium - every guard and store is literal; `0x807485D0`'s two arguments
/// are dropped by the export and are restored from that body, which reads the
/// rectangle owner and the player position (`// inferred:`).
pub unsafe fn waki_keronpa_update_child_for_player_80748510(actor: usize, player: usize) {
    let keronpa = DaWakiKeronpa::at(actor);
    let inside = abi_call2!(crate::platform::rel(0x8074_85D0), actor, player);
    let child = keronpa.child_handle() as usize;

    if inside == 0 {
        if child != 0 {
            let live = abi_call1!(0x8016_2D00, child) as usize;
            if live == 0 {
                keronpa.set_child_handle(0);
                keronpa.set_countdown(keronpa.countdown_reload());
            } else {
                WakiKeronpaChild::at(live as usize).set_retire_flag(1);
            }
        }
    } else if child == 0 {
        // observed 0x80748544: `bc 4,1` branches to the spawn when NOT `r3 > 0`,
        // i.e. spawn while the count is <= 0.
        if (keronpa.countdown() as i16) < 1 {
            let spawned = crate::platform::in_frame(crate::platform::rel(0x8074_8750u32), || waki_keronpa_spawn_child_80748750(actor));
            keronpa.set_child_handle(spawned);
        } else {
            keronpa.set_countdown(keronpa.countdown().wrapping_sub(1));
        }
    } else {
        let live = abi_call1!(0x8016_2D00, child) as usize;
        if live == 0 {
            keronpa.set_child_handle(0);
            keronpa.set_countdown(keronpa.countdown_reload());
        }
    }
}

/// Finds the live player whose character byte equals the actor's.
///
/// # Original
/// - Ghidra: `FUN_807486e0` at `0x807486E0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807486e0_FUN_807486e0.c`
///
/// # Arguments
/// * `actor` - the owning object; character byte at `+0x349`.
///
/// # Returns
/// The matching player pointer, or `0` when no index `0..3` matches.
///
/// # Side effects
/// None; `0x8005F900` is a pure player lookup.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the loop bound, the signed-byte compare and both exits are literal.
pub unsafe fn waki_keronpa_find_player_with_matching_byte_349_807486e0(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let character = act.unk_349() as i8;
    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        let player_act = DActor::at(player as usize);
        if player != 0 && player_act.unk_349() as i8 == character {
            return player as u32;
        }

        index += 1;
        if index > 3 {
            return 0;
        }
    }
}

/// Spawns the `0xE0` child to one side of the camera.
///
/// The side is picked from the sign table `0x8042C1A0` with the index
/// `camera_y <= scene_y - camera_y` inverted; the horizontal offset is the
/// table byte multiplied by the camera spread at `0x807CE4AC`. The spawn
/// record's first word is returned.
///
/// # Original
/// - Ghidra: `FUN_80748750` at `0x80748750` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748750_FUN_80748750.c`
///
/// # Arguments
/// * `actor` - the owning object; its `+0xB0` height becomes the spawn `y`.
///
/// # Returns
/// The first word of the spawn record, or `0` when `0x80064680` fails.
///
/// # Side effects
/// Creates one `0xE0` actor through `0x80064680`.
///
/// # Safety
/// The scene tables `0x80429E00` and the sign table `0x8042C1A0` must be
/// initialised.
///
/// # Confidence
/// medium - every constant, the table index and the spawn call are literal;
/// the `CONCAT44(0x43300000, byte ^ 0x80000000)` block is the compiler's
/// signed-byte-to-double construction, so it is written as the equivalent
/// bit pattern, and the spawn record's role is inferred from its use.
///
/// `+0x8FEA8` is the screen's left edge that `dBg_c` saved before it last
/// moved the screen, so the difference is how far the screen went sideways.
pub unsafe fn waki_keronpa_spawn_child_80748750(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let smgr = WakiKeronpaSceneMgr::at(scene as usize);
    let relative = smgr.unk_38()
        - platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEA8);
    // observed: `countLeadingZeros(a <= b) >> 5` is the negated comparison.
    let side = if platform::read_f32(crate::platform::rel(0x807C_E4A0)) <= relative {
        0
    } else {
        1
    };
    let spread = platform::read_f32(crate::platform::rel(0x807C_E4A8)) * smgr.step_length();
    let facing = platform::read_u8(0x8042_C1A0 + side) as i8 as i32;
    // observed: `(double)CONCAT44(0x43300000, facing ^ 0x80000000)` minus the
    // double at 0x807CE4B8 is the signed-byte-to-double construction.
    let converted = f64::from_bits(
        0x4330_0000_0000_0000 | (facing as u32 ^ 0x8000_0000) as u64,
    ) - read_f64(crate::platform::rel(0x807C_E4B8));

    // `addi r6,r1,8`: 0x80064680 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        smgr.unk_38()
            + spread
            + converted as f32 * (platform::read_f32(crate::platform::rel(0x807C_E4AC)) + spread),
        body.pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_E4B0)),
    ]);
    let spawned = abi_call6!(
        0x8006_4680,
        0xE0,
        actor,
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    ) as usize;
    if spawned == 0 {
        0
    } else {
        platform::read_u32(spawned)
    }
}

/// Destroys the child spawner and optionally releases its storage.
///
/// The base destructor is `0x800642B0` (unlike the state twins, which use
/// `0x8015F800`); the storage is freed through `0x80162920` when `free` is
/// positive.
///
/// # Original
/// - Ghidra: `FUN_80748840` at `0x80748840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80748840_FUN_80748840.c`
///
/// # Arguments
/// * `state` - object pointer; may be null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x800642B0(state, 0)` and, when `free > 0`, `0x80162920(state)`.
///
/// # Safety
/// `state` must be null or a live object of this class.
///
/// # Confidence
/// high - the guard, both calls and the sign test are literal.
pub unsafe fn waki_keronpa_destruct_80748840(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8006_42B0, state, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, state);
        }
    }
    state
}

/// Tests the other actor's `(x, y)` against a stage collision rectangle.
///
/// Fetches the rectangle through `0x8008E890(stageRecord, playerIndex,
/// &rect)`, where the record is
/// `[0x80429E98] + 944 * [0x8042A1C8][0x120E]` and is nulled when its `+0x2C`
/// word is zero. The predicate is `rect.x <= x && x <= rect.x + rect.z &&
/// rect.y >= y && y >= rect.y - rect.w`, with `x` first transformed by
/// `0x80101AA0`.
///
/// # Original
/// - Ghidra: `FUN_807485d0` at `0x807485D0` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807485d0_FUN_807485d0.c`
///
/// # Arguments
/// * `this` - actor: player index in the low byte of `+0x394`.
/// * `other` - actor whose `+0xAC`/`+0xB0` coordinates are tested.
///
/// # Returns
/// `1` when the point is inside the rectangle, else `0`.
///
/// # Side effects
/// One rectangle fetch and one transform call.
///
/// # Safety
/// Both actors must be live and both `main.dol` cells (`0x8042A1C8`,
/// `0x80429E98`) must be initialised.
///
/// # Confidence
/// medium - the rectangle fetch, the transform and the four ordered compares
/// are literal; the rectangle's component meaning is inferred, so it stays
/// `// unknown:`.
pub unsafe fn waki_keronpa_point_in_stage_rect_807485d0(this: usize, other: usize) -> u32 {
    let keronpa = DaWakiKeronpa::at(this);
    let other_body = DBaseActor::at(other);
    let stage = platform::read_u32(0x8042_A1C8) as usize;
    let mode = WakiKeronpaModeMgr::at(stage as usize);
    let table = platform::read_u32(0x8042_9E98) as usize;
    let mut record = table + 944 * mode.unk_120e() as usize;
    if WakiKeronpaStageRec::at(record as usize).unk_2c() == 0 {
        record = 0;
    }

    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    // unknown: 0x8008E890(stageRecord, playerIndex, &mut [f32; 4])
    abi_call3!(
        0x8008_E890,
        record,
        keronpa.player_index() & 0xFF,
        rect.as_mut_ptr() as u32
    );

    let x0 = rect[0];
    let y0 = rect[1];
    let x1 = x0 + rect[2];
    let y1 = y0 - rect[3];
    let x = f32_of_f32(0x8010_1AA0, other_body.pos().x());
    let y = other_body.pos().y();
    if x0 <= x && x <= x1 && y0 >= y && y >= y1 {
        1
    } else {
        0
    }
}
