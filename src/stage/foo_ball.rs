//! `daFooBall_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DBg, DaFooBall};
use crate::game::bases::*;


/// Detaches from the handle and resets the `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_80688990` at `0x80688990` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688990_FUN_80688990.c`
///
/// # Arguments
/// * `actor` - live actor; handle `+0x570`, class vtable `+0x60`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `+0x570` is non-zero: dispatches virtual `+0xD4` of the class
/// vtable with the descriptor `0x8082A9B0`, then virtual `+0x1C` of the
/// interface block.
///
/// # Safety
/// `actor` must be live and both vtables valid.
///
/// # Confidence
/// medium - the slots, the guard and the descriptor are literal; the descriptor
/// is a state name whose text was not recovered.
pub unsafe fn da_foo_ball_execute_state_ready(actor: usize) {
    if DaFooBall::at(actor).unk_570() != 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_A9B0));
        vmethod0(actor + DaFooBall::OFFSET_UNK_394, 0x1C);
    }
}

/// Per-frame rise/settle step with a three-band height decision.
///
/// # Original
/// - Ghidra: `FUN_80688a40` at `0x80688A40` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688a40_FUN_80688a40.c`
///
/// # Arguments
/// * `actor` - live actor; speed `+0x560`, base height `+0x578`, value `+0xB0`,
///   band target `+0xF8`, angles `+0x102`/`+0x104`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0.005` to `+0x560`, clamps it at `0.1`, runs [`foo_ball_step_field_to_target`], the
/// generic mover `0x800955F0` and [`foo_ball_copy_position_x`], advances both angles by
/// `0x400`, and then selects a band speed at `+0xF8`: `1.5` between `+48` and
/// `+80` above `+0x578`, `0.5` at or above `+64`, and no write below `+48`;
/// at or above `+80` it instead dispatches virtual `+0xD4` with `0x8082A9F0`.
///
/// # Safety
/// `actor` must be live and the class vtable valid.
///
/// # Confidence
/// high - every constant was read from the image (`0x807C99CC` = `0.005`,
/// `0x807C99D0` = `0.1`, `0x807C99D4` = `80`, `0x807C99D8` = `48`,
/// `0x807C99DC` = `1.5`, `0x807C99E0` = `64`, `0x807C99E4` = `0.5`).
pub unsafe fn da_foo_ball_execute_state_rise(actor: usize) {
    let foo_ball = DaFooBall::at(actor);
    let base_actor = DBaseActor::at(actor);
    let limit = platform::read_f32(crate::platform::rel(0x807C_99D0));
    let speed = foo_ball.unk_560() + platform::read_f32(crate::platform::rel(0x807C_99CC));
    foo_ball.set_unk_560(speed);
    if limit <= speed {
        foo_ball.set_unk_560(limit);
    }

    foo_ball_step_field_to_target(actor);
    abi_call1!(0x8009_55F0, actor);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || foo_ball_copy_position_x(actor));

    let base = foo_ball.unk_578();
    let level = base_actor.pos().y();
    crate::game::layouts::RecDaFooBallExecuteStateRiseActor::at(actor as usize).set_angle( (base_actor.angle().y() as u16).wrapping_add(0x400));
    crate::game::layouts::RecDaFooBallExecuteStateRiseActor::at(actor as usize).set_unk_104( (base_actor.angle().z() as u16).wrapping_add(0x400));

    if !(level >= platform::read_f32(crate::platform::rel(0x807C_99D4)) + base) {
        if !(level >= platform::read_f32(crate::platform::rel(0x807C_99D8)) + base) {
            if platform::read_f32(crate::platform::rel(0x807C_99E0)) + base <= level {
                crate::game::layouts::RecDaFooBallExecuteStateRiseActor::at(actor as usize).set_speed_target( platform::read_u32(crate::platform::rel(0x807C_99E4)));
            }
        } else {
            crate::game::layouts::RecDaFooBallExecuteStateRiseActor::at(actor as usize).set_speed_target( platform::read_u32(crate::platform::rel(0x807C_99DC)));
        }
    } else {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_A9F0));
    }
}

