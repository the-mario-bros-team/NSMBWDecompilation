//! `daEnLandBarrel_c`: 19 functions.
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
    let owner = actor + 0x394;
    let getter = platform::read_u32(platform::read_u32(owner) as usize + 0x2C) as usize;
    let target = call1(getter, owner as u32) as usize;
    let test = platform::read_u32(platform::read_u32(target) as usize + 0x18) as usize;
    if call2(test, target as u32, crate::platform::rel(0x80B7_5350)) != 0 {
        platform::write_u16(actor + 0x550, 0);
        platform::write_u16(actor + 0x552, 0);
    }
}


/// Allocates and constructs one `daEnKuribo_c` actor (size `0x578`).
///
/// Installs class vtable `0x80B556A8`, initialises the actor sub-object at
/// `+0x524`, zeroes `+0x540`, constructs the state owner at `+0x544` with
/// `0x8016A2F0`, and zeroes `+0x55C`/`+0x560`.
///
/// # Original
/// - Ghidra: `FUN_80ab5140` at `0x80AB5140` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5140_FUN_80ab5140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and vtable are explicit; class identity comes from
/// the adjacent `daEnKuribo_c` state table.
pub unsafe fn alloc_kuribo_actor() -> usize {
    let base = call1(FN_801628C0, 0x578) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(0x80B5_56A8));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
        platform::write_u32(base + 0x55C, 0);
        platform::write_u32(base + 0x560, 0);
    }
    base
}

/// Copies a fixed block of hit/attack parameters onto the actor and marks it
/// as active.
///
/// Observed stores:
///
/// | destination | source |
/// |---|---|
/// | `+0x414..+0x42C` | seven words at `0x80B2FD30..0x80B2FD48` |
/// | `+0x430` | `u8(0x80B2FD4C >> 24)` |
/// | `+0x431` | `u8(0x80B2FD4C >> 16)` |
/// | `+0x432` | `1` |
///
/// The `+0x430`/`+0x431` split is exactly what Ghidra shows: two bytes
/// extracted from one source word. The block is written *before* the active
/// flag, which is why `+0x432` is set last.
///
/// # Original
/// - Ghidra: `FUN_80ab5e50` at `0x80AB5E50` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5e50_FUN_80ab5e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` Ã¢-- `daEnKuribo_c` instance with a writable `+0x414..+0x432` block.
///
/// # Side effects
/// Nine word writes and three byte writes. No calls.
///
/// # Safety
/// `actor` must be a valid, writable actor instance.
///
/// # Confidence
/// high - every source and destination offset is explicit; the semantic name
/// of the block is unknown.
pub unsafe fn fn_80ab5e50(actor: usize) {
    platform::write_u8(actor + 0x432, 1);
    platform::write_u32(actor + 0x414, platform::read_u32(crate::platform::rel(0x80B2_FD30)));
    platform::write_u32(actor + 0x418, platform::read_u32(crate::platform::rel(0x80B2_FD34)));
    platform::write_u32(actor + 0x41C, platform::read_u32(crate::platform::rel(0x80B2_FD38)));
    platform::write_u32(actor + 0x420, platform::read_u32(crate::platform::rel(0x80B2_FD3C)));
    platform::write_u32(actor + 0x424, platform::read_u32(crate::platform::rel(0x80B2_FD40)));
    platform::write_u32(actor + 0x428, platform::read_u32(crate::platform::rel(0x80B2_FD44)));
    platform::write_u32(actor + 0x42C, platform::read_u32(crate::platform::rel(0x80B2_FD48)));
    let word = platform::read_u32(crate::platform::rel(0x80B2_FD4C));
    platform::write_u8(actor + 0x430, (word >> 24) as u8);
    platform::write_u8(actor + 0x431, (word >> 16) as u8);
}

