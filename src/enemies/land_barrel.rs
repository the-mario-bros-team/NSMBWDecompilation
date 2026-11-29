//! `daEnLandBarrel_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame handler that advances the actor animation then either switches
/// state or damps motion.
///
/// Observed sequence: base updates (`0x8006CD90`, `0x8006CDE0(this)`,
/// `0x800955F0(this)`), a shared update at `0x80AB5BD0`, then an animation
/// query at `this+0x1EC`. When the query returns non-zero:
///
/// * if vertical speed equals `0x80B2FCE4`, horizontal speed is reloaded from
///   the byte-indexed table at `0x80B2FC98` and scaled by `0x80B2FCD8`;
/// * vertical speed is scaled by `0x80B2FD50`;
/// * a 16-byte stack buffer holding the `this+0xAC` vector is passed to
///   sound/effect helper `0x80198C30` with id `0x2D0`;
/// * the `u16` timer at `+0x550` is halved, clamped to `0x10`;
/// * the state vtable's `+0xD4` method is called with `&0x80B75390` (the
///   next-state descriptor).
///
/// # Original
/// - Ghidra: `FUN_80ab5f20` at `0x80AB5F20` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5f20_FUN_80ab5f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance; `+0x60` is the class vtable,
///   `+0x1EC` the animation object, `+0x348` the direction byte.
///
/// # Side effects
/// Writes speed and timer fields, emits one effect/sound request, and may
/// change the actor state through the vtable.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - the flow is explicit but the state role and table constants are
/// inferred from the cluster; no StateID string is attached to this address.
pub unsafe fn fn_80ab5f20(actor: usize) {
    // inferred: Ghidra prints no argument, but the actor is still live in r3.
    call1(0x8006_CD90, actor as u32);
    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);
    call1(crate::platform::rel(0x80AB_5BD0), actor as u32);

    if call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        if read_f32(crate::platform::rel(0x80B2_FCE4)) == read_f32(actor + 0xE8) {
            let index = platform::read_u8(actor + 0x348) as usize;
            write_f32(
                actor + 0xF4,
                read_f32(crate::platform::rel(0x80B2_FC98) + index * 4) * read_f32(crate::platform::rel(0x80B2_FCD8)),
            );
        }
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xEC));

        let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(0x8006_A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        let timer = (platform::read_u16(actor + 0x550) as i16) >> 1;
        platform::write_u16(actor + 0x550, timer as u16);
        if timer < 0x10 {
            platform::write_u16(actor + 0x550, 0x10);
        }

        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_5390));
    }
}

