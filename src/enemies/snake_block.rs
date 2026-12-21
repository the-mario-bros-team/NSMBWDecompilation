//! `daEnSnakeBlock_c`: 40 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Per-frame ground step: settles the two fixed segments, then the trailing
/// chain, and switches the actor out when [`fn_80b05620`] fires.
///
/// # Original
/// - Ghidra: `FUN_80b05df0` at `0x80B05DF0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05df0_FUN_80b05df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the rail buffer is at `+0x2B1C`.
///
/// # Side effects
/// Advances every segment along the rail and may call `0x80064D10(actor, 1)`.
///
/// # Safety
/// The rail buffer and every segment must be valid.
///
/// # Confidence
/// high - the three receivers, the rail-buffer argument and the landing test
/// are explicit.
pub unsafe fn fn_80b05df0(actor: usize) {
    let rail = crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b1c() as usize;
    platform::in_frame(crate::platform::rel(0x80B0_43F0u32), || fn_80b043f0(actor + 0x540, rail));
    platform::in_frame(crate::platform::rel(0x80B0_43F0u32), || fn_80b043f0(actor + 0x6FC, rail));
    let count = crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b18() as i32;
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80B0_43F0u32), || fn_80b043f0(element, rail));
        element += 0x1B8;
        index += 1;
    }

    if fn_80b05620(actor) {
        call2(FN_80064D10, actor as u32, 1);
    }
}

/// Per-frame integration of the whole chain while the chain is still growing.
///
/// Each segment's holder is settled (`0x8007F950` on `+0xC8` when the
/// sub-object flag at `+0x6E4`/`+0x1A4` is set), then [`fn_80b043c0`] applies
/// gravity and the position is advanced by the per-segment velocity. The second
/// segment is only advanced while `count << 3` is below `+0x2B30`, and the
/// trailing loop is clamped to `+0x2B30 >> 3`. Finally `+0x2B30` is incremented
/// and the actor may switch out.
///
/// # Original
/// - Ghidra: `FUN_80b05f00` at `0x80B05F00` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05f00_FUN_80b05f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Float updates on every segment position, holder settles, `+0x2B30`
/// incremented and a possible call to `0x80064D10(actor, 1)`.
///
/// # Safety
/// Every segment holder and the frame timer must be valid.
///
/// # Confidence
/// high - the guards, the two clamps and every float add are literal; the
/// duplicated `0x8007F950` call in the trailing loop is reproduced as printed.
pub unsafe fn fn_80b05f00(actor: usize) {
    if crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_6e4() != 0 {
        call1(FN_8007F950, (actor + 0x608) as u32);
    }
    fn_80b043c0(actor + 0x540);
    write_f32(
        actor + 0x5E4,
        read_f32(actor + 0x5E4) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f0(),
    );
    write_f32(
        actor + 0x5E8,
        read_f32(actor + 0x5E8) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f4(),
    );
    write_f32(
        actor + 0x5EC,
        read_f32(actor + 0x5EC) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f8(),
    );

    if ((crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b18() as i32) << 3) < crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b30() {
        if crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_8a0() != 0 {
            call1(FN_8007F950, (actor + 0x7C4) as u32);
        }
        fn_80b043c0(actor + 0x6FC);
        write_f32(
            actor + 0x7A0,
            read_f32(actor + 0x7A0) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7ac(),
        );
        write_f32(
            actor + 0x7A4,
            read_f32(actor + 0x7A4) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7b0(),
        );
        write_f32(
            actor + 0x7A8,
            read_f32(actor + 0x7A8) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7b4(),
        );
    }

    let mut limit = crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b30() >> 3;
    let last = (crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b18() as i32) - 1;
    if last < limit {
        limit = last;
    }

    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < limit + 1 {
        call1(FN_8007F950, (element + 0xC8) as u32);
        if platform::read_u8(element + 0x1A4) != 0 {
            call1(FN_8007F950, (element + 0xC8) as u32);
        }
        fn_80b043c0(element);
        write_f32(
            element + 0xA4,
            read_f32(element + 0xA4) + read_f32(element + 0xB0),
        );
        write_f32(
            element + 0xA8,
            read_f32(element + 0xA8) + read_f32(element + 0xB4),
        );
        write_f32(
            element + 0xAC,
            read_f32(element + 0xAC) + read_f32(element + 0xB8),
        );
        element += 0x1B8;
        index += 1;
    }

    crate::game::layouts::DaEnSnakeBlock::at(actor as usize).set_unk_2b30(crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b30() + 1);

    if fn_80b05620(actor) {
        call2(FN_80064D10, actor as u32, 1);
    }
}

/// Second per-frame integration variant: advances the whole chain every frame.
///
/// Same as [`fn_80b05f00`] but without the `+0x2B30` growth window: the second
/// segment is always advanced and the trailing loop always runs to `+0x2B18`.
///
/// # Original
/// - Ghidra: `FUN_80b06120` at `0x80B06120` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b06120_FUN_80b06120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Float updates on every segment position, holder settles and a possible call
/// to `0x80064D10(actor, 1)`.
///
/// # Safety
/// Every segment holder and the frame timer must be valid.
///
/// # Confidence
/// high - identical arithmetic to the sibling with the growth guards removed,
/// which is exactly the difference between the two exports.
pub unsafe fn fn_80b06120(actor: usize) {
    if crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_6e4() != 0 {
        call1(FN_8007F950, (actor + 0x608) as u32);
    }
    fn_80b043c0(actor + 0x540);
    write_f32(
        actor + 0x5E4,
        read_f32(actor + 0x5E4) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f0(),
    );
    write_f32(
        actor + 0x5E8,
        read_f32(actor + 0x5E8) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f4(),
    );
    write_f32(
        actor + 0x5EC,
        read_f32(actor + 0x5EC) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_5f8(),
    );

    if crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_8a0() != 0 {
        call1(FN_8007F950, (actor + 0x7C4) as u32);
    }
    fn_80b043c0(actor + 0x6FC);
    write_f32(
        actor + 0x7A0,
        read_f32(actor + 0x7A0) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7ac(),
    );
    write_f32(
        actor + 0x7A4,
        read_f32(actor + 0x7A4) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7b0(),
    );
    write_f32(
        actor + 0x7A8,
        read_f32(actor + 0x7A8) + crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_7b4(),
    );

    let count = crate::game::layouts::DaEnSnakeBlock::at(actor as usize).unk_2b18() as i32;
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        if platform::read_u8(element + 0x1A4) != 0 {
            call1(FN_8007F950, (element + 0xC8) as u32);
        }
        fn_80b043c0(element);
        write_f32(
            element + 0xA4,
            read_f32(element + 0xA4) + read_f32(element + 0xB0),
        );
        write_f32(
            element + 0xA8,
            read_f32(element + 0xA8) + read_f32(element + 0xB4),
        );
        write_f32(
            element + 0xAC,
            read_f32(element + 0xAC) + read_f32(element + 0xB8),
        );
        element += 0x1B8;
        index += 1;
    }

    if fn_80b05620(actor) {
        call2(FN_80064D10, actor as u32, 1);
    }
}

// --- 131b.1 `0x80B058A0` rail actor trailing-segment rebuild ----------------

/// Re-probes both rails of the world-map rail actor and rebuilds the tail.
///
/// When either rail probe reports a live rail, both rails are advanced, one
/// `0x27C` sound is emitted at the actor position, every trailing segment is
/// re-placed by [`fn_80b054d0`], the live count at `+0x2B34` is raised by one
/// (capped at `+0x2B38`) and each of the `+0x8B8 + i*0x1B8` segments is bound
/// to the `"create"` clip with a staggered `+0x48` time. Whenever either rail
/// *advanced*, the class parameter object at `+0x2B28` decides which of the two
/// state objects `0x80B78618`/`0x80B78518` is dispatched.
///
/// # Original
/// - Ghidra: `FUN_80b058a0` at `0x80B058A0` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b058a0_FUN_80b058a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x2B40`-byte rail actor; `+4` stage descriptor, `+0x2B1C`
///   rail payload pointer, `+0x2B28` class parameter object, `+0x2B34` live
///   segment count, `+0x2B38` count cap, `+0x540`/`+0x6FC` the two rails,
///   `+0x8B8` the segment array (stride `0x1B8`).
///
/// # Side effects
/// Advances both rails, plays sound `0x27C`, rewrites every trailing segment
/// position, binds the `"create"` clip on up to `+0x2B38` segments and may
/// dispatch a new state through the actor vtable `+0xD4`.
///
/// # Safety
/// `this`, the rail payload and both rail objects must be live; every segment
/// up to the cap must already be constructed.
///
/// # Confidence
/// high - both probes, the sound id, the `16.0`/`{0.5, 1.0, 1.4, 1.0}` step
/// and the two state words are literal; the closed `for` reproduces the
/// original's `i < *(s32 *)(this+0x2B34)` loop.
pub unsafe fn fn_80b058a0(this: usize) {
    let rail = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b1c();
    let probed_left = fn_80b04680(this + 0x540, rail as usize);
    let probed_right = fn_80b04680(this + 0x6FC, rail as usize);

    let mut advanced_left = 0u32;
    let mut advanced_right = 0u32;
    if probed_left != 0 || probed_right != 0 {
        // observed: the payload pointer is re-read for each advance.
        advanced_left = fn_80b04740(this + 0x540, crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b1c() as usize);
        advanced_right = fn_80b04740(this + 0x6FC, crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b1c() as usize);

        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (this + 0xAC) as u32,
        );
        call4(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x27C,
            position.as_ptr() as u32,
            0,
        );
        fn_80b054d0(this);

        let cap = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b38();
        let mut count = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b34() + 1;
        crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b34(count);
        if count > cap {
            count = cap;
            crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b34(count);
        }

        let word = platform::read_u32(this + 4);
        let divisor = read_f32(crate::platform::rel(0x80B3_1A84) + ((word >> 6) & 0xC) as usize);
        // observed: `fctiw` rounds to nearest; the four table entries give
        // 32, 16, 11 and 16 under either rounding mode, so the cast is exact.
        let step = (read_f32(crate::platform::rel(0x80B3_1A74)) / divisor) as i32;

        let mut time = 0u32;
        for i in 0..count {
            let segment = this + 0x8B8 + i as usize * 0x1B8;
            // observed: `addi r4,r27,0x6490`: the `"create"` clip name.
            platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(segment, crate::platform::rel(0x80B6_6490u32)));
            call3_f64(
                0x8016_62F0,
                time as f32 as f64,
                (segment + 0x48) as u32,
                0,
            );
            time = time.wrapping_add(step as u32);
        }
    }

    if advanced_left != 0 || advanced_right != 0 {
        let parameter = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b28() as usize;
        let parameter_vtable = platform::read_u32(parameter) as usize;
        let found = call2(
            platform::read_u32(parameter_vtable + 0x10) as usize,
            parameter as u32,
            crate::platform::rel(0x80B7_8618),
        );
        let state_vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let target = if found == 0 { crate::platform::rel(0x80B7_8518) } else { crate::platform::rel(0x80B7_8618) };
        call2(
            platform::read_u32(state_vtable + 0xD4) as usize,
            this as u32,
            target,
        );
    }
}

