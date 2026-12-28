//! `dSmallScore_c`: 15 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;
    use crate::game::layouts::{DSmallScore};
    use crate::game::layouts::{LytPane};
    use crate::game::layouts::{UirSmallScoreCounterObject};


// ===========================================================================
// 5. Per-frame node animation (0x800156B0, 0x80015C10)
// ===========================================================================

/// Updates a four-float interpolation record and its active byte.
///
/// When the state poll at `0x800B54B0` returns a zero byte, the body reads
/// the `u16` counter at `**0x8042A480 + 0x06` and derives a
/// half-speed step between the record's two boundary floats. The four values
/// are always written, even on the nonzero path (where they are zero).
///
/// # Original
/// - Ghidra: `FUN_800156B0` at `0x800156B0` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800156b0_FUN_800156b0.c`
///
/// # Arguments
/// * `this` - record with boundaries at `+0x1C4`/`+0x1C8` and output at
///   `+0x94..+0xA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the no-argument state poll; reads one global pointer and one `u16`;
/// writes four floats and one byte.
///
/// # Safety
/// `this` must be writable through `+0xA4`; the global pointer must be valid.
///
/// # Confidence
/// medium - the arithmetic is exact, but the Ghidra C inverts the branch and
/// the `+0xA4` boolean; this body follows the instruction stream.
pub unsafe fn small_score_scissor_mask_set(this: usize) {
    let score = DSmallScore::at(this);
    let zero = read_f32(SDA_ZERO_F32);
    // observed 0x800156E0: call through the 0x800B54B0 thunk; no arguments.
    let active = call0_r(0x800B_54B0) as u8 != 0;

    let mut local_24 = zero;
    let mut local_20 = zero;
    let mut local_1c = zero;
    let mut flag = 0u8;

    // observed 0x800156E8: `bne` skips the block when the poll byte is
    // non-zero, so the scissor values are only computed when it is zero.
    if !active {
        let globals = platform::read_u32(SDA_FRAME_COUNTER_PTR) as usize;
        let counter_object = platform::read_u32(globals) as usize;
        let counter_object_fields = UirSmallScoreCounterObject::at(counter_object);
        let counter = counter_object_fields.unk_6() as f32;
        local_1c = score.unk_1c8();
        local_20 = score.unk_1c4();
        // observed: 0.5 * (counter - this[+0x1C8]), computed in single
        // precision after the 0x43300000 integer conversion.
        local_24 = read_f32(SDA_HALF_F32) * (counter - score.unk_1c8());
        flag = 1;
    }

    // observed 0x8001573C..0x80015760: common store block.
    write_f32(this + DSmallScore::OFFSET_LAYOUT + 0x90, zero);
    write_f32(this + DSmallScore::OFFSET_LAYOUT + 0x94, local_24);
    write_f32(this + DSmallScore::OFFSET_LAYOUT + 0x98, local_20);
    write_f32(this + DSmallScore::OFFSET_LAYOUT + 0x9C, local_1c);
    platform::write_u8(this + DSmallScore::OFFSET_LAYOUT + 0xA0, flag);
}

