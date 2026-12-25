//! `daEnBounceBall_c`: 19 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, BounceBallDeadPos, BounceBallDelta, BounceBallOther, BounceBallReport, BounceBallSupport, DActor, DBaseActor, DaEnBounceBall};

/// The float 1.0: the base of the per-side weight and the dead-copy height offset.
const ONE: usize = 0x80B2_BB7C;
/// The float 2.0: the per-side step of the weight.
const TWO: usize = 0x80B2_BBC0;
/// The float 0.8: the contact-weight scale of the Carry entry.
const WEIGHT_SCALE: usize = 0x80B2_BB48;
/// The float 1.0 written to the speed y word.
const SPEED_Y: usize = 0x80B2_BB4C;
/// The float -6.0 written to the speed target y word.
const SPEED_TARGET_Y: usize = 0x80B2_BBC4;
/// The float 0.15, negated into the gravity word.
const GRAVITY_MAGNITUDE: usize = 0x80B2_BB5C;
/// The float 0.0: the in-front compare threshold and the minimum dy in the push.
const ZERO: usize = 0x80B2_BB78;
/// The six-word support object registered by register_bounce_ball_states.
const SUPPORT_OBJECT: usize = 0x80B6_FEA4;
/// Vtable installed in the support object at 0x80B6FEA4.
const SUPPORT_VTABLE: usize = 0x80B3_BD48;
/// Descriptor word installed at +0x00 of the 0x76-byte support element.
const SUPPORT_DESCRIPTOR: usize = 0x80B3_BD54;
/// Fixed-capacity container of six support elements (element size 0x28).
const SUPPORT_CONTAINER: usize = 0x80B6_FED0;
/// Module data at `0x8082_C47C`.
const WORD_8082C47C: u32 = 0x8082_C47C;
/// Module data at `0x8042_9D5C`.
const DATA_80429D60: usize = 0x8042_9D60;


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
pub unsafe fn da_en_bounce_ball_initialize_state_move(this: usize) {
    let ball = DaEnBounceBall::at(this);
    let spawn = crate::game::layouts::FBase::at(this as usize).params();
    let side = (spawn >> 0x1C) & 1;
    crate::game::layouts::DActor::at(this as usize).set_facing(side as u8);

    // observed: the export folds the u32 side into `f32` before the product.
    let weight = (read_f32(crate::platform::rel(ONE)) - read_f32(crate::platform::rel(TWO)) * side as f32)
        * read_f32(crate::platform::rel(WEIGHT_SCALE));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(weight);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(SPEED_Y))));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(SPEED_TARGET_Y))));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-read_f32(crate::platform::rel(GRAVITY_MAGNITUDE)));

    let id = call1(vmethod(this, VPTR, 0x2A4), this as u32);
    ball.set_unk_6d4(id as u16);

    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    // observed: `mr r3,r31` - the slot takes `this`.
    let height = call1_ret_f64(platform::read_u32(vtable + 0x28C) as usize, this as u32) as f32;
    let sign = platform::read_u8(DAT_8042C1A0 + side as usize) as i8 as i32;
    ball.set_unk_6d8(height);
    ball.set_unk_6b4(0);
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
    platform::write_u32(crate::platform::rel(0x80B6_FEB4), crate::platform::rel(SUPPORT_OBJECT as u32));
    platform::write_u32(crate::platform::rel(0x80B6_FEB8), 0);
    platform::write_u32(crate::platform::rel(0x80B6_FEBC), 0);
    platform::write_u32(crate::platform::rel(SUPPORT_OBJECT), crate::platform::rel(SUPPORT_VTABLE as u32));
    call3(
        crate::platform::rel(STATE_PUSH),
        crate::platform::rel(SUPPORT_OBJECT as u32),
        crate::platform::rel(CB_BOUNCE_BALL) as u32,
        crate::platform::rel(0x80B6_FE98),
    );

    call5(
        CONSTRUCT_ARRAY,
        crate::platform::rel(SUPPORT_CONTAINER as u32),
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
pub unsafe fn bounce_ball_support_destruct_and_free_80a2cde0(object: usize, mode: i32) -> usize {
    let support = BounceBallSupport::at(object);
    if object != 0 {
        call2(W123_FN_802BE7C0, support.member_sub_addr(), 0xFFFF_FFFF);
        call2(W123_FN_802BE7C0, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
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
pub unsafe fn bounce_ball_support_construct_80a2ce50(object: usize) -> usize {
    let support = BounceBallSupport::at(object);
    support.set_unk_4(0);
    support.set_unk_8(0);
    platform::write_u32(object, crate::platform::rel(SUPPORT_DESCRIPTOR as u32));
    call1(W123_FN_800E8340, support.member_sub_addr());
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
pub unsafe fn bounce_ball_teardown_802be7c0_and_free_80a2cea0(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(W123_FN_802BE7C0, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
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
pub unsafe fn release_object_and_free_80a2cf80(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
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
pub unsafe fn get_word_80a2cfe0() -> u32 {
    crate::platform::rel(WORD_8082C47C)
}

/// Walks the `+0x30` owner chain of the support object.
///
/// Five unrolled steps invoke the `+0x0C` slot of `owner = *(object + 0x30)`;
/// when all five report zero the function re-enters on the fifth owner, the
/// same shape as [`s_f_state_virtual_id_da_en_bomhei_super_id`].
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
pub unsafe fn s_f_state_virtual_id_da_en_bounce_ball_super_id(object: usize) -> usize {
    let mut current = object;
    let mut step = 0;
    while step < 5 {
        let owner = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(owner) as usize;
        // inferred: the +0xC slot takes the owner in r3.
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        step += 1;
        if step == 5 {
            // observed: the export re-enters on the fifth owner itself.
            return platform::in_frame(crate::platform::rel(0x80A2_D0D0u32), || s_f_state_virtual_id_da_en_bounce_ball_super_id(owner));
        }
        current = owner;
    }
    current
}

/// Compares the support object's `:`-suffixed name with a candidate.
///
/// Both strings are trimmed at their first `:`, the object name comes from its
/// `+0x20` slot, and the suffixes are compared with `0x802E1AB4`. Same shape as
/// [`s_f_state_id_da_en_bomhei_is_same_name`] and [`s_f_state_id_da_en_bubble_is_same_name`].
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
pub unsafe fn s_f_state_id_da_en_bounce_ball_is_same_name(object: usize, name: usize) -> u32 {
    let mut candidate = name;
    let found = call2(STRRCHR, name as u32, 0x3A) as usize;
    if found != 0 {
        candidate = found + 1;
    }
    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_suffix = call2(STRRCHR, own_name as u32, 0x3A) as usize;
    // observed: the export adds 1 unconditionally, even when the search failed.
    let result = call2(STRCMP, (own_suffix + 1) as u32, candidate as u32);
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
pub unsafe fn s_f_state_id_da_en_bounce_ball_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second state destroying-destructor trampoline; byte-identical to
/// [`s_f_state_id_da_en_bounce_ball_execute_state`].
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
pub unsafe fn s_f_state_id_da_en_bounce_ball_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Reports the touch of a player whose state byte is `1`.
///
/// `0x38C` (on the other actor) must be `1`; then `0x806B4ED0(this, 1)` runs and
/// the class slot `+0x29C` is read when the other actor's `+0x1090` kind is
/// `3`, otherwise `+0x298`. Both slots return a `double` that the export
/// truncates to `f32` before the damage report. The report goes through the
/// other actor's `+0x3FC` slot with `(value, other+0xE8, other, 1,
/// 0x806B4F40(this), 0)`, and the actor's own `+0x2B8` slot closes the step.
///
/// # Original
/// - Ghidra: `FUN_80a2bae0` at `0x80A2BAE0` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2bae0_FUN_80a2bae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: `daEnBomhei_c` actor with the vtable at `+0x60`.
/// - `other`: the touching actor (`+0x38C` state byte, `+0x1090` kind,
///   `+0xE8` weight, vtable at `+0x60`).
///
/// # Side effects
/// Emits a damage report and two virtual calls.
///
/// # Safety
/// Both actors' vtables and the `+0x3FC`/`+0x2B8` slots must be valid.
///
/// # Confidence
/// medium - every call, slot and store is literal; the role of the two `0x298`
/// / `0x29C` getters and of `0x806B4ED0`/`0x806B4F40` is inferred.
pub unsafe fn bounce_ball_report_touch_to_other_80a2bae0(this: usize, other: usize) {
    let other_act = DActor::at(other);
    let other_body = DBaseActor::at(other);
    let other_obj = BounceBallOther::at(other);
    if other_act.kind() != 1 {
        return;
    }
    call2(crate::platform::rel(W92_FN_806B4ED0), this as u32, 1);

    let vtable = platform::read_u32(this + VPTR) as usize;
    let slot = if other_obj.variant() == 3 {
        0x29C
    } else {
        0x298
    };
    // observed: `mr r3,r31` - the slot takes `this`.
    let value = call1_ret_f64(platform::read_u32(vtable + slot) as usize, this as u32) as f32;
    let weight = other_body.speed().x();
    let tag = call1(crate::platform::rel(W92_FN_806B4F40), this as u32);

    let report = platform::read_u32(other + VPTR) as usize;
    let report_obj = BounceBallReport::at(report as usize);
    w90_call6_f64x2(
        report_obj.unk_3fc() as usize,
        value as f64,
        weight as f64,
        other as u32,
        1,
        tag,
        0,
    );

    call1(vmethod(this, VPTR, 0x2B8), this as u32);
}

/// Contact dispatcher for the two modes the actor reacts to.
///
/// Mode `1` (the other actor's `+0x38C`) calls `0x806B4ED0(this, 1)` and then
/// the contact walker `0x80A2BC50` with a third argument derived from the
/// relative x position: `1` when `this+0xAC` does not exceed `other+0xAC`
/// (`// observed:` the export computes it with a `countLeadingZeros` of the
/// `0.0 < dx` compare). Mode `3` raises the one-shot flag through
/// [`bounce_ball_latch_one_shot_80a2c210`].
///
/// # Original
/// - Ghidra: `FUN_80a2bbc0` at `0x80A2BBC0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2bbc0_FUN_80a2bbc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position at `+0xAC`.
/// - `other`: the touching actor with the state byte `+0x38C`.
///
/// # Side effects
/// May run the whole contact walker `0x80A2BC50`.
///
/// # Safety
/// Both actors must be live; the walker's contract is unknown.
///
/// # Confidence
/// medium - the two branches and the derived flag are literal; the walker
/// `0x80A2BC50` is untranslated (damaged export) and its role is inferred.
pub unsafe fn bounce_ball_contact_dispatch_by_kind_80a2bbc0(this: usize, other: usize) {
    let body = DBaseActor::at(this);
    let other_act = DActor::at(other);
    let other_body = DBaseActor::at(other);
    let mode = other_act.kind();
    if mode == 1 {
        call2(crate::platform::rel(W92_FN_806B4ED0), this as u32, 1);
        let forward = body.pos().x() - other_body.pos().x();
        let behind = if read_f32(crate::platform::rel(ZERO)) < forward {
            0
        } else {
            1
        };
        call3(crate::platform::rel(W92_FN_80A2BC50), this as u32, other as u32, behind);
    } else if mode == 3 {
        bounce_ball_latch_one_shot_80a2c210(this, 1);
    }
}

/// Raises position sound `0x537`.
///
/// Copies the `+0xAC` position with `0x8006A4B0` and hands it to the sound
/// manager `0x80429D5C` through `0x80198C30` with id `0x537`.
///
/// # Original
/// - Ghidra: `FUN_80a2c100` at `0x80A2C100` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c100_FUN_80a2c100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position at `+0xAC`.
///
/// # Side effects
/// Requests one positional sound.
///
/// # Safety
/// The sound manager must be initialised.
///
/// # Confidence
/// high - the id, the position copy and the four-argument call are literal.
pub unsafe fn bounce_ball_play_sound_0x537_80a2c100(this: usize) {
    let body = DBaseActor::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DATA_80429D60),
        0x537,
        point.as_ptr() as u32,
        0,
    );
}

/// Raises position sound `0x538`, the first of the pair.
///
/// Identical to [`bounce_ball_play_sound_0x537_80a2c100`] with id `0x538`.
///
/// # Original
/// - Ghidra: `FUN_80a2c150` at `0x80A2C150` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c150_FUN_80a2c150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position at `+0xAC`.
///
/// # Side effects
/// Requests one positional sound.
///
/// # Safety
/// The sound manager must be initialised.
///
/// # Confidence
/// high - same literal sequence as [`bounce_ball_play_sound_0x537_80a2c100`], id `0x538`.
pub unsafe fn bounce_ball_play_sound_0x538_80a2c150(this: usize) {
    let body = DBaseActor::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DATA_80429D60),
        0x538,
        point.as_ptr() as u32,
        0,
    );
}

/// Raises position sound `0x538`, the second copy.
///
/// The export is byte-identical to [`bounce_ball_play_sound_0x538_80a2c150`]; the two bodies exist because
/// the original has two distinct call sites.
///
/// # Original
/// - Ghidra: `FUN_80a2c1a0` at `0x80A2C1A0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c1a0_FUN_80a2c1a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the position at `+0xAC`.
///
/// # Side effects
/// Requests one positional sound.
///
/// # Safety
/// The sound manager must be initialised.
///
/// # Confidence
/// high - between this body and [`bounce_ball_play_sound_0x538_80a2c150`] only the call site differs.
pub unsafe fn bounce_ball_play_sound_0x538_80a2c1a0(this: usize) {
    let body = DBaseActor::at(this);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(DATA_80429D60),
        0x538,
        point.as_ptr() as u32,
        0,
    );
}

/// Latches the one-shot flag at `+0x6F7` and stores its word at `+0x6F8`.
///
/// # Original
/// - Ghidra: `FUN_80a2c210` at `0x80A2C210` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c210_FUN_80a2c210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor with the flag byte `+0x6F7`.
/// - `value`: word stored at `+0x6F8`.
///
/// # Safety
/// `this` must point at a live actor.
///
/// # Confidence
/// high - both stores are the whole body.
pub unsafe fn bounce_ball_latch_one_shot_80a2c210(this: usize, value: u32) {
    let ball = DaEnBounceBall::at(this);
    ball.set_one_shot(1);
    ball.set_one_shot_value(value);
}

/// Two-actor push/bounce effect.
///
/// # Original
/// - Ghidra: `FUN_80a2bc50` at `0x80A2BC50` (456 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a2bc50_FUN_80a2bc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the pushing actor; `+0x6C4` is its floor height and `+0x60` the
///   class vtable carrying the `+0x294`/`+0x298`/`+0x29C`/`+0x2A0`/`+0x2B8`
///   slots.
/// - `other`: the contacted actor; `+0x38C` is its class byte, `+0x1090` its
///   variant and `+0x60` its vtable (`+0x3FC` receive slot).
///
/// # Side effects
/// Pushes this actor, normalises the horizontal delta into a `Vector3`,
/// applies the `+0x2A0` height scale and the `+0x294` speed scale, clamps the
/// height to the `+0x29C`/`+0x298` limit and hands `(f1 = height, f2 = delta x)`
/// to the contacted actor's `+0x3FC` slot with `r4 = 1`, `r5 = 0x806B4F40`,
/// `r6 = 0`.
///
/// # Safety
/// Both actors and both vtables must be live.
///
/// # Confidence
/// high - both constants are in-REL, every call argument is literal, and the
/// two dead `Vector3` copies are reproduced because they are part of the body.
pub unsafe fn bounce_ball_bounce_other_actor_80a2bc50(this: usize, other: usize) {
    let ball = DaEnBounceBall::at(this);
    let body = DBaseActor::at(this);
    let other_act = DActor::at(other);
    let other_body = DBaseActor::at(other);
    let other_obj = BounceBallOther::at(other);
    if other_act.kind() != 1 {
        return;
    }

    call2(crate::platform::rel(W130_FN_806B4ED0), this as u32, 0);

    let dx = other_body.pos().x() - body.pos().x();
    let dy = other_body.pos().y() - body.pos().y();
    let mut delta = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = delta.as_mut_ptr() as usize;
    let delta_v = BounceBallDelta::at(base as usize);
    write_f32(base, dx);
    let zero = read_f32(crate::platform::rel(ZERO));
    delta_v.set_y(if dy > zero { dy } else { zero });
    delta_v.set_z(zero);
    call1(M_VEC3_NORMALIZE, base as u32);

    // 0x80A2BCE0: the height term uses the `+0x2A0` scale and the floor.
    let floor = ball.floor_y();
    let height_scale = call1_ret_f32(
        vmethod(this, VPTR, 0x2A0),
        this as u32,
    );
    delta_v.set_y(delta_v.y() + height_scale * (other_body.pos().y() - floor));

    // 0x80A2BD0C: the `+0x294` scale applies to all three words.
    let speed = call1_ret_f32(
        platform::read_u32(platform::read_u32(this + VPTR) as usize + 0x294) as usize,
        this as u32,
    );
    write_f32(base, read_f32(base) * speed);
    delta_v.set_y(delta_v.y() * speed);
    delta_v.set_z(delta_v.z() * speed);

    // 0x80A2BD3C: two dead copies of the contacted actor's position.
    let mut dead = crate::platform::GuestLocal::new( [0u32; 6]);
    let dead_base = dead.as_mut_ptr() as usize;
    let dead_v = BounceBallDeadPos::at(dead_base as usize);
    dead_v.set_b_x(other_body.pos().x());
    dead_v.set_b_z(other_body.pos().z());
    dead_v.set_b_y(other_body.pos().y() + read_f32(crate::platform::rel(ONE)));
    dead_v.set_a_y(other_body.pos().y() + read_f32(crate::platform::rel(ONE)));
    dead_v.set_a_z(other_body.pos().z());
    write_f32(dead_base, other_body.pos().x() + read_f32(base));

    // 0x80A2BD70: the height limit depends on the contacted variant.
    let vtable = platform::read_u32(this + VPTR) as usize;
    let limit = if other_obj.variant() == 3 {
        call1_ret_f32(
            platform::read_u32(vtable + 0x29C) as usize,
            this as u32,
        )
    } else {
        call1_ret_f32(
            platform::read_u32(vtable + 0x298) as usize,
            this as u32,
        )
    };
    let mut height = delta_v.y();
    if height > limit {
        height = limit;
    }
    delta_v.set_y(height);

    // 0x80A2BDC4: report the push to the contacted actor.
    let _ = call1(
        platform::read_u32(platform::read_u32(this + VPTR) as usize + 0x2B8) as usize,
        this as u32,
    );
    let value = call1(crate::platform::rel(W130_FN_806B4F40), this as u32);
    let _ = call6_f64x2(
        vmethod(other, VPTR, 0x3FC),
        height as f64,
        read_f32(base) as f64,
        other as u32,
        1,
        value,
        0,
    );
}

/// Truncated square of the `+0xE8` word, negated and sign-extended.
///
/// # Original
/// - Ghidra: `FUN_80a2c2a0` at `0x80A2C2A0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a2c2a0_FUN_80a2c2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the bounce-ball actor; `+0xE8` holds an `f32` (a raw yaw word).
///
/// # Returns
/// `(i32)(i16)(-(i32)trunc(x * x))` with `x = *(f32*)(this + 0xE8)`.
///
/// # Side effects
/// None; the body is a leaf with no calls and no stores.
///
/// # Safety
/// `this + 0xE8` must be readable.
///
/// # Confidence
/// high - all nineteen words are decoded from the ELF. The `0x80A2C2A4..`
/// `..0x80A2C2C8` block converts the literal `4096` through the `2^52` idiom
/// and nothing reads it (Ghidra folds it into the `4.5e15 - DAT_80b2bbb8`
/// factor, which is why waves 92/123 thought the yaw scale was unrecoverable).
pub unsafe fn bounce_ball_negated_truncated_square_speed_x_80a2c2a0(this: usize) -> i32 {
    let body = DBaseActor::at(this);
    let x = body.speed().x();
    let product = x * x;
    // observed: `fctiwz` truncates toward zero and returns 0x8000_0000 for NaN
    // and for anything outside the signed 32-bit range.
    let truncated = if product.is_nan() || product >= 2_147_483_648.0 {
        i32::MIN
    } else {
        product as i32
    };
    // observed: `neg r0,r0` then `extsh r3,r0` - negate first, then keep the low
    // halfword, so i32::MIN also yields 0.
    (truncated.wrapping_neg() as i16) as i32
}