// --- 132b.4 `0x80B05740` world-map rail actor rebind ------------------------

/// Rebinds every segment of the world-map rail actor and recomputes its counts.
///
/// The `"create"` name is bound to the `+0x540` rail and to the first trailing
/// segment `+0x8B8`, the `"ridden"` name to the `+0x6FC` segment and to the
/// `+0x2B18 - 1` remaining segments, and the `+0x588` animation element 0 gets
/// the rate form `0.0` and then the value form `25.0`. The three saved vectors
/// `+0x5E4..+0x5EC`/`+0x7A0..+0x7A8` are copied into their live slots, the live
/// count `+0x2B34` is cleared, and the count cap `+0x2B38` becomes the element's
/// frame divided by the class-dependent integer step `fctiwz(16.0 / divisor)`
/// with `divisor = table[(object_id >> 6) & 0xC]`.
///
/// # Original
/// - Ghidra: `FUN_80b05740` at `0x80B05740` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05740_FUN_80b05740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x2B40`-byte rail actor; `+0x540`/`+0x6FC`/`+0x8B8` the three
///   clip owners, `+0x1B8` the segment stride from `+0xA70`, `+0x2B18` the
///   segment count, `+0x2B34`/`+0x2B38` the live count and its cap.
///
/// # Side effects
/// Rebinds up to `+0x2B18` clips, rewrites six saved floats, clears `+0x2B34`
/// and writes `+0x2B38`.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed and `+0x588` must be a
/// valid animation holder.
///
/// # Confidence
/// high - every name, table index, copy and the `fctiwz` step are literal; the
/// loop starts at 1 because `+0xA70 = +0x8B8 + 0x1B8`.
pub unsafe fn fn_80b05740(this: usize) {
    // observed: the clip names in `r4`: "create" (`0x80B66490`) for `+0x540`
    // and `+0x8B8`, "ridden" (`0x80B66478`) for `+0x6FC` and the later segments.
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x540, crate::platform::rel(0x80B6_6490u32)));
    call3_f64(FN_80166310, read_f32(crate::platform::rel(0x80B3_1A58)) as f64, (this + 0x588) as u32, 0);
    call3_f64(FN_801662F0, read_f32(crate::platform::rel(0x80B3_1AAC)) as f64, (this + 0x588) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x6FC, crate::platform::rel(0x80B6_6478u32)));
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x8B8, crate::platform::rel(0x80B6_6490u32)));

    let segments = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() as i32;
    let mut i = 1;
    while i < segments {
        platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0xA70 + (i as usize - 1) * 0x1B8, crate::platform::rel(0x80B6_6478u32)));
        i += 1;
    }

    let word = platform::read_u32(this + 4);
    let divisor = read_f32(crate::platform::rel(0x80B3_1A84) + ((word >> 6) & 0xC) as usize);
    // observed: `fctiwz` on `16.0 / divisor`; `16.0/1.4` truncates to 11.
    let step = (read_f32(crate::platform::rel(0x80B3_1A74)) / divisor) as i32;

    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_5fc(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_5e4());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_600(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_5e8());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_604(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_5ec());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_7b8(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_7a0());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_7bc(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_7a4());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_7c0(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_7a8());
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b34(0);

    let frame = call2_ret_f32(W150_FN_80166360, (this + 0x588) as u32, 0);
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b38((frame as f64 / (step as f32) as f64) as i32);
}

// --- 136b.10 `0x80B05A80` `daEnSnakeBlock_c` clip binder ---------------------

/// Rebinds every `daEnSnakeBlock_c` segment clip and reloads the collapse timer.
///
/// The four initial holders `+0x540`/`+0x588`/`+0x6FC`/`+0x744` are bound with
/// the `ridden` name (dropped by [`fn_80b04120`], see its own note) and weight
/// `0.0`, then the `+0x2B18` counted segments at stride `0x1B8` are bound the
/// same way with their clip element at `+0x48`. `+0x2B24` finally becomes
/// `segment_count + 60`.
///
/// # Original
/// - Ghidra: `FUN_80b05a80` at `0x80B05A80` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05a80_FUN_80b05a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the rail actor; `+0x2B18` the segment count, `+0x8B8` the first
///   segment, `+0x2B24` the timer.
///
/// # Side effects
/// Rebinds `4 + count` clips and writes `+0x2B24`.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed.
///
/// # Confidence
/// high - the four binders, the `0x1B8`/`0x48` layout and the `count + 60`
/// timer are literal. The Ghidra export prints `0x3c` at `0x80B05B14`; the
/// instruction is `addi r0,r0,60` and `r0` still holds the segment count.
pub unsafe fn fn_80b05a80(this: usize) {
    // observed: `addi r4,r30,0x6478` ("ridden") before every 0x80B04120 call.
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x540, crate::platform::rel(0x80B6_6478u32)));
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x588) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x6FC, crate::platform::rel(0x80B6_6478u32)));
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x744) as u32, 0);

    let mut k = 0u32;
    while k < crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() {
        let segment = this + 0x8B8 + k as usize * 0x1B8;
        platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(segment, crate::platform::rel(0x80B6_6478u32)));
        call3_f64(
            FN_80166310,
            read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64,
            (segment + 0x48) as u32,
            0,
        );
        k += 1;
    }

    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b24(crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18().wrapping_add(60) as u16);
}

// --- 136c.1 `0x80B05B80` snake-block binder without the timer ----------------

/// Binds every `daEnSnakeBlock_c` segment clip without touching the timer.
///
/// Word-for-word the same body as [`fn_80b05a80`] except for the closing
/// `+0x2B24` store: this sibling binds the four initial holders and the
/// `+0x2B18` counted segments and returns. It is the untaken row below the
/// wave-153 specification cut.
///
/// # Original
/// - Ghidra: `FUN_80b05b80` at `0x80B05B80` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05b80_FUN_80b05b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the rail actor; `+0x2B18` the segment count, `+0x8B8` the first
///   segment.
///
/// # Side effects
/// Rebinds `4 + count` clips; no timer write.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed.
///
/// # Confidence
/// high - the two bodies are identical over `0x80B05B80..0x80B05C10` and only
/// the timer store differs.
pub unsafe fn fn_80b05b80(this: usize) {
    // observed: `addi r4,r30,0x6478` ("ridden") before every 0x80B04120 call.
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x540, crate::platform::rel(0x80B6_6478u32)));
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x588) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(this + 0x6FC, crate::platform::rel(0x80B6_6478u32)));
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x744) as u32, 0);

    let mut k = 0u32;
    while k < crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() {
        let segment = this + 0x8B8 + k as usize * 0x1B8;
        platform::in_frame(crate::platform::rel(0x80B0_4120u32), || fn_80b04120(segment, crate::platform::rel(0x80B6_6478u32)));
        call3_f64(
            FN_80166310,
            read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64,
            (segment + 0x48) as u32,
            0,
        );
        k += 1;
    }
}


// ---------------------------------------------------------------------------
// 12c. `block_snake_ice` rail actor.
//
// The model string `g3d/block_snake_ice.brres` at `0x80B6644C` ties this run
// together. The actor moves by following a byte rail: each entry is an index
// into the direction table initialised by [`fn_80b043f0`], and the actor
// advances to the next entry once it has travelled far enough.
// ---------------------------------------------------------------------------

