//! `daCannonPipe_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 4: daCannonPipe_c stage actor (0x8066A040..0x8066B010)
// ---------------------------------------------------------------------------
//
// `daCannonPipe_c` is the pipe that fires the player as a cannon ball. The
// class name comes from the eight `s_daCannonPipe_c__StateID_*` strings in
// `fn_8066a820`; the registration callback is the destructor `0x8066AEC0`.
// The object layout below is `// inferred:` from the field offsets used by
// this cluster: `+0x60` vtable, `+0x44C` launch angle (s16), `+0x454`
// interface object, `+0x4BC` one-shot launch flag, `+0x524` model holder,
// `+0x540` model state word, `+0x544`/`+0x594` sub-objects, `+0x760` sprite
// record pointer, `+0x766` player index (byte), `+0x768` facing-down flag.

/// Updates the cannon-pipe launch angle from its sprite record.
///
/// Calls the shared update helper `0x80669530`, copies the sprite's halfword
/// at `+4` into the actor's `+0x44C`, and records whether that angle is below
/// `0x4000` (facing up) in the byte at `+0x768`.
///
/// # Original
/// `FUN_8066A040`, `0x8066A040`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a040_FUN_8066a040.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80669530` to select the sprite record at `+0x760`, then writes
/// `+0x44C` and `+0x768`.
///
/// # Safety
/// `actor` and the sprite pointer at `+0x760` must be valid.
///
/// # Confidence
/// high - one call, one halfword copy, one compare and one byte store.
pub unsafe fn fn_8066a040(actor: usize) {
    // observed: 0x80669530 selects the sprite record from the low nibble of
    // actor+4 and stores it at actor+0x760; the C drops the argument.
    abi_call1!(crate::platform::rel(0x8066_9530), actor);
    let angle = platform::read_u16(platform::read_u32(actor + 0x760) as usize + 4);
    platform::write_u16(actor + 0x44C, angle);
    if angle < 0x4000 {
        platform::write_u8(actor + 0x768, 1);
    } else {
        platform::write_u8(actor + 0x768, 0);
    }
}

/// Plays the cannon-pipe launch effect and forwards to the "waiting" state.
///
/// Rebuilds the actor's name/owner string into a stack buffer, queues sound
/// `0x29A` when the player index is below 4, and dispatches state descriptor
/// `0x80829508` (`StateID_WaitShoo`) through the interface object at `+0x454`
/// when the name lookup succeeded.
///
/// # Original
/// `FUN_8066A0B0`, `0x8066A0B0`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a0b0_FUN_8066a0b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object. Ghidra loses this argument because
///   the body starts with the `0x802DCD74` register-save thunk; the C recovers
///   it as `puVar2`, and the Rust passes it explicitly.
/// * `angle` - signed halfword stored at `+0x44C`. The first instruction after
///   the save thunk is `sth r4,0x44C(r3)`, so Ghidra dropped a second register
///   argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x44C`, calls `0x8015F4F0`, `0x80044550`, `0x80669560`,
/// `0x80069530`, `0x8006A4B0` and `0x80199390`; may dispatch the interface
/// virtual at `object+0x18`.
///
/// # Safety
/// `actor` must be live and the interface word at `+0x454` must be a valid
/// object when the name lookup returns non-zero.
///
/// # Confidence
/// high - the lost `this` and the lost `angle` are reconstructed from the
/// prologue instructions; every other call and store is explicit.
pub unsafe fn fn_8066a0b0(actor: usize, angle: i16) {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    platform::write_u16(actor + 0x44C, angle as u16);
    // unknown: 0x8015F4F0 formats/copies the actor name into +0x44E; its second
    // argument is the signed halfword at +0x44C and its third is the size 0x100.
    let name_result = abi_call3!(
        0x8015_F4F0,
        actor + 0x44E,
        platform::read_u16(actor + 0x44C) as i16 as i32 as u32,
        0x100
    );
    abi_call1!(0x8004_4550, actor);
    abi_call1!(crate::platform::rel(0x8066_9560), actor);

    if platform::read_u8(actor + 0x766) < 4 {
        // observed: r3 still holds the sign-extended byte at +0x766 when the
        // call to 0x80069530 is made.
        let sound_context =
            abi_call1!(0x8006_9530, platform::read_u8(actor + 0x766) as u32);
        // unknown: 0x8006A4B0 copies a three-float vector from actor+0xAC into
        // the 40-byte stack buffer consumed by the sound call.
        let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x29A,
            platform::read_u32(actor),
            sample.as_mut_ptr() as u32,
            sound_context
        );
    }

    if name_result != 0 {
        // observed: the dispatch target is descriptor 0x80829508, the
        // `StateID_WaitShoo` entry registered by fn_8066a820.
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9508));
    }
}

/// Re-runs the name lookup and dispatches the `StateID_Wait` descriptor.
///
/// This is the short form of [`fn_8066a0b0`] used by the model/update path: it
/// rebuilds the name buffer, calls the shared release helpers, and when the
/// lookup succeeded dispatches descriptor `0x80829408` (`StateID_Wait`).
///
/// # Original
/// `FUN_8066A2C0`, `0x8066A2C0`, 120 bytes,
/// `work/ghidra/rel-d_basesNP/export/8066a2c0_FUN_8066a2c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daCannonPipe_c` object.
/// * `angle` - signed halfword stored at `+0x44C`. The body begins with
///   `sth r4,0x44C(r3)`, so Ghidra dropped a second register argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x44C`; calls `0x8015F4F0`, `0x80044550`, `0x80669560`; may
/// dispatch through the interface at `+0x454`.
///
/// # Safety
/// `actor` must be live and `+0x454` must be a valid interface object.
///
/// # Confidence
/// high - the body is one store, three calls and one conditional virtual call;
/// the lost `angle` is reconstructed from the prologue.
pub unsafe fn fn_8066a2c0(actor: usize, angle: i16) {
    platform::write_u16(actor + 0x44C, angle as u16);
    let name_result = abi_call3!(
        0x8015_F4F0,
        actor + 0x44E,
        platform::read_u16(actor + 0x44C) as i16 as i32 as u32,
        0x100
    );
    abi_call1!(0x8004_4550, actor);
    abi_call1!(crate::platform::rel(0x8066_9560), actor);

    if name_result != 0 {
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9408));
    }
}

/// Leaves the rider's current state, or detaches when no player is bound.
///
/// # Original
/// - Ghidra: `FUN_80669F70` at `0x80669F70` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80669f70_FUN_80669f70.c`
///
/// # Arguments
/// * `actor` - live rider/board object; state interface `+0x454`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When no player is bound ([`fn_80669230`] returns `0`), or when the global
/// detach gate `0x8013FAC0` reports true, dispatches state `0x80829488` through
/// interface slot `+0x18`.
///
/// # Safety
/// `actor` and its state interface must be live.
///
/// # Confidence
/// high - the two branches and the interface call are literal; the gate's
/// receiver is `r3` at `0x80669FB0`, which still holds the player returned by
/// `0x80669230`.
pub unsafe fn fn_80669f70(actor: usize) {
    let player = fn_80669230(actor);
    if player == 0 || abi_call1!(0x8013_FAC0, player) != 0 {
        vmethod1(actor + 0x454, 0x18, crate::platform::rel(0x8082_9488));
    }
}
