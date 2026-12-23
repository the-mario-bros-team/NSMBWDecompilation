//! `daEnHammerBros_c`: 19 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Plays the `jump_st` clip and resets the three speed fields.
///
/// # Original
/// - Ghidra: `FUN_80a6f8f0` at `0x80A6F8F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f8f0_FUN_80a6f8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that starts a jump.
///
/// # Side effects
/// Starts the `jump_st` clip and writes `+0xE8`, `+0xEC`, `+0xF0` with
/// `0x80B2DA80`.
///
/// # Safety
/// The actor's model and animation holders must be valid.
///
/// # Confidence
/// high - the clip name and the three identical stores are explicit.
pub unsafe fn da_en_hammer_bros_initialize_state_jump_st(actor: usize) {
    call4_f64(FN_80024E80, read_f32(crate::platform::rel(DAT_80B2DAB0)) as f64, actor as u32, crate::platform::rel(STR_JUMP_ST) as u32, 1);
    let neutral = platform::read_u32(crate::platform::rel(DAT_80B2DA80));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(neutral));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(neutral));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(neutral));
}

// --- 130b.2 `0x80A6FBC0` animation-gated sway ramp --------------------------

/// Per-frame sway step of an actor whose model holder is `+0x544` and whose
/// animation holder is `+0x584`.
///
/// After the holder step and the two shared base steps the body compares the
/// current clip frame (`0x80168080`) against the class branch length
/// (vtable `+0x2CC`): at or past the length it ramps `+0x706` by `0x109` when
/// the frame is also `>= 28.0`, otherwise it ramps `+0x704` by the `494` step
/// of the `+0x85C` variant. Both angles clamp at `-0x1D00`. When the class
/// "clear" slot `+0x300` returns zero the body zeroes the `+0xE8` tilt triple,
/// and then runs the two-state machine on `+0x360`: state 1 waits for the
/// `+0x2C8` length, state 2 handles the `+0x2F0`/`+0x2E8`/`+0xD4` exits.
///
/// # Original
/// - Ghidra: `FUN_80a6fbc0` at `0x80A6FBC0` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6fbc0_FUN_80a6fbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x60` class vtable, `+0x544`/`+0x584` holders,
///   `+0x360` state word, `+0x704`/`+0x706` sway angles, `+0x85C` variant index.
///
/// # Side effects
/// Writes the two sway angles, the tilt triple and the state word; may enter
/// `0x80352CB4` through `+0xD4`.
///
/// # Safety
/// Both holders and the class vtable must be live.
///
/// # Confidence
/// high - every slot number, offset, constant and the `-0x1D00` clamp are
/// literal; the `stfd f31`/`psq_st f31,...,qr0,0` pair is the f31 spill.
pub unsafe fn da_en_hammer_bros_execute_state_air_attack(this: usize) {
    let holder = platform::read_u32(this + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (this + 0x544) as u32,
    );
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let branch = call1_ret_f32(
        platform::read_u32(vtable + 0x2CC) as usize,
        this as u32,
    );
    let current = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    if current >= branch {
        let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
        if frame >= read_f32(crate::platform::rel(0x80B2_DAD0)) {
            let mut angle = read_i16(this + 0x706).wrapping_sub(0x109);
            if angle < -0x1D00 {
                angle = -0x1D00;
            }
            platform::write_u16(this + 0x706, angle as u16);
        }
    } else {
        let index = platform::read_i32(this + 0x85C) as usize;
        // observed: both entries of the two-entry table are `494`.
        let step = read_i16(crate::platform::rel(0x80B2_DACC) + index * 2);
        let mut angle = read_i16(this + 0x704).wrapping_sub(step);
        if angle < -0x1D00 {
            angle = -0x1D00;
        }
        platform::write_u16(this + 0x704, angle as u16);
    }

    let mut clear = false;
    if call1(
        platform::read_u32(vtable + 0x300) as usize,
        this as u32,
    ) == 0
    {
        let zero = platform::read_u32(crate::platform::rel(0x80B2_DA80));
        if call1(0x8007_2BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
            clear = true;
        }
        if call2(0x8006_FA40, (this + 0x1EC) as u32, 0) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
        }
    }

    let state = crate::game::layouts::DActor::at(this as usize).action_state();
    if state == 1 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + 0x2C8) as usize,
            this as u32,
        );
        if call1_ret_f32(FN_80168080, (this + 0x584) as u32) >= limit {
            call1(
                platform::read_u32(vtable + 0x2EC) as usize,
                this as u32,
            );
            crate::game::layouts::DActor::at(this as usize).set_action_state(2);
        }
    } else if state == 2 {
        let limit = call1_ret_f32(
            platform::read_u32(vtable + 0x2CC) as usize,
            this as u32,
        );
        // observed: the `+0x2CC` result is still in f1 for 0x801690E0.
        if crate::platform::guest_fn!(FN_801690E0, fn(u32, f32) -> u32)((this + 0x584) as u32, limit) != 0 {
            call1(
                platform::read_u32(vtable + 0x2F0) as usize,
                this as u32,
            );
        } else {
            let current = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
            if current >= limit {
                if call1(FN_80169020, (this + 0x584) as u32) != 0 && clear {
                    switch_state(this, 0x8035_2CB4);
                }
            } else {
                call1(0x8002_4190, this as u32);
                call1(
                    platform::read_u32(vtable + 0x2E8) as usize,
                    this as u32,
                );
            }
        }
    }
}


