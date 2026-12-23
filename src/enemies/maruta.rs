//! `daEnMaruta_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `lift_maruta` lift actor (`0x5E8` bytes).
///
/// Installs class vtable `0x80B58720` at `+0x60`, initialises the resource
/// holder at `+0x524`, the animation holder at `+0x544`, and the twelve-slot
/// table at `+0x550` (`0xC`-byte stride) through `0x802DC9A0`. The slot count
/// at `+0x5E0` and the "moving" latch at `+0x5E2` start at zero.
///
/// # Original
/// - Ghidra: `FUN_80ac0660` at `0x80AC0660` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0660_FUN_80ac0660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x5E8` bytes and runs four sub-object constructors.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// medium - every size and offset is literal; the base-actor constructor's
/// `this` argument is inferred from the sibling constructors (Ghidra shows no
/// visible argument).
pub unsafe fn da_en_maruta_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x5E8) as usize;
    if base != 0 {
        // inferred: the base-actor constructor takes the instance in r3, as in
        // every sibling constructor; the export shows no visible argument.
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(VT_80B58720));
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_8016A2F0, (base + 0x544) as u32);
        call5(
            FN_802DC9A0,
            (base + 0x550) as u32,
            crate::platform::rel(LB_80AC0700) as u32,
            crate::platform::rel(FN_80AC0710) as u32,
            0xC,
            0xC,
        );
        platform::write_u16(base + 0x5E0, 0);
        platform::write_u8(base + 0x5E2, 0);
    }
    base
}


/// Second normaliser copy: runs the engine callback `0x802B9280` when both the
/// descriptor and the mode are non-zero/positive.
///
/// Unlike [`s_f_state_id_da_en_manhole_choropu_destruct`], the export shows no `0x8015F800` name build here.
///
/// # Original
/// - Ghidra: `FUN_80ac0710` at `0x80AC0710` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0710_FUN_80ac0710.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is returned unchanged.
/// * `mode` - only a positive value triggers the callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// May call `0x802B9280` with no visible arguments.
///
/// # Safety
/// `descriptor` must be a live object when `mode > 0`.
///
/// # Confidence
/// high - the guard and the call are literal; the callee takes no visible
/// argument in this export.
pub unsafe fn fn_80ac0710(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 && mode > 0 {
        call1(FN_802B9280, descriptor as u32);
    }
    descriptor as u32
}

/// Binds the `g3d/lift_maruta.brres` archive and its `lift_maruta` node to the
/// lift actor's holders.
///
/// Opens the resource holder at `+0x524`, allocates the model into `+0x540`,
/// builds the `+0x544` animation holder from that model and the scene at
/// `+0x524`, then closes the resource holder.
///
/// # Original
/// - Ghidra: `FUN_80ac0a90` at `0x80AC0A90` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0a90_FUN_80ac0a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `lift_maruta` actor.
///
/// # Side effects
/// Allocates a model, writes `+0x540` and `+0x544`, and calls the holder's
/// `+0x14` virtual method through `0x80064BF0`.
///
/// # Safety
/// `this`, the holder at `+0x524` and the resource manager at `0x8042A038`
/// must be valid.
///
/// # Confidence
/// high - the archive/node strings, both holders and every call are literal.
pub unsafe fn fn_80ac0a90(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B58714) as u32,
        crate::platform::rel(STR_80B586FC) as u32,
    );
    platform::write_u32(this + 0x540, model);

    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(STR_80B58714) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_8016A3A0,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x544) as u32);
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Clears the twelve-slot rider/cargo table: every slot's second word is set
/// to the actor's first word.
///
/// The table starts at `+0x550` and runs to `+0x5E0` with a `0xC`-byte stride
/// (twelve slots). Only the word at slot offset `+0x4` is written.
///
/// # Original
/// - Ghidra: `FUN_80ac0d60` at `0x80AC0D60` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0d60_FUN_80ac0d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
///
/// # Side effects
/// Writes twelve words at `+0x554 + 0xC * n`.
///
/// # Safety
/// `this + 0x550..0x5E0` must be writable.
///
/// # Confidence
/// high - the loop bounds and stride are literal.
pub unsafe fn fn_80ac0d60(this: usize) {
    let value = platform::read_u32(this);
    let mut slot = this + 0x550;
    while slot < this + 0x5E0 {
        platform::write_u32(slot + 4, value);
        slot += 0xC;
    }
}