/// Settles the actor and leaves the state when it has dropped to the base.
///
/// # Original
/// - Ghidra: `FUN_80688d50` at `0x80688D50` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688d50_FUN_80688d50.c`
///
/// # Arguments
/// * `actor` - live actor; value `+0xB0`, base `+0x578`, angles
///   `+0x102`/`+0x104`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`foo_ball_step_field_to_target`], `0x800955F0` and [`foo_ball_copy_position_x`], advances both angles
/// by `0x400`, and dispatches virtual `+0xD4` with `0x8082AA70` when
/// `+0xB0 <= +0x578`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export prints [`foo_ball_step_field_to_target`] without its argument; the
/// receiver is the same `param_1` the two neighbouring calls use.
pub unsafe fn da_foo_ball_execute_state_fall(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    foo_ball_step_field_to_target(actor);
    abi_call1!(0x8009_55F0, actor);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || foo_ball_copy_position_x(actor));

    crate::game::layouts::RecDaFooBallExecuteStateFallActor::at(actor as usize).set_angle( (base_actor.angle().y() as u16).wrapping_add(0x400));
    crate::game::layouts::RecDaFooBallExecuteStateFallActor::at(actor as usize).set_unk_104( (base_actor.angle().z() as u16).wrapping_add(0x400));

    if base_actor.pos().y() <= DaFooBall::at(actor).unk_578() {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_AA70));
    }
}

/// Resets the speed, band targets and height after a state entry.
///
/// # Original
/// - Ghidra: `FUN_80688f80` at `0x80688F80` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688f80_FUN_80688f80.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, fields `+0xF4`, `+0xF8`,
///   `+0xFC`, `+0x560` and `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x98` of the class vtable, then copies five rodata words:
/// zero into `+0xF4` and `+0xFC`, `0x807C99FC` into `+0xF8`, `0.1875` into
/// `+0x560` and `1948.0` into `+0xB4`.
///
/// # Safety
/// `actor` must be live and the class vtable valid.
///
/// # Confidence
/// medium - the stores and constants are literal; the export prints the `+0x98`
/// dispatch without its receiver, which is `param_1` in `r3`.
pub unsafe fn da_foo_ball_initialize_state_drop(actor: usize) {
    actor_method0(actor, 0x98);

    crate::game::layouts::RecDaFooBallInitializeStateDropActor::at(actor as usize).set_speed_target( platform::read_u32(crate::platform::rel(0x807C_9998)));
    crate::game::layouts::RecDaFooBallInitializeStateDropActor::at(actor as usize).set_unk_f8( platform::read_u32(crate::platform::rel(0x807C_99FC)));
    crate::game::layouts::RecDaFooBallInitializeStateDropActor::at(actor as usize).set_unk_fc( platform::read_u32(crate::platform::rel(0x807C_9998)));
    crate::game::layouts::RecDaFooBallInitializeStateDropActor::at(actor as usize).set_unk_560( platform::read_u32(crate::platform::rel(0x807C_9A00)));
    crate::game::layouts::RecDaFooBallInitializeStateDropActor::at(actor as usize).set_pos( platform::read_u32(crate::platform::rel(0x807C_9A04)));
}

