//! `daEnHanachan_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Advances the one-shot segment "grow" sequence, one segment per timer.
///
/// Every call first runs virtual slot `+0x30` on every segment. In state 1 the
/// `+0x500` timer gates the sequence: when it reaches zero the segment at
/// index `+0x938` runs virtual slot `+0x18`, the index advances, and the timer
/// reloads to 10 frames. After the last segment the timer becomes 70 frames
/// and the actor enters state 2. In state 2 the segment root is stepped
/// through `0x800B6DF0`; when the timer expires the class state-switch slot
/// `+0xD4` enters `daEnHanachan_c::StateID_Dush`.
///
/// # Original
/// - Ghidra: `FUN_80a71d60` at `0x80A71D60` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71d60_FUN_80a71d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the mode at `+0x360` and the timer at
///   `+0x500`.
///
/// # Side effects
/// Calls several segment virtuals, advances `+0x938`, writes `+0x500` and
/// `+0x360`, and may switch to the `Dush` state.
///
/// # Safety
/// Every segment vtable, the `+0x60` class vtable and the state descriptor
/// must be valid.
///
/// # Confidence
/// high - all three phases and both virtual slots are explicit. The export
/// unrolls the eight-step index walk; the Rust keeps the equivalent loop.
pub unsafe fn fn_80a71d60(actor: usize) {
    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        let vtable = platform::read_u32(segment) as usize;
        // inferred: the receiver is still live in r3 although the export
        // prints an empty argument list.
        call1(platform::read_u32(vtable + 0x30) as usize, segment as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }

    let mode = platform::read_i32(actor + 0x360);
    if mode == 1 {
        if platform::read_u16(actor + 0x500) == 0 {
            let target_index = platform::read_i32(actor + 0x938);
            let mut segment = actor + 0x544;
            let mut walked = 0i32;
            while walked < target_index {
                segment = platform::read_u32(segment + 0x238) as usize;
                walked += 1;
            }
            let vtable = platform::read_u32(segment) as usize;
            call1(platform::read_u32(vtable + 0x18) as usize, segment as u32);

            let next = target_index + 1;
            platform::write_i32(actor + 0x938, next);
            if next < platform::read_i32(actor + 0x540) + 1 {
                platform::write_u16(actor + 0x500, 10);
            } else {
                platform::write_u16(actor + 0x500, 0x46);
                platform::write_i32(actor + 0x360, 2);
            }
        }
    } else if mode == 2 {
        // observed: the timer test is the second half of one `&&` expression,
        // so the root step always runs while the actor stays in state 2.
        call1(FN_800B6DF0, (actor + 0x544) as u32);
        if platform::read_u16(actor + 0x500) == 0 {
            let vtable = platform::read_u32(actor + 0x60) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(STATE_HANACHAN_DUSH) as u32,
            );
        }
    }
}

/// Resets the chain to the walk sequence.
///
/// The walk binder `0x80A71700` is re-run (it is called with no printed
/// argument; the actor is still in `r3`), every segment runs virtual slot
/// `+0x18`, the attack index `+0x93C` is cleared and the mode returns to 1.
///
/// # Original
/// - Ghidra: `FUN_80a72150` at `0x80A72150` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72150_FUN_80a72150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Calls the untranslated walk binder, one virtual per segment, then clears
/// `+0x93C` and writes `+0x360 = 1`.
///
/// # Safety
/// The walk binder requires a fully constructed chain; every segment vtable
/// must be valid.
///
/// # Confidence
/// medium - the body is explicit, but `0x80A71700` is GQR-damaged in the
/// export and is called by address.
pub unsafe fn fn_80a72150(actor: usize) {
    // observed: `0x80A71700` is the walk binder; its parameter is the incoming
    // `r3`, which is the actor here.
    call1(crate::platform::rel(FN_80A71700), actor as u32);

    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        let vtable = platform::read_u32(segment) as usize;
        call1(platform::read_u32(vtable + 0x18) as usize, segment as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }

    platform::write_i32(actor + 0x93C, 0);
    platform::write_i32(actor + 0x360, 1);
}

