//! `daEnSnakeBlock_c`: 7 functions.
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
    let rail = platform::read_u32(actor + 0x2B1C) as usize;
    fn_80b043f0(actor + 0x540, rail);
    fn_80b043f0(actor + 0x6FC, rail);
    let count = platform::read_i32(actor + 0x2B18);
    let mut element = actor + 0x8B8;
    let mut index = 0;
    while index < count {
        fn_80b043f0(element, rail);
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
    if platform::read_u8(actor + 0x6E4) != 0 {
        call1(FN_8007F950, (actor + 0x608) as u32);
    }
    fn_80b043c0(actor + 0x540);
    write_f32(
        actor + 0x5E4,
        read_f32(actor + 0x5E4) + read_f32(actor + 0x5F0),
    );
    write_f32(
        actor + 0x5E8,
        read_f32(actor + 0x5E8) + read_f32(actor + 0x5F4),
    );
    write_f32(
        actor + 0x5EC,
        read_f32(actor + 0x5EC) + read_f32(actor + 0x5F8),
    );

    if (platform::read_i32(actor + 0x2B18) << 3) < platform::read_i32(actor + 0x2B30) {
        if platform::read_u8(actor + 0x8A0) != 0 {
            call1(FN_8007F950, (actor + 0x7C4) as u32);
        }
        fn_80b043c0(actor + 0x6FC);
        write_f32(
            actor + 0x7A0,
            read_f32(actor + 0x7A0) + read_f32(actor + 0x7AC),
        );
        write_f32(
            actor + 0x7A4,
            read_f32(actor + 0x7A4) + read_f32(actor + 0x7B0),
        );
        write_f32(
            actor + 0x7A8,
            read_f32(actor + 0x7A8) + read_f32(actor + 0x7B4),
        );
    }

    let mut limit = platform::read_i32(actor + 0x2B30) >> 3;
    let last = platform::read_i32(actor + 0x2B18) - 1;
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

    platform::write_i32(
        actor + 0x2B30,
        platform::read_i32(actor + 0x2B30) + 1,
    );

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
    if platform::read_u8(actor + 0x6E4) != 0 {
        call1(FN_8007F950, (actor + 0x608) as u32);
    }
    fn_80b043c0(actor + 0x540);
    write_f32(
        actor + 0x5E4,
        read_f32(actor + 0x5E4) + read_f32(actor + 0x5F0),
    );
    write_f32(
        actor + 0x5E8,
        read_f32(actor + 0x5E8) + read_f32(actor + 0x5F4),
    );
    write_f32(
        actor + 0x5EC,
        read_f32(actor + 0x5EC) + read_f32(actor + 0x5F8),
    );

    if platform::read_u8(actor + 0x8A0) != 0 {
        call1(FN_8007F950, (actor + 0x7C4) as u32);
    }
    fn_80b043c0(actor + 0x6FC);
    write_f32(
        actor + 0x7A0,
        read_f32(actor + 0x7A0) + read_f32(actor + 0x7AC),
    );
    write_f32(
        actor + 0x7A4,
        read_f32(actor + 0x7A4) + read_f32(actor + 0x7B0),
    );
    write_f32(
        actor + 0x7A8,
        read_f32(actor + 0x7A8) + read_f32(actor + 0x7B4),
    );

    let count = platform::read_i32(actor + 0x2B18);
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
            // observed: the `"create"` name at `0x80B66490` is dropped by the
            // translated callee, which resolves the clip from `+4`.
            fn_80b04120(segment);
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
    // observed: `fn_80b04120` resolves the clip from `+4`; the two name literals
    // ("create"/"ridden") are dropped by that translated callee.
    fn_80b04120(this + 0x540);
    call3_f64(FN_80166310, read_f32(crate::platform::rel(0x80B3_1A58)) as f64, (this + 0x588) as u32, 0);
    call3_f64(FN_801662F0, read_f32(crate::platform::rel(0x80B3_1AAC)) as f64, (this + 0x588) as u32, 0);
    fn_80b04120(this + 0x6FC);
    fn_80b04120(this + 0x8B8);

    let segments = crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() as i32;
    let mut i = 1;
    while i < segments {
        fn_80b04120(this + 0xA70 + (i as usize - 1) * 0x1B8);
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
    fn_80b04120(this + 0x540);
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x588) as u32, 0);
    fn_80b04120(this + 0x6FC);
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x744) as u32, 0);

    let mut k = 0u32;
    while k < crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() {
        let segment = this + 0x8B8 + k as usize * 0x1B8;
        fn_80b04120(segment);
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
    fn_80b04120(this + 0x540);
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x588) as u32, 0);
    fn_80b04120(this + 0x6FC);
    call3_f64(FN_80166310, read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64, (this + 0x744) as u32, 0);

    let mut k = 0u32;
    while k < crate::game::layouts::DaEnSnakeBlock::at(this as usize).unk_2b18() {
        let segment = this + 0x8B8 + k as usize * 0x1B8;
        fn_80b04120(segment);
        call3_f64(
            FN_80166310,
            read_f32(crate::platform::rel(W154_F32_80B31A58)) as f64,
            (segment + 0x48) as u32,
            0,
        );
        k += 1;
    }
}
