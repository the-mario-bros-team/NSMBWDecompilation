//! `daEnBossCastleRoy_c`: 37 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80c15a20Current};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa, DaEnBossCastleRoy};
use crate::game::bosses::*;


/// Recoil/landing handler in the `0x80C14xxx` range on the `+0x360` state word.
///
/// State 1 waits until the actor is descending (`+0xEC < 0x80C57770`) and has
/// reached the recorded ground height (`+0xB0 <= +0x10EC + 0x80C5D3AC`), then
/// inverts the vertical velocity through `0x80C5D3A4`, writes acceleration
/// `0x80C5D3A8`, clears `+0x274`, calls class slot `+0x550` with the double
/// `0x80C5777C`, plays id `0x52D`, and moves to state 2. State 2 calls
/// `0x80064F50(actor, 0)` every frame.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c14390`, address `0x80C14390`, size 288 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c14390_FUN_80c14390.c`.
///
/// # Arguments
/// * `actor` - actor with the shared action layout.
///
/// # Side effects
/// Writes velocity, acceleration, `+0x274`, state and animation id.
///
/// # Safety
/// `actor+0x60` must hold a valid vtable and the animation controller must be
/// initialized.
///
/// # Confidence
/// medium - every branch and store is exact; the double argument at slot
/// `+0x550` is passed as printed, and the slot's role is inferred.
pub unsafe fn da_en_boss_castle_roy_execute_state_die_fumi(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);
    vcall1(actor + DaEnBossCastleRoy::OFFSET_VPTR, 0x54C, actor as u32);

    match DActor::at(actor).action_state() as i32 {
        1 => {
            if DBaseActor::at(actor).speed().y() < platform::read_f32(crate::platform::rel(0x80C5_7770))
                && DBaseActor::at(actor).pos().y()
                    <= DaEnBossCastleRoy::at(actor).unk_10ec() + platform::read_f32(crate::platform::rel(0x80C5_D3AC))
            {
                let argument = platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64;
                DBaseActor::at(actor).speed().set_y(platform::read_f32(crate::platform::rel(0x80C5_D3A4)) * -DBaseActor::at(actor).speed().y());
                DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_D3A8))));
                DBaseActor::at(actor).set_unk_274(0);

                vcall_f64_1(actor + DaEnBossCastleRoy::OFFSET_VPTR, 0x550, argument, actor as u32);
                vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x52D, 0);
                DActor::at(actor).set_action_state(2);
            }
        }
        2 => {
            platform::call2(0x8006_4F50, actor as u32, 0);
        }
        _ => {}
    }
}

/// Four-shot countdown state handler.
///
/// Every frame the model updates, the facing byte is re-derived, and
/// `0x800AA620(actor, 0x400)` is polled. When the counter `+0x110C` is below
/// one the handler sends action `0x80C6DBEC`; otherwise, once the timer
/// `+0x500` is zero and the poll succeeds, it decrements `+0x110C` and sends
/// action `0x80C6DBAC`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c12fe0`, address `0x80C12FE0`, size 188 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c12fe0_FUN_80c12fe0.c`.
///
/// # Arguments
/// * `actor` - boss actor with the charge counter at `+0x110C`.
///
/// # Side effects
/// Facing byte, action dispatch through slot `+0xD4`, and the counter write.
///
/// # Safety
/// The actor and its class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - branches, slot, counter and action addresses are literal.
pub unsafe fn da_en_boss_castle_roy_execute_state_peek_wait(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);

    let facing = platform::call2(0x8009_6240, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32) as u8;
    DActor::at(actor as usize).set_facing(facing);

    let poll = platform::call2(0x800A_A620, actor as u32, 0x400);
    if DaEnBossCastleRoy::at(actor).remaining() < 1 {
        vcall2(actor + DaEnBossCastleRoy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_DBEC));
    } else if DEn::at(actor).timer_0() == 0 && poll != 0 {
        DaEnBossCastleRoy::at(actor).set_remaining(((DaEnBossCastleRoy::at(actor).remaining() as u32) - 1) as i32);
        vcall2(actor + DaEnBossCastleRoy::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_DBAC));
    }
}