/// Allocates and constructs one `0x868`-byte segmented actor.
///
/// The object starts as an item chain root: `+0x540` holds the extra-segment
/// count, `+0x544` the first segment (body holder plus `+0x584` rotate
/// object), and `+0x5C0` a three-word attachment block. The tail installs the
/// deferred object at `+0x71C`, the self-back-pointer at `+0x720` and the
/// helper at `+0x724`.
///
/// # Original
/// - Ghidra: `FUN_80a6ee90` at `0x80A6EE90` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6ee90_FUN_80a6ee90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size and every vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x868` bytes and writes the class vtable plus the embedded
/// holders.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL image
/// mapped at the synthetic base.
///
/// # Confidence
/// high - size, vtable stores and every field initialiser are explicit; the
/// class label is `// inferred:` from the shared chain layout.
pub unsafe fn da_en_hammer_bros_c_class_init() -> usize {
    let base = call1(FN_801628C0, 0x868) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        // observed: the original writes a pre-install vtable word first and
        // replaces it with the class vtable at the end of the body.
        platform::write_u32(base + 0x60, DAT_80302414);
        call1(FN_80069020, (base + 0x524) as u32);
        platform::write_u32(base + 0x540, 0);
        call1(FN_80169CD0, (base + 0x544) as u32);
        call1(FN_80168D10, (base + 0x584) as u32);
        platform::write_u32(base + 0x584, crate::platform::rel(VTABLE_GURU_ROTATE));

        platform::write_u32(base + 0x5BC, 0);
        platform::write_u32(base + 0x5C0, DAT_803295D8);
        platform::write_u32(base + 0x5C4, 0);
        platform::write_u32(base + 0x5C8, 0);
        call1(FN_8016A5E0, (base + 0x5CC) as u32);
        platform::write_u32(base + 0x5C0, DAT_80329548);
        platform::write_u32(base + 0x5E8, 0);

        platform::write_u16(base + 0x704, 0);
        platform::write_u16(base + 0x706, 0);
        platform::write_u32(base + 0x718, 0);
        platform::write_u32(base + 0x71C, DAT_80302738);
        platform::write_u32(base + 0x720, base as u32);
        call1(FN_802D7AA0, (base + 0x724) as u32);
        platform::write_u32(base + 0x724, DAT_80329958);

        platform::write_u32(base + 0x838, 0);
        platform::write_u32(base + 0x83C, 0);
        platform::write_u8(base + 0x840, 0);
        platform::write_u8(base + 0x841, 0);
        platform::write_u32(base + 0x844, 0);
        platform::write_u32(base + 0x848, 0);
        platform::write_u32(base + 0x60, crate::platform::rel(VTABLE_SEGMENTED_868));
        platform::write_u32(base + 0x84C, 0);
    }
    base
}