/// Per-frame handler for a walking/turning state: mirrors horizontal speed
/// when the actor is on the ground and halves the timer each frame.
///
/// Observed sequence: base updates, shared update `0x80AB5B40`, a ground test
/// at `this+0x1EC`. On the ground:
///
/// * if `|horizontal speed| >= 0x80B2FCE4`, it calls [`fn_80ab5e50`] and
///   returns (the "hit something" branch);
/// * otherwise both horizontal speeds are multiplied by `0x80B2FD50` and the
///   direction byte `+0x348` is toggled;
/// * two more shared updates run; when the animation query is non-zero,
///   vertical speed is damped and the timer at `+0x550` is set to `0xC00` or
///   halved/clamped to `0x10`;
/// * when the vertical speed is below `0x80B2FD2C`, it is cleared, two
///   animation direction bytes are saved at `+0x554`/`+0x555`, and the state
///   switches through vtable `+0xD4` with `&0x80B753D0`.
///
/// # Original
/// - Ghidra: `FUN_80ab60a0` at `0x80AB60A0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab60a0_FUN_80ab60a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance.
///
/// # Side effects
/// Writes speed, direction, timer and animation-direction fields; emits one
/// effect/sound request; may switch state.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - explicit flow, but the handler's StateID is not recoverable.
pub unsafe fn fn_80ab60a0(actor: usize) {
    // inferred: Ghidra prints no argument, but the actor is still live in r3.
    call1(0x8006_CD90, actor as u32);
    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);
    call1(crate::platform::rel(0x80AB_5B40), actor as u32);

    if call2(0x8006_FA40, (actor + 0x1EC) as u32, 0) != 0 {
        if read_f32(crate::platform::rel(0x80B2_FCE4)) <= read_f32(actor + 0xE8).abs() {
            fn_80ab5e50(actor);
            return;
        }
        let speed_x = read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xE8);
        let speed_y = read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xF4);
        let direction = platform::read_u8(actor + 0x348) ^ 1;
        platform::write_u8(actor + 0x348, direction);
        write_f32(actor + 0xE8, speed_x);
        write_f32(actor + 0xF4, speed_y);
    }

    call1(crate::platform::rel(0x80AB_5BD0), actor as u32);
    call1(crate::platform::rel(0x80AB_5C70), actor as u32);
    if call1(0x8007_2BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xEC));
        if platform::read_u16(actor + 0x550) == 0 {
            platform::write_u16(actor + 0x550, 0x0C00);
            platform::write_u16(actor + 0x552, 0);
        } else {
            let timer = (platform::read_u16(actor + 0x550) as i16) >> 1;
            platform::write_u16(actor + 0x550, timer as u16);
            if timer < 0x10 {
                platform::write_u16(actor + 0x550, 0x10);
            }
        }

        let mut vector = crate::platform::GuestLocal::new( [0u8; 12]);
        call2(0x8006_A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        if read_f32(actor + 0xEC).abs() < read_f32(crate::platform::rel(0x80B2_FD2C)) {
            write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B2_FCE4)));
            let direction = platform::read_u8(actor + 0x348);
            // observed: both helpers return the byte directly, not a pointer.
            let first =
                call2(0x8007_0820, (actor + 0x1EC) as u32, direction as u32) as u8;
            platform::write_u8(actor + 0x554, first);
            let second = call1(0x8007_0760, (actor + 0x1EC) as u32) as u8;
            platform::write_u8(actor + 0x555, second);

            let vtable = platform::read_u32(actor + 0x60) as usize;
            let switch_state = platform::read_u32(vtable + 0xD4) as usize;
            call2(switch_state, actor as u32, crate::platform::rel(0x80B7_53D0));
        }
    }
}

/// Per-frame handler for a running/turning state, including the ground/air
/// split.
///
/// Observed differences from [`fn_80ab60a0`]: the shared update is
/// `0x80AB5D30`, both horizontal speeds are tested together, an effect is
/// emitted when the `0x80070CB0` query is zero, and the state switch target is
/// `&0x80B75390` when the `0x80072BC0` animation query returns zero or
/// `&0x80B753D0` when it succeeds.
///
/// # Original
/// - Ghidra: `FUN_80ab6280` at `0x80AB6280` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6280_FUN_80ab6280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance.
///
/// # Side effects
/// Writes speed, animation-direction and state fields; emits effect/sound
/// requests; may switch state.
///
/// # Safety
/// `actor` and its vtable/animation sub-objects must be valid.
///
/// # Confidence
/// medium - explicit flow, but the handler's StateID is not recoverable.
pub unsafe fn fn_80ab6280(actor: usize) {
    // inferred: both callees print no argument, but the actor is live in r3.
    call1(crate::platform::rel(0x80AB_5D30), actor as u32);
    call1(0x8006_CDE0, actor as u32);
    call1(0x8009_55F0, actor as u32);
    call1(crate::platform::rel(0x80AB_5B40), actor as u32);

    if call2(0x8006_FA40, (actor + 0x1EC) as u32, 0) != 0 {
        if read_f32(crate::platform::rel(0x80B2_FCE4)) <= read_f32(actor + 0xE8).abs() {
            fn_80ab5e50(actor);
            return;
        }
        let speed_x = read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xE8);
        let speed_y = read_f32(crate::platform::rel(0x80B2_FD50)) * read_f32(actor + 0xF4);
        let direction = platform::read_u8(actor + 0x348) ^ 1;
        platform::write_u8(actor + 0x348, direction);
        write_f32(actor + 0xE8, speed_x);
        write_f32(actor + 0xF4, speed_y);

        let mut vector = crate::platform::GuestLocal::new( [0u8; 20]);
        call2(0x8006_A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call4(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x2D0,
            vector.as_mut_ptr() as u32,
            0,
        );

        if read_f32(actor + 0xF4).abs() < read_f32(crate::platform::rel(0x80B2_FD54)) {
            let zero = read_f32(crate::platform::rel(0x80B2_FCE4));
            write_f32(actor + 0xF4, zero);
            write_f32(actor + 0xE8, zero);
        }
    }

    let grounded = call1(0x8007_0CB0, (actor + 0x1EC) as u32);
    let animation_done = call1(0x8007_2BC0, (actor + 0x1EC) as u32);
    if animation_done == 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        let switch_state = platform::read_u32(vtable + 0xD4) as usize;
        call2(switch_state, actor as u32, crate::platform::rel(0x80B7_5390));
    } else {
        if grounded == 0 {
            let mut vector = crate::platform::GuestLocal::new( [0u8; 8]);
            call2(0x8006_A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
            call4(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2D0,
                vector.as_mut_ptr() as u32,
                0,
            );
        }
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(0x80B2_FCE4)));
        // observed: both helpers return the byte directly, not a pointer.
        let second = call1(0x8007_0760, (actor + 0x1EC) as u32) as u8;
        platform::write_u8(actor + 0x555, second);
        if second == 0 {
            platform::write_u8(actor + 0x554, 2);
        } else {
            let direction = platform::read_u8(actor + 0x348);
            let first = call2(0x8007_0820, (actor + 0x1EC) as u32, direction as u32) as u8;
            platform::write_u8(actor + 0x554, first);
        }
        // observed: no state switch in this branch.
    }
}