/// Loads the `lift_taru` model into the actor's model holder and binds its
/// animation.
///
/// # Original
/// - Ghidra: `FUN_80ab5350` at `0x80AB5350` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5350_FUN_80ab5350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with a model holder at `+0x524` and animation holder at
///   `+0x544`.
///
/// # Side effects
/// Resets the holder, loads `g3d/lift_taru.brres` (resource names at
/// `0x80B55698`/`0x80B55684`), stores the model at `+0x540`, builds the
/// animation record in a stack word, and binds it to the holder.
///
/// # Safety
/// `actor` and the two holders must be valid; the resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every call, offset and the two surviving resource-name addresses
/// are literal in the export.
pub unsafe fn fn_80ab5350(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(0x80B5_5698),
        crate::platform::rel(0x80B5_5684),
    );
    platform::write_u32(actor + 0x540, model);
    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(0x80B5_5698));
    call6(
        FN_8016A3A0,
        (actor + 0x544) as u32,
        record.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x544) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Rebuilds the actor's render matrix from its position and three rotation
/// fields, then pushes it into the model holder.
///
/// # Original
/// - Ghidra: `FUN_80ab54b0` at `0x80AB54B0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab54b0_FUN_80ab54b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with position at `+0xAC..+0xB4`, rotations at
///   `+0x100..+0x104`, matrix at `+0x7C` and model holder at `+0x544`.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, its rotation fields, and attaches both the
/// matrix and the scale vector at `+0xDC` to the holder.
///
/// # Safety
/// `actor` and the holder must be valid.
///
/// # Confidence
/// high - the whole sequence is literal; the axis roles are inferred from the
/// three setter call order (`0x8016EDD0`, `0x8016ECB0`, `0x8016EEF0`).
pub unsafe fn fn_80ab54b0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(crate::platform::rel(DAT_80B2FCE8)) + read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);

    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + 0x7C) as u32,
    );

    let mut store = crate::platform::GuestLocal::new( [angles[1]]);
    call2(FN_8016EDD0, (actor + 0x7C) as u32, store.as_mut_ptr() as u32);
    store[0] = angles[0];
    call2(FN_8016ECB0, (actor + 0x7C) as u32, store.as_mut_ptr() as u32);
    store[0] = angles[2];
    call2(FN_8016EEF0, (actor + 0x7C) as u32, store.as_mut_ptr() as u32);

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);
}

/// Collision predicate: reports whether the contacted actor is *not* class
/// `0x156`, and marks a hit record when it is not.
///
/// # Original
/// - Ghidra: `FUN_80ab56d0` at `0x80AB56D0` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab56d0_FUN_80ab56d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the colliding actor (the export loses the argument at the call
///   site, but it is live in `r3`).
/// * `other` - unused second argument.
/// * `contact` - record whose word at `+0x04` points at the contacted object.
///
/// # Returns
/// `true` when the contacted object's `u16` at `+0x08` differs from `0x156`.
///
/// # Side effects
/// On a `true` result, calls [`fn_80ab5e50`] to write the hit block.
///
/// # Safety
/// `contact + 4` must point at a readable object with a word at `+0x08`.
///
/// # Confidence
/// medium - the comparison and the conditional call are literal, but the
/// `0x156` id's meaning and the recovered `actor` argument are inferred.
pub unsafe fn fn_80ab56d0(actor: usize, _other: usize, contact: usize) -> bool {
    let target = platform::read_u32(contact + 4) as usize;
    let different = platform::read_u16(target + 8) != 0x156;
    if different {
        // observed: the export prints FUN_80ab5e50() with no arguments; the
        // actor is still in r3 at that call.
        fn_80ab5e50(actor);
    }
    different
}