/// Advances a coin-pane fade: step the scale, clamp the screen point and push
/// it into the pane's transform.
///
/// The body exits immediately when bit 0 of the pane's visibility byte at
/// `+0xBB` is clear. Otherwise it:
///
/// 1. compares the step at `+0x1A8` with zero;
/// 2. adds the step to the offset at `+0x1B8` and subtracts the decrement at
///    `+0x1B0` from the step;
/// 3. computes `x`/`y` from `+0x19C`/`+0x1A0` plus the offset, clamped by the
///    maximum at `+0x1F4`;
/// 4. passes the pair to `0x800B33D0` and writes the result to the pane at
///    `+0x2C`/`+0x30`/`+0x34`.
///
/// # Original
/// - Ghidra: `FUN_80015C10` at `0x80015C10` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015c10_FUN_80015c10.c`
///
/// # Arguments
/// * `this` - HUD node with the pane pointer at `+0x1D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B33D0(point2)`; writes three floats to the pane and two to
/// the node.
///
/// # Safety
/// `this` must be valid through `+0x1F4`; `*(this + 0x1D4)` must point to a
/// pane whose `+0xBB` byte and `+0x2C..+0x34` floats are accessible.
///
/// # Confidence
/// high for the flow and offsets; medium for the projection role of
/// `0x800B33D0`.
pub unsafe fn small_score_position_set(this: usize) {
    let score = DSmallScore::at(this);
    let pane = score.unk_1d4() as usize;
    // observed 0x80015C1C..0x80015C2C: `lbz +0xBB; rlwinm 0,31,31; beq`.
    if (LytPane::at(pane as usize).flags_bb() & 1) == 0 {
        return;
    }

    let zero = read_f32(SDA_ZERO_F32);
    let mut step = score.unk_1a8();
    // observed 0x80015C34..0x80015C5C: only `step <= 0` stores zero, so a NaN
    // takes the add arm.
    if !(step <= zero) {
        let offset = score.unk_1b8();
        score.set_unk_1b8(offset + step);
        let decrement = score.unk_1b0();
        score.set_unk_1a8(step - decrement);
    } else {
        score.set_unk_1a8(zero);
    }

    // observed 0x80015C60..0x80015C80: build the 2-float point.
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 2]);
    point[0] = score.unk_19c();
    point[1] = score.unk_1a0() + score.unk_1b8();
    let maximum = score.unk_1f4();
    if maximum <= point[1] {
        point[1] = maximum;
    }

    // observed 0x80015C84..0x80015C88.
    let _ = call1(FN_800B33D0, point.as_mut_ptr() as u32);

    // observed 0x80015C8C..0x80015CB8: reload the pane pointer, then store.
    let pane = score.unk_1d4() as usize;
    LytPane::at(pane as usize).translate().set_x(point[0]);
    LytPane::at(pane as usize).translate().set_y(point[1]);
    LytPane::at(pane as usize).translate().set_z(zero);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::{Dat80351ea8Data, Dat80351ebcData};
    use crate::game::layouts::{SmallScoreRow4};
    use crate::ui::hud::*;
    use crate::game::layouts::{DSmallScore};
    use crate::game::layouts::{LytPane};
    use crate::game::layouts::{SmallScoreColor};
    use crate::game::layouts::{UirSmallScoreEntry, UirSmallScorePosition};


// ===========================================================================
// Cluster 1: pointGet scene (layout at +0x04)
// ===========================================================================

/// Constructs the `pointGet` scene object: installs the scene vtable,
/// constructs the embedded layout at `+0x04`, and zeroes/initialises the
/// motion fields used by the coin pop-up.
///
/// The four words at `+0x19C..+0x1A8` are set to `0.0f` (start position and
/// current offset) and the two at `+0x1BC`/`+0x1C0` to `1.0f` (scale-like
/// factors). `+0x21C`/`+0x21D` (built flag, motion flag) and `+0x208` start at
/// zero.
///
/// # Original
/// - Ghidra: `FUN_80014f10` at `0x80014F10` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014f10_FUN_80014f10.c`
///
/// # Arguments
/// - `this`: storage for the scene object; must be at least `0x220` bytes and
///   writable.
///
/// # Returns
/// `this`, so the caller can chain construction.
///
/// # Side effects
/// Writes `+0x00` (vtable), the layout object at `+0x04`, four `0.0f`, two
/// `1.0f`, and three zero bytes/words.
///
/// # Safety
/// `this` must point to writable target memory. The embedded layout
/// constructor writes through `this + 4`.
///
/// # Confidence
/// medium - the control flow is exact; the two constants are resolved from the
/// SDA2 image bytes, but the vtable/field roles are inferred.
///
/// Ghidra: 80014f10 80014f10_FUN_80014f10.c
pub unsafe fn small_score_ct(this: usize) -> usize {
    let score = DSmallScore::at(this);
    // +0x00: scene vtable (data address 0x802FF738).
    platform::write_u32(this, VT_POINT_GET);

    // +0x04: embedded nw4r::lyt::Layout.
    platform::call1(FN_800C8950, p32(this + 4));

    // +0x19C..+0x1A8: four copies of the SDA2 float 0.0f.
    score.set_unk_19c(read_f32(F32_SDA2_ZERO));
    score.set_unk_1a0(read_f32(F32_SDA2_ZERO));
    score.set_unk_1a4(read_f32(F32_SDA2_ZERO));
    score.set_unk_1a8(read_f32(F32_SDA2_ZERO));

    // +0x1BC/+0x1C0: two copies of the SDA2 float 1.0f.
    score.set_unk_1bc(read_f32(F32_SDA2_ONE));
    score.set_unk_1c0(read_f32(F32_SDA2_ONE));

    // +0x21C/+0x21D: build flag and motion flag.
    score.set_unk_21c(0);
    score.set_unk_21d(0);

    // +0x208: zero word (role unknown).
    score.set_unk_208(0);

    this
}