/// Returns the heading from the actor at `+0x5EC` toward the actor at `+0x61C`.
///
/// Both `+0x5EC` and `+0x61C` are transform holders; the routine extracts each
/// translation, converts the `(x, y)` difference to an engine angle and
/// offsets the result by half a turn.
///
/// # Original
/// - Ghidra: `FUN_80a6f2a0` at `0x80A6F2A0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f2a0_FUN_80a6f2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning both transform holders.
///
/// # Returns
/// Heading in 16-bit angle units, biased by `-0x8000` (half a turn).
///
/// # Side effects
/// Writes two 12-byte scratch buffers on the stack.
///
/// # Safety
/// Both holders must be valid transform objects.
///
/// # Confidence
/// medium - the two reads and the angle call are explicit; the meaning of the
/// `-0x8000` bias is `// inferred:` from the callers' facing logic.
pub unsafe fn fn_80a6f2a0(actor: usize) -> i32 {
    let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(FN_8016F130, (actor + 0x5EC) as u32, first.as_mut_ptr() as u32);
    call2(FN_8016F130, (actor + 0x61C) as u32, second.as_mut_ptr() as u32);

    // observed: the arguments are (dy, dx) in that order.
    let angle = call2_f64_f64(
        FN_801611C0,
        (first[1] - second[1]) as f64,
        (first[0] - second[0]) as f64,
    ) as u16 as i16;

    (angle as i32).wrapping_sub(0x8000) as i16 as i32
}

/// Resolves the actor stored in `+0x718` and returns it only when it is free.
///
/// Returns `0` when the id is zero, when `0x80162D00` cannot resolve it, or
/// when the linked actor already carries a rider/owner at `+0x420`.
///
/// # Original
/// - Ghidra: `FUN_80a6f3b0` at `0x80A6F3B0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f3b0_FUN_80a6f3b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x718` word is an object id.
///
/// # Returns
/// The resolved actor, or `0`.
///
/// # Safety
/// A non-zero result is a live actor whose `+0x420` word was read.
///
/// # Confidence
/// medium - the three guards are explicit; Ghidra drops the argument of
/// `0x80162D00`, so the receiver is `// inferred:` from the identical wave-13
/// call site.
pub unsafe fn fn_80a6f3b0(actor: usize) -> usize {
    let id = platform::read_u32(actor + 0x718);
    if id == 0 {
        return 0;
    }
    // inferred: the id travels in r3; Ghidra prints the call with no arguments.
    let other = call1(FN_80162D00, id) as usize;
    if other == 0 {
        return 0;
    }
    if platform::read_u32(other + 0x420) != 0 {
        return 0;
    }
    other
}

/// Contact callback: latch the variant and enter state `0x80358004`.
///
/// Runs only while `+0x490` is zero. The contacted actor is read from
/// `collision + 4`; when its `+0xE8` speed is below the threshold
/// `0x80B2DA80`, `+0x480` is set to 1 (otherwise 0), the timer at `+0x84C`
/// is cleared, the contacted actor's class name byte is copied to `+0x4B4`,
/// and the class state machine switches to `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80a6f450` at `0x80A6F450` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f450_FUN_80a6f450.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - reacting actor.
/// * `_unused` - second argument; the original never reads it.
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes `+0x480`, `+0x84C`, `+0x4B4` and switches state.
///
/// # Safety
/// The collision record must hold a live actor with a valid class vtable.
///
/// # Confidence
/// high - every read, store and virtual call is explicit.
pub unsafe fn fn_80a6f450(actor: usize, _unused: u32, collision: usize) -> u32 {
    if platform::read_u32(actor + 0x490) == 0 {
        let other = platform::read_u32(collision + 4) as usize;
        let slow = read_f32(other + 0xE8) < read_f32(crate::platform::rel(DAT_80B2DA80));
        platform::write_u8(actor + 0x480, slow as u8);
        platform::write_u32(actor + 0x84C, 0);

        // observed: the actor's class-name byte is fetched through the
        // virtual `+0x6C` slot of the contacted actor and sign-extended,
        // because the export types it as `char`.
        let vtable = platform::read_u32(other + 0x60) as usize;
        let name = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
        platform::write_u32(actor + 0x4B4, (platform::read_u8(name) as i8 as i32) as u32);

        let own_vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(own_vtable + 0xD4) as usize,
            actor as u32,
            STATE_80358004 as u32,
        );
    }
    1
}