/// Grounded jump/land state handler.
///
/// Updates the model and physics, zeroes the vertical velocity on floor
/// contact, and sends action `0x80358284` when the timer `+0x500` is zero or
/// the current clip has finished.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c13730`, address `0x80C13730`, size 160 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c13730_FUN_80c13730.c`.
///
/// # Arguments
/// * `actor` - boss actor with the ground probe at `+0x1EC` and clip at
///   `+0x644`.
///
/// # Side effects
/// Physics updates, one velocity write and one action dispatch.
///
/// # Safety
/// The actor and its class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - every call, branch and store is literal.
pub unsafe fn da_en_boss_castle_roy_execute_state_land_on(actor: usize) {
    vcall1(actor + DEnTorideKokoopa::OFFSET_MODEL, 0x1C, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32);
    platform::call1(0x8006_CDE0, actor as u32);
    platform::call1(0x8009_55F0, actor as u32);

    let grounded = platform::call1(0x8007_2BC0, (actor + DActor::OFFSET_BC) as u32);
    if grounded != 0 {
        DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7770))));
    }

    if DEn::at(actor).timer_0() == 0
        || platform::call1(0x8016_9020, (actor + DEnTorideKokoopa::OFFSET_ANIM) as u32) != 0
    {
        vcall2(actor + DaEnBossCastleRoy::OFFSET_VPTR, 0xD4, actor as u32, 0x8035_8284);
    }
}

/// Returns the clamped ratio of `value` within `low..high`.
///
/// The export's four outcomes are preserved: equal bounds return the constant
/// at `0x80C57770`; values outside the band return `0x80C57770` (below) or
/// `0x80C5777C` (above); values inside return `(value - low) / (high - low)`.
/// The descending case uses the same formula, literally as printed.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c13560`, address `0x80C13560`, size 180 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c13560_FUN_80c13560.c`.
///
/// # Arguments
/// * `value` - pointer to the sample.
/// * `low` - pointer to the first bound.
/// * `high` - pointer to the second bound.
///
/// # Returns
/// The ratio as `f64`, or one of the two bound constants.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The three pointers must be readable `f32` values.
///
/// # Confidence
/// high - all four branches and the constants are literal.
pub unsafe fn compute_clamped_ratio_80c13560(value: usize, low: usize, high: usize) -> f64 {
    let sample = platform::read_f32(value);
    let first = platform::read_f32(low);
    let second = platform::read_f32(high);

    if first == second {
        return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
    }

    if first < second {
        if sample <= first {
            return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
        }
        // observed: tested as `sample >= second` (cror gt|eq), so a NaN
        // sample falls through to the ratio.
        if sample >= second {
            return platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64;
        }
        return ((sample - first) / (second - first)) as f64;
    }

    if first <= sample {
        return platform::read_f32(crate::platform::rel(0x80C5_7770)) as f64;
    }
    // observed: tested as `sample <= second` (cror lt|eq).
    if sample <= second {
        return platform::read_f32(crate::platform::rel(0x80C5_777C)) as f64;
    }
    ((sample - first) / (second - first)) as f64
}