/// Builds the `pointGet` scene on first use: loads `pointGet_02.brlyt`,
/// resolves the six counter panes plus `N_coin_00`, starts the coin
/// animation, hides all eight objects, then marks the scene built.
///
/// Sequence (observed):
/// 1. guard on `+0x21D` (already built), else store the argument at `+0x88`;
/// 2. virtual `layout + 0x14` loads `pointGet_02.brlyt`;
/// 3. `0x80007220` fetches the layout's animation handle into `+0x1D4`;
/// 4. `0x800C8EB0` resolves the six-name table at `0x802FF700` into
///    `+0x1D8..+0x1F0`;
/// 5. `0x800C9A60` starts animation `0x67` at frame `0x32`;
/// 6. `0x800C8D60` resolves `N_coin_00` into `+0x1F0`;
/// 7. clears visibility bit 0 on `+0x1D4..+0x1F0` (all hidden);
/// 8. writes `+0x10 = 7`, `+0x1F8 = 4` (scene ready), `+0x21D = 1`,
///    `+0x21E/+0x21F/+0x221 = 0`.
///
/// # Original
/// - Ghidra: `FUN_80014ff0` at `0x80014FF0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014ff0_FUN_80014ff0.c`
///
/// # Arguments
/// - `this`: scene object from [`small_score_ct`].
/// - `arg`: stored at `+0x88` before the layout work (role unknown).
///
/// # Returns
/// Always `1`. The layout loader's own success/failure is not checked here.
///
/// # Side effects
/// Loads a layout archive, allocates panes/animation objects, writes the pane
/// slots `+0x1D4..+0x1F0`, clears the visibility bit on each, and updates the
/// scene state at `+0x1F8`.
///
/// # Safety
/// `this` must be a live scene object; the function dereferences the vtable at
/// `+0x0C` and each pane pointer it stores.
///
/// # Confidence
/// high - strings, pane tables, and the state constant are all observed; the
/// NW4R helper names are inferred from their call shapes.
///
/// Ghidra: 80014ff0 80014ff0_FUN_80014ff0.c
pub unsafe fn small_score_create_layout(this: usize, arg: u32) -> u32 {
    let score = DSmallScore::at(this);
    if score.unk_21d() == 0 {
        // +0x88: caller-supplied value (role unknown).
        score.layout().set_resource_accessor(arg);

        // Virtual method layout+0x14: load "pointGet_02.brlyt" into the layout.
        let load = vtable_method(this, 0x0C, 0x14);
        platform::call3(load, p32(this + 4), p32(S_POINTGET_02_BRLYT), 0);

        // +0x1D4: layout animation handle (0x80007220 = *(layout + 0x20)).
        let anim = platform::call1(FN_80007220, p32(this + 4));
        score.set_unk_1d4(anim);

        // +0x1D8..+0x1EF: six counter panes (T_100_00 .. T_coinPoint_00).
        call4(
            FN_800C8EB0,
            p32(this + 4),
            p32(TABLE_POINT_GET_PANES),
            p32(this + 0x1D8),
            6,
        );

        // Start animation 0x67 at frame 0x32 on the last resolved pane
        // (+0x1E8). 0x800CDC60 returns the global animation handle.
        let handle = call0_r(FN_800CDC60);
        call5(
            FN_800C9A60,
            score.unk_1e8(),
            handle,
            0x67,
            0x32,
            0,
        );

        // +0x1F0: one more pane, "N_coin_00".
        call4(
            FN_800C8D60,
            p32(this + 4),
            p32(TABLE_SDA_N_COIN_00),
            p32(this + 0x1F0),
            1,
        );

        // Hide every resolved object by clearing visibility bit 0 at +0xBB.
        // The order matches the Ghidra output; +0x1D4 is cleared last.
        for slot in [0x1D8usize, 0x1DC, 0x1E0, 0x1E4, 0x1E8, 0x1EC, 0x1F0, 0x1D4] {
            let obj = platform::read_u32(this + slot) as usize;
            LytPane::at(obj as usize).set_flags_bb(LytPane::at(obj as usize).flags_bb() & 0xFE);
        }

        // +0x10: layout mode/state byte; +0x1F8: scene state 4 = ready.
        platform::write_u8(this + DSmallScore::OFFSET_LAYOUT + 0xC, 7);
        score.set_unk_1f8(4);

        // +0x21D: built flag; +0x21E/+0x21F/+0x221: cleared sub-state flags.
        score.set_unk_21d(1);
        score.set_unk_21e(0);
        score.set_unk_21f(0);
        score.set_unk_221(0);
    }
    1
}

