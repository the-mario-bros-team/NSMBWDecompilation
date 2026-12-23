//! `daEnBlockAngle_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a1e100Target};
use crate::game::layouts::{ActUnk80a1e100};
use crate::game::enemies::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DActorMultiState};
use crate::game::layouts::{DaEnBlockAngle};
use crate::game::layouts::{DaEnBlockAngleFound, DaEnBlockAngleSecond};


/// Resolves and captures the follow target, then enters the "left ground"
/// state.
///
/// # Original
/// - Ghidra: `FUN_80a1edf0` at `0x80A1EDF0` (100 bytes)
/// - Symbol: `daEnBlockAngle_c::executeState_SearchID()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1edf0_FUN_80a1edf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower actor.
///
/// # Side effects
/// When [`find_side_actor_80a1e7e0`] finds a target, writes the capture through
/// [`capture_target_angles_80a1e880`], runs the untranslated `0x80A1E990` placement step and
/// dispatches the `+0xD4` class slot with `0x80B6F718`.
///
/// # Safety
/// The found target and the actor's class vtable must be live.
///
/// # Confidence
/// medium - the gate, the call order and the state token are literal; the
/// argument of the zero-argument `0x80A1E990` call is the still-live `r3`.
pub unsafe fn execute_state_search_id_80a1edf0(this: usize) {
    let target = crate::platform::in_frame(crate::platform::rel(0x80A1_E7E0u32), || find_side_actor_80a1e7e0(this));
    if target == 0 {
        return;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A1_E880u32), || capture_target_angles_80a1e880(this, target as usize));
    // unknown: `0x80A1E990` (560 bytes) consumes a GQR3 quantiser and stays
    // untranslated; only its receiver is provable.
    call1(crate::platform::rel(W133_FN_80A1E990), this as u32);
    w130_state_call(this, crate::platform::rel(W133_TOKEN_80B6F718));
}

/// Runs the frame handler when there is no target or the tracked flag is clear. With
/// the tracked flag set, it runs only while the captured angle is a cardinal direction.
///
/// # Original
/// - Ghidra: `FUN_80a1ee80` at `0x80A1EE80` (144 bytes)
/// - Symbol: `daEnBlockAngle_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ee80_FUN_80a1ee80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower; `+0x71C` the captured target word, `+0x714` the
///   tracked flag, `+0x710`/`+0x712` the captured and current angles.
///
/// # Side effects
/// Calls [`run_block_angle_frame_80a1e2a0`] when there is no target, when the tracked flag is
/// clear, or when the captured and current angles agree and are cardinal; the
/// function returns before the final validator when the angles disagree.
///
/// # Safety
/// The actor's state holder must be live (the callee dereferences it).
///
/// # Confidence
/// high - the three-arm gate, the four cardinal values (`0`, `0x4000`,
/// `0xC000`, `0x8000`) and the early return are literal.
pub unsafe fn execute_state_wait_80a1ee80(this: usize) {
    if DaEnBlockAngle::at(this).target_id() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || run_block_angle_frame_80a1e2a0(this));
    } else if DaEnBlockAngle::at(this).found_kind() == 1 {
        let captured = DaEnBlockAngle::at(this).tracked_angle();
        if DaEnBlockAngle::at(this).target_angle() != captured {
            return;
        }
        if captured == 0 || captured == 0x4000 || captured == 0xC000 || captured == 0x8000 {
            crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || run_block_angle_frame_80a1e2a0(this));
        }
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || run_block_angle_frame_80a1e2a0(this));
    }
    call1(W133_FN_80021780, this as u32);
}

/// Unconditional wrapper that runs the frame handler and the post-step
/// validator.
///
/// # Original
/// - Ghidra: `FUN_80a1ef30` at `0x80A1EF30` (52 bytes)
/// - Symbol: `daEnBlockAngle_c::executeState_NonMoveWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ef30_FUN_80a1ef30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor, forwarded unchanged as `r3` to both calls.
///
/// # Side effects
/// Everything [`run_block_angle_frame_80a1e2a0`] and `0x80021780` do.
///
/// # Safety
/// The same requirements as [`run_block_angle_frame_80a1e2a0`].
///
/// # Confidence
/// high - the two calls and the unchanged `r3` are literal.
pub unsafe fn execute_state_non_move_wait(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x80A1_E2A0u32), || run_block_angle_frame_80a1e2a0(this));
    call1(W133_FN_80021780, this as u32);
}