/// Advances the actor's yaw by its horizontal speed and emits sound/effect
/// `0x2CE` at its position.
///
/// # Original
/// - Ghidra: `FUN_80ab5b40` at `0x80AB5B40` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5b40_FUN_80ab5b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with speed at `+0xE8`, yaw at `+0x100` and position at
///   `+0xAC`.
///
/// # Side effects
/// Adds `2048.0 * speed` to the `i16` yaw and calls `0x80199390` with the
/// actor word at `+0x00` and id `0x2CE`.
///
/// # Safety
/// `actor` must be live; the sound manager at `0x80429D60` and the position
/// must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the export renders the float load at
/// `+0xE8` as an integer cast (`(float)param_1[0x3a]`); it is reconstructed
/// as an `f32` read, consistent with every other speed field in the cluster.
pub unsafe fn fn_80ab5b40(actor: usize) {
    let tag = platform::read_u32(actor);
    let step = (read_f32(crate::platform::rel(DAT_80B2FD04)) * read_f32(actor + 0xE8)) as i32 as i16;
    let yaw = platform::read_u16(actor + 0x100).wrapping_add(step as u16);
    platform::write_u16(actor + 0x100, yaw);

    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call5(
        FN_80199390,
        platform::read_u32(DAT_80429D60),
        0x2CE,
        tag,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Advances a clamped tilt angle and derives the actor's vertical offset from
/// the remaining timer.
///
/// # Original
/// - Ghidra: `FUN_80ab5bd0` at `0x80AB5BD0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5bd0_FUN_80ab5bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with timer at `+0x550`, tilt at `+0x552` and output at
///   `+0x104`.
///
/// # Side effects
/// Adds `0x0C00` to the tilt and writes `timer * sin-like(tilt/256)` as an
/// `i16` at `+0x104` while the timer is positive.
///
/// # Safety
/// `actor` must be writable; the angular helper `0x80237BD0` must be callable.
///
/// # Confidence
/// medium - the GQR paired-single conversion artifacts were folded back to
/// the standard signed-int-to-double trick the export encodes; the angle math
/// itself is inferred.
pub unsafe fn fn_80ab5bd0(actor: usize) {
    let timer = platform::read_u16(actor + 0x550) as i16;
    if timer > 0 {
        let tilt = platform::read_u16(actor + 0x552) as i16;
        // observed: (double)(float)(1/256 * tilt) is passed to 0x80237BD0.
        let curved =
            // `sth` then `psq_l ..,1,3`: the halfword is widened unsigned.
            call1_f64_ret_f32(FN_80237BD0, (read_f32(crate::platform::rel(DAT_80B2FD08)) * tilt as u16 as f32) as f64);
        platform::write_u16(actor + 0x552, tilt.wrapping_add(0x0C00) as u16);
        // observed: `fmuls` (rounded to single) before `fctiwz`.
        let offset = (timer as f32 * curved) as i32 as i16;
        platform::write_u16(actor + 0x104, offset as u16);
    }
}

/// Steps a signed 16-bit angle toward `0x4000` by `0x80` per call and clamps
/// it there.
///
/// # Original
/// - Ghidra: `FUN_80ab5c70` at `0x80AB5C70` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5c70_FUN_80ab5c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `i16` angle lives at `+0x102`.
///
/// # Side effects
/// Writes at most two `u16` values at `+0x102`; no calls.
///
/// # Safety
/// `actor` must be writable.
///
/// # Confidence
/// high - the two-branch clamp is literal, including the `0x80` step.
pub unsafe fn fn_80ab5c70(actor: usize) {
    let angle = platform::read_u16(actor + 0x102) as i16;
    if angle > 0x4000 {
        let next = angle.wrapping_sub(0x80);
        platform::write_u16(actor + 0x102, next as u16);
        if next > 0x3FFF {
            return;
        }
        platform::write_u16(actor + 0x102, 0x4000);
    } else {
        if angle > 0x3FFF {
            return;
        }
        let next = angle.wrapping_add(0x80);
        platform::write_u16(actor + 0x102, next as u16);
        if next < 0x4001 {
            return;
        }
        platform::write_u16(actor + 0x102, 0x4000);
    }
}

/// Chooses the actor's facing byte from the low two bits of its spawn word,
/// falling back to a collision query.
///
/// # Original
/// - Ghidra: `FUN_80ab5cc0` at `0x80AB5CC0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5cc0_FUN_80ab5cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the spawn/mode word at `+0x04` and facing byte at
///   `+0x348`.
///
/// # Side effects
/// Writes the facing byte; the fallback branch calls `0x80096240(actor,
/// actor + 0xAC)`.
///
/// # Safety
/// `actor` and the collision helper must be valid.
///
/// # Confidence
/// high - the bit mask, both constants and the fallback call are literal.
pub unsafe fn fn_80ab5cc0(actor: usize) {
    match platform::read_u32(actor + 4) & 3 {
        1 => platform::write_u8(actor + 0x348, 1),
        2 => platform::write_u8(actor + 0x348, 0),
        _ => {
            let facing = call2(
                FN_80096240,
                actor as u32,
                (actor + 0xAC) as u32,
            ) as u8;
            platform::write_u8(actor + 0x348, facing);
        }
    }
}

/// Shared animation/speed update used by the translated Kuribo handlers.
///
/// # Original
/// - Ghidra: `FUN_80ab5d30` at `0x80AB5D30` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5d30_FUN_80ab5d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with animation bytes at `+0x554`/`+0x555`, facing at
///   `+0x348`, speed at `+0xE8` and cached speed at `+0x558`.
///
/// # Side effects
/// Writes the blend rate at `+0x11C`, the forward speed at `+0xF4`, the
/// facing byte, and the cached forward speed at `+0x558`; calls
/// `0x8006CD90`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the flow is explicit, but the export reuses one float temporary
/// across four branches; the branch-local values are reconstructed by hand.
pub unsafe fn fn_80ab5d30(actor: usize) {
    let mode = platform::read_u8(actor + 0x554) as i8;
    let table_index = platform::read_u8(actor + 0x555) as i8 as isize;
    let mut forward = read_f32((crate::platform::rel(DAT_80B2FD18) as isize + table_index * 4) as usize);
    write_f32(actor + 0x11C, read_f32(crate::platform::rel(DAT_80B2FD28)) * forward);

    let direction;
    if mode == 1 {
        direction = (platform::read_u8(actor + 0x348) ^ 1) as i8 as isize;
    } else if mode == 0 {
        direction = platform::read_u8(actor + 0x348) as i8 as isize;
    } else {
        forward = read_f32(actor + 0x558);
        direction = platform::read_u8(actor + 0x348) as i8 as isize;
    }

    write_f32(
        actor + 0xF4,
        forward
            * read_f32((crate::platform::rel(DAT_80B2FC98) as isize + direction * 4) as usize)
            * read_f32(crate::platform::rel(DAT_80B2FCD8)),
    );

    call1(FN_8006CD90, actor as u32);
    if read_f32(actor + 0xE8) >= read_f32(crate::platform::rel(DAT_80B2FCE4)) {
        platform::write_u8(actor + 0x348, 0);
    } else {
        platform::write_u8(actor + 0x348, 1);
    }

    if mode != 2 {
        let damping = read_f32(actor + 0xE8).abs() / read_f32(crate::platform::rel(DAT_80B2FCD8));
        write_f32(actor + 0x558, damping);
        let limit = read_f32(crate::platform::rel(DAT_80B2FD2C));
        if limit < damping {
            write_f32(actor + 0x558, limit);
        }
    }
}

/// State-table normaliser used by the next actor's registration entries.
///
/// # Original
/// - Ghidra: `FUN_80ab6a50` at `0x80AB6A50` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6a50_FUN_80ab6a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object, or null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)`, then `0x802B9280(state)` when `mode > 0`.
///
/// # Safety
/// `state` must be a valid state object or null.
///
/// # Confidence
/// high - byte-identical to [`fn_80ab4fc0`].
pub unsafe fn fn_80ab6a50(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` deleting-destructor forwarder of the next actor.
///
/// # Original
/// - Ghidra: `FUN_80ab6b70` at `0x80AB6B70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6b70_FUN_80ab6b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object.
/// * `state` - state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80ab50e0`].
///
/// # Confidence
/// medium - visible call exact, and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80ab6b70(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as fn_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x18);
}

/// Second `0x802DCBFC` deleting-destructor forwarder of the next actor.
///
/// # Original
/// - Ghidra: `FUN_80ab6ba0` at `0x80AB6BA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab6ba0_FUN_80ab6ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - enclosing object.
/// * `state` - state record forwarded twice.
///
/// # Side effects
/// Calls `0x802DCBFC(state, state, object)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80ab50e0`].
///
/// # Confidence
/// medium - byte-for-byte identical to [`fn_80ab6b70`].
pub unsafe fn fn_80ab6ba0(object: u32, state: u32) {
    // observed: same modelled r12 this-adjust convention as fn_80a6c810.
    crate::game::bases::interface_call_thunk::<u32>(object as usize, state, 0x24);
}

/// Two-actor kind test and bounce exchange.
///
/// # Original
/// - Ghidra: `FUN_80ab5710` at `0x80AB5710` (1064 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab5710_FUN_80ab5710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`, `other`: the two colliding actors.
///
/// # Side effects
/// Rewrites `+0xEC` on both actors (the bounce impulse), flips the `+0x348`
/// side byte of `this`, splits the averaged `+0xE8` speed between them with
/// opposite signs, zeroes both when the result is below `0.35`, and raises the
/// `0x2D0` effect on the manager at `0x80429D60`.
///
/// # Safety
/// Both actors must be live and their `+0x394` owner objects must expose the
/// two vtable slots used below.
///
/// # Confidence
/// high - every branch and both tokens are literal; only the names of the two
/// `main.dol` type tokens are unknown, and they are used as operands only.
pub unsafe fn fn_80ab5710(this: usize, other: usize) {
    let this_impulse = read_f32(this + 0xEC).abs();
    let other_impulse = read_f32(other + 0xEC).abs();

    if read_f32(this + 0xB0) > read_f32(other + 0xB0) {
        // 0x80AB5774: the higher actor keeps 0.75 of its impulse.
        let a = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75390));
        let b = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75350));
        if a != 0 || b != 0 {
            write_f32(this + 0xEC, read_f32(crate::platform::rel(W129_DAT_80B2FCF4)) * this_impulse);
        }
        let c = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75390));
        let d = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75350));
        if c != 0 || d != 0 {
            write_f32(other + 0xEC, read_f32(crate::platform::rel(W129_DAT_80B2FCF8)) * other_impulse);
        }
    } else {
        // 0x80AB587C: mirrored assignment for the lower actor.
        let a = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75390));
        let b = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75350));
        if a != 0 || b != 0 {
            write_f32(this + 0xEC, read_f32(crate::platform::rel(W129_DAT_80B2FCF8)) * this_impulse);
        }
        let c = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75390));
        let d = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75350));
        if c != 0 || d != 0 {
            write_f32(other + 0xEC, read_f32(crate::platform::rel(W129_DAT_80B2FCF4)) * other_impulse);
        }
    }

    // 0x80AB5980: flip the side and exchange the averaged speed.
    let old = platform::read_u8(this + 0x348);
    let side = old ^ 1;
    platform::write_u8(this + 0x348, side);
    let sign = read_f32(crate::platform::rel(W129_DAT_80B2FC98) + side as usize * 4);
    let speed = read_f32(crate::platform::rel(W129_DAT_80B2FCFC))
        * (read_f32(this + 0xE8).abs() + read_f32(other + 0xE8).abs())
        * sign;
    write_f32(this + 0xE8, speed);
    write_f32(other + 0xE8, -speed);

    if speed.abs() < read_f32(crate::platform::rel(W129_DAT_80B2FD00)) {
        let a = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75390));
        let b = w129_kind_test(this, crate::platform::rel(W129_TOKEN_80B75350));
        if a != 0 || b != 0 {
            write_f32(this + 0xE8, read_f32(crate::platform::rel(W129_DAT_80B2FCE4)));
        }
        let c = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75390));
        let d = w129_kind_test(other, crate::platform::rel(W129_TOKEN_80B75350));
        if c != 0 || d != 0 {
            write_f32(other + 0xE8, read_f32(crate::platform::rel(W129_DAT_80B2FCE4)));
        }
    }

    // 0x80AB5AE0: report the contact position to the effect manager.
    let manager = platform::read_u32(W129_PTR_80429D60);
    let mut local = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(W129_FN_8006A4B0, local.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(W129_FN_80198C30, manager, 0x2D0, local.as_ptr() as u32, 0);
}