/// Tears the `pointGet` scene down when it is not in the ready state (`4`):
/// dispatches the unresolved jump table at `0x802DCBFC`, updates the coin
/// fade, then calls virtual `layout + 0x10`.
///
/// # Original
/// - Ghidra: `FUN_80015160` at `0x80015160` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015160_FUN_80015160.c`
///
/// # Arguments
/// - `this`: `pointGet` scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches the state-selected member function, runs the coin-pane tick, and
/// calls the virtual destructor-like method `layout + 0x10`.
///
/// # Safety
/// `this` must be a live scene object; `+0x0C` must hold a valid vtable.
///
/// # Confidence
/// high - `state * 12 + 0x802EDDA0` is the `r12` descriptor, `0x802DCBFC` is
/// the canonical [`crate::runtime::cpp::ptmf_scall`] dispatcher, the tick is
/// [`crate::game::actor::small_score_position_set`], and the final `lwz r12,0xC(r31)` /
/// `lwz r12,0x10(r12)` / `bcctrl` chain is [`vtable_method`].
///
/// Ghidra: 80015160 80015160_FUN_80015160.c
pub unsafe fn small_score_execute(this: usize) {
    let score = DSmallScore::at(this);
    let state = score.unk_1f8() as i32;
    if state != 4 {
        // observed: `mulli r0,r0,12`; `addi r4,0x802EDDA0`; `add r12,r4,r0`.
        let descriptor = DAT_802EDDA0.wrapping_add(state as usize * 12);
        interface_call_desc(Descriptor::new(descriptor), p32(this));

        crate::platform::in_frame(0x8001_5C10, || crate::game::actor::small_score_position_set(this));

        let close = vtable_method(this, 0x0C, 0x10);
        platform::call1(close, p32(this + 4));
    }
}

/// Re-inserts the scene's layout node into the global sorted list when the
/// scene has started but is not yet ready.
///
/// States `1..=3` are "in progress", `4` is "ready" (skip), `0` is idle
/// (skip). The insert is the sorted-list helper at `0x80163850`, reached
/// through the 4-byte thunk at `0x80006EA0`.
///
/// # Original
/// - Ghidra: `FUN_800151d0` at `0x800151D0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800151d0_FUN_800151d0.c`
///
/// # Arguments
/// - `this`: `pointGet` scene object; layout node at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May link the node into the global list at `0x80377AB0`.
///
/// # Safety
/// `this + 4` must be a valid list node (the list compares its `+0x0C` byte).
///
/// # Confidence
/// high - simple, fully observed control flow.
///
/// Ghidra: 800151d0 800151d0_FUN_800151d0.c
pub unsafe fn small_score_draw(this: usize) {
    let score = DSmallScore::at(this);
    let state = score.unk_1f8() as i32;
    if state == 4 {
        return;
    }
    if state < 1 {
        return;
    }
    platform::call1(THUNK_80163850, p32(this + 4));
}