/// Per-frame ground probe: turns toward the player and latches the drop.
///
/// # Original
/// - Ghidra: `FUN_80689000` at `0x80689000` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689000_FUN_80689000.c`
///
/// # Arguments
/// * `actor` - live actor; latch `+0x56C`, target `+0xF8`, position `+0xAC`,
///   value `+0xB0`, surface byte `+0x38F`, angles `+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`foo_ball_step_field_to_target`] and `0x800955F0`, advances both angles by `0x400` when
/// `+0x56C` is clear and by `0x280` when it is set, aims at the player through
/// `0x80097170` with speed `1.0`, and then compares `+0xB0` against the ground
/// surface at `0x80429E00` (`+0x3C - +0x44 - 32`). Above that line it runs the
/// generic teardown `0x80162510`; below it, when the latch is still clear and
/// `0x80075270(x, +0x38F, 0)` reports a player, it sets the latch and halves
/// `+0xF8`.
///
/// # Safety
/// `actor` must be live; `0x80429E00` must hold the scene ground table.
///
/// # Confidence
/// high - the two angle steps, the probe, the ground expression and the latch
/// write are literal; only the callee identities are unresolved.
pub unsafe fn da_foo_ball_execute_state_drop(actor: usize) {
    let foo_ball = DaFooBall::at(actor);
    let base_actor = DBaseActor::at(actor);
    foo_ball_step_field_to_target(actor);
    abi_call1!(0x8009_55F0, actor);

    let step = if foo_ball.unk_56c() == 0 { 0x400 } else { 0x280 };
    crate::game::layouts::RecDaFooBallExecuteStateDropActor::at(actor as usize).set_angle( (base_actor.angle().y() as u16).wrapping_add(step));
    crate::game::layouts::RecDaFooBallExecuteStateDropActor::at(actor as usize).set_unk_104( (base_actor.angle().z() as u16).wrapping_add(step));

    call_f32_u32x2(
        0x8009_7170,
        platform::read_f32(crate::platform::rel(0x807C_9A08)),
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );

    let ground = platform::read_u32(0x8042_9E00) as usize;
    let surface = DBg::at(ground as usize).unk_3c() - DBg::at(ground as usize).unk_44();
    if surface - platform::read_f32(crate::platform::rel(0x807C_9A0C)) <= base_actor.pos().y() {
        if foo_ball.unk_56c() == 0 {
            // observed: f2 still holds `+0xB0` (y) from the compare, and
            // 0x80075270 reads it.
            let player = crate::platform::guest_fn!(0x8007_5270usize, fn(f32, f32, u32, u32) -> u32)(
                base_actor.pos().x(),
                base_actor.pos().y(),
                DActor::at(actor).layer() as u32,
                0,
            );
            if player != 0 {
                foo_ball.set_unk_56c(1);
                base_actor.speed_target().set_y(base_actor.speed_target().y() * platform::read_f32(crate::platform::rel(0x807C_99E4)));
            }
        }
    } else {
        abi_call1!(0x8016_2510, actor);
    }
}

/// Submits the actor position to the `0x80429EE8` effect system.
///
/// # Original
/// - Ghidra: `FUN_80689110` at `0x80689110` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689110_FUN_80689110.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three position words to the stack, calls `0x800925F0` with the
/// `0x80429EE8` system and the literal pair `2, 3`, then calls `0x80064D10`
/// with `(actor, 0)`.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// medium - all arguments are literal, but both callees are unprototyped, so
/// the meaning of `2` and `3` stays `// unknown:`.
pub unsafe fn da_foo_ball_initialize_state_break(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        crate::game::layouts::RecDaFooBallInitializeStateBreakActor::at(actor as usize).pos(),
        crate::game::layouts::RecDaFooBallInitializeStateBreakActor::at(actor as usize).unk_b0(),
        crate::game::layouts::RecDaFooBallInitializeStateBreakActor::at(actor as usize).unk_b4(),
    ]);
    abi_call4!(
        0x8009_25F0,
        platform::read_u32(0x8042_9EE8),
        point.as_mut_ptr() as u32,
        2,
        3
    );
    abi_call2!(0x8006_4D10, actor, 0);
}