/// Emits the effect at `0x73` from the transformation at `+0x5EC`.
///
/// # Original
/// - Ghidra: `FUN_80a6f720` at `0x80A6F720` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f720_FUN_80a6f720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor owning the transform at `+0x5EC`.
///
/// # Side effects
/// Fills a 12-byte position buffer and calls `0x80064610` with the variant
/// byte at `+0x348` OR-ed with `0xF0000`.
///
/// # Safety
/// The transform holder must be valid.
///
/// # Confidence
/// high - the buffer, the id and the five call arguments are explicit.
pub unsafe fn fn_80a6f720(actor: usize) {
    // observed: a global keeps this local's address; it is the original's `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    call2(
        FN_8016F130,
        (actor + 0x5EC) as u32,
        position.as_mut_ptr() as u32,
    );
    call5(
        FN_80064610,
        0x73,
        (platform::read_u8(actor + 0x348) as u32) | 0xF0000,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Plays the `throw` clip and applies the matching blend rate.
///
/// The per-variant word table `0x80B2DA38` (indexed by the signed word at
/// `+0x854`) selects between the two blend rates `0x80B2DAB4` and
/// `0x80B2DAB8`.
///
/// # Original
/// - Ghidra: `FUN_80a6f770` at `0x80A6F770` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f770_FUN_80a6f770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x854` word selects the variant.
///
/// # Side effects
/// Starts the `throw` clip through `0x80024E80` and blends `+0x584`.
///
/// # Safety
/// The actor's model and animation holders must be valid.
///
/// # Confidence
/// high - clip name, table lookup and both blend rates are explicit.
pub unsafe fn fn_80a6f770(actor: usize) {
    call4_f64(FN_80024E80, read_f32(crate::platform::rel(DAT_80B2DAB0)) as f64, actor as u32, crate::platform::rel(STR_THROW) as u32, 1);

    let index = platform::read_i32(actor + 0x854) as usize;
    if platform::read_i32(crate::platform::rel(DAT_80B2DA38) + index * 4) == 1 {
        call2_f64(FN_801680E0, read_f32(crate::platform::rel(DAT_80B2DAB4)) as f64, (actor + 0x584) as u32);
    } else {
        call2_f64(FN_801680E0, read_f32(crate::platform::rel(DAT_80B2DAB8)) as f64, (actor + 0x584) as u32);
    }
}

/// Chooses the timer length for the current variant.
///
/// The `+0x394` controller is asked for a child object; the child's virtual
/// `+0x14` slot is then compared with the descriptor `0x80352CB4`. A match
/// writes `0x0F`; otherwise the per-variant word at `0x80B2DA38` selects
/// between `0x1E` and `0x2D`.
///
/// # Original
/// - Ghidra: `FUN_80a6f7f0` at `0x80A6F7F0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f7f0_FUN_80a6f7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x6DC` counter is written.
///
/// # Side effects
/// Writes the frame count at `+0x6DC`.
///
/// # Safety
/// The `+0x394` controller and the returned child must have valid vtables.
///
/// # Confidence
/// high - the three-way table selection and the virtual calls are explicit.
pub unsafe fn fn_80a6f7f0(actor: usize) {
    let controller = (actor + 0x394) as usize;
    let controller_vtable = platform::read_u32(controller) as usize;
    let child = call1(
        platform::read_u32(controller_vtable + 0x2C) as usize,
        controller as u32,
    ) as usize;

    let child_vtable = platform::read_u32(child) as usize;
    let matched = call2(
        platform::read_u32(child_vtable + 0x14) as usize,
        child as u32,
        DAT_80352CB4 as u32,
    );

    let timer = if matched == 0 {
        let index = platform::read_i32(actor + 0x854) as usize;
        if platform::read_i32(crate::platform::rel(DAT_80B2DA38) + index * 4) == 1 {
            0x1E
        } else {
            0x2D
        }
    } else {
        0x0F
    };
    platform::write_u32(actor + 0x6DC, timer);
}

/// Shared state-object release callback (second of three copies).
///
/// # Original
/// - Ghidra: `FUN_80a70140` at `0x80A70140` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70140_FUN_80a70140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; `0` is passed through untouched.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`, and `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - byte-for-byte identical to [`fn_80a6ed10`].
pub unsafe fn fn_80a70140(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Shared state-object release callback (third of three copies).
///
/// # Original
/// - Ghidra: `FUN_80a701a0` at `0x80A701A0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a701a0_FUN_80a701a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; `0` is passed through untouched.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800`, and `0x802B9280` when `mode > 0`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - byte-for-byte identical to [`fn_80a6ed10`].
pub unsafe fn fn_80a701a0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the constant word `0x80352CF4`.
///
/// # Original
/// - Ghidra: `FUN_80a70200` at `0x80A70200` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70200_FUN_80a70200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80352CF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - single constant return; the meaning of the constant is
/// `// unknown:` (probably a descriptor/vtable word).
pub unsafe fn fn_80a70200() -> u32 {
    DAT_80352CF4
}

/// Returns the constant word `0x80352C34`.
///
/// # Original
/// - Ghidra: `FUN_80a70210` at `0x80A70210` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70210_FUN_80a70210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The address `0x80352C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - single constant return; the meaning of the constant is
/// `// unknown:`.
pub unsafe fn fn_80a70210() -> u32 {
    DAT_80352C34
}

/// Walks up to five child links looking for the first occupied entry.
///
/// Each level reads the child pointer at `+0x30`, probes it, and descends only
/// while the probe returns zero. The sixth level recurses instead of being
/// unrolled, exactly as the original does.
///
/// # Original
/// - Ghidra: `FUN_80a70300` at `0x80A70300` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70300_FUN_80a70300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node whose `+0x30` child is probed.
///
/// # Returns
/// The node whose probe reported an occupied entry, or the recursion result.
///
/// # Side effects
/// Calls one virtual predicate per level.
///
/// # Safety
/// Every visited `+0x30` link must point at a live object.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn fn_80a70300(node: usize) -> usize {
    let mut current = node;
    let mut taken = chain_probe_80a70300(current);
    if taken == 0 {
        current = platform::read_u32(current + 0x30) as usize;
        taken = chain_probe_80a70300(current);
        if taken == 0 {
            current = platform::read_u32(current + 0x30) as usize;
            taken = chain_probe_80a70300(current);
            if taken == 0 {
                current = platform::read_u32(current + 0x30) as usize;
                taken = chain_probe_80a70300(current);
                if taken == 0 {
                    current = platform::read_u32(current + 0x30) as usize;
                    taken = chain_probe_80a70300(current);
                    if taken == 0 {
                        current = platform::in_frame(crate::platform::rel(0x80A7_0300u32), || fn_80a70300(platform::read_u32(current + 0x30) as usize));
                    }
                }
            }
        }
    }
    current
}

/// Compares the short class name of this object with a caller-supplied name.
///
/// Both names may carry a `:` prefix; [`FN_802E1C40`] finds the **last** colon
/// in each string and [`FN_802E1AB4`] compares the tails.
///
/// # Original
/// - Ghidra: `FUN_80a703e0` at `0x80A703E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a703e0_FUN_80a703e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object whose first word is the class vtable.
/// * `name` - C string to compare against.
///
/// # Returns
/// `true` when both short names are equal.
///
/// # Side effects
/// Calls the virtual `+0x20` name getter and scans two C strings.
///
/// # Safety
/// `name` must be a NUL-terminated string and `this` must have a valid vtable.
///
/// # Confidence
/// high - both helpers are identified by their bodies (`strrchr`, `strcmp`).
pub unsafe fn fn_80a703e0(this: usize, name: usize) -> bool {
    let mut right = name;
    let colon = call2(FN_802E1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        right = colon + 1;
    }

    let vtable = platform::read_u32(this) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, this as u32) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A) as usize;

    call2(FN_802E1AB4, (own_colon + 1) as u32, right as u32) == 0
}