/// Runs the per-segment attack sequence.
///
/// Each segment first steps the sub-object at `+8` through virtual slot
/// `+0x1C`. While the loop index is below `+0x93C`, the segment itself runs
/// virtual slot `+0x38`. The state block mirrors [`fn_80a71d60`]: in state 1
/// the timer drives one segment per 10 frames through slot `+0x34`; after the
/// last segment the timer becomes 90 frames and the actor enters state 2,
/// where expiry switches to `daEnHanachan_c::StateID_Recover`.
///
/// # Original
/// - Ghidra: `FUN_80a721f0` at `0x80A721F0` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a721f0_FUN_80a721f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the mode at `+0x360`, the timer at `+0x500`
///   and the attack index at `+0x93C`.
///
/// # Side effects
/// Three virtual calls per segment, index and timer writes, and a state
/// switch.
///
/// # Safety
/// The sub-object at every `segment + 8` and all vtables must be valid.
///
/// # Confidence
/// high - every slot, timer value and state target is literal.
pub unsafe fn fn_80a721f0(actor: usize) {
    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        let sub = segment + 8;
        let sub_vtable = platform::read_u32(sub) as usize;
        call1(platform::read_u32(sub_vtable + 0x1C) as usize, sub as u32);

        if index < platform::read_i32(actor + 0x93C) {
            let vtable = platform::read_u32(segment) as usize;
            call1(platform::read_u32(vtable + 0x38) as usize, segment as u32);
        }

        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }

    let mode = platform::read_i32(actor + 0x360);
    if mode == 1 {
        if platform::read_u16(actor + 0x500) == 0 {
            let target_index = platform::read_i32(actor + 0x93C);
            let mut segment = actor + 0x544;
            let mut walked = 0i32;
            while walked < target_index {
                segment = platform::read_u32(segment + 0x238) as usize;
                walked += 1;
            }
            let vtable = platform::read_u32(segment) as usize;
            call1(platform::read_u32(vtable + 0x34) as usize, segment as u32);

            let next = target_index + 1;
            platform::write_i32(actor + 0x93C, next);
            if next < platform::read_i32(actor + 0x540) + 1 {
                platform::write_u16(actor + 0x500, 10);
            } else {
                platform::write_u16(actor + 0x500, 0x5A);
                platform::write_i32(actor + 0x360, 2);
            }
        }
    } else if mode == 2 && platform::read_u16(actor + 0x500) == 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(STATE_HANACHAN_RECOVER) as u32,
        );
    }
}

/// Triggers the per-segment attack reaction in order.
///
/// Every segment steps its `+8` sub-object through virtual slot `+0x1C`; the
/// segments before `+0x940` additionally run slot `+0x3C`. State 1 advances
/// `+0x940` one segment per 10 frames; after the last one the timer becomes 40
/// frames and state 2 fires, where expiry switches to
/// `daEnHanachan_c::StateID_Dush`.
///
/// # Original
/// - Ghidra: `FUN_80a723f0` at `0x80A723F0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a723f0_FUN_80a723f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with `+0x360`, `+0x500` and `+0x940`.
///
/// # Side effects
/// Two virtual calls per relevant segment and the usual timer/mode writes.
///
/// # Safety
/// All segment vtables and the `+8` sub-objects must be valid.
///
/// # Confidence
/// high - the index gating and the two state targets are literal.
pub unsafe fn fn_80a723f0(actor: usize) {
    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        let sub = segment + 8;
        let sub_vtable = platform::read_u32(sub) as usize;
        call1(platform::read_u32(sub_vtable + 0x1C) as usize, sub as u32);

        if index < platform::read_i32(actor + 0x940) {
            let vtable = platform::read_u32(segment) as usize;
            call1(platform::read_u32(vtable + 0x3C) as usize, segment as u32);
        }

        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }

    let mode = platform::read_i32(actor + 0x360);
    if mode == 1 {
        if platform::read_u16(actor + 0x500) == 0 {
            let next = platform::read_i32(actor + 0x940) + 1;
            platform::write_i32(actor + 0x940, next);
            if next < count + 1 {
                platform::write_u16(actor + 0x500, 10);
            } else {
                platform::write_u16(actor + 0x500, 0x28);
                platform::write_i32(actor + 0x360, 2);
            }
        }
    } else if mode == 2 && platform::read_u16(actor + 0x500) == 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(STATE_HANACHAN_DUSH) as u32,
        );
    }
}