/// Registers Castle Roy's 20 `daEnBossCastleRoy_c` states.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c146b0`, address `0x80C146B0`, size 4,368 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c146b0_FUN_80c146b0.c`.
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`); the body has no incoming
///   register read and no return value.
///
/// # Side effects
/// Writes eight table words, registers eight demo/attack state families with
/// vtable `0x80C5E19C` and runner `0x80C15820` (all 20 states carry a `+0x30`
/// factory result), then runs a guarded late table write keyed by
/// `0x80C6DE60`.
///
/// # Safety
/// The table, state, descriptor and node ranges must be writable.
///
/// # Confidence
/// high - 20 complete blocks; one recovered name is passed as `symbol + 1`.
pub unsafe fn register_roy_states_80c146b0() {
    // observed: eight static table words written before registration; role unknown.
    // Each is the float `lfs`'d from 0x80C57770 (0.0) or 0x80C577C0, not an address.
    platform::write_u32(crate::platform::rel(0x80C5D284), platform::read_u32(crate::platform::rel(0x80C57770usize)));
    platform::write_u32(crate::platform::rel(0x80C5D288), platform::read_u32(crate::platform::rel(0x80C577C0usize)));
    platform::write_u32(crate::platform::rel(0x80C5D28C), platform::read_u32(crate::platform::rel(0x80C57770usize)));
    platform::write_u32(crate::platform::rel(0x80C5D290), platform::read_u32(crate::platform::rel(0x80C577C0usize)));
    platform::write_u32(crate::platform::rel(0x80C5D294), platform::read_u32(crate::platform::rel(0x80C57770usize)));
    platform::write_u32(crate::platform::rel(0x80C5D298), platform::read_u32(crate::platform::rel(0x80C577C0usize)));
    platform::write_u32(crate::platform::rel(0x80C5D29C), platform::read_u32(crate::platform::rel(0x80C57770usize)));
    platform::write_u32(crate::platform::rel(0x80C5D2A0), platform::read_u32(crate::platform::rel(0x80C577C0usize)));

    // observed: s__daEnBossCastleRoy_c__StateID_De_80c5de87 + 1
    register_state(crate::platform::rel(0x80C6D96C), crate::platform::rel(0x80C5DBB8), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15930), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6D960), crate::platform::rel(0x80C5DE88));
    // observed: s_daEnBossCastleRoy_c__StateID_Dem_80c5deb0
    register_state(crate::platform::rel(0x80C6D9AC), crate::platform::rel(0x80C5DBDC), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15920), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6D9A0), crate::platform::rel(0x80C5DEB0));
    // observed: s_daEnBossCastleRoy_c__StateID_Dem_80c5ded8
    register_state(crate::platform::rel(0x80C6D9EC), crate::platform::rel(0x80C5DC00), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15910), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6D9E0), crate::platform::rel(0x80C5DED8));
    // observed: s_daEnBossCastleRoy_c__StateID_Big_80c5df08
    register_state(crate::platform::rel(0x80C6DA2C), crate::platform::rel(0x80C5DC24), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15900), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DA20), crate::platform::rel(0x80C5DF08));
    // observed: s_daEnBossCastleRoy_c__StateID_Big_80c5df30
    register_state(crate::platform::rel(0x80C6DA6C), crate::platform::rel(0x80C5DC48), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158F0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DA60), crate::platform::rel(0x80C5DF30));
    // observed: s_daEnBossCastleRoy_c__StateID_Ent_80c5df58
    register_state(crate::platform::rel(0x80C6DAAC), crate::platform::rel(0x80C5DC6C), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11DF0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DAA0), crate::platform::rel(0x80C5DF58));
    // observed: s_daEnBossCastleRoy_c__StateID_Hid_80c5df7c
    register_state(crate::platform::rel(0x80C6DAEC), crate::platform::rel(0x80C5DC90), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E00), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DAE0), crate::platform::rel(0x80C5DF7C));
    // observed: s_daEnBossCastleRoy_c__StateID_Pee_80c5dfa0
    register_state(crate::platform::rel(0x80C6DB2C), crate::platform::rel(0x80C5DCB4), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E10), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DB20), crate::platform::rel(0x80C5DFA0));
    // observed: s_daEnBossCastleRoy_c__StateID_Pee_80c5dfc4
    register_state(crate::platform::rel(0x80C6DB6C), crate::platform::rel(0x80C5DCD8), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E20), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DB60), crate::platform::rel(0x80C5DFC4));
    // observed: s_daEnBossCastleRoy_c__StateID_Fei_80c5dfec
    register_state(crate::platform::rel(0x80C6DBAC), crate::platform::rel(0x80C5DCFC), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E30), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DBA0), crate::platform::rel(0x80C5DFEC));
    // observed: s_daEnBossCastleRoy_c__StateID_Exi_80c5e010
    register_state(crate::platform::rel(0x80C6DBEC), crate::platform::rel(0x80C5DD20), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E40), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DBE0), crate::platform::rel(0x80C5E010));
    // observed: s_daEnBossCastleRoy_c__StateID_Dro_80c5e034
    register_state(crate::platform::rel(0x80C6DC2C), crate::platform::rel(0x80C5DD44), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E50), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DC20), crate::platform::rel(0x80C5E034));
    // observed: s_daEnBossCastleRoy_c__StateID_Lan_80c5e058
    register_state(crate::platform::rel(0x80C6DC6C), crate::platform::rel(0x80C5DD68), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158E0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DC60), crate::platform::rel(0x80C5E058));
    // observed: s_daEnBossCastleRoy_c__StateID_She_80c5e07c
    register_state(crate::platform::rel(0x80C6DCAC), crate::platform::rel(0x80C5DD8C), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158D0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DCA0), crate::platform::rel(0x80C5E07C));
    // observed: s_daEnBossCastleRoy_c__StateID_She_80c5e0a8
    register_state(crate::platform::rel(0x80C6DCEC), crate::platform::rel(0x80C5DDB0), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158C0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DCE0), crate::platform::rel(0x80C5E0A8));
    // observed: s_daEnBossCastleRoy_c__StateID_She_80c5e0d0
    register_state(crate::platform::rel(0x80C6DD2C), crate::platform::rel(0x80C5DDD4), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C11E60), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DD20), crate::platform::rel(0x80C5E0D0));
    // observed: s_daEnBossCastleRoy_c__StateID_She_80c5e0fc
    register_state(crate::platform::rel(0x80C6DD6C), crate::platform::rel(0x80C5DDF8), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158B0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DD60), crate::platform::rel(0x80C5E0FC));
    // observed: s_daEnBossCastleRoy_c__StateID_Fum_80c5e124
    register_state(crate::platform::rel(0x80C6DDAC), crate::platform::rel(0x80C5DE1C), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C158A0), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DDA0), crate::platform::rel(0x80C5E124));
    // observed: s_daEnBossCastleRoy_c__StateID_Fir_80c5e14c
    register_state(crate::platform::rel(0x80C6DDEC), crate::platform::rel(0x80C5DE40), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15890), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DDE0), crate::platform::rel(0x80C5E14C));
    // observed: s_daEnBossCastleRoy_c__StateID_Die_80c5e174
    register_state(crate::platform::rel(0x80C6DE2C), crate::platform::rel(0x80C5DE64), crate::platform::rel(0x80C5E19C), crate::platform::rel(0x80C15880), crate::platform::rel(0x80C15820), crate::platform::rel(0x80C6DE20), crate::platform::rel(0x80C5E174));

    // observed: one-time late table initialization guarded by 0x80C6DE60.
    if platform::read_u8(crate::platform::rel(0x80C6DE60)) == 0 {
        platform::write_u32(crate::platform::rel(0x80C5D370), platform::read_u32(crate::platform::rel(0x80C57770usize)));
        platform::write_u32(crate::platform::rel(0x80C5D374), platform::read_u32(crate::platform::rel(0x80C577C4usize)));
        platform::write_u32(crate::platform::rel(0x80C5D378), platform::read_u32(crate::platform::rel(0x80C57770usize)));
        platform::write_u32(crate::platform::rel(0x80C5D384), platform::read_u32(crate::platform::rel(0x80C577C8usize)));
        platform::write_u32(crate::platform::rel(0x80C5D388), platform::read_u32(crate::platform::rel(0x80C577CCusize)));
        platform::write_u32(crate::platform::rel(0x80C5D38C), platform::read_u32(crate::platform::rel(0x80C577D0usize)));
        platform::write_u32(crate::platform::rel(0x80C5D390), platform::read_u32(crate::platform::rel(0x80C57770usize)));
        platform::write_u32(crate::platform::rel(0x80C5D394), platform::read_u32(crate::platform::rel(0x80C577D4usize)));
        platform::write_u32(crate::platform::rel(0x80C5D398), platform::read_u32(crate::platform::rel(0x80C577D8usize)));
        platform::write_u32(crate::platform::rel(0x80C5D39C), platform::read_u32(crate::platform::rel(0x80C577D8usize)));
        platform::write_u8(crate::platform::rel(0x80C6DE60), 1);
    }
}

/// Castle Roy state teardown runner (all 20 states).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c15820`, address `0x80C15820`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15820_FUN_80c15820.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive means "release after clearing".
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Same base teardown and release calls as [`clear_state_object_80c046d0`].
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - identical body; the role comes from the Castle Roy registrar.
pub unsafe fn forward_80c15820(this: usize, free_it: i32) -> usize {
    clear_state_object_80c046d0(this, free_it)
}