/// Releases a resource object and, when the count is positive, frees its
/// buffer.
///
/// # Original
/// - Ghidra: `FUN_80a1f390` at `0x80A1F390` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f390_FUN_80a1f390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object pointer; a null pointer skips both calls.
/// - `count`: when positive, the buffer is freed through `0x802B9280`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` always runs when the pointer is non-null; the free
/// only runs when `count > 0` (the comma in the export makes the release
/// unconditional).
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the null gate, the comma-separated release and the count test are
/// literal.
pub unsafe fn fn_80a1f390(this: u32, count: i32) -> u32 {
    if this != 0 {
        call2(W133_FN_8015F800, this, 0);
        if count > 0 {
            call1(W133_FN_802B9280, this);
        }
    }
    this
}

// --- 133b.8 `0x80A1F4B0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1f4b0` at `0x80A1F4B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f4b0_FUN_80a1f4b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a1f4b0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 133b.9 `0x80A1F4E0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1f4e0` at `0x80A1F4E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f4e0_FUN_80a1f4e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80a1f4e0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Advances the `+0x70C` state from `10` once the object query reports `2` or
/// `3`.
///
/// # Original
/// - Ghidra: `FUN_80a1e170` at `0x80A1E170` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e170_FUN_80a1e170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x70C` is the sub-state, `+0x6EC` the object slot
///   passed to the query.
///
/// # Returns
/// `1` when the state is not `10`, and `1`/`0` inside state `10` depending on
/// whether the query returned `2` or `3`.
///
/// # Side effects
/// Writes `0x10` (query result `3`) or `1` (query result `2`) to `+0x70C`.
///
/// # Safety
/// The manager at `0x8042A0D0` must be initialised.
///
/// # Confidence
/// high - the `10` gate, the `result - 2 < 2` range test and both state writes
/// are literal.
pub unsafe fn advance_block_angle_state_80a1e170(this: usize) -> u32 {
    if DaEnBlockAngle::at(this).sub_state() != 10 {
        return 1;
    }
    let result = call4(
        W133_FN_800E76A0,
        platform::read_u32(W133_PTR_8042A0D0),
        (this + 0x6EC) as u32,
        0,
        0,
    );
    // observed: `iVar1 - 2U < 2` accepts only 2 and 3.
    if result.wrapping_sub(2) < 2 {
        DaEnBlockAngle::at(this).set_sub_state(if result == 3 { 0x10 } else { 1 });
        1
    } else {
        0
    }
}

/// Reports whether the `+0x67D` latch is set and, if so, emits the landing
/// effect and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a1e200` at `0x80A1E200` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e200_FUN_80a1e200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x67D` is the latch, `+0x67E` a direction byte,
///   `+0xAC..+0xB4` the position, `+0x534` the collision block.
///
/// # Returns
/// `1` when the latch is set, else `0`.
///
/// # Side effects
/// When latched, emits a 12-byte effect record through `0x80088030`, refreshes
/// `+0x534` and calls `0x80064D10(this, 1)`.
///
/// # Safety
/// The effect system at `0x80429E18` must be live.
///
/// # Confidence
/// medium - the latch, the record layout and all three calls are literal; the
/// direction byte at `+0x67E` and the trailing zero bytes are typed by their
/// positions only.
pub unsafe fn check_landing_latch_80a1e200(this: usize) -> u32 {
    let latched = DaEnBlockAngle::at(this).landing_latch() != 0;
    if latched {
        // observed: {x, y, byte +0x67E, 0, 0} as three words.
        let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
        record[0] = (DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(W133_DAT_80B2B6DC))).to_bits();
        record[1] = (read_f32(crate::platform::rel(W133_DAT_80B2B6DC)) + DBaseActor::at(this).pos().y()).to_bits();
        record[2] = (DaEnBlockAngle::at(this).unk_67e() as u32) << 24;

        call3(
            W133_FN_80088030,
            platform::read_u32(W133_PTR_80429E18),
            record.as_mut_ptr() as u32,
            0,
        );
        call1(W133_FN_8007F950, (this + 0x534) as u32);
        call2(W133_FN_80064D10, this as u32, 1);
    }
    latched as u32
}