/// Fourth copy of the `0x802DCBFC` state-destructor forwarder in this block.
///
/// # Original
/// - Ghidra: `FUN_80a704a0` at `0x80A704A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a704a0_FUN_80a704a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a704a0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Fifth copy of the `0x802DCBFC` state-destructor forwarder in this block.
///
/// # Original
/// - Ghidra: `FUN_80a704d0` at `0x80A704D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a704d0_FUN_80a704d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a6c810`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a704d0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Three-band altitude state machine.
///
/// # Original
/// - Ghidra: `FUN_80a6efb0` at `0x80A6EFB0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6efb0_FUN_80a6efb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; the altitude delta is `+0xB0 - +0x850`.
///
/// # Returns
/// `1` below `56.0`, the tail call's value in the middle band, `0` above.
///
/// # Side effects
/// Writes `0`, `1` or `2` to the `+0x860` state word; the middle band also
/// tail-calls `0x800B2EE0(2)`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the bands, the compares and the `+0x860` stores are literal, but the
/// middle band ends in a `void` tail call, so its return value is the callee's
/// leftover `r3`; the port takes the specification's `return 2;` reading.
pub unsafe fn fn_80a6efb0(this: usize) -> i32 {
    let delta = read_f32(this + 0xB0) - read_f32(this + 0x850);
    if delta < read_f32(crate::platform::rel(W137_DAT_80B2DA60)) {
        platform::write_u32(this + 0x860, 0);
        return 1;
    }
    if delta >= read_f32(crate::platform::rel(W137_DAT_80B2DA60)) && delta < read_f32(crate::platform::rel(W137_DAT_80B2DA64)) {
        platform::write_u32(this + 0x860, 1);
        // observed 0x80A6F000: `b 0x800B2EE0` is a tail call, so the body
        // returns the callee's value, not the literal 2.
        return call1(W137_FN_800B2EE0, 2) as i32;
    }
    platform::write_u32(this + 0x860, 2);
    0
}

