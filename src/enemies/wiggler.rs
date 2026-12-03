//! `daEnHanachan_c`: 33 functions.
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
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // the callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        if kind < 4 {
            call6_f64x2(
                FN_800E20A0,
                read_f32(DAT_8042CC88) as f64,
                read_f32(DAT_8042CC8C) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                platform::read_u32(actor + 0x428),
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call5_f64x2(
                FN_800E23C0,
                read_f32(crate::platform::rel(DAT_80B2DAD8)) as f64,
                read_f32(crate::platform::rel(DAT_80B2DBB4)) as f64,
                platform::read_u32(DAT_8042A050),
                actor as u32,
                platform::read_u32(actor + 0x428),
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
    let reached = platform::in_frame(crate::platform::rel(0x80A7_0EB0u32), || fn_80a70eb0(actor));
    platform::in_frame(crate::platform::rel(0x80A7_0F40u32), || fn_80a70f40(actor));
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let mut contact = false;
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2DAD8)));
        if platform::in_frame(crate::platform::rel(0x80A7_0FE0u32), || fn_80a70fe0(actor)) != 0 {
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
    // The callee's guest calls run one original frame lower, as in the
    // original, so `mEf::createEffect` below sees the same stack leftovers.
    platform::in_frame(crate::platform::rel(0x80A7_1700u32), || fn_80a71700(actor));

    // The original's slot `r1 + 8`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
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
    let reached = platform::in_frame(crate::platform::rel(0x80A7_0EB0u32), || fn_80a70eb0(actor));
    platform::in_frame(crate::platform::rel(0x80A7_0F40u32), || fn_80a70f40(actor));
    call1(FN_8006CDE0, actor as u32);
    call1(FN_8006CD40, actor as u32);

    let mut contact = false;
    if call1(FN_80072BC0, (actor + 0x1EC) as u32) != 0 {
        write_f32(actor + 0xEC, read_f32(crate::platform::rel(DAT_80B2DAD8)));
        if platform::in_frame(crate::platform::rel(0x80A7_0FE0u32), || fn_80a70fe0(actor)) != 0 {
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


/// Registers the six `daEnHanachan_c` states.
///
/// States in link order: `Walk`, `Angry`, `Dush` (rush), `Down`, `Recover`,
/// `DieFall`. `DieFall` uses death vtable `0x80B4B448`, callback `0x80A72F10`
/// and an extra callback from `0x80A72F70`.
///
/// # Original
/// - Ghidra: `FUN_80a729e0` at `0x80A729E0` (1,228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a729e0_FUN_80a729e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates six `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - six distinct `daEnHanachan_c::StateID_*` strings.
pub unsafe fn register_hanachan_states() {
    register_state(
        crate::platform::rel(0x80B7_29D8),
        crate::platform::rel(0x80B7_29E8),
        crate::platform::rel(0x80B4_B388), // s__daEnHanachan_c__StateID_Walk_ + 1
        crate::platform::rel(0x80B4_B47C),
        crate::platform::rel(0x80B4_B2B0),
        crate::platform::rel(0x80A7_2EB0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2A18),
        crate::platform::rel(0x80B7_2A28),
        crate::platform::rel(0x80B4_B3A8), // StateID_Angry
        crate::platform::rel(0x80B4_B47C),
        crate::platform::rel(0x80B4_B2D4),
        crate::platform::rel(0x80A7_2EB0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2A58),
        crate::platform::rel(0x80B7_2A68),
        crate::platform::rel(0x80B4_B3C8), // StateID_Dush
        crate::platform::rel(0x80B4_B47C),
        crate::platform::rel(0x80B4_B2F8),
        crate::platform::rel(0x80A7_2EB0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2A98),
        crate::platform::rel(0x80B7_2AA8),
        crate::platform::rel(0x80B4_B3E8), // StateID_Down
        crate::platform::rel(0x80B4_B47C),
        crate::platform::rel(0x80B4_B31C),
        crate::platform::rel(0x80A7_2EB0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2AD8),
        crate::platform::rel(0x80B7_2AE8),
        crate::platform::rel(0x80B4_B408), // StateID_Recover
        crate::platform::rel(0x80B4_B47C),
        crate::platform::rel(0x80B4_B340),
        crate::platform::rel(0x80A7_2EB0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_2B18),
        crate::platform::rel(0x80B7_2B24),
        crate::platform::rel(0x80B4_B428), // StateID_DieFall
        crate::platform::rel(0x80B4_B448),
        crate::platform::rel(0x80B4_B364),
        crate::platform::rel(0x80A7_2F10),
        Some(call0_ret_u32(crate::platform::rel(0x80A7_2F70))),
    );
}

/// Allocates and constructs one `0x988`-byte segmented actor.
///
/// Larger sibling of [`fn_80a6ee90`]. The root carries the first segment
/// inline: `+0x544` holds the segment vtable, `+0x54C` its body holder,
/// `+0x58C` its rotate object, and `+0x5C4..+0x5D4` its position and angles.
/// [`FN_800B6830`] is called with those three addresses to attach the body.
/// The tail builds the `+0x7BC` sub-object, the `+0x7F4` helper, the
/// `+0x908..+0x91C` counters and a five-slot container at `+0x948`.
///
/// # Original
/// - Ghidra: `FUN_80a70500` at `0x80A70500` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70500_FUN_80a70500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size and every vtable are constants.
///
/// # Returns
/// The new actor, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x988` bytes, attaches one segment body, and creates one
/// five-element container.
///
/// # Safety
/// Must run on a PowerPC target (or ABI-compatible host) with the REL image
/// mapped at the synthetic base.
///
/// # Confidence
/// high - size, vtable stores and every field initialiser are explicit; the
/// class label is `// inferred:` from the shared chain layout.
pub unsafe fn fn_80a70500() -> usize {
    let base = call1(FN_801628C0, 0x988) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + 0x60, crate::platform::rel(VTABLE_SEGMENTED_988));
        call1(FN_80069020, (base + 0x524) as u32);

        // observed: the three words copied into the first segment are read
        // from the freshly allocated (zeroed) position fields.
        let z = platform::read_u32(base + 0xB4);
        let y = platform::read_u32(base + 0xB0);
        let x = platform::read_u32(base + 0xAC);

        platform::write_u32(base + 0x544, VTABLE_SEGMENT_ROOT);
        platform::write_u32(base + 0x548, 0);
        call1(FN_80169CD0, (base + 0x54C) as u32);
        call1(FN_80168D10, (base + 0x58C) as u32);
        platform::write_u32(base + 0x58C, crate::platform::rel(VTABLE_GURU_ROTATE));
        platform::write_u32(base + 0x5C4, x);
        platform::write_u32(base + 0x5C8, y);
        platform::write_u32(base + 0x5CC, z);
        platform::write_u16(base + 0x5D0, 0);
        platform::write_u16(base + 0x5D2, 0);
        platform::write_u16(base + 0x5D4, 0);
        call1(FN_8008C200, (base + 0x608) as u32);
        call1(FN_8008C200, (base + 0x6AC) as u32);

        platform::write_u32(base + 0x768, base as u32);
        platform::write_u32(base + 0x76C, 1);
        platform::write_u16(base + 0x774, 0);
        platform::write_u32(base + 0x778, platform::read_u32(crate::platform::rel(DAT_80B2DAD8)));
        platform::write_u32(base + 0x77C, 0);

        // observed: attach the first segment body to the root transform.
        call4_f64(
            FN_800B6830,
            read_f32(DAT_8042C5C8) as f64,
            (base + 0x544) as u32,
            (base + 0x5C4) as u32,
            (base + 0x5D0) as u32,
        );
        platform::write_u32(base + 0x544, VTABLE_SEGMENT_BODY);

        call1(FN_80168D10, (base + 0x7BC) as u32);
        platform::write_u32(base + 0x7BC, crate::platform::rel(VTABLE_SEGMENT_AUX));
        call1(FN_802D7AA0, (base + 0x7F4) as u32);
        platform::write_u32(base + 0x7F4, DAT_80329958);

        platform::write_u32(base + 0x908, 0);
        platform::write_u32(base + 0x90C, 0);
        platform::write_u8(base + 0x910, 0);
        platform::write_u8(base + 0x911, 0);
        platform::write_u32(base + 0x914, 0);
        platform::write_u32(base + 0x918, 0);
        platform::write_u32(base + 0x91C, 0);

        // observed: five-slot container of 0xC-byte elements.
        call5(
            FN_802DC9A0,
            (base + 0x948) as u32,
            crate::platform::rel(DAT_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0xC,
            5,
        );
    }
    base
}

/// Rebuilds the `0x988`-byte actor's render list for one frame.
///
/// Resets the holder at `+0x524`, rebuilds the segment list, then registers
/// the chain container and commits the holder.
///
/// # Original
/// - Ghidra: `FUN_80a70770` at `0x80A70770` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70770_FUN_80a70770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x988`-byte actor.
///
/// # Side effects
/// Calls five helpers, two of them translated here ([`fn_80a70a70`] and
/// [`fn_80a70b00`]).
///
/// # Safety
/// The actor and its render holder must be valid.
///
/// # Confidence
/// high - the five-call sequence is explicit; the first callee keeps its
/// Ghidra argument count.
pub unsafe fn fn_80a70770(actor: usize) {
    call6(
        FN_8016A960,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
        0,
    );
    // unknown: 0x80A707E0 allocates one 0x278-byte object per missing segment,
    // but its export has removed unreachable blocks and GQR artefacts.
    call1(crate::platform::rel(FN_80A707E0), actor as u32);
    platform::in_frame(crate::platform::rel(0x80A7_0A70u32), || fn_80a70a70(actor));
    platform::in_frame(crate::platform::rel(0x80A7_0B00u32), || fn_80a70b00(actor));
    call1(FN_8016A9B0, (actor + 0x524) as u32);
}

/// Runs the per-segment model update for the whole chain.
///
/// Walks `+0x540 + 1` segments starting at `+0x544`. Each segment's virtual
/// `+0x0C` slot receives the render holder at `+0x524`, then its `+0x14` slot
/// is advanced. The next segment is read from `+0x238`.
///
/// # Original
/// - Ghidra: `FUN_80a70a70` at `0x80A70A70` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70a70_FUN_80a70a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Two virtual calls per segment; no direct stores.
///
/// # Safety
/// Every segment must have a valid vtable and a valid `+0x238` link (the last
/// link may be null only if the loop stops before reading it).
///
/// # Confidence
/// high - loop bound, both slots and the `+0x238` step are explicit.
pub unsafe fn fn_80a70a70(actor: usize) {
    let count = platform::read_i32(actor + 0x540) + 1;
    let mut segment = actor + 0x544;
    let mut index = 0;
    while index < count {
        let vtable = platform::read_u32(segment) as usize;
        call2(
            platform::read_u32(vtable + 0x0C) as usize,
            segment as u32,
            (actor + 0x524) as u32,
        );
        call1(platform::read_u32(vtable + 0x14) as usize, segment as u32);
        segment = platform::read_u32(segment + 0x8E * 4) as usize;
        index += 1;
    }
}

/// Allocates the segment container for the chain.
///
/// Allocates `(count + 1) * 0xC + 0x10` bytes, builds a container of that many
/// 0xC-byte elements with [`FN_80A00200`] as the element constructor, and
/// stores the handle at `+0x91C`.
///
/// # Original
/// - Ghidra: `FUN_80a70b00` at `0x80A70B00` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70b00_FUN_80a70b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root whose `+0x540` word is the extra-segment count.
///
/// # Side effects
/// Allocates memory, writes `+0x91C`.
///
/// # Safety
/// The allocator and container constructor must be valid.
///
/// # Confidence
/// high - the size expression and the five constructor arguments are explicit.
pub unsafe fn fn_80a70b00(actor: usize) {
    let count = platform::read_i32(actor + 0x540) + 1;
    let raw = call1(FN_802B9250, count as u32 * 0xC + 0x10);
    let container = call5(
        FN_802DC7E0,
        raw,
        crate::platform::rel(DAT_80A2FC50) as u32,
        crate::platform::rel(FN_80A00200) as u32,
        0xC,
        count as u32,
    );
    platform::write_u32(actor + 0x91C, container);
}

/// Releases the chain when the actor is torn down.
///
/// Mode `2` resets the two embedded collision blocks at `+0xC4` and `+0x168`
/// of every segment before the base teardown runs.
///
/// # Original
/// - Ghidra: `FUN_80a70bd0` at `0x80A70BD0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70bd0_FUN_80a70bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
/// * `mode` - teardown mode forwarded to `0x80095480`.
///
/// # Side effects
/// Resets two blocks per segment and calls the base teardown.
///
/// # Safety
/// Every segment must be live while the loop runs.
///
/// # Confidence
/// high - the mode guard, the loop and the forwarded call are explicit.
pub unsafe fn fn_80a70bd0(actor: usize, mode: u32) {
    if mode == 2 {
        let count = platform::read_i32(actor + 0x540) + 1;
        let mut segment = actor + 0x544;
        let mut index = 0;
        while index < count {
            call1(FN_8008C2C0, (segment + 0xC4) as u32);
            call1(FN_8008C2C0, (segment + 0x168) as u32);
            segment = platform::read_u32(segment + 0x238) as usize;
            index += 1;
        }
    }
    call2(FN_80095480, actor as u32, mode);
}

/// Steps the aim angle one table entry toward the variant's target.
///
/// Reads the target angle from `0x80B2DAE4` and the step from `0x80B2DAE8`
/// (both indexed by `2 * variant`), adds the step to `+0x102`, and clamps back
/// to the target once the absolute value has caught up.
///
/// # Original
/// - Ghidra: `FUN_80a70eb0` at `0x80A70EB0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70eb0_FUN_80a70eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor whose `+0x348` variant byte selects the table entry.
///
/// # Returns
/// `true` when the angle reached (or passed) the target this frame.
///
/// # Side effects
/// Writes the angle at `+0x102`.
///
/// # Safety
/// The two tables must be readable; they are module data.
///
/// # Confidence
/// high - the two table reads, the clamp and the `abs` helper are explicit.
pub unsafe fn fn_80a70eb0(actor: usize) -> bool {
    let index = platform::read_u8(actor + 0x348) as usize * 2;
    let target = read_i16(crate::platform::rel(DAT_80B2DAE4) + index);

    let stepped = read_i16(actor + 0x102).wrapping_add(read_i16(crate::platform::rel(DAT_80B2DAE8) + index));
    platform::write_u16(actor + 0x102, stepped as u16);

    // observed: 0x802DE514 is the integer absolute value.
    let target_abs = call1(FN_802DE514, target as i32 as u32) as i32;
    let current_abs = call1(FN_802DE514, read_i16(actor + 0x102) as i32 as u32) as i32;
    if target_abs <= current_abs {
        platform::write_u16(actor + 0x102, target as u16);
    }
    target_abs <= current_abs
}

/// Forward ground probe used to decide whether the actor can keep moving.
///
/// Selects one of two forward offsets (`0x80B2DB88` or `0x80B2DB90`, indexed
/// by the variant byte) depending on whether the `+0x394` controller's list
/// carries the marker `0x80B729E8`, probes at `(x + offset, y + 0x80B2DB98,
/// z)`, and rejects the step when the ground is more than `0x80B2DB9C` below
/// the actor.
///
/// # Original
/// - Ghidra: `FUN_80a70fe0` at `0x80A70FE0` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70fe0_FUN_80a70fe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that wants to step forward.
///
/// # Returns
/// `1` when the step is allowed, `0` when the ground drops away.
///
/// # Side effects
/// Calls one list virtual, one probe, and writes a 3-word position buffer.
///
/// # Safety
/// The `+0x394` controller and its list must have valid vtables.
///
/// # Confidence
/// medium - the probe and both thresholds are explicit; the marker test's
/// gameplay meaning is `// inferred:`.
pub unsafe fn fn_80a70fe0(actor: usize) -> u32 {
    let controller = (actor + 0x394) as usize;
    let controller_vtable = platform::read_u32(controller) as usize;
    let list = call1(
        platform::read_u32(controller_vtable + 0x28) as usize,
        controller as u32,
    ) as usize;
    let list_vtable = platform::read_u32(list) as usize;
    let marked = call2(
        platform::read_u32(list_vtable + 0x14) as usize,
        list as u32,
        crate::platform::rel(DAT_80B729E8) as u32,
    );

    let variant = platform::read_u8(actor + 0x348) as usize;
    let probe_x = if marked != 0 {
        read_f32(actor + 0xAC) + read_f32(crate::platform::rel(DAT_80B2DB88) + variant * 4)
    } else {
        read_f32(actor + 0xAC) + read_f32(crate::platform::rel(DAT_80B2DB90) + variant * 4)
    };
    let probe_y = read_f32(crate::platform::rel(DAT_80B2DB98)) + read_f32(actor + 0xB0);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = probe_x.to_bits();
    position[1] = probe_y.to_bits();
    position[2] = platform::read_u32(actor + 0xB4);

    let mut height = crate::platform::GuestLocal::new( [read_f32(crate::platform::rel(DAT_80B2DAD8)).to_bits()]);
    let mut hit = crate::platform::GuestLocal::new( [0xFFFF_FFFFu32]);
    let probed = call6(
        FN_800757E0,
        position.as_mut_ptr() as u32,
        height.as_mut_ptr() as u32,
        hit.as_mut_ptr() as u32,
        platform::read_u8(actor + 0x38F) as u32,
        1,
        0xFFFF_FFFF,
    );

    let ground = f32::from_bits(height[0]);
    if probed != 0 && read_f32(actor + 0xB0) - read_f32(crate::platform::rel(DAT_80B2DB9C)) <= ground {
        return 0;
    }
    1
}

/// Landing check: land on top of the other actor, otherwise fall through.
///
/// When the collision record's word at `+0x18` is `1` and this actor's Y plus
/// the record's `+0x20` offset is at or below the other actor's Y minus
/// `0x80B2DB68`, the actor is considered to have landed: it runs its
/// `+0x224` handler, applies two `+0x24C`/`+0x260` responses to the other
/// actor and, when the list carries `0x80B729E8`, switches to state
/// `0x80B72A28`. Otherwise the base collision response runs.
///
/// # Original
/// - Ghidra: `FUN_80a71290` at `0x80A71290` (288 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71290_FUN_80a71290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that is falling.
/// * `info` - collision info record (flag at `+0x18`, Y offset at `+0x20`).
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Side effects
/// Four virtual calls on success, one base call on failure, and a state switch.
///
/// # Safety
/// All three pointers and both vtables must be valid.
///
/// # Confidence
/// medium - the height test and calls are explicit; the virtual slot names are
/// `// inferred:` from the neighbouring handlers.
pub unsafe fn fn_80a71290(actor: usize, info: usize, collision: usize) {
    let other = platform::read_u32(collision + 4) as usize;

    let mut landed = false;
    if platform::read_i32(info + 0x18) == 1 {
        let bottom = read_f32(actor + 0xB0) + read_f32(info + 0x20);
        if bottom - read_f32(crate::platform::rel(DAT_80B2DB68)) <= read_f32(other + 0xB0) {
            landed = true;
        }
    }

    if landed {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call1(platform::read_u32(vtable + 0x224) as usize, actor as u32);
        call2(
            platform::read_u32(vtable + 0x24C) as usize,
            actor as u32,
            other as u32,
        );
        call2(
            platform::read_u32(vtable + 0x260) as usize,
            actor as u32,
            other as u32,
        );

        let controller = (actor + 0x394) as usize;
        let controller_vtable = platform::read_u32(controller) as usize;
        let list = call1(
            platform::read_u32(controller_vtable + 0x28) as usize,
            controller as u32,
        ) as usize;
        let list_vtable = platform::read_u32(list) as usize;
        let marked = call2(
            platform::read_u32(list_vtable + 0x14) as usize,
            list as u32,
            crate::platform::rel(DAT_80B729E8) as u32,
        );
        if marked != 0 {
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(STATE_80B72A28) as u32,
            );
        }
    } else {
        // observed: the branch reaches the call with r4/r5 still this body's
        // `info`/`collision`; 0x80095C80 reads `collision + 4`.
        call3(FN_80095C80, actor as u32, info as u32, collision as u32);
    }
}

/// Body contact: bounce the other actor off this one at most once per variant.
///
/// Reads the other actor from `collision + 4`, fetches its class-name byte,
/// and only acts when the per-variant counter at `+0x504 + 2 * byte` is zero.
/// It then arms that counter to `8`, runs this actor's `+0x224` handler, applies
/// its `+0x260` response to the other actor, starts the other actor's `+0x3FC`
/// blend with the `0x80B2DBA0` rate and its current speed, and switches to
/// state `0x80B72A28` when the list carries `0x80B729E8`.
///
/// # Original
/// - Ghidra: `FUN_80a713b0` at `0x80A713B0` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a713b0_FUN_80a713b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that was hit.
/// * `_unused` - second argument; the original never reads it.
/// * `collision` - collision record whose word at `+4` is the other actor.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Arms one `i16` counter, calls four virtual slots and may switch state.
///
/// # Safety
/// Both actors and their vtables must be valid; `+0x504` must have room for
/// `2 * id` bytes.
///
/// # Confidence
/// medium - every call and store is explicit; the counter's gameplay meaning
/// is `// inferred:` as a per-body bounce cooldown.
pub unsafe fn fn_80a713b0(actor: usize, _unused: u32, collision: usize) -> u32 {
    let other = platform::read_u32(collision + 4) as usize;

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let name = call1(
        platform::read_u32(other_vtable + 0x6C) as usize,
        other as u32,
    ) as usize;
    // observed: the class-name byte is sign-extended (the export types it as
    // `char`) and doubles as a small per-body index.
    let index = platform::read_u8(name) as i8 as isize;
    let counter = (actor as isize + 0x504 + index * 2) as usize;

    if platform::read_u16(counter) == 0 {
        // observed: the original re-fetches the name before arming the counter.
        let other_vtable = platform::read_u32(other + 0x60) as usize;
        let name = call1(
            platform::read_u32(other_vtable + 0x6C) as usize,
            other as u32,
        ) as usize;
        let index = platform::read_u8(name) as i8 as isize;
        platform::write_u16((actor as isize + 0x504 + index * 2) as usize, 8);

        let vtable = platform::read_u32(actor + 0x60) as usize;
        call1(platform::read_u32(vtable + 0x224) as usize, actor as u32);
        call2(
            platform::read_u32(vtable + 0x260) as usize,
            actor as u32,
            other as u32,
        );

        let other_vtable = platform::read_u32(other + 0x60) as usize;
        call6_f64x2(
            platform::read_u32(other_vtable + 0x3FC) as usize,
            read_f32(crate::platform::rel(DAT_80B2DBA0)) as f64,
            read_f32(other + 0x10C) as f64,
            other as u32,
            1,
            0,
            0,
        );

        let controller = (actor + 0x394) as usize;
        let controller_vtable = platform::read_u32(controller) as usize;
        let list = call1(
            platform::read_u32(controller_vtable + 0x28) as usize,
            controller as u32,
        ) as usize;
        let list_vtable = platform::read_u32(list) as usize;
        let marked = call2(
            platform::read_u32(list_vtable + 0x14) as usize,
            list as u32,
            crate::platform::rel(DAT_80B729E8) as u32,
        );
        if marked != 0 {
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(STATE_80B72A28) as u32,
            );
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 17a. Chain-actor handler tail (`0x80A71820..0x80A72500`)
// ---------------------------------------------------------------------------

/// Writes the attack box and starts both walk clips on every chain segment.
///
/// The actor stores a five-word attack descriptor at `+0x920..+0x934`: two
/// zero offsets, a zero response word, an `i32` turn product at `+0x924`
/// (`0x80B2DAF0 * side`, where `side` is the sign table entry `+1`/`-1`), the
/// two words `0xA000`/`0x4000`, and a pointer to the response block at
/// `+0x92C`. The whole block is handed to `0x8006D090` together with the
/// physics object at `+0x1EC`. Each segment then receives the two three-float
/// vectors `0x80B2DB04` and `0x80B2DB28` through the two binders.
///
/// # Original
/// - Ghidra: `FUN_80a71820` at `0x80A71820` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71820_FUN_80a71820.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root with the side byte at `+0x348`, the physics object
///   at `+0x1EC` and the segment chain at `+0x540`/`+0x544`.
///
/// # Side effects
/// Writes the `+0x920..+0x934` block, calls the attack binder and two segment
/// binders per segment.
///
/// # Safety
/// Every segment and the physics object must be valid; `+0x500` and the
/// per-segment buffers must be writable.
///
/// # Confidence
/// high - every store and call is explicit; the two segment binders keep
/// addresses because their names are outside the export.
pub unsafe fn fn_80a71820(actor: usize) {
    // observed: the side byte indexes the signed {+1, -1} table at 0x8042C1A0.
    let side = platform::read_u8(actor + 0x348) as usize;
    let sign = platform::read_u8(DAT_8042C1A0 + side) as i8 as i32;
    let turn = platform::read_i32(crate::platform::rel(DAT_80B2DAF0));

    platform::write_u32(actor + 0x920, platform::read_u32(crate::platform::rel(DAT_80B2DAEC)));
    platform::write_u32(actor + 0x930, 0xA000);
    platform::write_u32(actor + 0x928, platform::read_u32(crate::platform::rel(DAT_80B2DAF4)));
    platform::write_u32(actor + 0x92C, 0);
    platform::write_u32(actor + 0x934, 0x4000);
    platform::write_i32(actor + 0x924, turn.wrapping_mul(sign));

    call5(
        FN_8006D090,
        (actor + 0x1EC) as u32,
        actor as u32,
        (actor + 0x920) as u32,
        0,
        (actor + 0x92C) as u32,
    );

    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        call2(FN_800B66F0, segment as u32, crate::platform::rel(DAT_80B2DB04) as u32);
        call2(FN_800B6790, segment as u32, crate::platform::rel(DAT_80B2DB28) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Recomputes both hit offsets of every segment from its local vectors.
///
/// For each segment the owner position is taken from the pointer at `+0x224`.
/// The first hit offset (`+0xE0`/`+0xE4`) is `+0x80/+0x84 + 0x214/+0x218`
/// minus the owner's `+0xAC/+0xB0`; the second (`+0x184`/`+0x188`) does the
/// same with `+0x21C/+0x220`. All four words are `f32`.
///
/// # Original
/// - Ghidra: `FUN_80a71910` at `0x80A71910` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71910_FUN_80a71910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root; only `+0x540` and `+0x544` are read.
///
/// # Side effects
/// Writes four `f32` fields per segment.
///
/// # Safety
/// The chain and every `+0x224` owner must be valid pointers.
///
/// # Confidence
/// high - the arithmetic and the two output pairs are literal.
pub unsafe fn fn_80a71910(actor: usize) {
    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        let owner = platform::read_u32(segment + 0x224) as usize;

        write_f32(
            segment + 0xE0,
            read_f32(segment + 0x80) + read_f32(segment + 0x214) - read_f32(owner + 0xAC),
        );
        write_f32(
            segment + 0xE4,
            read_f32(segment + 0x84) + read_f32(segment + 0x218) - read_f32(owner + 0xB0),
        );
        write_f32(
            segment + 0x184,
            read_f32(segment + 0x80) + read_f32(segment + 0x21C) - read_f32(owner + 0xAC),
        );
        write_f32(
            segment + 0x188,
            read_f32(segment + 0x84) + read_f32(segment + 0x220) - read_f32(owner + 0xB0),
        );

        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Releases the two auxiliary objects of every chain segment.
///
/// The objects at segment `+0xC4` and `+0x168` are passed to `0x8008C380`,
/// the container-release helper used elsewhere in this file.
///
/// # Original
/// - Ghidra: `FUN_80a719a0` at `0x80A719A0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a719a0_FUN_80a719a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - chain root.
///
/// # Side effects
/// Two release calls per segment.
///
/// # Safety
/// Both embedded containers must be initialised on every segment.
///
/// # Confidence
/// high - the loop and both call sites are literal.
pub unsafe fn fn_80a719a0(actor: usize) {
    let mut segment = actor + 0x544;
    let count = platform::read_i32(actor + 0x540);
    let mut index = 0i32;
    while index < count + 1 {
        call1(FN_8008C380, (segment + 0xC4) as u32);
        call1(FN_8008C380, (segment + 0x168) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 17b. `daEnHanachan_c` state callbacks and class helpers
//      (`0x80A72EB0..0x80A744D0`)
// ---------------------------------------------------------------------------

/// Shared `daEnHanachan_c` state callback.
///
/// Every state except `DieFall` registers this function. It destroys the
/// state object with `0x8015F800(state, 0)` and, only for a positive mode
/// argument, also releases the allocation with `0x802B9280`. The state pointer
/// is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a72eb0` at `0x80A72EB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72eb0_FUN_80a72eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object; `0` is returned untouched.
/// * `mode` - release flag forwarded from the engine; `> 0` frees the object.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Destroys the state object and may free it.
///
/// # Safety
/// `state` must either be `0` or a live state object.
///
/// # Confidence
/// high - three stores and two calls, byte for byte with the table's use.
pub unsafe fn fn_80a72eb0(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(FN_8015F800, state, 0);
        if mode > 0 {
            call1(FN_802B9280, state);
        }
    }
    state
}

/// `daEnHanachan_c` `DieFall` state callback.
///
/// Byte-identical to [`fn_80a72eb0`]: destroy the state object, free it only
/// for a positive mode, and return it. The `DieFall` registration uses the
/// separate entry so the table carries two distinct callback addresses.
///
/// # Original
/// - Ghidra: `FUN_80a72f10` at `0x80A72F10` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72f10_FUN_80a72f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object; `0` is returned untouched.
/// * `mode` - release flag; `> 0` frees the object.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Destroys the state object and may free it.
///
/// # Safety
/// `state` must either be `0` or a live state object.
///
/// # Confidence
/// high - identical body to [`fn_80a72eb0`].
pub unsafe fn fn_80a72f10(state: u32, mode: i32) -> u32 {
    if state != 0 {
        call2(FN_8015F800, state, 0);
        if mode > 0 {
            call1(FN_802B9280, state);
        }
    }
    state
}

/// Returns the shared extra descriptor word `0x80357BF4`.
///
/// The `DieFall` registration of `daEnHanachan_c` calls this as its optional
/// tenth descriptor word. The same constant is built by the `daEnBuku_c`
/// `DieFall` factory `0x80A059D0`, so it is a shared engine word and not a
/// per-class object.
///
/// # Original
/// - Ghidra: `FUN_80a72f70` at `0x80A72F70` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a72f70_FUN_80a72f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the single `li` result is printed verbatim.
pub unsafe fn fn_80a72f70() -> u32 {
    0x8035_7BF4
}

/// Walks up to five `+0x30` links and returns the first object whose `+0xC`
/// virtual slot is non-zero.
///
/// Starting at `actor`, the function reads the child pointer at `+0x30`,
/// loads its vtable and calls slot `+0xC`. A non-zero result stops the walk
/// and returns the *parent* of that child. When all five levels report zero,
/// the function recurses on the sixth child. This is the "climb to the root
/// controller" shape also used by `0x80A70300` in this file.
///
/// # Original
/// - Ghidra: `FUN_80a73060` at `0x80A73060` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73060_FUN_80a73060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object whose `+0x30` link chain is probed.
///
/// # Returns
/// The highest probed object whose child passed the `+0xC` test, or the
/// recursion's result after six zero answers.
///
/// # Side effects
/// One virtual call per probed level.
///
/// # Safety
/// Each `+0x30` child must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled levels and the recursive tail are explicit.
pub unsafe fn fn_80a73060(actor: usize) -> usize {
    let mut current = actor;
    let mut level = 0;
    while level < 5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        // inferred: the child is still in r3 at the call site.
        if call1(platform::read_u32(vtable + 0x0C) as usize, child as u32) != 0 {
            return current;
        }
        current = child;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x80A7_3060u32), || fn_80a73060(platform::read_u32(current + 0x30) as usize))
}

/// Compares the object's `:`-suffix name with a caller-supplied name.
///
/// Both strings are split with `strrchr(..., ':')`; present separators are
/// skipped, then `strcmp` decides equality. The result is inverted so the
/// function returns `true` when the names match.
///
/// # Original
/// - Ghidra: `FUN_80a73140` at `0x80A73140` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73140_FUN_80a73140.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose virtual slot `+0x20` returns its class name.
/// * `name` - candidate name; its `:`-suffix is compared.
///
/// # Returns
/// `true` when the suffixes are equal.
///
/// # Side effects
/// Two string scans and one comparison.
///
/// # Safety
/// Both strings must be NUL-terminated; `object`'s vtable must be valid.
///
/// # Confidence
/// high - the two `strrchr`/`strcmp` shapes match the helpers already named in
/// this file. `// observed:` the second `strrchr` result is used unchecked,
/// so a name without `:` compares from address `1`; the Rust keeps that.
pub unsafe fn fn_80a73140(object: usize, name: usize) -> bool {
    let mut candidate = name;
    let colon = call2(FN_802E1C40, candidate as u32, 0x3A);
    if colon != 0 {
        candidate = colon as usize + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A);
    let compared = call2(FN_802E1AB4, (own_colon as usize + 1) as u32, candidate as u32);
    compared == 0
}

/// First `0x802DCBFC` state-destructor forwarder of the Hanachan block.
///
/// The visible body forwards `(object, object, state)` to `0x802DCBFC`, the
/// hidden-`r12` indirect jump used by every 48-byte forwarder in this REL.
///
/// # Original
/// - Ghidra: `FUN_80a73200` at `0x80A73200` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73200_FUN_80a73200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a6ee30`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a73200(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder of the Hanachan block.
///
/// Byte-identical to [`fn_80a73200`].
///
/// # Original
/// - Ghidra: `FUN_80a73230` at `0x80A73230` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a73230_FUN_80a73230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - state object passed as the third word.
/// * `object` - object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80a6ee30`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `state` and forwards `object` as the receiver.
pub unsafe fn fn_80a73230(state: u32, object: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

// ---------------------------------------------------------------------------
// 102a. Chain-actor walk steps (`0x80A70E20..0x80A71F40`)
// ---------------------------------------------------------------------------

/// Reports whether a queried world position lies inside the stage x band.
///
/// The body asks `0x8006CED0` for the object's world position, takes its x,
/// and returns `true` when `x` is between the stage origin `0x80429E00 + 0x38`
/// and that origin plus the horizontal extent at `+0x40`.
///
/// `// observed:` the export performs the same query twice, into two different
/// stack buffers, and never reads the second buffer. The second call is kept
/// because a query can still touch the object it inspects.
///
/// # Original
/// - Ghidra: `FUN_80a70e20` at `0x80A70E20` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70e20_FUN_80a70e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `point` - object the world-position query reads.
///
/// # Returns
/// `true` when the position is inside the stage band (both ends inclusive).
///
/// # Side effects
/// Two world-position queries; no writes.
///
/// # Safety
/// `point` must be a valid query object and the stage record at `0x80429E00`
/// must be mapped.
///
/// # Confidence
/// medium - the compare chain is literal, but the query's exact output layout
/// is only established to "word 0 is x".
pub unsafe fn fn_80a70e20(point: usize) -> bool {
    let mut probe = crate::platform::GuestLocal::new( [0u32; 6]);
    call2(FN_8006CED0, probe.as_mut_ptr() as u32, point as u32);
    let x = f32::from_bits(probe[0]);

    // observed: identical call into a second buffer; its result is never read.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(FN_8006CED0, scratch.as_mut_ptr() as u32, point as u32);

    let scene = platform::read_u32(DAT_80429E00) as usize;
    let origin = read_f32(scene + 0x38);
    let extent = read_f32(scene + 0x40);
    if x < origin {
        return false;
    }
    // observed: the export folds the upper test into a `countLeadingZeros`
    // idiom that yields "not (origin + extent < x)".
    x <= origin + extent
}

/// Rebuilds the two horizontal speed fields from the heading angle.
///
/// The heading is the `i16` at `+0x102` scaled by `1/256`; its sine is written
/// to `+0xF0` and its cosine to `+0xE8`, both multiplied by the actor's
/// `+0x10C` speed word. The export re-reads `+0x102` for the second conversion
/// because the halfword sits in a paired-single register.
///
/// # Original
/// - Ghidra: `FUN_80a70f40` at `0x80A70F40` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a70f40_FUN_80a70f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor with the heading at `+0x102`, the speed at `+0x10C` and
///   the two output fields at `+0xE8`/`+0xF0`.
///
/// # Side effects
/// Writes `+0xE8` and `+0xF0`.
///
/// # Safety
/// The two trigonometric helpers must be callable.
///
/// # Confidence
/// medium - both stores and the `1/256` unit are literal; `0x80237C40` is
/// the cosine and `0x80237BD0` the sine (interleaved table at `0x802F74A0`).
pub unsafe fn fn_80a70f40(actor: usize) {
    // observed: the export multiplies in double precision, rounds the argument
    // to `f32` before the call, and widens both results again.
    // observed: `lha` / `sth` to r1+0xA / `psq_l f1,0(r4),1,qr3`; GQR3 is
    // 0x00050005 (u16), so the halfword converts unsigned.
    let scaled = read_f32(crate::platform::rel(W121_DAT_80B2DB80)) as f64 * platform::read_u16(actor + 0x102) as f64;
    let angle = scaled as f32 as f64;
    let speed = f64::from(read_f32(actor + 0x10C));

    // observed: `0x80237C40` reads the interleaved table's odd entries (1.0 at
    // index 1), i.e. it is the cosine; `0x80237BD0` reads entry 0 (0.0), the sine.
    let cosine = call1_f64_ret_f64(W96_FN_80237C40, angle);
    let sine = call1_f64_ret_f64(FN_80237BD0, angle);

    write_f32(actor + 0xF0, (speed * cosine) as f32);
    write_f32(actor + 0xE8, (speed * sine) as f32);
}

/// Starts the `walk_normal` clip on every chain segment.
///
/// The actor is the incoming `r3` (`mr r26,r3` right after the `0x802DCD70`
/// `_savegpr_26` prologue); the matching `0x802DCDC0` exit is `_restgpr_26`.
/// Each segment receives one
/// of the five frame values `0.0, 0.0, 4.0, 8.0, 12.0` on its `+0x48`
/// animation; the binder `0x800B69F0` gets the `0x80B2DAD8` constant (0.0).
///
/// `// observed:` the export prints those five values as
/// `4503601774854144.0 - 0x80B2DB78`, `...148.0 - ...`, `...152.0 - ...` and
/// `...156.0 - ...`. The subtrahend is the signed-integer bias
/// `2^52 + 2^31`, so the values are exactly the ones written here.
///
/// # Original
/// - Ghidra: `FUN_80a715e0` at `0x80A715E0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a715e0_FUN_80a715e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Arguments
/// * `actor` - the live chain root (`r3`).
///
/// # Side effects
/// Binds one clip and one frame per segment, then closes the frame.
///
/// # Safety
/// `actor` must be the live chain actor and every segment holder must be
/// constructed.
///
/// # Confidence
/// high - the same five-frame loop and the same `walk_normal` binder are
/// already proven by `fn_80a10730`.
pub unsafe fn fn_80a715e0(actor: usize) {
    // observed: the five stack words the export encodes with the 2^52 bias.
    const FRAMES: [f32; 5] = [0.0, 0.0, 4.0, 8.0, 12.0];

    // observed: the array sits at `r1+8` and the last two bias doubles at
    // `r1+0x20`/`r1+0x28` of the original's frame (as in [`fn_80a71700`]),
    // so they are written to the same slots.
    let frames = crate::platform::GuestLocal::at_frame(8, FRAMES);
    let bias = crate::platform::GuestLocal::at_frame(
        0x20,
        [0x4330_0000u32, 0x8000_000C, 0x4330_0000, 0x8000_0008],
    );
    let _ = (frames.as_ptr(), bias.as_ptr());

    let count = platform::read_i32(actor + 0x540) + 1;
    let mut segment = actor + 0x544;
    let mut index = 0i32;
    while index < count {
        let frame = FRAMES[index as usize] as f64;
        // observed: `lfs f1,-0x2528(r31)`: the clip call gets the 0x80B2DAD8
        // constant; only `0x80168FE0` gets the frame.
        call3_f64(
            W121_FN_800B69F0,
            read_f32(crate::platform::rel(DAT_80B2DAD8)) as f64,
            segment as u32,
            crate::platform::rel(W121_STR_WALK_NORMAL) as u32,
        );
        call2_f64(FN_80168FE0, frame, (segment + 0x48) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Starts the `walk_angly` clip on every chain segment.
///
/// Byte-for-byte the sibling of [`fn_80a715e0`] with the other clip name and
/// the other frame array: `0.0, 0.0, 2.0, 4.0, 6.0`.
///
/// # Original
/// - Ghidra: `FUN_80a71700` at `0x80A71700` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a71700_FUN_80a71700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Arguments
/// * `actor` - the live chain root (`r3`).
///
/// # Side effects
/// Binds one clip and one frame per segment, then closes the frame.
///
/// # Safety
/// Same requirements as [`fn_80a715e0`].
///
/// # Confidence
/// high - identical flow to [`fn_80a715e0`]; only the clip name and the four
/// bias-encoded frame words differ.
pub unsafe fn fn_80a71700(actor: usize) {
    // observed: `4503601774854144.0 - bias` through `4503601774854150.0 - bias`
    // in steps of two.
    const FRAMES: [f32; 5] = [0.0, 0.0, 2.0, 4.0, 6.0];

    // observed: the array sits at `r1+8` and the last two bias doubles at
    // `r1+0x20`/`r1+0x28` of the original's frame. They stay there as stack
    // leftovers that `mEf::createEffect` in [`fn_80a71c60`] builds its effect
    // over, so they are written to the same slots.
    let frames = crate::platform::GuestLocal::at_frame(8, FRAMES);
    let bias = crate::platform::GuestLocal::at_frame(
        0x20,
        [0x4330_0000u32, 0x8000_0006, 0x4330_0000, 0x8000_0004],
    );
    let _ = (frames.as_ptr(), bias.as_ptr());

    let count = platform::read_i32(actor + 0x540) + 1;
    let mut segment = actor + 0x544;
    let mut index = 0i32;
    while index < count {
        let frame = FRAMES[index as usize] as f64;
        // observed: `lfs f1,-0x2528(r31)`: the clip call gets the 0x80B2DAD8
        // constant; only `0x80168FE0` gets the frame.
        call3_f64(
            W121_FN_800B69F0,
            read_f32(crate::platform::rel(DAT_80B2DAD8)) as f64,
            segment as u32,
            crate::platform::rel(W121_STR_WALK_ANGLY) as u32,
        );
        call2_f64(FN_80168FE0, frame, (segment + 0x48) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

// --- 134b.9 `0x80A707E0` chain-segment builder -------------------------------

/// Appends one `0x278`-byte chain segment per `+0x540` slot.
///
/// The body reads the per-side halfword `0x80B2DAE4[+0x348]`, halves it into
/// the ground-record `y` angle, calls `0x800B6830(10.4, this+0x544,
/// this+0xAC, &angles)` and doubles the angle for the segments. It then walks
/// `+0x540` slots: the `x` accumulator `+0x5C4` advances by
/// `(+/-1) * 10.4`, a segment object is allocated and filled (temporary
/// vtable `0x803158D8`, holder vtables `0x80B330E0` / `0x803295D8` then
/// `0x80329548`, final vtable `0x80315840`, position at `+0x80`, angles at
/// `+0x8C`, parent at `+0x224`, slot index at `+0x270`), and the chain is
/// linked through `+0x238`.
///
/// # Original
/// - Ghidra: `FUN_80a707e0` at `0x80A707E0` (652 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a707e0_FUN_80a707e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the chain owner; `+0x348` side byte, `+0x540` slot count,
///   `+0x544` first link slot, `+0x5C4..+0x5CC` the segment cursor.
///
/// # Side effects
/// Allocates and initialises up to `+0x540` segment objects and rewrites the
/// `+0x238` links.
///
/// # Safety
/// `+0x540` must bound the allocated chain; the side byte must be `0` or `1`.
///
/// # Confidence
/// high - the body is literal from the raw stream; the incoming `r5` is dead
/// (the first use of the halfword is the `lhax` read of `0x80B2DAE4`), so the
/// signature takes only `actor`. `docs/SPEC_WAVE151_ENEMIES.md` guessed a
/// `u16` argument and a write-back there; the stream has neither.
pub unsafe fn fn_80a707e0(actor: usize) {
    let side = platform::read_u8(actor + 0x348) as usize;
    let halved = (platform::read_u16(crate::platform::rel(W152_U16_80B2DAE4) + side * 2) as i16) / 2;

    let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
    angles[1] = halved as u16;
    call4_f64(
        W152_FN_800B6830,
        read_f32(crate::platform::rel(W152_F32_80B2DB50)) as f64,
        (actor + 0x544) as u32,
        (actor + 0xAC) as u32,
        angles.as_mut_ptr() as u32,
    );
    let doubled = halved.wrapping_mul(2) as u16;

    let mut x = read_f32(actor + 0x5C4);
    let y = read_f32(actor + 0x5C8);
    let z = read_f32(actor + 0x5CC);
    let direction = platform::read_u8(W152_TABLE_8042C1A0 + (side ^ 1)) as i8 as f32;
    let step = direction * read_f32(crate::platform::rel(W152_F32_80B2DB50));
    let count = platform::read_u32(actor + 0x540) as i32;

    let mut link = actor + 0x544;
    for index in 0..count {
        x += step;
        let object = call1(W152_FN_802B9210, 0x278) as usize;
        if object != 0 {
            platform::write_u32(object, W152_VT_803158D8);
            platform::write_u32(object + 4, 0);
            call1(FN_80169CD0, (object + 8) as u32);
            call1(FN_80168D10, (object + 0x48) as u32);
            platform::write_u32(object + 0x48, crate::platform::rel(W152_VT_80B330E0));
            write_f32(object + 0x80, x);
            write_f32(object + 0x84, y);
            write_f32(object + 0x88, z);
            platform::write_u16(object + 0x8C, angles[0]);
            platform::write_u16(object + 0x8E, doubled);
            platform::write_u16(object + 0x90, angles[2]);
            call1(FN_8008C200, (object + 0xC4) as u32);
            call1(FN_8008C200, (object + 0x168) as u32);
            platform::write_u32(object + 0x224, actor as u32);
            platform::write_u32(object + 0x228, 1);
            platform::write_u16(object + 0x230, 0);
            write_f32(object + 0x234, read_f32(crate::platform::rel(W152_F32_80B2DAD8)));
            platform::write_u32(object + 0x238, 0);
            call4_f64(
                W152_FN_800B6830,
                read_f32(W152_F32_8042C5C8) as f64,
                object as u32,
                (object + 0x80) as u32,
                (object + 0x8C) as u32,
            );
            platform::write_u32(object, W152_VT_80315840);
            platform::write_u32(object + 0x23C, 0);
            platform::write_u32(object + 0x240, W152_VT_803295D8);
            platform::write_u32(object + 0x244, 0);
            platform::write_u32(object + 0x248, 0);
            call1(FN_8016A5E0, (object + 0x24C) as u32);
            platform::write_u32(object + 0x240, W152_VT_80329548);
            platform::write_u32(object + 0x268, 0);
            write_f32(object + 0x26C, read_f32(crate::platform::rel(W152_F32_80B2DB70)));
            // observed: `stw r28,0x270` - the slot index, not zero.
            platform::write_u32(object + 0x270, index as u32);
            platform::write_u8(object + 0x274, 0);
            platform::write_u8(object + 0x275, 0);
            platform::write_u16(object + 0x276, 0);
        }
        platform::write_u32(link + 0x238, object as u32);
        link = object + 0x238;
    }
}