/// Main frame handler of the `0x80A1E000` actor: controller-mode transitions,
/// pad state machine and the impact record.
///
/// # Original
/// - Ghidra: `FUN_80a1e2a0` at `0x80A1E2A0` (716 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e2a0_FUN_80a1e2a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the state holder, `+0x704`/`+0x70C` the two
///   state words, `+0x60C` the pad flag word, `+0x68D`/`+0x694` the mode bytes,
///   `+0x6EC`/`+0x708` the effect-row arguments.
///
/// # Side effects
/// Returns early when [`check_landing_latch_80a1e200`] fires or both state queries are zero.
/// Otherwise it may emit the impact record and retire the actor, always rises
/// `+0xB4` by `1.0`, dispatches the `+0xD4` class slot for controller modes 1
/// and 2, copies `+0x694` to `+0x38D`, runs [`advance_block_angle_state_80a1e170`], dispatches the
/// effect row and finally submits a 24-byte position record.
///
/// # Safety
/// The `+0x394` holder, the actor's class vtable and both external managers
/// must be live.
///
/// # Confidence
/// medium - every branch, store and argument is literal; the state-word and
/// record-field roles are inferred from the values compared and written.
pub unsafe fn run_block_angle_frame_80a1e2a0(this: usize) {
    if platform::in_frame(crate::platform::rel(0x80A1_E200u32), || check_landing_latch_80a1e200(this)) != 0 {
        return;
    }

    let holder = this + DActorMultiState::OFFSET_STATE_MGR;
    let object = w133_vt0_ret(holder, 0x28) as usize;
    if w133_vt1_ret(object, 0x14, crate::platform::rel(W133_TOKEN_80B6F718)) == 0 {
        let object = w133_vt0_ret(holder, 0x28) as usize;
        if w133_vt1_ret(object, 0x14, crate::platform::rel(W133_TOKEN_80B6F758)) == 0 {
            return;
        }
    }

    let mode = call1(W133_FN_800212C0, this as u32) as u8;
    if mode == 0 {
        return;
    }

    if DaEnBlockAngle::at(this).unk_704() == 2 && DaEnBlockAngle::at(this).sub_state() == 0 {
        if (DaEnBlockAngle::at(this).unk_60c() & 8) != 0 || mode == 3 {
            // observed: {x, y, +0x68D, 1, 1, +0x694, u16 0} = 14 bytes; the y addend is
            // 0x80B2B6E4 (16.0), not 0x80B2B6DC (8.0).
            let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
            record[0] = (DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(W133_DAT_80B2B6DC))).to_bits();
            record[1] = (read_f32(crate::platform::rel(0x80B2_B6E4)) + DBaseActor::at(this).pos().y()).to_bits();
            record[2] = ((DaEnBlockAngle::at(this).unk_68d() as u32) << 24)
                | (1u32 << 16)
                | (1u32 << 8)
                | DaEnBlockAngle::at(this).unk_694() as u8 as u32;

            call2(
                W133_FN_80087F40,
                platform::read_u32(W133_PTR_80429E18),
                record.as_mut_ptr() as u32,
            );
            let player_byte = platform::read_u8(
                platform::read_u32(W133_PTR_8042A1C8) as usize + 0x120E,
            ) as u32;
            call5(
                W133_FN_800D0470,
                platform::read_u32(W133_PTR_80429FC8),
                (this + 0x6EC) as u32,
                player_byte,
                3,
                DaEnBlockAngle::at(this).unk_708(),
            );
            call1(W133_FN_8007F950, (this + 0x534) as u32);
            call2(W133_FN_80064D10, this as u32, 1);
            return;
        }
        DaEnBlockAngle::at(this).set_sub_state(0x11);
    }

    ActUnk80a1e100::at(this).set_unk_b4(DBaseActor::at(this).pos().z() + read_f32(crate::platform::rel(W133_DAT_80B2B6D4)));

    if mode == 1 {
        w130_state_call(this, W133_WORD_80352AF4 as u32);
        DaEnBlockAngle::at(this).set_unk_68a(2);
        DaEnBlockAngle::at(this).set_unk_689(0);
    } else if mode == 2 {
        w130_state_call(this, W133_WORD_80352B34 as u32);
        DaEnBlockAngle::at(this).set_unk_68a(1);
        DaEnBlockAngle::at(this).set_unk_689(1);
    }

    platform::write_u8(this + DActor::OFFSET_OWNER_PLAYER, DaEnBlockAngle::at(this).unk_694() as u8);

    let mut dispatched = platform::in_frame(crate::platform::rel(0x80A1_E170u32), || advance_block_angle_state_80a1e170(this)) != 0;
    if DaEnBlockAngle::at(this).unk_704() == 2 && DaEnBlockAngle::at(this).sub_state() == 0x11 {
        dispatched = false;
    }
    if dispatched {
        let player_byte =
            platform::read_u8(platform::read_u32(W133_PTR_8042A1C8) as usize + 0x120E) as u32;
        call5(
            W133_FN_800D0470,
            platform::read_u32(W133_PTR_80429FC8),
            (this + 0x6EC) as u32,
            player_byte,
            0,
            DaEnBlockAngle::at(this).unk_708(),
        );
    }

    let _ = platform::in_frame(0x8002_2100u32, || crate::ui::hud::advance_transition_record_state_80022100(
        this as u32,
        this + DaEnBlockAngle::OFFSET_SUB_STATE,
        (DaEnBlockAngle::at(this).unk_694()) as i32 as u32,
    ));

    // observed 0x80A1E534..4C: byte +0x694 at +0xC, the whole `[+0x70C]` word at
    // +0x10, then three zero bytes at +0x14..16 (24-byte record).
    let state = DaEnBlockAngle::at(this).sub_state();
    let mut record = crate::platform::GuestLocal::new( [0u32; 6]);
    record[0] = DBaseActor::at(this).pos().x().to_bits();
    record[1] = DBaseActor::at(this).pos().y().to_bits();
    record[2] = DBaseActor::at(this).pos().z().to_bits();
    record[3] = (DaEnBlockAngle::at(this).unk_694() as u8 as u32) << 24;
    record[4] = state;
    call2(W133_FN_80022600, this as u32, record.as_mut_ptr() as u32);
}