/// Rebinds the walk clips, writes the per-segment constant and plays a
/// landing effect.
///
/// `0x80A71700` re-runs the walk binder, every segment's `+0x88` is set to
/// `7000.0`, and the attack index `+0x93C` is cleared. When the body id at
/// `+0x428` is non-negative the function picks a landing effect from the
/// class byte `+0x431`: ids below 4 use `0x800E20A0` (offsets `0.0`/`24.0`),
/// id `0x32` uses `0x800E23C0` with the REL constants `0x80B2DAD8`/
/// `0x80B2DBB4`. Finally virtual slot `+0x98` runs and the mode becomes 1.
///
/// # Original
/// - Ghidra: `FUN_80a72500` at `0x80A72500` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72500_FUN_80a72500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the body id at `+0x428`/`+0x431`.
///
/// # Side effects
/// Calls the walk binder, writes `+0x88` per segment, `+0x93C`, may spawn one
/// effect, and runs the class slot `+0x98`.
///
/// # Safety
/// The walk binder and the class vtable must be valid; `+0x428`/`+0x431`
/// must be readable.
///
/// # Confidence
/// medium - the effect branches are explicit, but the export types the two
/// `main.dol` offset globals as overlapping `f64` words while the sibling
/// branch promotes two `f32` values; both are read as `f32` here.
pub unsafe fn fn_80a72500(actor: usize) {
    call1(crate::platform::rel(FN_80A71700), actor as u32);

    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        write_f32(segment + 0x88, read_f32(crate::platform::rel(DAT_80B4AFFC)));
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }

    platform::write_i32(actor + 0x93C, 0);

    if platform::read_i32(actor + 0x428) >= 0 {
        let kind = platform::read_u8(actor + 0x431);
        if kind < 4 {
            call4_f64x2(
                FN_800E20A0,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
            );
        } else if kind == 0x32 {
            call4_f64x2(
                FN_800E23C0,
                read_f32(crate::platform::rel(DAT_80B2DAD8)) as f64,
                read_f32(crate::platform::rel(DAT_80B2DBB4)) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
            );
        }
    }

    let vtable = platform::read_u32(actor + 0x60) as usize;
    call1(platform::read_u32(vtable + 0x98) as usize, actor as u32);
    platform::write_i32(actor + 0x360, 1);
}

/// Per-frame handler of the first chain actor: heading, ground and segment
/// step.
///
/// The body:
///
/// 1. steps the aim angle ([`fn_80a70eb0`]) and rebuilds the speed pair
///    ([`fn_80a70f40`]);
/// 2. runs the two base updates `0x8006CDE0` and `0x8006CD40`;
/// 3. on ground contact reloads the vertical speed `+0xEC` with `0.0` and asks
///    the forward probe [`fn_80a70fe0`] whether the step is allowed;
/// 4. when the angle reached its target *and* (the probe passed or the
///    per-side point test `0x8006FA40` reports contact), flips the side byte
///    `+0x348` and negates the turn word `+0x924`;
/// 5. runs virtual slot `+0x28` with the frame `10.4`, the segment and the
///    previous segment on every chain segment;
/// 6. subtracts `(+0xB4 - 1500.0)` from every segment's `+0x88`.
///
/// # Original
/// - Ghidra: `FUN_80a71aa0` at `0x80A71AA0` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71aa0_FUN_80a71aa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the side at `+0x348`, the physics object at
///   `+0x1EC` and the segment chain at `+0x540`/`+0x544`.
///
/// # Side effects
/// May write `+0x348`, `+0x924` and `+0xEC`; one virtual call and one `f32`
/// store per segment.
///
/// # Safety
/// The physics object, the `+0x394` controller and every segment vtable must
/// be valid.
///
/// # Confidence
/// medium - every call and store is literal; the meaning of the `+0x8006FA40`
/// point test is `// inferred:` from the sibling probe, and the `+0x28` slot's
/// role is inferred as the segment frame step.
pub unsafe fn fn_80a71aa0(actor: usize) {
    let reached = fn_80a70eb0(actor);
    fn_80a70f40(actor);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let mut contact = false;
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2DAD8)));
        if fn_80a70fe0(actor) != 0 {
            contact = true;
        }
    }

    // observed: the probe point is the signed {+1, -1} entry of the side
    // table, converted from `int` to `f32` by the usual 2^52 bias trick.
    let side = platform::read_u8(actor + 0x348) as usize;
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8;
    let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
    probe[0] = (sign as f32).to_bits();

    if reached
        && (contact
            || call2(
                FN_8006FA40,
                (actor + 0x1EC) as u32,
                probe.as_mut_ptr() as u32,
            ) != 0)
    {
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
        platform::write_i32(actor + 0x924, -platform::read_i32(actor + 0x924));
    }

    let frame = read_f32(crate::platform::rel(W121_DAT_80B2DB50)) as f64;
    let count = platform::read_i32(actor + 0x540) + 1;
    let mut segment = actor + 0x544;
    let mut previous = 0usize;
    let mut index = 0i32;
    while index < count {
        let vtable = platform::read_u32(segment) as usize;
        call3_f64(
            platform::read_u32(vtable + 0x28) as usize,
            frame,
            segment as u32,
            previous as u32,
        );
        previous = segment;
        segment = platform::read_u32(segment + 0x8E * 4) as usize;
        index += 1;
    }

    let drop = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(W121_DAT_80B2DBA8));
    let mut segment = actor + 0x544;
    let mut index = 0i32;
    while index < count {
        write_f32(segment + 0x88, read_f32(segment + 0x88) - drop);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Emits the `Wm_en_hanapetal` effect and arms the petal turn step.
///
/// The body restarts the `walk_angly` clips ([`fn_80a71700`]), spawns the
/// effect at `+0x780..+0x788`, zeroes the three speed words and `+0x938`, then
/// scales the turn word `+0x924` and the timer `+0x930` by `1.5` and stores
/// phase 1.
///
/// # Original
/// - Ghidra: `FUN_80a71c60` at `0x80A71C60` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71c60_FUN_80a71c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the effect position at `+0x780`.
///
/// # Side effects
/// Binds every segment's clip, spawns one effect and writes five actor fields.
///
/// # Safety
/// The chain and the effect manager (`0x8016C890`) must be valid.
///
/// # Confidence
/// high - every call, constant and store is explicit.
pub unsafe fn fn_80a71c60(actor: usize) {
    fn_80a71700(actor);

    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0x780),
        platform::read_u32(actor + 0x784),
        platform::read_u32(actor + 0x788),
    ]);
    call5(
        FN_8016C890,
        crate::platform::rel(W121_STR_WM_EN_HANAPETAL) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed: the two integer-to-float conversions use the 2^52 bias and the
    // 1.5 scale at 0x80B2DBAC.
    let rate = read_f32(crate::platform::rel(W121_DAT_80B2DBAC));
    let turn = platform::read_i32(actor + 0x924) as f32 * rate;
    let timer = platform::read_i32(actor + 0x930) as f32 * rate;

    let zero = read_f32(crate::platform::rel(DAT_80B2DAD8));
    write_f32(actor + 0xE8, zero);
    write_f32(actor + 0xEC, zero);
    write_f32(actor + 0xF0, zero);
    platform::write_u32(actor + 0x938, 0);
    platform::write_i32(actor + 0x924, turn as i32);
    platform::write_i32(actor + 0x930, timer as i32);
    platform::write_i32(actor + 0x360, 1);
}