/// Releases a `pointGet` coin-pop-up scene.
///
/// When `this` is non-null the global at `r13 - 0x5A78` is cleared, the
/// embedded layout at `+4` is destroyed with flag `-1`, and the storage is
/// freed when `flag > 0`.
///
/// # Original
/// - Ghidra: `FUN_80014f80` at `0x80014F80` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014f80_FUN_80014f80.c`
///
/// # Arguments
/// - `this`: scene object; `0` is accepted.
/// - `flag`: `> 0` frees the scene after teardown.
///
/// # Returns
/// `this`, matching the original return value.
///
/// # Side effects
/// Clears one SDA global, destroys `lyt::Layout` at `+4`, and may free the
/// object through `0x802B9280`.
///
/// # Safety
/// `this` must be a fully constructed scene or null.
///
/// # Confidence
/// high - two guarded calls and one store are all observed.
pub unsafe fn small_score_dt(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::write_u32(SDA_BASE - 0x5A78, 0);
        platform::call2(FN_800C89A0, p32(this + 4), 0xFFFF_FFFF);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Applies one coin-pop-up colour pair to the counter panes.
///
/// The two five-word colour tables at `0x80351EA8` and `0x80351EBC` are
/// initialised once, guarded by the SDA bytes at `r13 - 0x5A74` and
/// `r13 - 0x5A73`. The selected word of each table is then passed to virtual
/// slot `+0x28` of the objects at `+0x1DC`, once with selector `0` and once
/// with selector `2`.
///
/// # Original
/// - Ghidra: `FUN_80015210` at `0x80015210` (412 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015210_FUN_80015210.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
/// - `index`: colour-table entry, observed `0..=4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both colour tables once, sets two one-shot SDA flags, and calls the
/// colour setter on the `+0x1DC` object twice.
///
/// # Safety
/// `this + 0x1DC` must hold a readable object pointer with a vtable at `+0`.
///
/// # Confidence
/// medium - the stores and both virtual calls are exact; the `0..=4` table
/// bound is inferred from the five initialisers.
pub unsafe fn small_score_set_player1000_color(this: usize, index: u32) {
    let score = DSmallScore::at(this);
    if platform::read_u8(SDA_BASE - 0x5A74) == 0 {
        for (offset, value) in [
            0xFFu8, 0x78, 0x00, 0xFF, 0x32, 0xFA, 0x32, 0xFF, 0x00, 0xB9, 0xDC, 0xFF, 0xFF,
            0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        ]
        .iter()
        .enumerate()
        {
            platform::write_u8(DAT_80351EA8 + offset, *value);
        }
        platform::write_u8(SDA_BASE - 0x5A74, 1);
    }

    if platform::read_u8(SDA_BASE - 0x5A73) == 0 {
        for (offset, value) in [
            0xFFu8, 0xC8, 0x28, 0xFF, 0xFF, 0xFF, 0x00, 0xFF, 0xD2, 0xFF, 0xFA, 0xFF, 0xFF,
            0xFF, 0xB4, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
        ]
        .iter()
        .enumerate()
        {
            platform::write_u8(DAT_80351EBC + offset, *value);
        }
        platform::write_u8(SDA_BASE - 0x5A73, 1);
    }

    let owner = score.unk_1dc() as usize;
    let setter = vtable_method(owner, 0, 0x28);

    let mut first = crate::platform::GuestLocal::new( [0u32; 1]);
    first[0] = Dat80351ea8Data::at(DAT_80351EA8).unk_0(index as usize);
    platform::call3(setter, p32(owner), 0, first.as_ptr() as u32);

    let mut second = crate::platform::GuestLocal::new( [0u32; 1]);
    second[0] = Dat80351ebcData::at(DAT_80351EBC).unk_0(index as usize);
    platform::call3(setter, p32(owner), 2, second.as_ptr() as u32);
}

/// Applies one digit colour to the coin-pop-up counter.
///
/// The four-entry RGBA table at `0x80351ED0` is initialised once, guarded by
/// `r13 - 0x5A72`. The selected four bytes are read and written as four
/// zero-extended halfwords at `+0x18..+0x1E` of the object returned by
/// virtual slot `+0x68` of `this + 0x1D8`.
///
/// # Original
/// - Ghidra: `FUN_800153b0` at `0x800153B0` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800153b0_FUN_800153b0.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
/// - `index`: digit-colour entry, observed `0..=3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the colour table once and writes four halfwords into the
/// returned digit record.
///
/// # Safety
/// `this + 0x1D8` must hold an object with a readable vtable at `+0`.
///
/// # Confidence
/// medium - the table and stores are exact; the callee's return type is
/// inferred from the immediate `+0x18` writes.
pub unsafe fn small_score_set_player100_color(this: usize, index: u32) {
    let score = DSmallScore::at(this);
    if platform::read_u8(SDA_BASE - 0x5A72) == 0 {
        for (offset, value) in [
            0xFFu8, 0x96, 0x55, 0xFF, 0x46, 0xFA, 0x46, 0xFF, 0x46, 0xC8, 0xE6, 0xFF, 0xFA,
            0xFF, 0x50, 0xFF, 0xFA, 0xFF, 0xFF, 0xFF,
        ]
        .iter()
        .enumerate()
        {
            platform::write_u8(DAT_80351ED0 + offset, *value);
        }
        platform::write_u8(SDA_BASE - 0x5A72, 1);
    }

    let owner = score.unk_1d8() as usize;
    // observed 0x80015454..0x80015464: `r3` is still `owner` at the `bctrl`.
    let record = platform::call1(vtable_method(owner, 0, 0x68), owner as u32) as usize;
    let color_view = SmallScoreColor::at(record);
    let entry = DAT_80351ED0 + index as usize * 4;
    let entry_fields = UirSmallScoreEntry::at(entry);

    color_view.set_unk_18(entry_fields.unk_0() as u16);
    color_view.set_unk_1a(entry_fields.unk_1() as u16);
    color_view.set_unk_1c(entry_fields.unk_2() as u16);
    color_view.set_unk_1e(entry_fields.unk_3() as u16);
}

/// Advances the coin-pop-up counter animation and selects the next digit
/// record.
///
/// While `+0x21E` is set, `+0x20C` is incremented. After ten ticks it wraps to
/// zero and scans the four state slots at `+0x388 + i*4` of the object
/// referenced by `r13 - 0x5704`, looking for the value `3`. The resulting
/// index is passed to `0x80015200` and stored back at `+0x210`.
///
/// # Original
/// - Ghidra: `FUN_800154e0` at `0x800154E0` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800154e0_FUN_800154e0.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments/wraps `+0x20C`, calls the digit record refresher, and stores the
/// selected index at `+0x210`.
///
/// # Safety
/// `this` must be writable through `+0x21E`; the SDA pointer at
/// `r13 - 0x5704` must be readable.
///
/// # Confidence
/// high - the counter, scan and call order are all literal.
pub unsafe fn small_score_chg_color(this: usize) {
    let score = DSmallScore::at(this);
    if score.unk_21e() == 0 {
        return;
    }

    let mut tick = (score.unk_20c() as i32) + 1;
    score.set_unk_20c((tick) as u32);
    if tick <= 9 {
        return;
    }

    score.set_unk_20c((0) as u32);
    let mut index = score.unk_210() as i32;
    let base = platform::read_u32(SDA_BASE - 0x5704) as usize;
    let mut slot = base + index as usize * 4;

    loop {
        index += 1;
        if index > 3 {
            index = 0;
            break;
        }
        let state = slot + 0x388;
        slot += 4;
        if platform::read_i32(state) == 3 {
            break;
        }
    }

    platform::call2(FN_80015200, p32(this), index as u32);
    score.set_unk_210((index) as u32);
}

/// Flashes the coin-pop-up counter colour.
///
/// Two eight-byte colour pairs at `r13 - 0x5A70` and `r13 - 0x5A60` are
/// initialised once. The byte at `+0x221` selects the pair and is cleared;
/// the selected words are then passed to virtual slot `+0x28` of the object
/// at `+0x1E0` with selectors `0` and `2`.
///
/// # Original
/// - Ghidra: `FUN_80015580` at `0x80015580` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015580_FUN_80015580.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises two SDA colour pairs, clears the one-shot byte `+0x221`, and
/// makes two virtual colour-setter calls.
///
/// # Safety
/// `this + 0x1E0` must hold a readable object pointer with a vtable at `+0`.
///
/// # Confidence
/// high - the guards, table selection and call shapes are literal.
pub unsafe fn small_score_set_normal_or_blue_color(this: usize) {
    let score = DSmallScore::at(this);
    if platform::read_u8(SDA_BASE - 0x5A71) == 0 {
        for (offset, value) in [0xFFu8, 0x0A, 0x0A, 0xFF, 0x3C, 0x78, 0xFF, 0xFF]
            .iter()
            .enumerate()
        {
            platform::write_u8(SDA_BASE - 0x5A70 + offset, *value);
        }
        platform::write_u8(SDA_BASE - 0x5A71, 1);
    }

    if platform::read_u8(SDA_BASE - 0x5A68) == 0 {
        for (offset, value) in [0xFFu8, 0x96, 0x96, 0xFF, 0xC8, 0xF0, 0xFF, 0xFF]
            .iter()
            .enumerate()
        {
            platform::write_u8(SDA_BASE - 0x5A60 + offset, *value);
        }
        platform::write_u8(SDA_BASE - 0x5A68, 1);
    }

    let selected = score.unk_221() != 0;
    if selected {
        score.set_unk_221(0);
    }
    let offset = if selected { 4usize } else { 0 };

    let owner = score.unk_1e0() as usize;
    let setter = vtable_method(owner, 0, 0x28);

    let mut first = crate::platform::GuestLocal::new( [0u32; 1]);
    first[0] = platform::read_u32(SDA_BASE - 0x5A70 + offset);
    platform::call3(setter, p32(owner), 0, first.as_ptr() as u32);

    let mut second = crate::platform::GuestLocal::new( [0u32; 1]);
    second[0] = platform::read_u32(SDA_BASE - 0x5A60 + offset);
    platform::call3(setter, p32(owner), 2, second.as_ptr() as u32);
}

/// Opens the battery warning window at a position and mode.
///
/// The window pane at `+0x1D4` is hidden first. When the debug/flag word at
/// `r13 - 0x5700` has bit `0x40` set and `mode < 8`, the function returns
/// without opening. Otherwise it copies the two-word position, stores the
/// mode and value, clears the interpolation words to the SDA2 zero float, and
/// resets the per-frame state.
///
/// # Original
/// - Ghidra: `FUN_80015ce0` at `0x80015CE0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015ce0_FUN_80015ce0.c`
///
/// # Arguments
/// - `this`: `batteryInfo` scene.
/// - `position`: pointer to two words (x/y) copied into `+0x19C`/`+0x1A0`.
/// - `mode`: stored at `+0x1FC`; also gates the debug early-out.
/// - `value`: stored at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Hides the pane, writes eight scene words and one byte, and clears the
/// state word at `+0x1F8`.
///
/// # Safety
/// `this` must be writable and `position` must point at two readable words.
///
/// # Confidence
/// high - every load and store is observed; the flag bit is unnamed.
pub unsafe fn small_score_create_small_score(this: usize, position: usize, mode: i32, value: u32) {
    let position_fields = UirSmallScorePosition::at(position);
    let score = DSmallScore::at(this);
    let pane = score.unk_1d4() as usize;
    LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);

    if (platform::read_u32(SDA_BASE - 0x5700) & 0x40) != 0 && mode < 8 {
        return;
    }

    let zero = platform::read_u32(F32_SDA2_ZERO);
    let x = position_fields.unk_0();
    let y = position_fields.unk_4();

    score.set_unk_1fc((mode) as u32);
    score.set_unk_208(value);
    score.set_unk_19c(f32::from_bits(x));
    score.set_unk_1a0(f32::from_bits(y));
    score.set_unk_1a4(f32::from_bits(zero));
    score.set_unk_1a8(f32::from_bits(zero));
    score.set_unk_1b4(zero);
    score.set_unk_1b8(f32::from_bits(zero));
    score.set_unk_21c(0);
    score.set_unk_1f8(0);
}

