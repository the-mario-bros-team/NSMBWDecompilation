//! `daEnBounceBall_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Enters the `Carry` state: seeds the side-dependent weight and the speeds.
///
/// Bit 28 of the spawn word at `+0x04` becomes the side byte `+0x348`;
/// `+0xEC` receives `1.0`, `+0xF8` receives `-6.0`, `+0x114` receives `-0.15`,
/// and `+0xE8` receives `(1.0 - 2.0 * side) * 0.8`. The class slot `+0x2A4`
/// supplies the halfword written to `+0x6D4`, the `+0x28C` slot supplies a
/// `double` stored as `f32` at `+0x6D8`, `+0x6B4` and `+0x360` are cleared, and
/// `+0x102` is set to `-0x1000` times the per-side sign read from the
/// `main.dol` table `0x8042C1A0`.
///
/// # Original
/// - Ghidra: `FUN_80a2c300` at `0x80A2C300` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c300_FUN_80a2c300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the spawn word, vtable, position and timers.
///
/// # Side effects
/// Writes eight words of actor state and calls two virtual slots.
///
/// # Safety
/// The vtable slots `+0x2A4` and `+0x28C` must be valid.
///
/// # Confidence
/// medium - every store is literal; the `+0x2A4`/`+0x28C` roles and the
/// `0x8042C1A0` sign table are inferred from their use.
pub unsafe fn fn_80a2c300(this: usize) {
    let spawn = crate::game::layouts::FBase::at(this as usize).params();
    let side = (spawn >> 0x1C) & 1;
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);

    // observed: the export folds the u32 side into `f32` before the product.
    let weight = (read_f32(crate::platform::rel(W92_DAT_80B2BB7C)) - read_f32(crate::platform::rel(W92_DAT_80B2BBC0)) * side as f32)
        * read_f32(crate::platform::rel(W92_DAT_80B2BB48));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(weight);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W92_DAT_80B2BB4C))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(W92_DAT_80B2BBC4))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-read_f32(crate::platform::rel(W92_DAT_80B2BB5C)));

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let id = call1(platform::read_u32(vtable + 0x2A4) as usize, this as u32);
    platform::write_u16(this + 0x6D4, id as u16);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let height = call0_ret_f64(platform::read_u32(vtable + 0x28C) as usize) as f32;
    let sign = platform::read_u8(DAT_8042C1A0 + side as usize) as i8 as i32;
    platform::write_f32(this + 0x6D8, height);
    platform::write_u32(this + 0x6B4, 0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(((sign * -0x1000) as i16 as u16) as i16);
    crate::game::layouts::DActor::at(this as usize).set_action_state(0);
}