/// Tests whether `candidate` is absent from the twelve-slot table.
///
/// # Original
/// - Ghidra: `FUN_80ac0d90` at `0x80AC0D90` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0d90_FUN_80ac0d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
/// * `candidate` - pointer to the word to compare against each slot's first
///   word.
///
/// # Returns
/// 0 when a slot matches, 1 when no slot matches.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x550..0x5E0` and `candidate` must be readable.
///
/// # Confidence
/// high - both loop bounds and the comparison are literal.
pub unsafe fn fn_80ac0d90(this: usize, candidate: usize) -> u32 {
    let wanted = platform::read_u32(candidate);
    let mut slot = this + 0x550;
    while slot < this + 0x5E0 {
        if platform::read_u32(slot) == wanted {
            return 0;
        }
        slot += 0xC;
    }
    1
}

/// Allocates the first free slot of the twelve-slot table and seeds it.
///
/// The seeding body is `FUN_80ac0750`, which is not translated in this pass;
/// see the constant [`FN_80AC0750`].
///
/// # Original
/// - Ghidra: `FUN_80ac0dd0` at `0x80AC0DD0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0dd0_FUN_80ac0dd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - actor owning the slot table.
///
/// # Side effects
/// Calls `0x80AC0750(slot)` for the first slot whose first word is zero.
///
/// # Safety
/// `this + 0x550..0x5E0` must be readable/writable and `0x80AC0750` must be
/// safe for the selected slot.
///
/// # Confidence
/// medium - the scan is literal; the callee body is untranslated.
pub unsafe fn fn_80ac0dd0(this: usize, other: u32) {
    let mut slot = this + 0x550;
    while slot < this + 0x5E0 {
        if platform::read_u32(slot) == 0 {
            // observed: a tail call (`b`) with `r4` passed straight through.
            call2(crate::platform::rel(FN_80AC0750), slot as u32, other);
            return;
        }
        slot += 0xC;
    }
}

/// Per-frame update of the twelve-slot rider/cargo table.
///
/// For every non-empty slot it calls the collision step `FUN_80ac0840`, then
/// adjusts the platform speed at `+0x5E0` by Ã‚±2 (or Ã‚±4 above 127) when a
/// rider is present and by -2 when the last rider leaves. The new count is
/// clamped to `0..0x800`, added to the angle at `+0x100`, and reported to the
/// sound/effect system as event `0x2B2` with the actor position at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80ac0e00` at `0x80AC0E00` (300 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0e00_FUN_80ac0e00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - live `lift_maruta` actor.
///
/// # Side effects
/// Writes `+0x100`, `+0x5E0` and `+0x5E2`; calls one untranslated slot step
/// and one sound event.
///
/// # Safety
/// `this` must be a live actor and `0x80AC0840` must accept each occupied
/// slot.
///
/// # Confidence
/// medium - the arithmetic, both clamps and the event id are literal; the
/// slot step is untranslated and the event payload role is inferred.
pub unsafe fn fn_80ac0e00(this: usize) {
    let mut occupied = false;
    let mut slot = this + 0x550;
    while slot < this + 0x5E0 {
        if platform::read_u32(slot) != 0 {
            call1(crate::platform::rel(FN_80AC0840), slot as u32);
            occupied = true;
        }
        slot += 0xC;
    }

    let mut count = platform::read_u16(this + 0x5E0) as i16 as i32;
    let step;
    if occupied {
        let mut next = count + 2;
        if count > 0x7F {
            next = count + 4;
        }
        platform::write_u8(this + 0x5E2, 1);
        step = next;
    } else {
        if platform::read_u8(this + 0x5E2) != 0 {
            platform::write_u8(this + 0x5E2, 0);
            if count < 0x80 {
                count = 0x80;
            }
        }
        step = count - 2;
    }

    let clamped = if step < 0 {
        0
    } else if step > 0x800 {
        0x800
    } else {
        step
    };
    let delta = clamped as i16;
    platform::write_u16(
        this + 0x100,
        platform::read_u16(this + 0x100).wrapping_add(delta as u16),
    );

    if clamped != 0 {
        let actor_id = platform::read_u32(this);
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call6(
            FN_801995A0,
            platform::read_u32(DAT_80429D60),
            0x2B2,
            actor_id,
            position.as_mut_ptr() as u32,
            delta as u32,
            0,
        );
    }
    platform::write_u16(this + 0x5E0, delta as u16);
}