/// Builds the `block_snake_ice` model, the body clip and the `ridden` chain.
///
/// The model is loaded as `g3d/block_snake_ice.brres` under the name
/// `block_snake_ice`. The body holder at `+0x8` receives animation id `0x32C`,
/// the clip holder at `+0x78` receives the same body clip through
/// `0x80167420`, and the `ridden` clip (`0x80B66478`) is bound to the holder
/// at `+0x48`.
///
/// # Original
/// - Ghidra: `FUN_80b03ed0` at `0x80B03ED0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03ed0_FUN_80b03ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - actor block whose model container is at `+4`.
/// * `animation` - animation context passed through to every holder binder.
///
/// # Side effects
/// Allocates the model, writes `+4`, `+8`, `+0x48`, `+0x74` and `+0x78`, and
/// commits the initial transform.
///
/// # Safety
/// The resource manager at `0x8042A038` and all holders must be valid.
///
/// # Confidence
/// high - the two asset strings, the holder offsets and the binder call shapes
/// are explicit.
pub unsafe fn fn_80b03ed0(owner: usize, animation: usize) {
    // observed: no heap setup here (the first call is 0x800DF180); the caller's
    // caller 0x80B04A30 opens it once through 0x8016A960.
    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "block_snake_ice"
        crate::platform::rel(0x80B6_6468),
        // "g3d/block_snake_ice.brres"
        crate::platform::rel(0x80B6_644C),
    );
    platform::write_u32(owner + 4, model);

    let body = call2(
        0x8023_9E30,
        (owner + 4) as u32,
        // "block_snake_ice"
        crate::platform::rel(0x80B6_6468),
    );
    let mut body_slot = crate::platform::GuestLocal::new( [body, 0, 0, 0, 0, 0, 0, 0]);
    call6(
        0x8016_9D90,
        (owner + 8) as u32,
        body_slot.as_mut_ptr() as u32,
        animation as u32,
        0x32C,
        1,
        0,
    );
    call1(0x8006_4BF0, (owner + 8) as u32);

    let clip = call2(
        0x8023_A270,
        (owner + 4) as u32,
        // "block_snake_ice"
        crate::platform::rel(0x80B6_6468),
    );
    platform::write_u32(owner + 0x74, clip);

    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call6(
        0x8016_7420,
        (owner + 0x78) as u32,
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        animation as u32,
        0,
        1,
    );

    let mut clip_ptr = crate::platform::GuestLocal::new( [platform::read_u32(owner + 0x74)]);
    call5(
        0x8016_7800,
        (owner + 0x78) as u32,
        (owner + 8) as u32,
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );

    call3_f64(
        0x8016_9F80,
        read_f32(crate::platform::rel(0x80B3_1A58)) as f64,
        (owner + 8) as u32,
        (owner + 0x78) as u32,
    );
    call3_f64(
        0x8016_7B40,
        read_f32(crate::platform::rel(0x80B3_1A5C)) as f64,
        (owner + 0x78) as u32,
        0,
    );

    let ridden = call2(
        0x8023_A190,
        (owner + 4) as u32,
        // "ridden"
        crate::platform::rel(0x80B6_6478),
    );
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut ridden_slot = crate::platform::GuestLocal::new( [ridden]);
    call6(
        0x8016_5C30,
        (owner + 0x48) as u32,
        body_ref.as_mut_ptr() as u32,
        ridden_slot.as_mut_ptr() as u32,
        animation as u32,
        0,
        1,
    );

    let mut ridden_ptr = crate::platform::GuestLocal::new( [ridden]);
    call5(
        0x8016_5FD0,
        (owner + 0x48) as u32,
        (owner + 8) as u32,
        ridden_ptr.as_mut_ptr() as u32,
        0,
        1,
    );

    let body_vtable = platform::read_u32(owner + 8) as usize;
    call2(
        platform::read_u32(body_vtable + 0x18) as usize,
        (owner + 8) as u32,
        (owner + 0x48) as u32,
    );
    call3_f64(
        0x8016_6310,
        read_f32(crate::platform::rel(0x80B3_1A58)) as f64,
        (owner + 0x48) as u32,
        0,
    );
}

/// Resets the three model sub-objects through their vtable `+0x10` slot.
///
/// # Original
/// - Ghidra: `FUN_80b04060` at `0x80B04060` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04060_FUN_80b04060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Three virtual calls on `+8`, `+0x48` and `+0x78`.
///
/// # Safety
/// All three holders must expose valid vtables.
///
/// # Confidence
/// high - the three slots and receivers are explicit.
pub unsafe fn fn_80b04060(owner: usize) {
    let vtable = platform::read_u32(owner + 8) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, (owner + 8) as u32);
    let vtable = platform::read_u32(owner + 0x48) as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (owner + 0x48) as u32,
    );
    let vtable = platform::read_u32(owner + 0x78) as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (owner + 0x78) as u32,
    );
}

/// Releases the two clip holders through their vtable `+0x14` slot.
///
/// # Original
/// - Ghidra: `FUN_80b040d0` at `0x80B040D0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b040d0_FUN_80b040d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Two virtual calls on `+0x48` and `+0x78`.
///
/// # Safety
/// Both holders must expose valid vtables.
///
/// # Confidence
/// high - both slots and receivers are explicit.
pub unsafe fn fn_80b040d0(owner: usize) {
    let vtable = platform::read_u32(owner + 0x48) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (owner + 0x48) as u32,
    );
    let vtable = platform::read_u32(owner + 0x78) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (owner + 0x78) as u32,
    );
}

/// Rebinds the body clip on the `+0x48` holder and commits it.
///
/// # Original
/// - Ghidra: `FUN_80b04120` at `0x80B04120` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04120_FUN_80b04120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Looks up a clip, rebinds `+0x48`, calls the body vtable `+0x18` slot and
/// sets the blend from `0x80B31A5C`.
///
/// # Safety
/// The model at `+4`, the holders and their vtables must be valid.
///
/// # Confidence
/// medium - the clip lookup shows only one argument in the export; the missing
/// name pointer is marked in the body.
pub unsafe fn fn_80b04120(owner: usize, name: u32) {
    // observed: `r4` (the clip name) passes straight through to 0x8023A190.
    let clip = call2(0x8023_A190, (owner + 4) as u32, name);

    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        0x8016_5FD0,
        (owner + 0x48) as u32,
        (owner + 8) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
        1,
    );

    let body_vtable = platform::read_u32(owner + 8) as usize;
    call2(
        platform::read_u32(body_vtable + 0x18) as usize,
        (owner + 8) as u32,
        (owner + 0x48) as u32,
    );
    call3_f64(
        0x8016_6310,
        read_f32(crate::platform::rel(0x80B3_1A5C)) as f64,
        (owner + 0x48) as u32,
        0,
    );
}

/// Places the rail model at the actor position plus a three-float offset.
///
/// The matrix is built through `0x801C0BD0`, committed to the `+8` holder, and
/// the holder's rotate/commit slots run with the constant `0x80B31A5C`.
///
/// # Original
/// - Ghidra: `FUN_80b041a0` at `0x80B041A0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b041a0_FUN_80b041a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor; its position is at `+0xA4`.
/// * `offset` - pointer to three `f32` values added to the position.
///
/// # Side effects
/// Writes a 60-byte matrix, three floats and calls the holder vtable `+0x14`.
///
/// # Safety
/// `owner` and `offset` must be readable; the matrix scratch is local.
///
/// # Confidence
/// high - the position offsets, matrix builder and holder calls are explicit.
pub unsafe fn fn_80b041a0(owner: usize, offset: usize) {
    let x = read_f32(owner + 0xA4) + read_f32(offset);
    let y = read_f32(owner + 0xA8) + read_f32(offset + 4);
    let z = read_f32(owner + 0xAC) + read_f32(offset + 8);

    // The original keeps x/y/z in three consecutive locals and passes their
    // address to 0x80064AF0, then reads the same locals back for the matrix
    // builder. The Rust mirrors that by round-tripping through one buffer.
    let mut vector = crate::platform::GuestLocal::new( [x.to_bits(), y.to_bits(), z.to_bits()]);
    call3(0x8006_4AF0, vector.as_mut_ptr() as u32, 0, 1);
    let x = f32::from_bits(vector[0]);
    let y = f32::from_bits(vector[1]);
    let z = f32::from_bits(vector[2]);

    let mut matrix = crate::platform::GuestLocal::new( [0u8; 60]);
    call4_f64x3(
        0x801C_0BD0,
        x as f64,
        y as f64,
        z as f64,
        matrix.as_mut_ptr() as u32,
    );
    call2(0x8016_A170, (owner + 8) as u32, matrix.as_mut_ptr() as u32);

    let blend = read_f32(crate::platform::rel(0x80B3_1A5C));
    let mut scale = crate::platform::GuestLocal::new( [blend.to_bits(); 3]);
    call2(0x8016_A150, (owner + 8) as u32, scale.as_mut_ptr() as u32);
    call2(0x8016_A1A0, (owner + 8) as u32, 0);

    let vtable = platform::read_u32(owner + 8) as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (owner + 8) as u32);
}