/// Initialises the `daEnBounceBall_c` support object and registers its single
/// `Move` state.
///
/// The preamble is not part of the usual state-table shape:
///
/// * a six-word object at `0x80B6FEA4` gets vtable `0x80B3BD48`, a back-link to
///   `0x80B6FEB0`, and a self-pointer `0x80350068` in the linked word;
/// * the object is pushed with callback [`CB_BOUNCE_BALL`] (`0x80A2CDE0`);
/// * a fixed-capacity container is built at `0x80B6FED0` with element size
///   `0x28` and six slots (`0x802DC9A0`), using `0x80A2CE50` as constructor
///   and `0x80A2CEA0` as destructor;
/// * a second push registers a null state with callback `0x80A2CF00`; that
///   address has no entry in `functions.tsv`, so its role is `// unknown:`.
///
/// The `Move` registration then follows the standard nine-word copy with
/// callback [`CB_BOUNCE_BALL_MOVE`] and the extra word from
/// [`EXTRA_BOUNCE_BALL`] (`0x8082C47C`).
///
/// # Original
/// - Ghidra: `FUN_80a2cc40` at `0x80A2CC40` (416 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2cc40_FUN_80a2cc40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the support object, builds a container, pushes two registrations,
/// and creates one `fState` record.
///
/// # Safety
/// Writable BSS/data; the container constructor/destructor words must be
/// valid for the original engine.
///
/// # Confidence
/// high for the descriptor/container stores; medium for the role of the
/// null-state registration because its callback address has no symbol.
pub unsafe fn register_bounce_ball_states() {
    // observed: six-word support object; 0x80350068 is stored as a raw word in
    // the second link slot and 0x80B3BD48 is its vtable.
    platform::write_u32(crate::platform::rel(0x80B6_FEB0), 0x8035_0068);
    platform::write_u32(crate::platform::rel(0x80B6_FEAC), crate::platform::rel(0x80B6_FEB0));
    platform::write_u32(crate::platform::rel(0x80B6_FEA8), 0);
    platform::write_u32(crate::platform::rel(0x80B6_FEB4), crate::platform::rel(0x80B6_FEA4));
    platform::write_u32(crate::platform::rel(0x80B6_FEB8), 0);
    platform::write_u32(crate::platform::rel(0x80B6_FEBC), 0);
    platform::write_u32(crate::platform::rel(0x80B6_FEA4), crate::platform::rel(0x80B3_BD48));
    call3(
        crate::platform::rel(STATE_PUSH),
        crate::platform::rel(0x80B6_FEA4),
        crate::platform::rel(CB_BOUNCE_BALL) as u32,
        crate::platform::rel(0x80B6_FE98),
    );

    call5(
        FN_802DC9A0,
        crate::platform::rel(0x80B6_FED0),
        crate::platform::rel(0x80A2_CE50), // observed: element constructor
        crate::platform::rel(0x80A2_CEA0), // observed: element destructor
        0x28,
        6,
    );

    // unknown: 0x80A2CF00 is passed as a callback but is not a function entry
    // in functions.tsv; the null first argument is also explicit in Ghidra.
    call3(crate::platform::rel(STATE_PUSH), 0, crate::platform::rel(0x80A2_CF00), crate::platform::rel(0x80B6_FEC0));

    register_state(
        crate::platform::rel(0x80B6_FFC0),
        crate::platform::rel(0x80B6_FFCC),
        crate::platform::rel(0x80B3_BCC0),
        crate::platform::rel(0x80B3_BCE0),
        crate::platform::rel(0x80B3_BC9C),
        crate::platform::rel(CB_BOUNCE_BALL_MOVE),
        Some(call0_ret_u32(crate::platform::rel(EXTRA_BOUNCE_BALL))),
    );
}

/// Destroys a small support object: two `0x802BE7C0` teardowns, then the
/// storage release when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80a2cde0` at `0x80A2CDE0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2cde0_FUN_80a2cde0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `mode` - positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Runs the `+0x0C` member teardown and the object teardown.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - the guard and all three calls are literal.
pub unsafe fn fn_80a2cde0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W123_FN_802BE7C0, (object + 0x0C) as u32, 0xFFFF_FFFF);
        call2(W123_FN_802BE7C0, object as u32, 0);
        if mode > 0 {
            call1(W123_FN_802B9280, object as u32);
        }
    }
    object
}

/// Constructor of the 0x76-byte support object: clears `+0x04`/`+0x08`,
/// installs the `0x80B3BD54` descriptor at `+0x00` and initialises the member
/// at `+0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80a2ce50` at `0x80A2CE50` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2ce50_FUN_80a2ce50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - storage for the new object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the first three words and initialises `+0x0C`.
///
/// # Safety
/// `object` must point at 0x76 writable bytes.
///
/// # Confidence
/// high - the three stores and the one call are literal.
pub unsafe fn fn_80a2ce50(object: usize) -> usize {
    platform::write_u32(object + 4, 0);
    platform::write_u32(object + 8, 0);
    platform::write_u32(object, crate::platform::rel(W123_WORD_80B3BD54));
    call1(W123_FN_800E8340, (object + 0x0C) as u32);
    object
}

/// Second teardown variant of the same support family, without the `+0x0C`
/// member call.
///
/// # Original
/// - Ghidra: `FUN_80a2cea0` at `0x80A2CEA0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2cea0_FUN_80a2cea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `mode` - positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802BE7C0(object, 0)` and possibly the storage release.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - the comma expression and the release guard are literal.
pub unsafe fn fn_80a2cea0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W123_FN_802BE7C0, object as u32, 0);
        if mode > 0 {
            call1(W123_FN_802B9280, object as u32);
        }
    }
    object
}