/// Destroys the embedded layout of a `pointGet` counter record.
///
/// The body is a single call to the layout teardown `0x800C9930` on
/// `this + 4`.
///
/// # Original
/// - Ghidra: `FUN_800151f0` at `0x800151F0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800151f0_FUN_800151f0.c`
///
/// # Arguments
/// - `this`: record whose `+4` holds the embedded layout.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the layout children and animation lists through `0x800C9930`.
///
/// # Safety
/// `this + 4` must point at a live NW4R layout object.
///
/// # Confidence
/// high - one call with one observed argument.
pub unsafe fn small_score_do_delete(this: usize) -> u32 {
    platform::call1(FN_800C9930, p32(this + 4))
}

/// Refreshes one digit colour of the coin counter.
///
/// `0x800B4730` receives the animation object stored at `+0x1E4` and the
/// selected digit index. The index is not printed in the callee signature in
/// the export, but the only caller (`0x800154E0`) passes it, so it is
/// preserved here.
///
/// # Original
/// - Ghidra: `FUN_80015200` at `0x80015200` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015200_FUN_80015200.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
/// - `digit`: colour-table entry selected by `0x800154E0` (`0..=3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two colour words of the selected digit through `0x800B4730`.
///
/// # Safety
/// `this + 0x1E4` must hold a live animation object.
///
/// # Confidence
/// medium - the call target and first argument are literal; the second
/// argument is recovered from the caller because Ghidra dropped it from this
/// eight-byte body.
pub unsafe fn small_score_set_player1up_color(this: usize, digit: u32) {
    let score = DSmallScore::at(this);
    platform::call2(FN_800B4730, score.unk_1e4(), digit);
}