/// Per-frame handler of the second chain actor: the same step plus a turn
/// countdown.
///
/// The first half is [`fn_80a71aa0`] without its point test. The angle result
/// then drives the `+0x944` countdown: at zero the body asks `0x80096240` for
/// the live side and flips the side byte when it differs, then reloads the
/// countdown with `0x4B`; while the countdown is positive the flip happens
/// instead when the forward probe passed or the per-side point test reports
/// contact.
///
/// # Original
/// - Ghidra: `FUN_80a71f40` at `0x80A71F40` (520 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71f40_FUN_80a71f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the countdown at `+0x944`.
///
/// # Side effects
/// Writes `+0x348`, `+0x924`, `+0x944` and `+0xEC`; one virtual and one `f32`
/// store per segment.
///
/// # Safety
/// Same requirements as [`fn_80a71aa0`]; `+0x944` must be mapped.
///
/// # Confidence
/// medium - the countdown and both flips are literal; the `+0x28` slot role is
/// `// inferred:` from the sibling handler.
pub unsafe fn fn_80a71f40(actor: usize) {
    let reached = fn_80a70eb0(actor);
    fn_80a70f40(actor);
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let mut contact = false;
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2DAD8)));
        if fn_80a70fe0(actor) != 0 {
            contact = true;
        }
    }

    if reached {
        let remaining = platform::read_i32(actor + 0x944) - 1;
        platform::write_i32(actor + 0x944, remaining);
        if remaining < 1 {
            let live_side = call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
            if platform::read_u8(actor + 0x348) != live_side {
                platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
                platform::write_i32(actor + 0x924, -platform::read_i32(actor + 0x924));
            }
            platform::write_i32(actor + 0x944, 0x4B);
        } else {
            let side = platform::read_u8(actor + 0x348) as usize;
            let sign = platform::read_u8(DAT_8042C1A0 + side) as i8;
            let mut probe = crate::platform::GuestLocal::new( [0u32; 4]);
            probe[0] = (sign as f32).to_bits();

            if contact
                || call2(
                    FN_8006FA40,
                    (actor + 0x1EC) as u32,
                    probe.as_mut_ptr() as u32,
                ) != 0
            {
                platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
                platform::write_i32(actor + 0x924, -platform::read_i32(actor + 0x924));
            }
        }
    }

    let frame = read_f32(crate::platform::rel(W121_DAT_80B2DB50)) as f64;
    let count = platform::read_i32(actor + 0x540) + 1;
    let mut segment = actor + 0x544;
    let mut previous = 0usize;
    let mut index = 0i32;
    while index < count {
        let vtable = platform::read_u32(segment) as usize;
        call3_f64(
            platform::read_u32(vtable + 0x28) as usize,
            frame,
            segment as u32,
            previous as u32,
        );
        previous = segment;
        segment = platform::read_u32(segment + 0x8E * 4) as usize;
        index += 1;
    }

    let drop = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(W121_DAT_80B2DBA8));
    let mut segment = actor + 0x544;
    let mut index = 0i32;
    while index < count {
        write_f32(segment + 0x88, read_f32(segment + 0x88) - drop);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}