/// Advances the positive-direction bob and lateral oscillation.
///
/// Steps `+0x564` by `0x200` and `+0x566` by `0x1800`, converts both through
/// the `1/256` angle scale and the sine helper, and adds the resulting vertical
/// and lateral offsets. When `+0x554` is set it also fires the `+0xD4` virtual
/// on a cosine zero crossing.
///
/// # Original
/// - Ghidra: `FUN_80688ba0` at `0x80688BA0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688ba0_FUN_80688ba0.c`
///
/// # Arguments
/// * `this` - object with `+0xAC`/`+0xB0` offsets, `+0x55C` vertical base,
///   `+0x564`/`+0x566` angles, `+0x554` trigger flag and the `+0x102`/`+0x104`
///   angle halfwords.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0xEC`, `+0x102`, `+0x104` and both angle
/// halfwords; calls [`foo_ball_copy_position_x`] and the `+0xD4` virtual of `this+0x60`.
///
/// # Safety
/// `this` must be a live actor with the offsets above and a live vtable at
/// `+0x60` whose slot `+0xD4` accepts one descriptor pointer.
///
/// # Confidence
/// high - every operand and call is literal; all four `qr3` loads are u16
/// (GQR3 = 0x00050005).
pub unsafe fn da_foo_ball_execute_state_rise_wait(this: usize) {
    let foo_ball = DaFooBall::at(this);
    let base_actor = DBaseActor::at(this);
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_99E8));
    let eight = platform::read_f32(crate::platform::rel(0x807C_99EC));
    let one_and_quarter = platform::read_f32(crate::platform::rel(0x807C_99F0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_9998));

    let old_angle = foo_ball.unk_564();
    let old_vertical = base_actor.pos().y();
    let new_angle = old_angle.wrapping_add(0x200);
    foo_ball.set_unk_564(new_angle);
    let vertical_sine = f32_of_f32(0x8023_7BD0, new_angle as f32 * inverse256);
    let vertical = foo_ball.unk_55c() + eight * vertical_sine;
    base_actor.pos().set_y(vertical);
    base_actor.speed().set_y(vertical - old_vertical);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || foo_ball_copy_position_x(this));

    let lateral_angle = foo_ball.unk_566().wrapping_add(0x1800);
    foo_ball.set_unk_566(lateral_angle);
    let lateral_sine = f32_of_f32(0x8023_7BD0, lateral_angle as f32 * inverse256);
    let lateral = base_actor.pos().x() + one_and_quarter * lateral_sine;
    base_actor.pos().set_x(lateral);
    crate::game::layouts::RecDaFooBallExecuteStateRiseWaitThis::at(this as usize).set_angle(
        (base_actor.angle().y() as u16).wrapping_add(0x400),
    );
    crate::game::layouts::RecDaFooBallExecuteStateRiseWaitThis::at(this as usize).set_unk_104(
        (base_actor.angle().z() as u16).wrapping_add(0x400),
    );

    if foo_ball.unk_554() != 0 {
        // observed: the crossing test is `cos(new) <= 0.0 && 0.0 < cos(old)`.
        let cosine_old = f32_of_f32(0x8023_7C40, old_angle as f32 * inverse256);
        let cosine_new = f32_of_f32(0x8023_7C40, new_angle as f32 * inverse256);
        if cosine_new <= zero && zero < cosine_old {
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_AA30));
        }
    }
}

/// Advances the negative-direction bob and lateral oscillation.
///
/// The mirror of [`da_foo_ball_execute_state_rise_wait`]: `+0x564` steps down by `0x200`, the trigger
/// flag is `+0x550` and the crossing descriptor is `0x8082A9B0`. Everything
/// else, including the four `qr3` angle conversions, is identical.
///
/// # Original
/// - Ghidra: `FUN_80688e10` at `0x80688E10` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688e10_FUN_80688e10.c`
///
/// # Arguments
/// * `this` - same layout as [`da_foo_ball_execute_state_rise_wait`], with `+0x550` as the trigger flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_foo_ball_execute_state_rise_wait`], with the `+0xD4` virtual notified against
/// `0x8082A9B0`.
///
/// # Safety
/// Same as [`da_foo_ball_execute_state_rise_wait`].
///
/// # Confidence
/// high - the only differences from [`da_foo_ball_execute_state_rise_wait`] are the step direction, the
/// flag offset and the descriptor; all four `qr3` loads are u16.
pub unsafe fn da_foo_ball_execute_state_fall_wait(this: usize) {
    let foo_ball = DaFooBall::at(this);
    let base_actor = DBaseActor::at(this);
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_99E8));
    let eight = platform::read_f32(crate::platform::rel(0x807C_99EC));
    let one_and_quarter = platform::read_f32(crate::platform::rel(0x807C_99F0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_9998));

    let old_angle = foo_ball.unk_564();
    let old_vertical = base_actor.pos().y();
    let new_angle = old_angle.wrapping_sub(0x200);
    foo_ball.set_unk_564(new_angle);
    let vertical_sine = f32_of_f32(0x8023_7BD0, new_angle as f32 * inverse256);
    let vertical = foo_ball.unk_55c() + eight * vertical_sine;
    base_actor.pos().set_y(vertical);
    base_actor.speed().set_y(vertical - old_vertical);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || foo_ball_copy_position_x(this));

    let lateral_angle = foo_ball.unk_566().wrapping_add(0x1800);
    foo_ball.set_unk_566(lateral_angle);
    let lateral_sine = f32_of_f32(0x8023_7BD0, lateral_angle as f32 * inverse256);
    let lateral = base_actor.pos().x() + one_and_quarter * lateral_sine;
    base_actor.pos().set_x(lateral);
    crate::game::layouts::RecDaFooBallExecuteStateFallWaitThis::at(this as usize).set_angle(
        (base_actor.angle().y() as u16).wrapping_add(0x400),
    );
    crate::game::layouts::RecDaFooBallExecuteStateFallWaitThis::at(this as usize).set_unk_104(
        (base_actor.angle().z() as u16).wrapping_add(0x400),
    );

    if foo_ball.unk_550() != 0 {
        let cosine_old = f32_of_f32(0x8023_7C40, old_angle as f32 * inverse256);
        let cosine_new = f32_of_f32(0x8023_7C40, new_angle as f32 * inverse256);
        if cosine_new <= zero && zero < cosine_old {
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_A9B0));
        }
    }
}