/// Death/removal handler: emits a particle burst, a sound and asks the actor
/// system to retire the actor.
///
/// Observed: builds a position from `this+0xAC..+0xB4` and adds
/// `0x80B2FCE8` to Y, calls `0x800925F0(0x80429EE8, &pos, 2, 3)`, emits effect
/// `0x80198C30(0x80429D60, 0x2CF, &pos, 0)`, then calls `0x80064D10(this, 0)`.
/// The last call is the only unconditional "remove/deactivate" call in the
/// Kuribo cluster.
///
/// # Original
/// - Ghidra: `FUN_80ab6430` at `0x80AB6430` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6430_FUN_80ab6430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance; position is read from `+0xAC..+0xB4`.
///
/// # Side effects
/// Spawns particles, requests a sound, and calls the actor removal helper.
///
/// # Safety
/// `actor` must be a valid actor; the two engine callbacks must be callable.
///
/// # Confidence
/// medium - the effect/sound/removal sequence is explicit; the exact StateID
/// that owns it is inferred from the cluster.
pub unsafe fn fn_80ab6430(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    platform::write_u32(position.as_mut_ptr() as usize, platform::read_u32(actor + 0xAC));
    platform::write_u32(
        position.as_mut_ptr() as usize + 4,
        (read_f32(crate::platform::rel(0x80B2_FCE8)) + read_f32(actor + 0xB0)).to_bits(),
    );
    platform::write_u32(position.as_mut_ptr() as usize + 8, platform::read_u32(actor + 0xB4));

    // unknown: the first word is a `main.dol` global; its declared type is not
    // visible in this export, so it is passed as the observed raw word.
    call4(
        0x8009_25F0,
        platform::read_u32(0x8042_9EE8),
        position.as_mut_ptr() as u32,
        2,
        3,
    );
    let mut vector = crate::platform::GuestLocal::new( [0u8; 8]);
    call2(0x8006_A4B0, vector.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2CF,
        vector.as_mut_ptr() as u32,
        0,
    );
    call2(0x8006_4D10, actor as u32, 0);
}

/// Resets the idle timer when the actor's controller reports the
/// `0x80B75350` state.
///
/// # Original
/// - Ghidra: `FUN_80ab6020` at `0x80AB6020` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6020_FUN_80ab6020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with controller object at `+0x394` and timers at
///   `+0x550`/`+0x552`.
///
/// # Side effects
/// Writes the neutral blend rate at `+0x11C` and, when the controller test is
/// non-zero, clears both `u16` timers.
///
/// # Safety
/// The `+0x394` chain and its two vtables must be valid.
///
/// # Confidence
/// medium - the stores are literal; the two virtual-method roles are inferred
/// from their slots (`+0x2C`, `+0x18`).
pub unsafe fn fn_80ab6020(actor: usize) {
    write_f32(actor + 0x11C, read_f32(crate::platform::rel(DAT_80B2FD28)));
    let owner = platform::read_u32(actor + 0x394) as usize;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x2C) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(target) as usize + 0x18) as usize;
    if call2(test, target as u32, crate::platform::rel(0x80B7_5350)) != 0 {
        platform::write_u16(actor + 0x550, 0);
        platform::write_u16(actor + 0x552, 0);
    }
}
