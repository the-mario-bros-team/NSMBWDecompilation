//! `daEnLiftHammerBros_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaEnLiftHammerBros};
use crate::game::layouts::{DaEnLiftHammerBrosOwner};
use crate::game::layouts::{DaEnLiftHammerBrosHandle};


/// Binds the `jump_st` clip to the actor's second holder and resets its scale.
///
/// # Original
/// - Ghidra: `FUN_80ab9030` at `0x80AB9030` (140 bytes)
/// - Symbol: `daEnLiftHammerBros_c::initializeState_JumpSt()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9030_FUN_80ab9030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with model holder `+0x540`, clip holder `+0x544` and the
///   second holder at `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Attaches the `jump_st` clip, applies the blend and rate constants
/// (`0x80B2FEE0` = `0.0`, `0x80B2FF08` = `1.0`) and writes `+0xE8..+0xF0`.
///
/// # Safety
/// Both holders and the animation bank must be initialised.
///
/// # Confidence
/// high - the clip name at `0x80B56468`, the two constants and every store are
/// literal.
pub unsafe fn initialize_state_jump_st(actor: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(0x80B5_6468)); // "jump_st"
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B2_FEE0)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B2_FF08)) as f64, (actor + 0x584) as u32);

    let value = read_f32(crate::platform::rel(0x80B2_FEE0));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(value);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(value);
}


/// Normaliser of the `0x548`-byte `lift_trampoline` actor block.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80ab98b0` at `0x80AB98B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab98b0_FUN_80ab98b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn delete_lift_descriptor_80ab98b0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80ab99d0` at `0x80AB99D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab99d0_FUN_80ab99d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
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
pub unsafe fn call_interface_slot_18_80ab99d0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second, byte-identical copy of [`call_interface_slot_18_80ab99d0`].
///
/// # Original
/// - Ghidra: `FUN_80ab9a00` at `0x80AB9A00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab9a00_FUN_80ab9a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`call_interface_slot_18_80ab99d0`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn call_interface_slot_24_80ab9a00(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Three-phase timer step that returns "still waiting" as `1`.
///
/// Phase `0` arms phase `1` and returns `0`; phase `1` waits for the `+0x854`
/// countdown and then rolls a two-way random choice (`0x800B2EE0(2)`) to pick
/// phase `2` or back to phase `0`; phase `2` returns `1` and returns to
/// phase `1`.
///
/// # Original
/// - Ghidra: `FUN_80ab8a60` at `0x80AB8A60` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8a60_FUN_80ab8a60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the phase word at `+0x850` and the countdown `+0x854`.
///
/// # Returns
/// `1` while the caller should wait, `0` when the wait just finished.
///
/// # Side effects
/// Decrements `+0x854` while positive and rewrites `+0x850` every frame.
///
/// # Safety
/// `actor` must be writable through `+0x854`.
///
/// # Confidence
/// high - all three phases, the countdown and the random call are literal.
pub unsafe fn step_hammer_bro_timer_80ab8a60(actor: usize) -> u32 {
    let mut waiting = 0;
    if DaEnLiftHammerBros::at(actor).unk_854() > 0 {
        let next = DaEnLiftHammerBros::at(actor).unk_854() - 1;
        DaEnLiftHammerBros::at(actor).set_unk_854(next);
    }

    let phase = DaEnLiftHammerBros::at(actor).unk_850();
    if phase == 0 {
        DaEnLiftHammerBros::at(actor).set_unk_850(1);
        waiting = 0;
    } else if phase == 1 {
        if DaEnLiftHammerBros::at(actor).unk_854() < 1 {
            waiting = call1(FN_800B2EE0, 2);
        } else {
            waiting = 1;
        }
        if waiting == 0 {
            DaEnLiftHammerBros::at(actor).set_unk_850(2);
        } else {
            DaEnLiftHammerBros::at(actor).set_unk_850(0);
        }
    } else if phase == 2 {
        waiting = 1;
        DaEnLiftHammerBros::at(actor).set_unk_850(1);
    }
    waiting
}