/// Release helper that runs the interface teardown, then optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806898c0` at `0x806898C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806898c0_FUN_806898c0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage returns to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// `0x8015F800(object, 0)` always runs when `object` is non-null; only a
/// positive `free` adds the `0x802B9280` deallocation.
///
/// # Safety
/// `object` must be a live block of this family.
///
/// # Confidence
/// high - the comma expression, both calls and the returned pointer are literal;
/// the same shape as the wave-122 [`free_when_flagged_806d1670`] family with the interface
/// teardown included.
pub unsafe fn foo_ball_release_teardown(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806899e0` at `0x806899E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806899e0_FUN_806899e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806899e0` at `0x806899E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806899e0_FUN_806899e0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806899e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80689a10` at `0x80689A10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689a10_FUN_80689a10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80689a10` at `0x80689A10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689a10_FUN_80689a10.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_80689a10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the `pakkun_water` model and its `ball` pane.
///
/// # Original
/// `FUN_80688290`, `0x80688290`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80688290_FUN_80688290.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_pakkun_water_807ee5bc` from `s_g3d_pakkun_water_brres_807ee5a4`,
/// stores the container at `+0x540`, binds
/// `s_pakkun_water_ball_807ee5cc` at `+0x544`, and finalises it through
/// `0x80064BD0`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - all three strings and the binding call are explicit.
pub unsafe fn foo_ball_load_pakkun_water_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaFooBall::OFFSET_UNK_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_E5BCu32),
        crate::platform::rel(0x807E_E5A4u32)
    );
    DaFooBall::at(actor).set_unk_540(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaFooBall::OFFSET_UNK_540, crate::platform::rel(0x807E_E5CCu32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + DaFooBall::OFFSET_UNK_544,
        binding.as_mut_ptr() as u32,
        actor + DaFooBall::OFFSET_UNK_524,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + DaFooBall::OFFSET_UNK_544);
    abi_call1!(0x8006_90E0, actor + DaFooBall::OFFSET_UNK_524);
}