/// Third teardown variant, using the `0x8015F800` record clear instead of
/// `0x802BE7C0`.
///
/// # Original
/// - Ghidra: `FUN_80a2cf80` at `0x80A2CF80` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2cf80_FUN_80a2cf80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `mode` - positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and possibly the storage release.
///
/// # Safety
/// `object` must be null or a live object of this family.
///
/// # Confidence
/// high - the comma expression and the release guard are literal.
pub unsafe fn fn_80a2cf80(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W123_FN_8015F800, object as u32, 0);
        if mode > 0 {
            call1(W123_FN_802B9280, object as u32);
        }
    }
    object
}

/// Returns the shared class/descriptor word `0x8082C47C`.
///
/// # Original
/// - Ghidra: `FUN_80a2cfe0` at `0x80A2CFE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2cfe0_FUN_80a2cfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x8082C47C`, the same word on every call.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the return value is the whole body.
pub unsafe fn fn_80a2cfe0() -> u32 {
    crate::platform::rel(W123_WORD_8082C47C)
}

/// Walks the `+0x30` owner chain of the support object.
///
/// Five unrolled steps invoke the `+0x0C` slot of `owner = *(object + 0x30)`;
/// when all five report zero the function re-enters on the fifth owner, the
/// same shape as [`fn_80a2afd0`].
///
/// # Original
/// - Ghidra: `FUN_80a2d0d0` at `0x80A2D0D0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d0d0_FUN_80a2d0d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - first object of the chain.
///
/// # Returns
/// The last object whose owner still reported zero, or the recursive result.
///
/// # Side effects
/// Invokes the `+0x0C` predicate of every owner visited.
///
/// # Safety
/// Every owner and its vtable must stay valid for the walk.
///
/// # Confidence
/// medium - the five steps and the recursion are literal; the slot argument is
/// inferred from the live `r3`.
pub unsafe fn fn_80a2d0d0(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        step += 1;
        if step == 5 {
            // observed: the export re-enters on the fifth owner itself.
            return platform::in_frame(crate::platform::rel(0x80A2_D0D0u32), || fn_80a2d0d0(owner));
        }
        current = owner;
    }
    current
}

/// Compares the support object's `:`-suffixed name with a candidate.
///
/// Both strings are trimmed at their first `:`, the object name comes from its
/// `+0x20` slot, and the suffixes are compared with `0x802E1AB4`. Same shape as
/// [`fn_80a2b0b0`] and [`fn_80a2f910`].
///
/// # Original
/// - Ghidra: `FUN_80a2d1b0` at `0x80A2D1B0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d1b0_FUN_80a2d1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose `+0x20` slot returns its name.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when both suffixes compare equal, `0` otherwise.
///
/// # Side effects
/// None beyond the two string walks and the `+0x20` slot.
///
/// # Safety
/// Both name strings must be NUL-terminated; the object vtable must be live.
///
/// # Confidence
/// high - the two trims, the slot and the compare are literal.
pub unsafe fn fn_80a2d1b0(object: usize, name: usize) -> u32 {
    let mut candidate = name;
    let found = call2(W123_FN_802E1C40, name as u32, 0x3A) as usize;
    if found != 0 {
        candidate = found + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_suffix = call2(W123_FN_802E1C40, own_name as u32, 0x3A) as usize;
    // observed: the export adds 1 unconditionally, even when the search failed.
    let result = call2(W123_FN_802E1AB4, (own_suffix + 1) as u32, candidate as u32);
    (result == 0) as u32
}

/// State destroying-destructor trampoline into `0x802DCBFC`; one of the two
/// identical forwarders of this support family.
///
/// # Original
/// - Ghidra: `FUN_80a2d270` at `0x80A2D270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d270_FUN_80a2d270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a2d270(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x18);
}

/// Second state destroying-destructor trampoline; byte-identical to
/// [`fn_80a2d270`].
///
/// # Original
/// - Ghidra: `FUN_80a2d2a0` at `0x80A2D2A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2d2a0_FUN_80a2d2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object passed in `r3`.
/// * `param_2` - object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a2d2a0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    interface_call(param_1 as usize, param_2, 0x24);
}