/// Moves a signed 16-bit heading toward a target by at most `max_step`.
///
/// This is the clamp half of the castle aim solver: it returns the target when
/// the gap is within the step, otherwise the current heading advanced by one
/// step in the correct direction.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c12790`, address `0x80C12790`, size 120 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c12790_FUN_80c12790.c`.
///
/// # Arguments
/// * `current` - address of the current `i16` heading.
/// * `target` - address of the target `i16` heading.
/// * `max_step` - maximum change per call; negative values use their absolute
///   value.
///
/// # Returns
/// The new heading as an `i32` (the callers store it back as `i16`).
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// Both addresses must be readable 16-bit values.
///
/// # Confidence
/// high - the three arithmetic paths and the sign handling are literal.
pub unsafe fn step_heading_toward_target_80c12790(current: usize, target: usize, max_step: i32) -> i32 {
    let target_value = read_i16(target) as i32;
    let current_value = read_i16(current) as i32;
    if current_value == target_value {
        return target_value;
    }
    let mut step = max_step;
    if step < 0 {
        step = (step as i16).wrapping_neg() as i32;
    }
    if target_value <= current_value {
        if target_value < current_value - step {
            return (current_value as i16).wrapping_sub(step as i16) as i32;
        }
        return target_value;
    }
    if current_value <= target_value && target_value <= current_value + step {
        return target_value;
    }
    (current_value as i16).wrapping_add(step as i16) as i32
}

// ---------------------------------------------------------------------------
// Heading and state helpers (0x80C07870, 0x80C120D0, 0x80C12FE0, 0x80C13560,
// 0x80C13730, 0x80C27400)
// ---------------------------------------------------------------------------