/// Installs the follow controller that keeps the rail actor near a target.
///
/// The target pointer is latched into `+0x1B0` on the first call. The
/// controller rectangle is built from the delta between the actor position
/// (`+0xA4`) and the target position (`+0xAC`/`+0xB0`), expanded by
/// `0x80B31A60`, and registered through `0x8007FA40` with callbacks
/// [`fn_80b04580`] at `0x80B04660`/`0x80B04670`.
///
/// # Original
/// - Ghidra: `FUN_80b04270` at `0x80B04270` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04270_FUN_80b04270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `target` - actor to follow; latched when `+0x1B0` is still zero.
/// * `position` - pointer to three words copied into `+0xA4..+0xAC`.
///
/// # Side effects
/// Writes `+0xA4..+0xAC`, `+0x1B0`, `+0x198` and registers a controller.
///
/// # Safety
/// The target and position pointer must be readable and the actor writable.
///
/// # Confidence
/// high - the register layout of the `0x8007FA40` call was checked against the
/// instruction stream, which shows exactly four float and eight integer
/// arguments (Ghidra prints three trailing dead words).
pub unsafe fn fn_80b04270(owner: usize, target: usize, position: usize) {
    let x = platform::read_u32(position);
    let y = platform::read_u32(position + 4);
    let z = platform::read_u32(position + 8);
    platform::write_u32(owner + 0xA4, x);
    platform::write_u32(owner + 0xA8, y);
    platform::write_u32(owner + 0xAC, z);

    if platform::read_u32(owner + 0x1B0) == 0 {
        platform::write_u32(owner + 0x1B0, target as u32);
    }

    let follow = platform::read_u32(owner + 0x1B0) as usize;
    let dx = read_f32(owner + 0xA4) - read_f32(follow + 0xAC);
    let dy = read_f32(owner + 0xA8) - read_f32(follow + 0xB0);
    let margin = read_f32(crate::platform::rel(0x80B3_1A60));

    call12_f64x4(
        0x8007_FA40,
        (dx - margin) as f64,
        (margin + dy) as f64,
        (margin + dx) as f64,
        (dy - margin) as f64,
        (owner + 0xC8) as u32,
        follow as u32,
        crate::platform::rel(0x80B0_4580),
        crate::platform::rel(0x80B0_4660),
        crate::platform::rel(0x80B0_4670),
        1,
        0,
        0,
    );

    platform::write_u32(owner + 0x198, 4);
    call1(0x8007_F900, (owner + 0xC8) as u32);
}

/// Removes the follow controller and marks the actor's controller block.
///
/// # Original
/// - Ghidra: `FUN_80b04340` at `0x80B04340` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04340_FUN_80b04340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor with a latched follow target at `+0x1B0`.
///
/// # Side effects
/// Calls `0x8007FBF0` on `+0xC8`, sets bit 1 of `+0x198` and calls
/// `0x8007FDA0`.
///
/// # Safety
/// The follow target and the controller block must be valid.
///
/// # Confidence
/// high - the rectangle arithmetic, the bit set and the two calls are explicit.
pub unsafe fn fn_80b04340(owner: usize) {
    let follow = platform::read_u32(owner + 0x1B0) as usize;
    let dx = read_f32(owner + 0xA4) - read_f32(follow + 0xAC);
    let dy = read_f32(owner + 0xA8) - read_f32(follow + 0xB0);
    let margin = read_f32(crate::platform::rel(0x80B3_1A60));

    call6_f64x4(
        0x8007_FBF0,
        (dx - margin) as f64,
        (margin + dy) as f64,
        (margin + dx) as f64,
        (dy - margin) as f64,
        (owner + 0xC8) as u32,
        0,
    );

    platform::write_u32(
        owner + 0x198,
        platform::read_u32(owner + 0x198) | 2,
    );
    call1(0x8007_FDA0, (owner + 0xC8) as u32);
}

/// Adds the falling-speed step to `+0xB4` and clamps it to a minimum.
///
/// # Original
/// - Ghidra: `FUN_80b043c0` at `0x80B043C0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b043c0_FUN_80b043c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor with vertical speed at `+0xB4`.
///
/// # Side effects
/// Two `f32` writes at `+0xB4`.
///
/// # Safety
/// `owner` must be writable.
///
/// # Confidence
/// high - the add and both clamp stores are explicit.
pub unsafe fn fn_80b043c0(owner: usize) {
    let minimum = read_f32(crate::platform::rel(0x80B3_1A68));
    let speed = read_f32(owner + 0xB4) + read_f32(crate::platform::rel(0x80B3_1A64));
    write_f32(owner + 0xB4, speed);
    if minimum <= speed {
        return;
    }
    write_f32(owner + 0xB4, minimum);
}

/// Advances the rail actor one step along its byte rail.
///
/// The direction table at `0x80B78438` is initialised once (guarded by
/// `0x80B78430`) with five `(x, y)` pairs. Rail entry `0` means "end of rail":
/// the falling speed is clamped and the actor coasts by its velocity
/// `+0xB0..+0xB8`. Any other entry adds the table pair to the position; when
/// the distance from the last committed point (`+0xBC..+0xC4`) exceeds
/// `0x80B31A74`, the committed point is refreshed and the rail index at
/// `+0x1AC` advances.
///
/// # Original
/// - Ghidra: `FUN_80b043f0` at `0x80B043F0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b043f0_FUN_80b043f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail; `+0x1AC` is the current index.
///
/// # Side effects
/// Initialises the BSS direction table, may call `0x8007F950`, writes the
/// position, committed point, rail index and vertical speed.
///
/// # Safety
/// The rail payload and the actor must be readable/writable.
///
/// # Confidence
/// high - the table initialiser, the two rail branches and the distance test
/// are explicit.
pub unsafe fn fn_80b043f0(owner: usize, rail: usize) {
    if platform::read_u8(crate::platform::rel(0x80B7_8430)) == 0 {
        let zero = platform::read_u32(crate::platform::rel(0x80B3_1A58));
        platform::write_u32(crate::platform::rel(0x80B7_8438), zero);
        platform::write_u32(crate::platform::rel(0x80B7_843C), zero);
        platform::write_u32(crate::platform::rel(0x80B7_8440), zero);
        platform::write_u32(crate::platform::rel(0x80B7_8444), platform::read_u32(crate::platform::rel(0x80B3_1A6C)));
        platform::write_u32(crate::platform::rel(0x80B7_8448), zero);
        platform::write_u32(crate::platform::rel(0x80B7_844C), platform::read_u32(crate::platform::rel(0x80B3_1A70)));
        platform::write_u32(crate::platform::rel(0x80B7_8450), platform::read_u32(crate::platform::rel(0x80B3_1A70)));
        platform::write_u32(crate::platform::rel(0x80B7_8454), zero);
        platform::write_u32(crate::platform::rel(0x80B7_8458), platform::read_u32(crate::platform::rel(0x80B3_1A6C)));
        platform::write_u32(crate::platform::rel(0x80B7_845C), zero);
        // The guard is written last, exactly as in the original.
        platform::write_u8(crate::platform::rel(0x80B7_8430), 1);
    }

    if platform::read_u8(owner + 0x1A4) != 0 {
        call1(0x8007_F950, (owner + 0xC8) as u32);
    }

    let index = platform::read_u32(owner + 0x1AC) as usize;
    let direction = platform::read_u8(rail + index) as usize;
    if direction == 0 {
        fn_80b043c0(owner);
        write_f32(
            owner + 0xA4,
            read_f32(owner + 0xA4) + read_f32(owner + 0xB0),
        );
        write_f32(
            owner + 0xA8,
            read_f32(owner + 0xA8) + read_f32(owner + 0xB4),
        );
        write_f32(
            owner + 0xAC,
            read_f32(owner + 0xAC) + read_f32(owner + 0xB8),
        );
    } else {
        let x = read_f32(owner + 0xA4) + read_f32(crate::platform::rel(0x80B7_8438) + direction * 8);
        let y = read_f32(owner + 0xA8) + read_f32(crate::platform::rel(0x80B7_843C) + direction * 8);
        let dx = x - read_f32(owner + 0xBC);
        write_f32(owner + 0xA4, x);
        let dy = y - read_f32(owner + 0xC0);
        write_f32(owner + 0xA8, y);

        let distance = call1_f64_ret_f32(0x802B_E470, (dx * dx + dy * dy) as f64);
        if read_f32(crate::platform::rel(0x80B3_1A74)) as f64 <= distance as f64 {
            platform::write_u32(owner + 0xBC, platform::read_u32(owner + 0xA4));
            platform::write_u32(owner + 0xC0, platform::read_u32(owner + 0xA8));
            platform::write_u32(owner + 0xC4, platform::read_u32(owner + 0xAC));
            platform::write_u32(
                owner + 0x1AC,
                platform::read_u32(owner + 0x1AC) + 1,
            );
        }
    }
}

/// Contact response for the rail actor: switches state when the other actor is
/// a live player.
///
/// A player is recognised by `+0x38C == 1`, or by `+0x38C == 2` with a
/// non-`0xFF` kind byte from the class vtable `+0x6C`. If the actor's own
/// controller is in state `0x80B78498`, the class vtable `+0xD4` switches it
/// to `0x80B784D8`.
///
/// # Original
/// - Ghidra: `FUN_80b04580` at `0x80B04580` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04580_FUN_80b04580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `other` - the actor that touched it.
///
/// # Side effects
/// May call the `+0xD4` state switch on `owner`.
///
/// # Safety
/// Both actors and the controller/class vtables must be valid.
///
/// # Confidence
/// high - both player predicates and the single state comparison are explicit.
pub unsafe fn fn_80b04580(owner: usize, other: usize) {
    let mut is_player = false;
    if platform::read_u8(other + 0x38C) == 1 {
        is_player = true;
    } else if platform::read_u8(other + 0x38C) == 2 {
        let vtable = platform::read_u32(other + 0x60) as usize;
        let kind = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
        if platform::read_u8(kind) != 0xFF {
            is_player = true;
        }
    }

    if is_player {
        if state_has_name(controller_state(owner + 0x394), crate::platform::rel(0x80B7_8498)) != 0 {
            let vtable = platform::read_u32(owner + 0x60) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                owner as u32,
                crate::platform::rel(0x80B7_84D8),
            );
        }
    }
}