// --- 134b.3 `0x80AC0840` `lift_maruta` collision phase -----------------------

/// Turns the wrapped lift-counter phase into a height ramp for the cargo slot.
///
/// `this` is a `0xC`-byte slot record: `+0` and `+4` are two effect handles
/// resolved through `0x80162D00`, and `+8` is the halfword compared with the
/// first object's `+0x100` counter. The difference (mod `0x10000`) is widened
/// from the `qr3` halfword and scaled by `1/256` into the angle passed to
/// `0x80237C40`; `32.0 * sin` is added to the first object's y unless the
/// second object is a stander (kind `1`/`2`), in which case it is snapped. The
/// slot is released on a null partner, on an x distance above
/// `0.5 * 304.0`, on a positive `+0xEC`, or when the phase passes `0x4000`.
///
/// # Original
/// - Ghidra: `FUN_80ac0840` at `0x80AC0840` (396 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0840_FUN_80ac0840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `slot`: the `0xC`-byte slot record; `+0`/`+4` effect handles, `+8` the
///   compared halfword.
///
/// # Side effects
/// Writes the partner's `+0xB0` (or calls `0x80057D30`), may clear the
/// partner's `+0xEC`, and zeroes `slot + 0` on release.
///
/// # Safety
/// The handle at `+4` must resolve to a live object (the retail body does not
/// null-check it); `+0` may be zero.
///
/// # Confidence
/// medium - every guard, the `qr3` widen (`GQR3 = 0x00050005`, `W = 1`), the
/// `1/256` scale and the `32.0` height are literal; the object roles come from
/// the specification, and the `0x80237C40` result unit is inferred.
pub unsafe fn fn_80ac0840(slot: usize) {
    let first = call1(FN_80162D00, platform::read_u32(slot + 4)) as usize;
    let partner = call1(FN_80162D00, platform::read_u32(slot)) as usize;

    // observed: u16 wrap of `counter - 1 - compare` when the counter is lower.
    let counter = platform::read_u16(first + 0x100);
    let compare = platform::read_u16(slot + 8);
    let phase = if compare <= counter {
        counter.wrapping_sub(compare)
    } else {
        counter.wrapping_sub(1).wrapping_sub(compare)
    };

    if partner == 0 {
        platform::write_u32(slot, 0);
        return;
    }
    let limit = read_f32(crate::platform::rel(W152_F32_80B30194)) * read_f32(crate::platform::rel(W152_F32_80B301A0));
    if (read_f32(partner + 0xAC) - read_f32(first + 0xAC)).abs() > limit {
        let kind = platform::read_u8(partner + 0x38C);
        if kind != 1 && kind != 2 {
            write_f32(partner + 0xEC, read_f32(crate::platform::rel(W152_F32_80B30190)));
        }
        platform::write_u32(slot, 0);
        return;
    }
    if read_f32(partner + 0xEC) > read_f32(crate::platform::rel(W152_F32_80B30190)) {
        platform::write_u32(slot, 0);
        return;
    }

    // observed: `psq_l f1,0(r1+8),3,1` widens the stored u16 halfword.
    let angle = (phase as f32) * read_f32(crate::platform::rel(W152_F32_80B30198));
    let swing = call1_f64_ret_f64(W152_FN_80237C40, angle as f64);
    let height = (read_f32(crate::platform::rel(W152_F32_80B3019C)) as f64 * swing) as f32;

    let kind = platform::read_u8(partner + 0x38C);
    if kind == 1 || kind == 2 {
        // observed: f1 = first.y + height (the value the other arm stores).
        crate::platform::guest_fn!(W152_FN_80057D30, fn(u32, f32))(partner as u32, read_f32(first + 0xB0) + height);
    } else {
        write_f32(partner + 0xB0, read_f32(first + 0xB0) + height);
    }

    if phase > 0x4000 {
        let kind = platform::read_u8(partner + 0x38C);
        if kind != 1 && kind != 2 {
            write_f32(partner + 0xEC, read_f32(crate::platform::rel(W152_F32_80B30190)));
        }
        platform::write_u32(slot, 0);
    }
}