/// Rebuilds an actor/model transform and then applies the velocity offset.
///
/// This is the wave-6 sibling of [`rebuild_model_transform_80c01120`]: the position and the three
/// Euler angles at `+0x100..+0x104` are applied through `0x80064AF0`, the
/// transform at `+0x7C` is translated by the position, multiplied by a matrix
/// built from `+0xD0..+0xD8`, rotated by heading/pitch/roll, and then
/// multiplied by the negated velocity matrix. Finally the model at `+0x604`
/// receives the transform and a copy of `+0xDC`, and is reset.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c120d0`, address `0x80C120D0`, size 328 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c120d0_FUN_80c120d0.c`.
///
/// # Arguments
/// * `actor` - actor with the transform at `+0x7C`, angles at `+0x100` and
///   velocity at `+0xD0`.
///
/// # Side effects
/// Writes the transform and model transform through `0x801C0BD0`,
/// `0x801C0540`, `0x8016EDD0`, `0x8016ECB0`, `0x8016EEF0`, `0x8016A170`,
/// `0x8016A150` and `0x8016A1A0`.
///
/// # Safety
/// `actor+0x7C` must be a writable transform and `actor+0x604` a live model.
///
/// # Confidence
/// high - the stack arrays, call order and negated matrix match the export.
pub unsafe fn rebuild_transform_with_center_offset_80c120d0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);

    platform::call3(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1,
    );

    let offset = [
        DBaseActor::at(actor).center_offset().x(),
        DBaseActor::at(actor).center_offset().y(),
        DBaseActor::at(actor).center_offset().z(),
    ];

    call_fff_u(
        0x801C_0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        0x801C_0BD0,
        offset[0] as f64,
        offset[1] as f64,
        offset[2] as f64,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        0x801C_0540,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        matrix.as_ptr() as u32,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = rotation[1];
    platform::call2(
        0x8016_EDD0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );
    angle[0] = rotation[0];
    platform::call2(
        0x8016_ECB0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );
    angle[0] = rotation[2];
    platform::call2(
        0x8016_EEF0,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        angle.as_mut_ptr() as u32,
    );

    let mut inverse = crate::platform::GuestLocal::new( [0u32; 12]);
    call_fff_u(
        0x801C_0BD0,
        -(offset[0] as f64),
        -(offset[1] as f64),
        -(offset[2] as f64),
        inverse.as_mut_ptr() as u32,
    );
    platform::call3(
        0x801C_0540,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
        inverse.as_ptr() as u32,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    platform::call2(0x8016_A170, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    platform::call2(0x8016_A150, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);
    platform::call2(0x8016_A1A0, (actor + DEnTorideKokoopa::OFFSET_MODEL) as u32, 0);
}

// ---------------------------------------------------------------------------
// Wave 15 - derived actor constructors and element lifecycle
// (0x80C11C70..0x80C3D5A0)
// ---------------------------------------------------------------------------

/// Allocates `0x1118` bytes and constructs a member of the `0x80C69A00` family.
///
/// The constructor first installs the base vtable `0x80C69A00` and the profile
/// pointer `0x80C6A058`, then registers an `0x114`-byte controller and an
/// `0x128`-byte controller before switching `+0x60` to the derived vtable
/// `0x80C5D3B8`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11c70`, address `0x80C11C70`, size 168 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11c70_FUN_80c11c70.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the runtime allocator fails.
///
/// # Side effects
/// Allocates `0x1118` bytes, calls the base-object initializer `0x800A88A0`,
/// writes the two vtables and the two controller registrations, and stores the
/// actor pointer at `+0xE78`.
///
/// # Safety
/// The runtime allocator and controller helpers must be ready. The returned
/// object must only be used after the REL has been relocated.
///
/// # Confidence
/// high - every allocation size, vtable, callback and field offset is literal.
pub unsafe fn da_en_boss_castle_roy_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x1118) as usize;
    if this != 0 {
        platform::call1(0x800A_88A0, this as u32);
        platform::write_u32(this + DaEnBossCastleRoy::OFFSET_VPTR, crate::platform::rel(0x80C6_9A00));
        DaEnBossCastleRoy::at(this).set_unk_e74(crate::platform::rel(0x80C6_A058));
        DaEnBossCastleRoy::at(this).set_self_ptr(this as u32);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossCastleRoy::OFFSET_UNK_EA8) as u32,
            crate::platform::rel(0x80C0_4C80usize) as u32,
            crate::platform::rel(0x80C0_4CC0usize) as u32,
            0x114,
            1,
        );
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossCastleRoy::OFFSET_UNK_FBC) as u32,
            crate::platform::rel(0x80C0_A250usize) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            1,
        );
        platform::write_u32(this + DaEnBossCastleRoy::OFFSET_VPTR, crate::platform::rel(0x80C5_D3B8));
    }
    this
}