/// Probes one step ahead on the rail and reports whether a segment completed.
///
/// The step length is `0x80B31A84[+0x1B8]` and the direction comes from rail
/// entry `+0x1AC` applied to the table at `0x80B78460`. The test compares the
/// new position against the committed point `+0xBC`/`+0xC0` using the
/// threshold `0x80B31A74`.
///
/// # Original
/// - Ghidra: `FUN_80b04680` at `0x80B04680` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04680_FUN_80b04680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail.
///
/// # Returns
/// `1` when either axis moved at least the threshold, `0` otherwise.
///
/// # Side effects
/// Writes the probed position at `+0xA4`/`+0xA8`; no calls.
///
/// # Safety
/// The actor and the rail payload must be readable.
///
/// # Confidence
/// high - the scale table, direction table and both distance tests are
/// explicit.
pub unsafe fn fn_80b04680(owner: usize, rail: usize) -> u32 {
    let threshold = read_f32(crate::platform::rel(0x80B3_1A74));
    let index = platform::read_u32(owner + 0x1AC) as usize;
    let direction = platform::read_u8(rail + index) as usize;
    let scale = read_f32(crate::platform::rel(0x80B3_1A84) + platform::read_u32(owner + 0x1B8) as usize * 4);

    let x = read_f32(owner + 0xA4) + scale * read_f32(crate::platform::rel(0x80B7_8460) + direction * 8);
    let y = read_f32(owner + 0xA8) + scale * read_f32(crate::platform::rel(0x80B7_8464) + direction * 8);
    write_f32(owner + 0xA4, x);
    write_f32(owner + 0xA8, y);

    if threshold <= (x - read_f32(owner + 0xBC)).abs()
        || threshold <= (y - read_f32(owner + 0xC0)).abs()
    {
        1
    } else {
        0
    }
}

/// Commits the next rail position and reports whether the rail ended.
///
/// The step is `0x80B31A74 * direction`, applied to the committed point
/// `+0xBC`/`+0xC0`, and written to both the actor position and the committed
/// point. The rail index at `+0x1AC` is incremented before the next byte is
/// inspected; a zero byte means the end of the rail.
///
/// # Original
/// - Ghidra: `FUN_80b04740` at `0x80B04740` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04740_FUN_80b04740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail.
///
/// # Returns
/// `1` when the entry after the new index is zero (rail finished), else `0`.
///
/// # Side effects
/// Writes `+0xA4`, `+0xA8`, `+0xBC`, `+0xC0`, `+0xC4` and `+0x1AC`.
///
/// # Safety
/// The rail payload and the actor must be readable/writable.
///
/// # Confidence
/// high - the step arithmetic and the zero test are explicit.
pub unsafe fn fn_80b04740(owner: usize, rail: usize) -> u32 {
    let next_index = platform::read_u32(owner + 0x1AC) + 1;
    let index = platform::read_u32(owner + 0x1AC) as usize;
    let direction = platform::read_u8(rail + index) as usize;
    let step = read_f32(crate::platform::rel(0x80B3_1A74));

    let mut step_x = step * read_f32(crate::platform::rel(0x80B7_8460) + direction * 8);
    let mut step_y = step * read_f32(crate::platform::rel(0x80B7_8464) + direction * 8);

    platform::write_u32(owner + 0xC4, platform::read_u32(owner + 0xAC));
    step_x = read_f32(owner + 0xBC) + step_x;
    step_y = read_f32(owner + 0xC0) + step_y;
    platform::write_u32(owner + 0x1AC, next_index);
    write_f32(owner + 0xA4, step_x);
    write_f32(owner + 0xA8, step_y);
    write_f32(owner + 0xBC, step_x);
    write_f32(owner + 0xC0, step_y);

    let next = platform::read_u8(rail + next_index as usize);
    (next == 0) as u32
}

/// Per-frame dispatcher for the rail actor.
///
/// Runs the controller's `+0x10` update, then four local helpers in order:
/// `0x80B04C90`, `0x80B055D0`, `0x80B04E10` and `0x80B05670`. When the last
/// returns non-zero the actor is retired through `0x80064D10`. The handler
/// always reports `1` ("keep running").
///
/// # Original
/// - Ghidra: `FUN_80b04880` at `0x80B04880` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04880_FUN_80b04880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs five update calls and may retire the actor.
///
/// # Safety
/// The controller and all four local helpers must accept this actor.
///
/// # Confidence
/// high - the call order and the retire test are explicit; the four helper
/// roles are unknown and keep their addresses.
pub unsafe fn fn_80b04880(owner: usize) -> u32 {
    let vtable = platform::read_u32(owner + 0x394) as usize;
    call1(
        platform::read_u32(vtable + 0x10) as usize,
        (owner + 0x394) as u32,
    );
    // unknown: local rail helpers, not translated in this pass.
    call1(crate::platform::rel(0x80B0_4C90), owner as u32);
    call1(crate::platform::rel(0x80B0_55D0), owner as u32);
    call1(crate::platform::rel(0x80B0_4E10), owner as u32);
    if call1(crate::platform::rel(0x80B0_5670), owner as u32) != 0 {
        call2(0x8006_4D10, owner as u32, 0);
    }
    1
}

/// Allocates and constructs the rail actor (size `0x2B40`).
///
/// Observed object layout installed here:
///
/// | offset | contents |
/// |---|---|
/// | `+0x060` | class vtable `0x80B66498` |
/// | `+0x524` | actor sub-object (`0x80069020`) |
/// | `+0x540` | fixed-capacity array, `2` elements of `0x1BC` |
/// | `+0x8B8` | fixed-capacity array, `0x14` elements of `0x1B8` |
/// | `+0x2B1C` | rail byte-buffer pointer, cleared |
/// | `+0x2B20` | rail length accumulator, cleared |
/// | `+0x2B24` | `u16` scratch counter, cleared |
///
/// The two arrays are built by the container constructor `0x802DC9A0`, which
/// takes `(this, element_constructor, element_destructor, element_size,
/// count)`. The head pair uses [`fn_80b03bf0`]/[`fn_80b03e20`], the trailing
/// chain uses [`fn_80b03cc0`]/[`fn_80b03d80`].
///
/// # Original
/// - Ghidra: `FUN_80b03b40` at `0x80B03B40` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03b40_FUN_80b03b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates heap memory, runs the base constructor, installs two containers
/// and clears three counters.
///
/// # Safety
/// The allocator and both element constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable store, both container shapes and every cleared
/// field are literal.
pub unsafe fn fn_80b03b40() -> usize {
    let actor = call1(FN_801628C0, 0x2B40) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(EN67_VT_80B66498));
        call1(FN_80069020, (actor + 0x524) as u32);
        call5(
            FN_802DC9A0,
            (actor + 0x540) as u32,
            crate::platform::rel(0x80B0_3BF0),
            crate::platform::rel(0x80B0_3E20),
            0x1BC,
            2,
        );
        call5(
            FN_802DC9A0,
            (actor + 0x8B8) as u32,
            crate::platform::rel(0x80B0_3CC0),
            crate::platform::rel(0x80B0_3D80),
            0x1B8,
            0x14,
        );
        platform::write_u32(actor + 0x2B1C, 0);
        platform::write_u32(actor + 0x2B20, 0);
        platform::write_u16(actor + 0x2B24, 0);
    }
    actor
}

/// Constructs one element of the head pair (`0x1BC` bytes).
///
/// The element stores the base vtable, a null link, an embedded list/owner at
/// `+0x8`, two holder pairs (`+0x48`/`+0x78`), an animation holder at `+0xC8`
/// and finally the head class vtable `0x80B66718`. The holder at `+0x48` is
/// written twice: `0x803295D8` first, then `0x80329518`.
///
/// # Original
/// - Ghidra: `FUN_80b03bf0` at `0x80B03BF0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03bf0_FUN_80b03bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: storage for one element; the caller owns it.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Writes the vtables and the cleared fields listed above and runs three
/// embedded constructors.
///
/// # Safety
/// `element` must point at `0x1BC` writable bytes.
///
/// # Confidence
/// high - every store and every embedded constructor is literal; the store
/// order (including the double write at `+0x48`) is preserved.
pub unsafe fn fn_80b03bf0(element: usize) -> usize {
    platform::write_u32(element, crate::platform::rel(EN67_VT_80B66724));
    platform::write_u32(element + 4, 0);
    call1(FN_80169CD0, (element + 8) as u32);
    platform::write_u32(element + 0x4C, 0);
    platform::write_u32(element + 0x48, EN67_DAT_803295D8);
    platform::write_u32(element + 0x50, 0);
    call1(FN_8016A5E0, (element + 0x54) as u32);
    platform::write_u32(element + 0x70, 0);
    platform::write_u32(element + 0x48, EN67_DAT_80329518);
    platform::write_u32(element + 0x74, 0);
    platform::write_u32(element + 0x78, EN67_DAT_803295D8);
    platform::write_u32(element + 0x7C, 0);
    platform::write_u32(element + 0x80, 0);
    call1(FN_8016A5E0, (element + 0x84) as u32);
    platform::write_u32(element + 0xA0, 0);
    platform::write_u32(element + 0x78, EN67_DAT_80329578);
    call1(FN_8007F7A0, (element + 0xC8) as u32);
    platform::write_u32(element + 0x1B0, 0);
    platform::write_u16(element + 0x1B4, 0);
    platform::write_u32(element, crate::platform::rel(EN67_VT_80B66718));
    element
}