/// Advances the coin-pop-up position and flashes its two offsets.
///
/// The pane selected by `+0x218` receives the base position `+0x1BC/+0x1C0`
/// plus the animated offsets `+0x1CC/+0x1D0` at `+0x44/+0x48`. A ten-tick
/// counter at `+0x214` toggles the direction byte at `+0x220`, and both offsets
/// then move by the `r2 - 0x7EC0` step (add when the byte is clear, subtract
/// when it is set).
///
/// # Original
/// - Ghidra: `FUN_80015780` at `0x80015780` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80015780_FUN_80015780.c`
///
/// # Arguments
/// - `this`: `pointGet` scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats into the selected pane and four floats/one word into the
/// scene (`+0x214`, `+0x220`, `+0x1CC`, `+0x1D0`).
///
/// # Safety
/// `this + 0x1D8 + index*4` must hold a live pane pointer.
///
/// # Confidence
/// high - every load, arithmetic operation and store is literal.
pub unsafe fn small_score_big_small_anime(this: usize) {
    let score = DSmallScore::at(this);
    let step = platform::read_f32(F32_SDA2_POSITION_STEP);
    let base_x = score.unk_1bc();
    let base_y = score.unk_1c0();
    let offset_x = score.unk_1cc();
    let offset_y = score.unk_1d0();
    let index = (score.unk_218() as i32) as usize;
    let pane = SmallScoreRow4::at(this + index * 4).unk_1d8() as usize;

    LytPane::at(pane as usize).scale().set_x(base_x + offset_x);
    LytPane::at(pane as usize).scale().set_y(base_y + offset_y);

    let mut tick = (score.unk_214() as i32) + 1;
    score.set_unk_214((tick) as u32);
    if tick > 9 {
        score.set_unk_214((0) as u32);
        let next = if score.unk_220() == 0 { 1 } else { 0 };
        score.set_unk_220(next);
    }

    let mut new_x = score.unk_1cc();
    let mut new_y = score.unk_1d0();
    if score.unk_220() == 0 {
        new_x += step;
        new_y += step;
    } else {
        new_x -= step;
        new_y -= step;
    }
    score.set_unk_1cc(new_x);
    score.set_unk_1d0(new_y);
}
}