/// Finds the first actor of kind `0x1A3` or `0x1A4` in list order whose side byte
/// `+0x728`.
///
/// # Original
/// - Ghidra: `FUN_80a1e7e0` at `0x80A1E7E0` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e7e0_FUN_80a1e7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the searcher; `+0x728` is the wanted side byte, `+0x714` records
///   which kind matched.
///
/// # Returns
/// The matching actor pointer, or `0` when neither kind has one.
///
/// # Side effects
/// Writes `0` to `+0x714` for a `0x1A3` match and `1` for a `0x1A4` match.
///
/// # Safety
/// The actor lists behind `0x80162D50` must be walkable.
///
/// # Confidence
/// high - both iterator loops, the two compared offsets (`+0x39C` and
/// `+0x3E2`) and the two flag writes are literal.
pub unsafe fn find_side_actor_80a1e7e0(this: usize) -> u32 {
    let wanted = DaEnBlockAngle::at(this).wanted_side();
    let mut found = 0u32;
    loop {
        found = call2(W133_FN_80162D50, 0x1A3, found);
        if found == 0 {
            let mut second = 0u32;
            loop {
                second = call2(W133_FN_80162D50, 0x1A4, second);
                if second == 0 {
                    return 0;
                }
                if wanted == DaEnBlockAngleSecond::at(second as usize).unk_3e2() {
                    break;
                }
            }
            DaEnBlockAngle::at(this).set_found_kind(1);
            return second;
        }
        if wanted == DaEnBlockAngleFound::at(found as usize).unk_39c() {
            break;
        }
    }
    DaEnBlockAngle::at(this).set_found_kind(0);
    found
}