/// Constructs one element of the trailing chain (`0x1B8` bytes).
///
/// Identical to [`fn_80b03bf0`] except that the base vtable `0x80B66724` is
/// kept; only the two head elements are promoted to `0x80B66718`.
///
/// # Original
/// - Ghidra: `FUN_80b03cc0` at `0x80B03CC0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03cc0_FUN_80b03cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: storage for one trailing element.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Same stores as [`fn_80b03bf0`], minus the final vtable write.
///
/// # Safety
/// `element` must point at `0x1B8` writable bytes.
///
/// # Confidence
/// high - the body is the sibling with the final store removed, which is
/// exactly what the export shows.
pub unsafe fn fn_80b03cc0(element: usize) -> usize {
    platform::write_u32(element, crate::platform::rel(EN67_VT_80B66724));
    platform::write_u32(element + 4, 0);
    call1(FN_80169CD0, (element + 8) as u32);
    platform::write_u32(element + 0x4C, 0);
    platform::write_u32(element + 0x48, EN67_DAT_803295D8);
    platform::write_u32(element + 0x50, 0);
    call1(FN_8016A5E0, (element + 0x54) as u32);
    platform::write_u32(element + 0x70, 0);
    platform::write_u32(element + 0x48, EN67_DAT_80329518);
    platform::write_u32(element + 0x74, 0);
    platform::write_u32(element + 0x78, EN67_DAT_803295D8);
    platform::write_u32(element + 0x7C, 0);
    platform::write_u32(element + 0x80, 0);
    call1(FN_8016A5E0, (element + 0x84) as u32);
    platform::write_u32(element + 0xA0, 0);
    platform::write_u32(element + 0x78, EN67_DAT_80329578);
    call1(FN_8007F7A0, (element + 0xC8) as u32);
    platform::write_u32(element + 0x1B0, 0);
    platform::write_u16(element + 0x1B4, 0);
    element
}

/// Destructs one trailing element: restores the base vtable, then releases the
/// animation holder, both holder pairs and the embedded list.
///
/// # Original
/// - Ghidra: `FUN_80b03d80` at `0x80B03D80` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03d80_FUN_80b03d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: element to destruct; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Four holder releases with `-1` as the clip id and an optional free.
///
/// # Safety
/// `element` must be null or a live element.
///
/// # Confidence
/// high - the vtable store, the four releases and the guarded free are
/// literal, and the release offsets match the constructors.
pub unsafe fn fn_80b03d80(element: usize, mode: i32) -> usize {
    if element != 0 {
        platform::write_u32(element, crate::platform::rel(EN67_VT_80B66724));
        call1(FN_8007F950, (element + 0xC8) as u32);
        call2(FN_8007F810, (element + 0xC8) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (element + 0x78) as u32, 0xFFFF_FFFF);
        call2(FN_80165E70, (element + 0x48) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (element + 8) as u32, 0xFFFF_FFFF);
        if mode > 0 {
            call1(FN_802B9280, element as u32);
        }
    }
    element
}

/// Destructs one head element: writes the head vtable, then runs the same
/// teardown as [`fn_80b03d80`].
///
/// Ghidra prints a second, nested `!= 0` guard around the base teardown; it is
/// the inlined base destructor repeating the check and is always true here.
///
/// # Original
/// - Ghidra: `FUN_80b03e20` at `0x80B03E20` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03e20_FUN_80b03e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: head element to destruct; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Two vtable stores (head, then base), the four holder releases and an
/// optional free.
///
/// # Safety
/// `element` must be null or a live head element.
///
/// # Confidence
/// high - the two vtable stores and the release sequence are literal; the
/// duplicate guard is documented rather than reproduced.
pub unsafe fn fn_80b03e20(element: usize, mode: i32) -> usize {
    if element != 0 {
        platform::write_u32(element, crate::platform::rel(EN67_VT_80B66718));
        call1(FN_8007F950, (element + 0xC8) as u32);
        platform::write_u32(element, crate::platform::rel(EN67_VT_80B66724));
        call1(FN_8007F950, (element + 0xC8) as u32);
        call2(FN_8007F810, (element + 0xC8) as u32, 0xFFFF_FFFF);
        call2(FN_801676A0, (element + 0x78) as u32, 0xFFFF_FFFF);
        call2(FN_80165E70, (element + 0x48) as u32, 0xFFFF_FFFF);
        call2(FN_80169D20, (element + 8) as u32, 0xFFFF_FFFF);
        if mode > 0 {
            call1(FN_802B9280, element as u32);
        }
    }
    element
}

// ---------------------------------------------------------------------------
// Segment-wide frame operations
// ---------------------------------------------------------------------------

/// Rebuilds the whole chain for one frame: opens a render list, re-places every
/// segment, then commits the list.
///
/// The render list is opened on the actor sub-object at `+0x524` with the
/// global batch word `0x80377C48`; [`fn_80b04d00`] installs the model of every
/// segment and `0x80B04E90` rebuilds the rail byte buffer.
///
/// # Original
/// - Ghidra: `FUN_80b04a30` at `0x80B04A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04a30_FUN_80b04a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Opens and commits a render list and re-binds every segment model.
///
/// # Safety
/// The actor and the actor sub-object must be valid.
///
/// # Confidence
/// medium - the call order and the six arguments are literal, but
/// `0x80B04E90` (the rail-buffer builder) is still untranslated, so it is
/// called by address.
pub unsafe fn fn_80b04a30(actor: usize) {
    call6(
        FN_8016A960,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0,
    );
    platform::in_frame(crate::platform::rel(0x80B0_4D00u32), || fn_80b04d00(actor));
    // untranslated: 0x80B04E90 fills the rail direction buffer; kept by
    // address so the call order stays literal.
    call1(crate::platform::rel(0x80B0_4E90), actor as u32);
    call1(FN_8016A9B0, (actor + 0x524) as u32);
}

/// Releases the two clip holders of every segment.
///
/// # Original
/// - Ghidra: `FUN_80b04c90` at `0x80B04C90` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04c90_FUN_80b04c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Two holder releases on the two fixed segments and two per trailing segment.
///
/// # Safety
/// Every segment's holders must expose valid vtables.
///
/// # Confidence
/// high - the two fixed receivers, the loop bound and the `0x1B8` stride are
/// explicit.
pub unsafe fn fn_80b04c90(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_40D0u32), || fn_80b040d0(actor + 0x540));
    platform::in_frame(crate::platform::rel(0x80B0_40D0u32), || fn_80b040d0(actor + 0x6FC));
    let count = platform::read_i32(actor + 0x2B18);
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80B0_40D0u32), || fn_80b040d0(element));
        element += 0x1B8;
        index += 1;
    }
}

/// Binds the rail model of every segment (head, second and each trailing one).
///
/// # Original
/// - Ghidra: `FUN_80b04d00` at `0x80B04D00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04d00_FUN_80b04d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the animation context is at `+0x524`.
///
/// # Side effects
/// Loads the model on the two fixed segments and on every trailing segment.
///
/// # Safety
/// The resource manager, the animation context and every segment must be valid.
///
/// # Confidence
/// high - the three receivers, the loop bound and the `0x1B8` stride are
/// explicit.
pub unsafe fn fn_80b04d00(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_3ED0u32), || fn_80b03ed0(actor + 0x540, actor + 0x524));
    platform::in_frame(crate::platform::rel(0x80B0_3ED0u32), || fn_80b03ed0(actor + 0x6FC, actor + 0x524));
    let count = platform::read_i32(actor + 0x2B18);
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80B0_3ED0u32), || fn_80b03ed0(element, actor + 0x524));
        element += 0x1B8;
        index += 1;
    }
}

/// Resets every segment through its holder's vtable `+0x10` slot.
///
/// # Original
/// - Ghidra: `FUN_80b04d80` at `0x80B04D80` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04d80_FUN_80b04d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Three virtual calls per segment.
///
/// # Safety
/// Every segment's holders must expose valid vtables.
///
/// # Confidence
/// high - the receivers, the loop bound and the stride are explicit.
pub unsafe fn fn_80b04d80(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_4060u32), || fn_80b04060(actor + 0x540));
    platform::in_frame(crate::platform::rel(0x80B0_4060u32), || fn_80b04060(actor + 0x6FC));
    let count = platform::read_i32(actor + 0x2B18);
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80B0_4060u32), || fn_80b04060(element));
        element += 0x1B8;
        index += 1;
    }
}