/// Destructor wrapper that releases the two controller arrays of an actor.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11d60`, address `0x80C11D60`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11d60_FUN_80c11d60.c`.
///
/// # Arguments
/// * `this` - actor to clean up; a null pointer is returned unchanged.
/// * `free_it` - positive to release the actor after the arrays are cleared.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Releases the `0x128`-stride controller array at `+0xFBC` with
/// [`destroy_controller_element_80c005b0`], the `0x114`-stride array at `+0xEA8` with
/// [`destroy_controller_80c04cc0`], calls the base destructor `0x800A8B10`, and optionally
/// frees the object with `0x80162920`.
///
/// # Safety
/// `this` must be a live actor of the `0x1118` family or null.
///
/// # Confidence
/// high - the two array descriptors and the guard are literal.
pub unsafe fn destroy_controller_arrays_80c11d60(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call4(
            0x802D_CA98,
            (this + DaEnBossCastleRoy::OFFSET_UNK_FBC) as u32,
            crate::platform::rel(0x80C0_05B0usize) as u32,
            0x128,
            1,
        );
        platform::call4(
            0x802D_CA98,
            (this + DaEnBossCastleRoy::OFFSET_UNK_EA8) as u32,
            crate::platform::rel(0x80C0_4CC0usize) as u32,
            0x114,
            1,
        );
        platform::call2(0x800A_8B10, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

/// Per-frame timer that advances the controller and releases the Morton relay
/// at the end of the countdown.
///
/// Slot `+0x10` of the object at `+0x394` ticks first. When `+0xE94` is
/// positive it is decremented, and reaching zero calls the release
/// [`release_flagged_players_80c473f0`]. The return value is always `1`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c12070`, address `0x80C12070`, size 96 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c12070_FUN_80c12070.c`.
///
/// # Arguments
/// * `actor` - Morton actor with the `+0x394` controller and `+0xE94` timer.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Virtual call through controller slot `+0x10`, writes `+0xE94`, and calls
/// [`release_flagged_players_80c473f0`] when the timer reaches zero.
///
/// # Safety
/// The controller and the actor must be live.
///
/// # Confidence
/// high - the guard, the decrement and the release call are literal.
pub unsafe fn step_countdown_80c12070(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);
    if DaEnBossCastleRoy::at(actor).countdown() > 0 {
        let next = DaEnBossCastleRoy::at(actor).countdown() - 1;
        DaEnBossCastleRoy::at(actor).set_countdown(next);
        if next == 0 {
            platform::in_frame(crate::platform::rel(0x80C4_73F0u32), || release_flagged_players_80c473f0(actor));
        }
    }
    1
}

/// Plays sound `0x52C` on the actor's audio object and runs the base release.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c123e0`, address `0x80C123E0`, size 60 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c123e0_FUN_80c123e0.c`.
///
/// # Arguments
/// * `actor` - actor with the `+0x544` audio object.
///
/// # Side effects
/// `0x80197E30(+0x544, 0x52C)` and `0x800A9EC0(actor)`.
///
/// # Safety
/// The audio object must be live.
///
/// # Confidence
/// medium - both calls and the sound id are literal; the `0x800A9EC0` role is
/// inferred from the surrounding destructor family.
pub unsafe fn da_en_boss_castle_roy_damage_proc(actor: usize) {
    platform::call2(0x8019_7E30, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x52C);
    platform::call1(0x800A_9EC0, actor as u32);
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c157c0`, address `0x80C157C0`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c157c0_FUN_80c157c0.c`.
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `free_it > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a valid state object.
///
/// # Confidence
/// high - the two guards, the teardown and the release are literal.
pub unsafe fn destroy_object_80c157c0(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Resolves five `+0x30` links and recurses on the next one.
///
/// Each probed node is tested with [`chain_probe`]
/// (`(*(node + 0x30))->vtable[+0x0C]`). The first node whose probe returns
/// nonzero is returned. When all five probes return zero the helper recurses
/// on `*(node + 0x30)` of the last probed node.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15a20`, address `0x80C15A20`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15a20_FUN_80c15a20.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body is byte-identical to [`find_pending_chain_node_80c09ed0`] after relocation.
pub unsafe fn find_pending_chain_node_80c15a20(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c15a20Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C1_5A20u32), || find_pending_chain_node_80c15a20(Rec80c15a20Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// Both strings are cut at the first `:` (`0x3A`); the candidate side advances
/// only when a delimiter exists, the object side always advances. The two
/// remainders are compared with `0x802E1AB4`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15b00`, address `0x80C15B00`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15b00_FUN_80c15b00.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - the byte flow is literal; `0x802E1C40`/`0x802E1AB4` are named as
/// `strchr`/`strcmp` from their calling shape only.
pub unsafe fn compare_name_suffix_80c15b00(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Returns the Castle Roy BSS state address `0x80C70984`.
///
/// `// observed:` the export is `return &DAT_80c70984;`, so the value is the
/// address of one word in this REL's BSS, never the word's contents.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15880`, address `0x80C15880`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15880_FUN_80c15880.c`.
///
/// # Returns
/// `0x80C70984`, the address of the BSS word `DAT_80c70984`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one address constant, inside the documented BSS
/// window `0x80C6C900..0x80C7117C`.
pub unsafe fn get_static_80c70984_80c15880() -> u32 {
    crate::platform::rel(0x80C7_0984)
}

/// Returns the opaque Castle Roy state id `0x80358404`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15890`, address `0x80C15890`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15890_FUN_80c15890.c`.
///
/// # Returns
/// `0x80358404`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358404_80c15890() -> u32 {
    0x8035_8404
}

/// Returns the opaque Castle Roy state id `0x803583C4`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158a0`, address `0x80C158A0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158a0_FUN_80c158a0.c`.
///
/// # Returns
/// `0x803583C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803583c4_80c158a0() -> u32 {
    0x8035_83C4
}

/// Returns the opaque Castle Roy state id `0x803585C4`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158b0`, address `0x80C158B0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158b0_FUN_80c158b0.c`.
///
/// # Returns
/// `0x803585C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803585c4_80c158b0() -> u32 {
    0x8035_85C4
}

/// Returns the Castle Roy BSS state address `0x80C70C44`.
///
/// `// observed:` the export is `return &DAT_80c70c44;`, so the value is the
/// address of one word in this REL's BSS, never the word's contents.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158c0`, address `0x80C158C0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158c0_FUN_80c158c0.c`.
///
/// # Returns
/// `0x80C70C44`, the address of the BSS word `DAT_80c70c44`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one address constant, inside the documented BSS
/// window `0x80C6C900..0x80C7117C`.
pub unsafe fn get_static_80c70c44_80c158c0() -> u32 {
    crate::platform::rel(0x80C7_0C44)
}

/// Returns the opaque Castle Roy state id `0x80358544`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158d0`, address `0x80C158D0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158d0_FUN_80c158d0.c`.
///
/// # Returns
/// `0x80358544`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358544_80c158d0() -> u32 {
    0x8035_8544
}