/// Captures a target actor's position and derives the distance, yaw and pitch
/// used by the follow state.
///
/// # Original
/// - Ghidra: `FUN_80a1e880` at `0x80A1E880` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e880_FUN_80a1e880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the follower; `+0x71C` receives the target word, `+0x714` selects
///   the tracked or the raw arm, `+0x720`/`+0x724`/`+0x726`/`+0x710` are the
///   derived distance, pitch, yaw and target angle, `+0x6F8`/`+0x6FC` the raw
///   x/y offsets.
/// - `target`: the actor returned by [`find_side_actor_80a1e7e0`]; `+0xAC`/`+0xB0` its
///   position, `+0x104` its angle.
///
/// # Side effects
/// Writes the target word and either the tracked triple or the two raw
/// offsets; `0x807073D0` is called twice and `0x80237ED0` once.
///
/// # Safety
/// The target actor must be live and the follower's own position query must
/// succeed.
///
/// # Confidence
/// medium - the sibling `0x80A428B0` has the identical shape and every store is
/// literal, but the roles of `0x802BE470`/`0x80237ED0`/`0x807073D0` are
/// inferred from their use.
pub unsafe fn capture_target_angles_80a1e880(this: usize, target: usize) {
    DaEnBlockAngle::at(this).set_target_id(ActUnk80a1e100Target::at(target).unk_0());

    let target_x = DBaseActor::at(target).pos().x();
    let target_y = DBaseActor::at(target).pos().y();
    // observed: the `+0xB4` word is copied into the dead local vector only.
    let _target_z = DBaseActor::at(target).pos().z().to_bits();

    // observed 0x8006CED0: it stores three floats at `+0/+4/+8`, and the call sites
    // put the target triple 12 bytes past the destination.
    let mut own = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(W133_FN_8006CED0, own.as_mut_ptr() as u32, this as u32);

    if DaEnBlockAngle::at(this).found_kind() == 1 {
        let dy = target_y - own[1];
        let dx = target_x - own[0];

        let distance = call1_f64_ret_f32(W133_FN_802BE470, (dx * dx + dy * dy) as f64);
        DaEnBlockAngle::at(this).set_radius(distance);

        // observed: the angle probe receives `(-dy, -dx)` as doubles.
        let yaw = call2_f64_f64(W133_FN_80237ED0, -(dy as f64), -(dx as f64)) as u16;
        DaEnBlockAngle::at(this).set_phase_offset((yaw) as i16);

        let correction = call1(crate::platform::rel(W133_FN_807073D0), target as u32) as u16;
        DaEnBlockAngle::at(this).set_phase_offset((yaw.wrapping_sub(correction)) as i16);

        let pitch_correction = call1(crate::platform::rel(W133_FN_807073D0), target as u32) as u16;
        let pitch = (DBaseActor::at(this).angle().z() as u16).wrapping_sub(pitch_correction);
        DaEnBlockAngle::at(this).set_z_angle_offset((pitch) as i16);

        DaEnBlockAngle::at(this).set_target_angle(DBaseActor::at(target).angle().z() as u16);
    } else {
        DaEnBlockAngle::at(this).set_offset_y(own[1] - target_y);
        DaEnBlockAngle::at(this).set_offset_x(own[0] - target_x);
    }
}

/// Seeds the `+0x698` record from the actor position and the `+0xDC` ramp value.
///
/// # Original
/// - Ghidra: `FUN_80a1e100` at `0x80A1E100` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e100_FUN_80a1e100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0xAC..+0xB4` is the position, `+0xDC` the ramp value,
///   `+0x104` the `s16` angle and `+0x698` the record.
///
/// # Side effects
/// Writes `+0x6A4/+0x6A8/+0x6AC` and `+0x6A2/+0x6B0/+0x6B4/+0x6B6`.
///
/// # Safety
/// Both `main.dol` setters must accept the object in `r3` and the floats in
/// `f1..f3`.
///
/// # Confidence
/// high - the object word sits in `r3` (`addi r3,r3,0x698`) and the three floats
/// in `f1`/`f2`/`f3`, which Ghidra prints in the wrong order; the angle negation
/// and the `extsh` truncation to `u16` are literal.
pub unsafe fn seed_block_record_80a1e100(this: usize) {
    let x = DBaseActor::at(this).pos().x() - read_f32(crate::platform::rel(W136_DAT_80B2B6DC));
    let y = -(DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(W136_DAT_80B2B6E4)));
    let z = DBaseActor::at(this).pos().z();
    let _ = call4_f64x3(
        W136_FN_800146B0,
        x as f64,
        y as f64,
        z as f64,
        (this + 0x698) as u32,
    );

    let angle = (DBaseActor::at(this).angle().z()).wrapping_neg();
    let _ = call3_f64(
        W136_FN_800146F0,
        DBaseActor::at(this).scale().x() as f64,
        (this + 0x698) as u32,
        angle as u16 as u32,
    );
}