/// Selects the per-variant word from the table at `0x80B66480`.
///
/// The variant index is the top nibble of the spawn word at `+4`
/// (`>> 0x1A`), scaled to a byte offset (`& 0x3C`), and the selected word is
/// stored at `+0x2B28`.
///
/// # Original
/// - Ghidra: `FUN_80b04df0` at `0x80B04DF0` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04df0_FUN_80b04df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the spawn word is at `+4`.
///
/// # Side effects
/// One word write at `+0x2B28`.
///
/// # Safety
/// The table at `0x80B66480` must hold four readable words.
///
/// # Confidence
/// high - the index mask and the table address are literal; the word's meaning
/// (a state descriptor pointer) is inferred from its use as a vtable receiver.
pub unsafe fn fn_80b04df0(actor: usize) {
    let index = ((platform::read_u32(actor + 4) >> 0x1A) & 0x3C) as usize;
    platform::write_u32(
        actor + 0x2B28,
        platform::read_u32(crate::platform::rel(EN67_DAT_80B66480) + index),
    );
}

/// Releases the follow controller of every segment and marks the second
/// segment as released.
///
/// # Original
/// - Ghidra: `FUN_80b04e10` at `0x80B04E10` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04e10_FUN_80b04e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the flag word of the second segment is at
///   `+0x894` (`+0x6FC + 0x198`).
///
/// # Side effects
/// Sets bit 0 of the second segment's flag word and runs the follow-controller
/// release on every segment.
///
/// # Safety
/// Every segment's `+0x1B0` follow target must be readable.
///
/// # Confidence
/// high - the two fixed receivers, the flag store and the loop are literal;
/// the flag/offset identity (`0x894 = 0x6FC + 0x198`) is arithmetic.
pub unsafe fn fn_80b04e10(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80B0_4340u32), || fn_80b04340(actor + 0x540));
    platform::in_frame(crate::platform::rel(0x80B0_4340u32), || fn_80b04340(actor + 0x6FC));
    platform::write_u32(
        actor + 0x894,
        platform::read_u32(actor + 0x894) | 1,
    );
    let count = platform::read_i32(actor + 0x2B18);
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80B0_4340u32), || fn_80b04340(element));
        element += 0x1B8;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// Position and timing helpers
// ---------------------------------------------------------------------------

/// Shifts the recorded positions one segment down the chain and seeds the head.
///
/// Every trailing segment copies the position of the segment in front of it
/// (descending, so the copy is non-destructive) with `z` forced to the constant
/// `0x80B31A9C`; the head's position at `+0x5E4`/`+0x5E8` then becomes the first
/// trailing segment's position. This is the chain-trail used by the frame
/// handlers below.
///
/// # Original
/// - Ghidra: `FUN_80b054d0` at `0x80B054D0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b054d0_FUN_80b054d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Writes `+0xA4`/`+0xA8`/`+0xAC` of every trailing segment from index `1` up,
/// plus `+0x95C`/`+0x960`/`+0x964` of segment `0`.
///
/// # Safety
/// The trailing array must hold `count` elements of `0x1B8` bytes.
///
/// # Confidence
/// high - both pointer walks, the `0x1B8` stride and the three tail stores are
/// literal; the descending index form is the same order the two pointers use.
pub unsafe fn fn_80b054d0(actor: usize) {
    let count = platform::read_i32(actor + 0x2B18);
    // z of the whole chain, in `0x80B31A9C` (the export re-reads the same word
    // for the tail; one read is enough).
    let z = platform::read_u32(crate::platform::rel(0x80B3_1A9C));

    let mut index = count - 1;
    while 0 < index {
        let source = actor + (index as usize - 1) * 0x1B8 + 0x8B8;
        let target = actor + index as usize * 0x1B8 + 0x8B8;
        platform::write_u32(target + 0xA4, platform::read_u32(source + 0xA4));
        platform::write_u32(target + 0xA8, platform::read_u32(source + 0xA8));
        platform::write_u32(target + 0xAC, z);
        index -= 1;
    }

    // Head position into trailing segment 0 (`0x8B8 + 0xA4 = 0x95C`).
    platform::write_u32(actor + 0x95C, platform::read_u32(actor + 0x5E4));
    platform::write_u32(actor + 0x960, platform::read_u32(actor + 0x5E8));
    platform::write_u32(actor + 0x964, z);
}

/// Copies the head position into the second segment's position triple.
///
/// # Original
/// - Ghidra: `FUN_80b055d0` at `0x80B055D0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b055d0_FUN_80b055d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// `actor` must be writable and `+0x5E4` readable.
///
/// # Confidence
/// high - three word copies and the constant `z` are the whole body.
pub unsafe fn fn_80b055d0(actor: usize) {
    let z = platform::read_u32(crate::platform::rel(0x80B3_1A9C));
    platform::write_u32(actor + 0xAC, platform::read_u32(actor + 0x5E4));
    platform::write_u32(actor + 0xB0, platform::read_u32(actor + 0x5E8));
    platform::write_u32(actor + 0xB4, z);
}

/// Tests whether the actor's `+0x7A4` height is still below the stage floor.
///
/// The floor is `frame->+0x3C - frame->+0x44` (where `frame` is the pointer at
/// `0x80429E00`) minus the step length `0x80B31A74`.
///
/// # Original
/// - Ghidra: `FUN_80b05620` at `0x80B05620` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05620_FUN_80b05620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Returns
/// `true` while the actor is below the floor.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80429E00` must hold a valid frame pointer.
///
/// # Confidence
/// high - the pointer indirection, both frame fields and the threshold are
/// explicit.
pub unsafe fn fn_80b05620(actor: usize) -> bool {
    let frame = platform::read_u32(0x8042_9E00) as usize;
    read_f32(actor + 0x7A4)
        < (read_f32(frame + 0x3C) - read_f32(frame + 0x44)) - read_f32(crate::platform::rel(0x80B3_1A74))
}

/// Reports whether the actor's controller already left the running state and
/// the frame timer passed the `+0xAC` mark.
///
/// The controller is reached through `+0x394`; `0x80B78498` is the state name
/// the actor is still in while it walks. When the name still matches, the
/// function reports `false`; otherwise it compares
/// `0x80B31AA8 + frame->+0x38 + frame->+0x40` against `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80b05670` at `0x80B05670` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05670_FUN_80b05670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Returns
/// `true` when the state changed and the timer has run out.
///
/// # Side effects
/// One controller accessor and one name comparison; nothing is written.
///
/// # Safety
/// The controller at `+0x394` and the frame pointer at `0x80429E00` must be
/// valid.
///
/// # Confidence
/// medium - the name comparison and the two frame fields are literal, but the
/// `+0x394` controller and the `0x80B78498` state name are identified from the
/// sibling callbacks in this module rather than from a symbol.
pub unsafe fn fn_80b05670(actor: usize) -> bool {
    if state_has_name(controller_state(actor + 0x394), crate::platform::rel(0x80B7_8498)) != 0 {
        return false;
    }

    let frame = platform::read_u32(0x8042_9E00) as usize;
    // observed 0x80B056E4/0x80B056E8: `fadds f2,f3,f2` (0x38 + 0x40) first, then
    // `fadds f0,f0,f2` (const + that).
    read_f32(crate::platform::rel(0x80B3_1AA8))
        + (read_f32(frame + 0x38) + read_f32(frame + 0x40))
        <= read_f32(actor + 0xAC)
}