/// Produces the shipped `30` constant through the `2^52` integer idiom.
///
/// # Original
/// - Ghidra: `FUN_80a6f8c0` at `0x80A6F8C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a6f8c0_FUN_80a6f8c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the body is a constant producer with two implicit operands built in
/// registers from the literals `0x4330`, `0x8000` and `30`.
///
/// # Returns
/// `fsubs((f64)(2^52 + 2^31 + 30), *(f64*)0x80B2DAC0)`: the double
/// difference rounded once to single, `30.0` (the lockstep checker's value).
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80B2DAC0` double must be mapped.
///
/// # Confidence
/// high - the twelve words are decoded from the ELF. The `2^52 + 2^31 + 30`
/// stack double is why Ghidra prints `4503601774854174.0 - DAT_80b2dac0`, and
/// `fsubs` (primary opcode 59) rounds only the result.
pub unsafe fn fn_80a6f8c0() -> f32 {
    // observed: `lis r0,0x4330` stores the high word, `xoris r3,r3,0x8000` with
    // `li r3,0x1E` the low word, i.e. 2^52 + 2^31 + 30.
    let biased = f64::from_bits(0x4330_0000_8000_001E);
    // observed: 0x80B2DAC0 = 0x4330000080000000 = 2^52 + 2^31.
    let bias = read_f64(crate::platform::rel(W138_DAT_80B2DAC0));
    // `fsubs f1,f0,f1` subtracts the doubles and rounds once: 30.0.
    platform::fsubs(biased, bias)
}