// --- 135b.13 `0x80AC0750` launch-angle solver --------------------------------

/// Solves the launch elevation from the guide towards a target.
///
/// `this + 0` copies the target's first word and `this + 4` resolves the guide.
/// The vertical delta `target.y - guide.y` is clamped into a `32`-unit sphere:
/// `dx2 = 32^2 - dy^2`, floored at `0.0`, and `dx = dx2 * rsqrt(dx2)` is the
/// horizontal leg. `0x801611C0(dx, dy)` returns the angle in
/// `1/65536` turns; it is negated, truncated to `s16`, clamped to the negative
/// half and biased by the guide's `+0x100` heading into the `s16` at `this + 8`.
///
/// # Original
/// - Ghidra: `FUN_80ac0750` at `0x80AC0750` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ac0750_FUN_80ac0750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the solver record; `+0` the copied word, `+4` the guide id,
///   `+8` the `s16` result angle.
/// - `target`: object whose `+0` word is copied and whose `+0xB0` is the target
///   height.
///
/// # Side effects
/// Writes `this + 0` and `this + 8`.
///
/// # Safety
/// The guide id must resolve and `target` must be live.
///
/// # Confidence
/// high - the `32^2` sphere, the `0.0` floor, the reciprocal square root and
/// the negate/clamp are literal; the argument order `(|dx|, dy)` is the
/// opposite of the wave-151 trail emitter and is kept as the stream has it.
pub unsafe fn fn_80ac0750(this: usize, target: usize) {
    let holder = call1(FN_80162D00, platform::read_u32(this + 4)) as usize;
    platform::write_u32(this, platform::read_u32(target));

    let dy = read_f32(target + 0xB0) - read_f32(holder + 0xB0);
    let radius = read_f32(crate::platform::rel(W152_F32_80B3019C));
    let zero = read_f32(crate::platform::rel(W152_F32_80B30190));
    let mut dx2 = radius * radius - dy * dy;
    if dx2 <= zero {
        dx2 = zero;
    }

    let dx = if !(dx2 <= zero) {
        let root = call1_f64_ret_f64(W152_FN_80237BA0, dx2 as f64);
        (dx2 as f64 * root) as f32
    } else {
        zero
    };

    // observed: `fmr f2,f31` stages `dy` in `f2`, so the pair is `(dx, dy)`.
    let mut launch = -(w141_angle16(dx as f64, dy as f64) as i32);
    // observed: `neg`, `extsh.`, then the `ble` clamp of the positive half.
    launch = (launch as i16) as i32;
    if launch > 0 {
        launch = 0;
    }
    let heading = platform::read_u16(holder + 0x100) as i16 as i32;
    platform::write_u16(this + 8, launch.wrapping_add(heading) as u16);
}