/// Rebuilds the `+0x544` model transform from the actor position and angles.
///
/// # Original
/// - Ghidra: `FUN_80688610` at `0x80688610` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688610_FUN_80688610.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, local transform `+0xDC`, model context `+0x544`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80064AF0` converts the angle triple into the unit vectors the matrix
/// builder consumes, `0x801C0BD0` writes the translation, the three
/// `0x8016Exxx` setters write the Euler angles, and the `+0x544` context is
/// bound to the finished matrix.
///
/// # Safety
/// `actor` must be live and `+0x544` must hold an initialised model context.
///
/// # Confidence
/// high - every call, offset and constant is literal; the `(double)` casts are
/// Ghidra's rendering of single-precision arguments.
pub unsafe fn foo_ball_rebuild_model_transform(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::at_frame(0x14, [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_b = crate::platform::GuestLocal::at_frame(0x10, [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_b.as_mut_ptr() as u32);
    let mut angle_a = crate::platform::GuestLocal::at_frame(0xC, [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_a.as_mut_ptr() as u32);
    let mut angle_c = crate::platform::GuestLocal::at_frame(8, [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_c.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaFooBall::OFFSET_UNK_544, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaFooBall::OFFSET_UNK_544, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaFooBall::OFFSET_UNK_544, 0);
}

/// Releases a heap object, freeing it only when asked.
///
/// # Original
/// - Ghidra: `FUN_80688820` at `0x80688820` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688820_FUN_80688820.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage returns to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls the main.dol deallocator `0x802B9280` with `object` in `r3` (the C
/// prints the call without arguments because it has no prototype).
///
/// # Safety
/// `object` must be a live heap block of this family.
///
/// # Confidence
/// high - both guards, the call and the returned pointer are literal.
pub unsafe fn foo_ball_release_heap_object(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Forwards three arguments to `0x80095C80` unless the mode test is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80688860` at `0x80688860` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688860_FUN_80688860.c`
///
/// # Arguments
/// * `a`, `b`, `c` - the three words the C forwards unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the no-argument predicate `0x800964A0`; only when it returns zero does
/// the three-argument `0x80095C80` run.
///
/// # Safety
/// The forwarded words must be valid for `0x80095C80`.
///
/// # Confidence
/// medium - the guard and the forwarding are literal, but both callees are
/// unprototyped, so the meaning of the three arguments stays `// unknown:`.
pub unsafe fn foo_ball_forward_unless_mode(a: u32, b: u32, c: u32) {
    // r3..r5 pass through; the original sets r6 = 1 (0x80688868).
    if platform::call4(0x8009_64A0, a, b, c, 1) == 0 {
        abi_call3!(0x8009_5C80, a, b, c);
    }
}

/// Steps one field toward its target and clamps on arrival.
///
/// # Original
/// - Ghidra: `FUN_806888c0` at `0x806888C0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806888c0_FUN_806888c0.c`
///
/// # Arguments
/// * `actor` - live actor; current value `+0xEC`, target `+0xF8`, step `+0x560`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Moves `+0xEC` toward `+0xF8` by `+0x560` and snaps it to the target once it
/// would cross. `+0x560` is the positive step; the C compares it directly, so
/// it is written as a signed `f32`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two branches and the three stores are literal.
pub unsafe fn foo_ball_step_field_to_target(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut current = base_actor.speed().y();
    let target = base_actor.speed_target().y();
    let step = DaFooBall::at(actor).unk_560();

    if current > target {
        current -= step;
        base_actor.speed().set_y(current);
        if current <= target {
            base_actor.speed().set_y(target);
        }
    } else if current < target {
        current += step;
        base_actor.speed().set_y(current);
        if current >= target {
            base_actor.speed().set_y(target);
        }
    }
}

/// Copies the first position component of the object behind `+0x570`.
///
/// # Original
/// - Ghidra: `FUN_80688920` at `0x80688920` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688920_FUN_80688920.c`
///
/// # Arguments
/// * `actor` - live actor; handle `+0x570`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the handle through `0x80162D00` and, when the target is live and its
/// `+0x390` marker byte is zero, copies the target's `+0xAC` word into `+0xAC`.
///
/// # Safety
/// `actor` must be live; the handle may be stale, which the resolver tolerates.
///
/// # Confidence
/// high - the guard, the resolution and the single-word copy are literal.
pub unsafe fn foo_ball_copy_position_x(actor: usize) {
    let target = abi_call1!(0x8016_2D00, DaFooBall::at(actor).unk_570()) as usize;
    if target != 0 && crate::game::layouts::RecFooBallCopyPositionXTarget::at(target as usize).unk_390() == 0 {
        crate::game::layouts::RecFooBallCopyPositionXActor::at(actor as usize).set_pos( crate::game::layouts::RecFooBallCopyPositionXTarget::at(target as usize).pos());
    }
}