/// Returns the opaque Castle Roy state id `0x80358244`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158e0`, address `0x80C158E0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158e0_FUN_80c158e0.c`.
///
/// # Returns
/// `0x80358244`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358244_80c158e0() -> u32 {
    0x8035_8244
}

/// Returns the Castle Roy BSS state address `0x80C709C4`.
///
/// `// observed:` the export is `return &DAT_80c709c4;`, so the value is the
/// address of one word in this REL's BSS, never the word's contents.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c158f0`, address `0x80C158F0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c158f0_FUN_80c158f0.c`.
///
/// # Returns
/// `0x80C709C4`, the address of the BSS word `DAT_80c709c4`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one address constant, inside the documented BSS
/// window `0x80C6C900..0x80C7117C`.
pub unsafe fn get_static_80c709c4_80c158f0() -> u32 {
    crate::platform::rel(0x80C7_09C4)
}

/// Returns the opaque Castle Roy state id `0x803581C4`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15900`, address `0x80C15900`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15900_FUN_80c15900.c`.
///
/// # Returns
/// `0x803581C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803581c4_80c15900() -> u32 {
    0x8035_81C4
}

/// Returns the opaque Castle Roy state id `0x80358744`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15910`, address `0x80C15910`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15910_FUN_80c15910.c`.
///
/// # Returns
/// `0x80358744`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358744_80c15910() -> u32 {
    0x8035_8744
}

/// Returns the opaque Castle Roy state id `0x80358704`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field. The same id is returned by the
/// Castle Iggy factory [`return_data_80358704_80c04790`]; the two bosses share the id, not the
/// factory body.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15920`, address `0x80C15920`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15920_FUN_80c15920.c`.
///
/// # Returns
/// `0x80358704`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80358704_80c15920() -> u32 {
    0x8035_8704
}

/// Returns the opaque Castle Roy state id `0x803586C4`.
///
/// `// inferred:` state-id factory; [`register_roy_states_80c146b0`] calls it once and copies
/// the result into the state's `+0x30` field. The same id is returned by the
/// Castle Iggy factory [`return_data_803586c4_80c047a0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15930`, address `0x80C15930`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15930_FUN_80c15930.c`.
///
/// # Returns
/// `0x803586C4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_803586c4_80c15930() -> u32 {
    0x8035_86C4
}