/// Returns the word at `+0x04` of the actor's current handle.
///
/// `0x800D9900` returns the first non-zero of the two handle words at `+0x10`
/// and `+0x14` of the object at `+0x2DC`; the export then reads that handle's
/// second word.
///
/// # Original
/// - Ghidra: `FUN_80ab8d50` at `0x80AB8D50` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8d50_FUN_80ab8d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose `+0x2DC` word is the handle container.
///
/// # Returns
/// The handle's `+0x04` word, or `0` when no handle is attached.
///
/// # Side effects
/// None; both reads are pure.
///
/// # Safety
/// `+0x2DC` and the selected handle must be readable.
///
/// # Confidence
/// medium - the two reads are literal; the role of the handle is inferred from
/// the `0x800D9900` body.
pub unsafe fn get_ride_handle_word_4_80ab8d50(actor: usize) -> u32 {
    let handle = call1(W72_FN_800D9900, (actor + DActor::OFFSET_RC) as u32) as usize;
    if handle == 0 {
        0
    } else {
        DaEnLiftHammerBrosHandle::at(handle).unk_4()
    }
}

/// Angle from the second holder to the first, in 1/65536 turn units.
///
/// Both holders at `+0x5EC`/`+0x61C` are copied out with `0x8016F130`, the two
/// `(x, y)` deltas are passed to the atan-style helper `0x801611C0`, and the
/// result is turned by half a circle (`-0x8000`).
///
/// # Original
/// - Ghidra: `FUN_80ab8e30` at `0x80AB8E30` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8e30_FUN_80ab8e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the two holders at `+0x5EC` and `+0x61C`.
///
/// # Returns
/// The signed 16-bit angle difference, widened to `i32`.
///
/// # Side effects
/// None; only stack scratch buffers are written.
///
/// # Safety
/// Both holders must be readable by `0x8016F130`.
///
/// # Confidence
/// medium - the copies, the subtraction order and the `-0x8000` turn are
/// literal; the helper `0x801611C0` is described by its export as an
/// `(x, y)` angle, and that role is what the call shape implies.
pub unsafe fn compute_hammer_bro_angle_80ab8e30(actor: usize) -> i32 {
    let mut first = crate::platform::GuestLocal::new( [0f32; 2]);
    let mut second = crate::platform::GuestLocal::new( [0f32; 2]);
    call2(FN_8016F130, (actor + 0x5EC) as u32, first.as_mut_ptr() as u32);
    call2(FN_8016F130, (actor + 0x61C) as u32, second.as_mut_ptr() as u32);

    let raw = call2_f64_f64(
        FN_801611C0,
        (first[1] - second[1]) as f64,
        (first[0] - second[0]) as f64,
    );
    let angle = ((raw as u16) as i16) as i32;
    ((angle - 0x8000) as i16) as i32
}

/// Returns the actor's owning actor when it is still active.
///
/// The actor is dropped when its `+0x718` owner word is zero, when the id
/// lookup `0x80162D00` fails, or when the owner's `+0x420` word is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80ab8f40` at `0x80AB8F40` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8f40_FUN_80ab8f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the owner word at `+0x718`.
///
/// # Returns
/// The resolved owner, or `0` when any of the three conditions holds.
///
/// # Side effects
/// One actor-id lookup.
///
/// # Safety
/// `actor` and, when found, the owner must be readable.
///
/// # Confidence
/// medium - the guard chain is literal; `0x80162D00` is documented in this file
/// as an id-to-actor resolver, which fixes the meaning of `+0x420` only
/// partially.
pub unsafe fn find_active_owner_80ab8f40(actor: usize) -> u32 {
    if DaEnLiftHammerBros::at(actor).unk_718() == 0 {
        return 0;
    }
    let owner = call1(FN_80162D00, DaEnLiftHammerBros::at(actor).unk_718());
    if owner == 0 || DaEnLiftHammerBrosOwner::at(owner as usize).unk_420() != 0 {
        return 0;
    }
    owner
}

/// Spawns effect family `0x73` from the first of the actor's two holders.
///
/// The flags word is the side byte at `+0x348` with bit 4 set.
///
/// # Original
/// - Ghidra: `FUN_80ab8fe0` at `0x80AB8FE0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8fe0_FUN_80ab8fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the holder at `+0x5EC` and the side byte at `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80064610` effect spawn from a stack buffer.
///
/// # Safety
/// The `+0x5EC` holder and the effect spawner must be valid.
///
/// # Confidence
/// high - the id, the flag word and the copy are literal.
pub unsafe fn spawn_hammer_bro_child_actor_80ab8fe0(actor: usize) -> u32 {
    let mut buffer = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 5]);
    call2(FN_8016F130, (actor + 0x5EC) as u32, buffer.as_mut_ptr() as u32);
    call5(
        FN_80064610,
        0x73,
        (DActor::at(actor).facing() | 0x10) as u32,
        buffer.as_mut_ptr() as u32,
        0,
        0,
    )
}