// --- 129b.8 `0x80A1E990` aim/placement step over a `qr3` angle --------------

/// Keeps the actor on a circle around the target read from `+0x71C`.
///
/// The target position and yaw come from `0x80162D00`; `+0x714 == 1` selects
/// the single-radius mode (`+0x720`, angles `+0x724/+0x726`) and every other
/// value the two-term `+0x6F8/+0x6FC` mode with a `0x4000` yaw offset. Both
/// modes widen an `s16` angle through `qr3` (one unsigned halfword) and scale
/// it by `1/256` before `sin`/`cos`; the x write uses the cosine and the y
/// write the sine, exactly as the two table pointers in `main.dol` show.
///
/// # Original
/// - Ghidra: `FUN_80a1e990` at `0x80A1E990` (560 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1e990_FUN_80a1e990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x71C` target id, `+0x714` mode byte, `+0x720`/
///   `+0x6F8`/`+0x6FC` radii, `+0xD0`/`+0xD4`/`+0xD8` offsets,
///   `+0x618`/`+0x61C`/`+0x620` deltas.
///
/// # Side effects
/// Writes `+0x712`, `+0x104` and the three position words.
///
/// # Safety
/// The target id must resolve and `this` must be live.
///
/// # Confidence
/// high - both `qr3` sites are the `(f32)(u16)` widen pinned by
/// `docs/REL_ELF_MAPPING.md`; the sine/cosine table identities were verified
/// from `work/dol/main.elf` (`0x802F74A0` sine, `0x802F74A4` cosine).
pub unsafe fn update_orbit_position_80a1e990(this: usize) {
    let target = call1(FN_80162D00, DaEnBlockAngle::at(this).target_id()) as usize;
    if target == 0 {
        return;
    }

    let target_x = DBaseActor::at(target).pos().x();
    let target_y = DBaseActor::at(target).pos().y();
    let target_yaw = DBaseActor::at(target).angle().z();
    let unit = read_f32(crate::platform::rel(0x80B2_B6F0));

    if DaEnBlockAngle::at(this).found_kind() == 1 {
        DaEnBlockAngle::at(this).set_tracked_angle(target_yaw as u16);
        let angle = target_yaw.wrapping_add(DaEnBlockAngle::at(this).phase_offset());
        DBaseActor::at(this).angle().set_z((DaEnBlockAngle::at(this).z_angle_offset().wrapping_add(target_yaw) as u16) as i16);
        let phase = (angle as u16) as f32 * unit;
        let cosine = w147_cos16(phase);
        // `extsh r30,r0` (0x7C1E0734) makes r30 `angle` before `sth r30,0xc(r1)`:
        // the sine takes `angle` too, not the target's own yaw.
        let sine = w147_sin16(phase);
        let radius = DaEnBlockAngle::at(this).radius();
        write_f32(
            this + DBaseActor::OFFSET_POS,
            ((target_x + radius * cosine) - DBaseActor::at(this).center_offset().x()) + DaEnBlockAngle::at(this).pos_delta_x(),
        );
        ActUnk80a1e100::at(this).set_unk_b0(((target_y + radius * sine) - DBaseActor::at(this).center_offset().y()) + DaEnBlockAngle::at(this).pos_delta_y());
    } else {
        let yaw = target_yaw.wrapping_add(0x4000);
        DBaseActor::at(this).angle().set_z((yaw as u16) as i16);
        let phase = (yaw as u16) as f32 * unit;
        let cosine = w147_cos16(phase);
        let sine = w147_sin16(phase);
        let k1 = DaEnBlockAngle::at(this).offset_x();
        let k2 = DaEnBlockAngle::at(this).offset_y();
        write_f32(
            this + DBaseActor::OFFSET_POS,
            ((target_x + (k1 * cosine - k2 * sine)) - DBaseActor::at(this).center_offset().x())
                + DaEnBlockAngle::at(this).pos_delta_x(),
        );
        ActUnk80a1e100::at(this).set_unk_b0(((target_y + (k1 * sine + k2 * cosine)) - DBaseActor::at(this).center_offset().y())
                + DaEnBlockAngle::at(this).pos_delta_y());
    }

    ActUnk80a1e100::at(this).set_unk_b4((DBaseActor::at(this).pos().z() - DBaseActor::at(this).center_offset().z()) + DaEnBlockAngle::at(this).pos_delta_z());
}