// ---------------------------------------------------------------------------
// Wave 27 - the last Castle Roy factories, the Larry and Koopa-demo-cage
// factory tables, and two `0x802DCBFC` adapter pairs
// ---------------------------------------------------------------------------
//
// Three owner-proven factory sets are completed here. Every body is twelve
// bytes and a single `return` of a constant; the owning registrar calls it
// once per state and stores the result at that state's `+0x30` word.
//
// * Castle Roy (`daEnBossCastleRoy_c`, registrar [`register_roy_states_80c146b0`]) has twenty
//   states. Wave 26 translated the twelve entries at
//   `0x80C15880..0x80C15930`; the eight at `0x80C11DF0..0x80C11E60` below
//   complete the set.
// * Larry (`daEnBossLarry_c`, registrar [`register_states_80c37030`]) has nine states. All
//   nine factories are below, in the two blocks the registrar uses: six at
//   `0x80C34D30..0x80C34D80` and three at `0x80C379A0..0x80C379C0`.
// * The Koopa demo cage (`daEnBossKoopaDemoCage_c`, registrar
//   [`register_cage_demo_states_80c29cc0`]) has three states, all at `0x80C29650..0x80C29670`.
//
// Seventeen of the twenty factories return the same opaque word,
// `0x80377A04` (eight Castle Roy, six Larry and three cage entries); the other
// three, all in the `0x80C379A0..0x80C379C0` Larry block, return distinct
// `0x8035....` words. The exports store the word and never dereference or call
// it, so the translations return it as a plain `u32`.

// --- Castle Roy: the eight remaining state-id factories ---------------------

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Enter` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11df0`, address `0x80C11DF0`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11df0_FUN_80c11df0.c`.
///
/// # Returns
/// `0x80377A04`, the word shared by all eight Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return; the raw text is the
/// relocated `lis`/`ori`/`blr` three-instruction form.
pub unsafe fn return_data_80377a04_80c11df0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Hide` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e00`, address `0x80C11E00`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e00_FUN_80c11e00.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e00() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Peek` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e10`, address `0x80C11E10`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e10_FUN_80c11e10.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e10() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Peek_Wait` and stores the result
/// in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e20`, address `0x80C11E20`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e20_FUN_80c11e20.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e20() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Feint` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e30`, address `0x80C11E30`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e30_FUN_80c11e30.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e30() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Exit` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e40`, address `0x80C11E40`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e40_FUN_80c11e40.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e40() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_Drop` and stores the result in
/// that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e50`, address `0x80C11E50`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e50_FUN_80c11e50.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e50() -> u32 {
    0x8037_7A04
}

/// Returns the opaque Castle Roy state id `0x80377A04`.
///
/// `// inferred:` state-id factory. [`register_roy_states_80c146b0`] calls it once while
/// registering `daEnBossCastleRoy_c::StateID_ShellAtk_Ed` and stores the
/// result in that state's `+0x30` word.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c11e60`, address `0x80C11E60`, size 12 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c11e60_FUN_80c11e60.c`.
///
/// # Returns
/// `0x80377A04`, shared with the other seven Castle Roy entries at
/// `0x80C11DF0..0x80C11E60`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c11e60() -> u32 {
    0x8037_7A04
}

// --- `0x802DCBFC` destructor adapters: the Castle Roy and Larry pairs -------
//
// Each body is 48 bytes. The raw text proves the hidden operand that wave 25
// could only describe: `addi r12,r5,0x18` (or `0x24`) runs before the branch to
// `0x802DCBFC`, with `r5` holding the first C argument. `platform::call3` has
// no way to load `r12`, so all four bodies stay `partial`; the observed
// adjustment is recorded per entry.
//
// The two words of each pair are adjacent in the REL data section (ELF offsets
// `0x5F1C8`/`0x5F1CC` for Castle Roy and `0x66EE0`/`0x66EE4` for Larry), next
// to the translated comparators [`compare_name_suffix_80c15b00`] and [`compare_name_suffix_80c37b90`].

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of the Castle Roy teardown pair; the sibling
/// [`call_interface_slot_24_80c15bf0`] differs only in the hidden `r12` adjustment (`+0x18` here,
/// `+0x24` there).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15bc0`, address `0x80C15BC0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15bc0_FUN_80c15bc0.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c15bc0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through `0x802DCBFC`.
///
/// `// inferred:` second half of the Castle Roy teardown pair; byte-identical
/// to [`call_interface_slot_18_80c15bc0`] except for the hidden `r12` adjustment, which is `+0x24`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c15bf0`, address `0x80C15BF0`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c15bf0_FUN_80c15bf0.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c15bf0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
