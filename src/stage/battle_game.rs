//! `daBattleGame_c`: 6 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DaBattleGame, SSceneColliderS};
use crate::game::bases::*;


/// Queues the water-bubble "finished" message when exactly one player remains.
///
/// # Original
/// - Ghidra: `FUN_8064bcd0` at `0x8064bcd0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064bcd0_FUN_8064bcd0.c`
///
/// # Arguments
/// * `this` - water-bubble actor; message interface at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries the `0x8042A440` manager's vtable slot `+0x10`, and when the result
/// is exactly `1` (its `countLeadingZeros(value - 1)` is `>= 32`) sets bits
/// `0`/`3` of `0x80429CF8` and sends `0x80828050` to the `+0x394` interface.
///
/// # Safety
/// The manager pointer at `0x8042A440` and the interface at `+0x394` must be
/// valid.
///
/// # Confidence
/// medium - the count-leading-zeros test is literal; its player-count meaning
/// is `// inferred:` from the surrounding wager code.
pub unsafe fn da_battle_game_execute_state_demo_start_wait(this: usize) {
    let manager = platform::read_u32(0x8042_A440) as usize;
    let value = vmethod0(manager, 0x10) as i32;
    // observed: Ghidra spells the test `countLeadingZeros(value - 1) >> 5`.
    if value.wrapping_sub(1).leading_zeros() >> 5 != 0 {
        platform::write_u8(0x8042_9CF8, platform::read_u8(0x8042_9CF8) | 9);
        vmethod1(this + DaBattleGame::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_8050));
    }
}

/// Counts down the two water-bubble timers and fires their side effects.
///
/// # Original
/// - Ghidra: `FUN_8064bd80` at `0x8064bd80` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064bd80_FUN_8064bd80.c`
///
/// # Arguments
/// * `this` - water-bubble actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D8`/`+0x3D4`, calls [`battle_game_mark_water_bubbles_released`] when `+0x3D8` reaches
/// `1`, and when `+0x3D4` reaches `1` clears the `0x80429CF8` bits `0`/`3`,
/// resets `0x80429D40 + 0x3C` and calls `0x8005CA50`.
///
/// # Safety
/// `this + 0x3D4..0x3DC` must be writable and the globals initialised.
///
/// # Confidence
/// high - all four guards, both globals and the call are literal.
pub unsafe fn da_battle_game_execute_state_demo_start_sound_start_wait(this: usize) {
    let battle_game = DaBattleGame::at(this);
    if battle_game.unk_3d8() != 0 {
        battle_game.set_unk_3d8(battle_game.unk_3d8() - 1);
    }
    if battle_game.unk_3d8() == 1 {
        crate::platform::in_frame(crate::platform::rel(0x8064_BC60u32), || battle_game_mark_water_bubbles_released(this));
    }
    if battle_game.unk_3d4() != 0 {
        battle_game.set_unk_3d4(battle_game.unk_3d4() - 1);
    }
    if battle_game.unk_3d4() == 1 {
        abi_call2!(0x8005_CA50, platform::read_u32(0x8042_9C94), 0);
        platform::write_u8(0x8042_9CF8, (platform::read_u8(0x8042_9CF8) as u32 & 0xF6) as u8);
        let manager = platform::read_u32(0x8042_9D40) as usize;
        SSceneColliderS::at(manager as usize).set_unk_3c(0);
    }
}


/// Destroys a resource owner, then releases it when the count is positive.
///
/// Same 22-instruction shape as [`b_gpolygon_destroy_owner`]; the shipped image carries one
/// copy per owning class.
///
/// # Original
/// - Ghidra: `FUN_8064c220` at `0x8064C220` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c220_FUN_8064c220.c`
///
/// # Arguments
/// * `this` - the resource owner, or `0`.
/// * `amount` - element count; the release call runs only when it is positive.
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Safety
/// A non-null `this` must be accepted by `0x8015F800` and `0x802B9280`.
///
/// # Confidence
/// high - the two callees and both guards are literal.
pub unsafe fn battle_game_destroy_owner(this: usize, amount: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8064c340` at `0x8064C340` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c340_FUN_8064c340.c`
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
/// - Ghidra: `FUN_8064c340` at `0x8064C340` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c340_FUN_8064c340.c`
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
pub unsafe fn call_interface_slot_18_8064c340(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8064c370` at `0x8064C370` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c370_FUN_8064c370.c`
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
/// - Ghidra: `FUN_8064c370` at `0x8064C370` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c370_FUN_8064c370.c`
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
pub unsafe fn call_interface_slot_24_8064c370(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Marks every water-bubble actor in the `0x19A` class as released.
///
/// # Original
/// - Ghidra: `FUN_8064bc60` at `0x8064bc60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064bc60_FUN_8064bc60.c`
///
/// # Arguments
/// * `this` - owner actor; the export ignores it but the class walks all peers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Walks `0x80162D50(0x19A, index)` and writes `1` to `+0x628` on every member.
///
/// # Safety
/// The actor registry `0x80162D50` must be initialised.
///
/// # Confidence
/// high - the class id, the walked field and the stored constant are literal.
pub unsafe fn battle_game_mark_water_bubbles_released(this: usize) {
    let _ = this;
    // `0x80162D50(profile, prev)` searches after the previous actor found (r4),
    // not by index.
    let mut prev = 0u32;
    loop {
        let actor = abi_call2!(0x8016_2D50, 0x19A, prev);
        if actor == 0 {
            break;
        }
        DaBattleGame::at(actor as usize).set_unk_628(1);
        prev = actor;
    }
}