/// Frees a star-coin object and returns it, so the caller can chain the free.
///
/// # Original
/// - Ghidra: `FUN_80b068d0` at `0x80B068D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b068d0_FUN_80b068d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base teardown `0x8015F800(this, 0)` and, for a positive `mode`, the
/// heap release `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null, and both callees must be callable.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn fn_80b068d0(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN82_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN82_FN_802B9280, this as u32);
        }
    }
    this
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80b069f0` at `0x80B069F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b069f0_FUN_80b069f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80b069f0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the 48-byte argument-swapping forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b06a20` at `0x80B06A20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b06a20_FUN_80b06a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80b069f0`]; only the address differs.
pub unsafe fn fn_80b06a20(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 130b.8 `0x80B04A90` chain-segment initialiser --------------------------

/// Lays out the `n+2` segments of the chain actor along -x at a 16-unit pitch.
///
/// The head is `this+0x540`, the `n` body segments start at `this+0x8B8` with a
/// `0x1B8` stride, and the tail is `this+0x6FC`. The seed comes from a 16-byte
/// entry of the stage-object section table selected by `(word >> 4) & 0xF` and
/// `((word >> 8) & 0xFF0)`: its two `s16` fields become
/// `x = 8.0 + a + 16*n` and `y = -b - 8.0`. Each segment is placed through
/// [`fn_80b04270`] with z `1516.0` (head/tail) or `1500.0` (body); the raw
/// `(word >> 20) & 1` fourth argument is dead because the callee overwrites
/// `r6` before `0x8007FA40`. The tail closes with `+0x6EC = n+1`, `+0x8A8 = 1`
/// and the `(word >> 8) & 3` variant in `+0x6F8`/`+0x8B4`.
///
/// # Original
/// - Ghidra: `FUN_80b04a90` at `0x80B04A90` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04a90_FUN_80b04a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain actor; `+4` stage descriptor, `+0x2B18` segment count,
///   `+0x540`/`+0x8B8`/`+0x6FC` segment objects.
///
/// # Side effects
/// Places every segment, then writes `+0x6EC`, `+0x6F8`, `+0x8A8` and `+0x8B4`.
///
/// # Safety
/// `this`, the stage section record and the area block must be live.
///
/// # Confidence
/// medium - every offset, stride and float is literal; the area-null guard is
/// kept but the port returns instead of reproducing the original's read through
/// address `0x3C` (the guard is dead in practice).
pub unsafe fn fn_80b04a90(this: usize) {
    let word = platform::read_u32(this + 4);
    let section = call1(0x800D_90C0, (word >> 4) & 0xF) as usize;

    let mut area = platform::read_u32(DAT_80429E98) as usize
        + platform::read_u8(
            (platform::read_u32(DAT_8042A1C8) as usize).wrapping_add(0x120E),
        ) as usize
            * 0x3B0;
    if platform::read_u32(area + 0x2C) == 0 {
        // observed 0x80B04B00/0x80B04B08: the record is cleared to null and the
        // stream then still reads its `+0x3C` word, i.e. `*(u32 *)0x3C`.
        area = 0;
    }

    let segments = platform::read_u16(section + 2) as usize;
    let table = platform::read_u32(area + 0x3C) as usize
        + segments * 0x10
        + ((word >> 8) & 0xFF0) as usize;
    let a = read_i16(table);
    let b = read_i16(table + 2);

    let count = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() as i32;
    // observed: the raw `mode = (word >> 20) & 1` in r6 is overwritten by the
    // callee before `0x8007FA40`, so `0x80B04270` takes only three arguments.
    let mut x = read_f32(crate::platform::rel(0x80B3_1A60))
        + (a as f32 + read_f32(crate::platform::rel(0x80B3_1A74)) * count as f32);
    let y = -(b as f32) - read_f32(crate::platform::rel(0x80B3_1A60));

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, x);
    write_f32(base + 4, y);
    write_f32(base + 8, read_f32(crate::platform::rel(0x80B3_1A98)));
    platform::in_frame(crate::platform::rel(0x80B0_4270u32), || fn_80b04270(this + 0x540, this, base));

    for i in 0..count {
        write_f32(base, x);
        write_f32(base + 8, read_f32(crate::platform::rel(0x80B3_1A9C)));
        platform::in_frame(crate::platform::rel(0x80B0_4270u32), || fn_80b04270(this + 0x8B8 + i as usize * 0x1B8, this, base));
        x -= read_f32(crate::platform::rel(0x80B3_1A74));
    }

    write_f32(base, x);
    write_f32(base + 8, read_f32(crate::platform::rel(0x80B3_1A98)));
    platform::in_frame(crate::platform::rel(0x80B0_4270u32), || fn_80b04270(this + 0x6FC, this, base));

    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_6ec((count + 1) as u32);
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_8a8(1);
    let variant = (word >> 8) & 3;
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_6f8(variant);
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_8b4(variant);
}

/// Builds the per-unit direction byte buffer of one stage-section polyline.
///
/// The object's `+4` word packs the section nibble (`(p >> 4) & 0xF`), the
/// starting point index (`(p >> 12) & 0xFF`) and a point offset (`(p >> 8) &
/// 0xFF0`). The point array is `points + entry[2] * 0x10` inside the current
/// stage section (`layer + section_index * 0x3B0`, with `+0x3C` the section's
/// point table); each point is 16 bytes and the direction of a step is computed
/// from the difference of the two points' `s16` x/y divided by 16.
///
/// Pass 1 sums `|dx| + |dy|` over the requested run and stores it at `+0x2B20`,
/// then allocates `total + 2` bytes at `+0x2B1C`. Pass 2 walks the same run and
/// writes, per segment, `min(|dx|, |dy|)` `(hdir, vdir)` pairs followed by the
/// excess as single direction bytes: `3`/`4` for a negative/positive dx and
/// `1`/`2` for a negative/positive dy, `0` for a zero component. The buffer's
/// first and last bytes are zeroed, so it is a NUL-terminated direction string
/// of exactly `total` steps.
///
/// # Original
/// - Ghidra: `FUN_80b04e90` at `0x80B04E90` (1592 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04e90_FUN_80b04e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the stage object; `+4` the packed section/start/offset word,
///   `+0x2B1C` the allocated buffer and `+0x2B20` the step count.
///
/// # Side effects
/// Writes `+0x2B20`, allocates through `0x802B9250` into `+0x2B1C` and fills
/// that buffer. When the section's `+0x2C` word is zero the code clears its
/// section pointer and then still reads `0x3C`, i.e. it dereferences the null
/// record; the port reproduces that address computation.
///
/// # Safety
/// The object's `+4` word must describe a section that has the point table the
/// nibble selects; the allocator must be callable.
///
/// # Confidence
/// high - all 398 instructions decode; every offset, mask and direction byte is
/// literal, there is no float and no indirect call, and the two emission arms
/// are the export's two `min`/excess cases.
pub unsafe fn fn_80b04e90(this: usize) {
    // observed: `lwz r0,4(r3)` / `rlwinm r3,r0,28,28,31` / `bl 0x800D90C0`.
    let param = platform::read_u32(this + 4);
    let entry = call1(W156_FN_800D90C0, (param >> 4) & 0xF) as usize;

    // observed: `lwz r4,-0x5E38(r4=0x80430000)` (0x8042A1C8) / `lbz r0,0x120E(r4)`
    // / `mulli r0,r0,0x3B0` / `lwz r5,-0x6168(r5)` (0x80429E98) / `add`.
    let section_index = platform::read_u8(platform::read_u32(W156_PTR_8042A1C8) as usize + 0x120E);
    let mut section = platform::read_u32(W156_PTR_80429E98) as usize + section_index as usize * 0x3B0;
    // observed: `lwz r0,0x2C(r4)` / `cmpwi` / `beq` -> `li r4,0`.
    if platform::read_u32(section + 0x2C) == 0 {
        section = 0;
    }

    // observed: `lhz r0,2(r3)` (point base selector), `lwz r6,4(r30)` /
    // `rlwinm r4,r6,24,20,27` (offset), `lwz r5,0x3C(r4)` (point table),
    // `lhz r3,4(r3)` (point count).
    let count = platform::read_u16(entry + 4) as i32;
    let points = (((param >> 8) & 0xFF0) as usize)
        + platform::read_u32(section + 0x3C) as usize
        + platform::read_u16(entry + 2) as usize * 0x10;
    let start = ((param >> 12) & 0xFF) as i32;

    // observed: the first pass walks from `start` to `count - 1`, one 16-byte
    // point per iteration, and uses `lha`/`srawi 4` for both components.
    let mut total = 0i32;
    let mut point = points;
    for _ in start..(count - 1) {
        let dx = ((read_i16(point + 0x10) as i32) >> 4)
            - ((read_i16(point) as i32) >> 4);
        let dy = ((read_i16(point + 0x12) as i32) >> 4)
            - ((read_i16(point + 2) as i32) >> 4);
        // observed: two `bl 0x802DE514` calls, results added as `s16`.
        let ax = call1(W156_FN_802DE514, dx as u32) as u16 as i16 as i32;
        let ay = call1(W156_FN_802DE514, dy as u32) as u16 as i16 as i32;
        total = total
            .wrapping_add(ax)
            .wrapping_add(ay);
        point += 0x10;
    }
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b20(total as u32);
    // observed: `addi r3,r16,2` / `bl 0x802B9250` / `stw r3,0x2B1C(r30)`.
    let buffer = call1(W156_FN_802B9250, total.wrapping_add(2) as u32) as usize;
    crate::game::layouts::DaEnSnakeBlock::at(this as usize).set_unk_2b1c(buffer as u32);

    // observed: `li r8,1` (out offset) then the same run again; the doubled
    // stores of the export are the compiler's unrolled fill of the two
    // direction bytes per step.
    let mut out = 1usize;
    let mut point = points;
    for _ in start..(count - 1) {
        // observed: `lha`/`srawi 4`/`subf` then the `(short)` truncation.
        let dx = (((read_i16(point + 0x10) as i32) >> 4)
            - ((read_i16(point) as i32) >> 4)) as i16;
        let dy = (((read_i16(point + 0x12) as i32) >> 4)
            - ((read_i16(point + 2) as i32) >> 4)) as i16;
        let ax = call1(W156_FN_802DE514, dx as i32 as u32) as u16 as i16 as i32;
        let ay = call1(W156_FN_802DE514, dy as i32 as u32) as u16 as i16 as i32;
        // observed: three-way sign selects into the hdir/vdir bytes.
        let hdir = if dx < 0 {
            3u8
        } else if dx > 0 {
            4u8
        } else {
            0u8
        };
        let vdir = if dy < 0 {
            1u8
        } else if dy > 0 {
            2u8
        } else {
            0u8
        };
        // observed: `if (ay < ax)` selects the pair-then-hdir arm; the other
        // arm emits pair-then-vdir.
        if ay < ax {
            for _ in 0..ay {
                platform::write_u8(buffer + out, hdir);
                platform::write_u8(buffer + out + 1, vdir);
                out += 2;
            }
            let mut excess = ax - ay;
            while excess > 0 {
                platform::write_u8(buffer + out, hdir);
                out += 1;
                excess -= 1;
            }
        } else {
            for _ in 0..ax {
                platform::write_u8(buffer + out, hdir);
                platform::write_u8(buffer + out + 1, vdir);
                out += 2;
            }
            let mut excess = ay - ax;
            while excess > 0 {
                platform::write_u8(buffer + out, vdir);
                out += 1;
                excess -= 1;
            }
        }
        point += 0x10;
    }

    // observed: `**(0x2B1C) = 0` and `*(0x2B1C + total + 1) = 0`.
    platform::write_u8(buffer, 0);
    platform::write_u8(buffer + (total as usize) + 1, 0);
}