// --- 130b.5 `0x80A1EBC0` circle/offset position solve (`qr3`) ---------------

/// Position solver of the `+0x714/+0x71C` target-following class.
///
/// With `+0x716 == 0` the target is resolved through `0x80162D00` and the body
/// writes a point either on a circle of radius `+0x720` around it (`+0x714 == 1`,
/// angle `target.yaw + +0x726`) or on the two-term `+0x6F8/+0x6FC` basis with a
/// `0x4000` yaw offset; both target modes then subtract `16.0` from the y write.
/// With `+0x716 != 0` the same `8.0` radius is applied to the actor's own yaw.
/// Either way z is the actor's own `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80a1ebc0` at `0x80A1EBC0` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ebc0_FUN_80a1ebc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the solver's owner; `+0x714` mode byte, `+0x716` s16 self flag,
///   `+0x71C` target id, `+0x720`/`+0x6F8`/`+0x6FC` radii, `+0x726` angle offset.
/// - `out`: destination of the three `f32` coordinates.
///
/// # Side effects
/// Writes `out[0..3]` only.
///
/// # Safety
/// `out` must be writable for three floats and the target id must resolve when
/// `+0x716 == 0`.
///
/// # Confidence
/// high - the six `qr3` sites are the `(f32)(u16)` widen pinned by
/// `docs/REL_ELF_MAPPING.md`; cosine drives x and sine y, matching the verified
/// `0x80237C40`/`0x80237BD0` table identities.
pub unsafe fn compute_orbit_point_80a1ebc0(this: usize, out: *mut f32) {
    let unit = read_f32(crate::platform::rel(0x80B2_B6F0));
    if DaEnBlockAngle::at(this).unk_716() == 0 {
        let target = call1(FN_80162D00, DaEnBlockAngle::at(this).target_id()) as usize;
        if target == 0 {
            return;
        }
        let target_x = DBaseActor::at(target).pos().x();
        let target_y = DBaseActor::at(target).pos().y();
        let target_yaw = DBaseActor::at(target).angle().z();

        if DaEnBlockAngle::at(this).found_kind() == 1 {
            let angle = target_yaw.wrapping_add(DaEnBlockAngle::at(this).phase_offset());
            let phase = (angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let sine = w147_sin16(phase);
            let radius = DaEnBlockAngle::at(this).radius();
            platform::write_f32(out as usize, target_x + radius * cosine);
            platform::write_f32(out as usize + (1) * 4, target_y + radius * sine - read_f32(crate::platform::rel(0x80B2_B6E4)));
            platform::write_f32(out as usize + (2) * 4, DBaseActor::at(this).pos().z());
        } else {
            let angle = target_yaw.wrapping_add(0x4000);
            let phase = (angle as u16) as f32 * unit;
            let cosine = w147_cos16(phase);
            let sine = w147_sin16(phase);
            let k1 = DaEnBlockAngle::at(this).offset_x();
            let k2 = read_f32(crate::platform::rel(0x80B2_B6DC)) + DaEnBlockAngle::at(this).offset_y();
            // `fsubs f4,f5,f4` / `fadds f1,f2,f1` first, then the target is added.
            platform::write_f32(out as usize, target_x + (k1 * cosine - k2 * sine));
            platform::write_f32(out as usize + (1) * 4, (target_y + (k1 * sine + k2 * cosine)) - read_f32(crate::platform::rel(0x80B2_B6E4)));
            platform::write_f32(out as usize + (2) * 4, DBaseActor::at(this).pos().z());
        }
    } else {
        let angle = (ActUnk80a1e100::at(this).unk_104()) as i16;
        let phase = (angle as u16) as f32 * unit;
        let cosine = w147_cos16(phase);
        let sine = w147_sin16(phase);
        let radius = read_f32(crate::platform::rel(0x80B2_B6DC));
        platform::write_f32(out as usize, DBaseActor::at(this).pos().x() + radius * cosine);
        platform::write_f32(out as usize + (1) * 4, DBaseActor::at(this).pos().y() + radius * sine);
        platform::write_f32(out as usize + (2) * 4, DBaseActor::at(this).pos().z());
    }
}
