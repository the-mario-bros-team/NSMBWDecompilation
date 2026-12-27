//! `dModelPlayDate_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DModelPlayDate};
use crate::game::layouts::LytPane;
use crate::game::layouts::{ModelPlayDateChild};
use crate::game::layouts::{UirModelPlayDateA};


/// Constructs a `dModelPlayBase_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DB260` at `+0x60`, and wraps the interface group at
/// `+0x70..+0x7C`. The final interface vtable is `0x807DB2B0`; the NW4R layout
/// at `+0xAC` is constructed last and `+0x278` is cleared.
///
/// # Original
/// `FUN_80626810`, `0x80626810`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80626810_FUN_80626810.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x8015FC90` and `0x800C8950`; writes `+0x60`,
/// `+0x70..+0x88`, `+0xAC` and `+0x278`.
///
/// # Safety
/// `actor` must point to at least `0x279` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dModelPlayBase_c` table and vtable family.
pub unsafe fn model_play_date_construct(actor: usize) -> usize {
    let model_play_date = DModelPlayDate::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModelPlayDate::OFFSET_VPTR, crate::platform::rel(0x807D_B260));
    platform::write_u32(model_play_date.state_mgr_addr() as usize, crate::platform::rel(0x807D_B2E0));
    UiStateMgr::at(actor + DModelPlayDate::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DModelPlayDate::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_B310));
    UiStateMgr::at(actor + DModelPlayDate::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_B328));
    UiStateMgr::at(actor + DModelPlayDate::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DModelPlayDate::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DModelPlayDate::OFFSET_STATE_MGR + 0x18,
        actor + DModelPlayDate::OFFSET_STATE_MGR + 0x4,
        actor + DModelPlayDate::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5A08u32)
    );
    platform::write_u32(model_play_date.state_mgr_addr() as usize, crate::platform::rel(0x807D_B2B0));
    abi_call1!(0x800C_8950, actor + DModelPlayDate::OFFSET_LAYOUT);
    model_play_date.set_unk_278(0);
    actor
}

/// Deleting destructor of a second `0x80626` screen object.
///
/// # Original
/// - Ghidra: `FUN_806268c0` at `0x806268C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806268c0_FUN_806268c0.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - identical in shape to [`free_object_when_flagged_80624150`]; the class is `// unknown:`.
pub unsafe fn free_object_when_flagged_806268c0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Deleting destructor of a third `0x80626` screen object, including the
/// `+0x18` sub-object clear.
///
/// # Original
/// - Ghidra: `FUN_80626940` at `0x80626940` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626940_FUN_80626940.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and, for a positive `free`, `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live heap object with a `0x18`-byte sub-object.
///
/// # Confidence
/// high - identical in shape to [`destroy_member_then_free_when_flagged_806241d0`]; the class is `// unknown:`.
pub unsafe fn destroy_member_then_free_when_flagged_80626940(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Marks the `+0x27C`-gated screen as open and spawns `Wm_2d_movieopen`.
///
/// # Original
/// - Ghidra: `FUN_80627080` at `0x80627080` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627080_FUN_80627080.c`
///
/// # Arguments
/// * `this` - screen object; `+0x27C` mode word and `+0x274` the source
///   transform block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `this[0x27C] == 4`: builds the 16-word matrix record from
/// `source[0x84..0xB0]` with the translation overwritten, runs
/// `0x800B37E0(record, 0)` and spawns `Wm_2d_movieopen` (`0x807DB238`) through
/// `0x8016C890`.
///
/// # Safety
/// `this` must be live and `+0x274` must point at a readable `0xB4`-byte block.
///
/// # Confidence
/// medium - every copied offset and both call arguments are literal; the
/// transform post-processing role of `0x800B37E0` is `// unknown:`.
pub unsafe fn spawn_model_play_movie_open_effect_80627080(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    if model_play_date.unk_27c() != 4 {
        return;
    }
    let source = model_play_date.unk_274() as usize;

    // observed: 3x4 matrix record at r1+0x08. Words 0..2 are the translation,
    // word 3 is never written by the stream, words 4..15 are the copied basis.
    let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
    record[0] = LytPane::at(source as usize).glb_mtx_03().to_bits();
    record[1] = LytPane::at(source as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_6FCC));
    // unknown: slot 3 (stack `local_3C`) is never assigned by the export.
    record[4] = LytPane::at(source as usize).glb_mtx_00().to_bits();
    record[5] = LytPane::at(source as usize).glb_mtx_01().to_bits();
    record[6] = LytPane::at(source as usize).glb_mtx_02().to_bits();
    record[7] = record[0];
    record[8] = LytPane::at(source as usize).glb_mtx_10().to_bits();
    record[9] = LytPane::at(source as usize).glb_mtx_11().to_bits();
    record[10] = LytPane::at(source as usize).glb_mtx_12().to_bits();
    record[11] = record[1];
    record[12] = LytPane::at(source as usize).glb_mtx_20().to_bits();
    record[13] = LytPane::at(source as usize).glb_mtx_21().to_bits();
    record[14] = LytPane::at(source as usize).glb_mtx_22().to_bits();
    record[15] = LytPane::at(source as usize).glb_mtx_23().to_bits();

    abi_call2!(0x800B_37E0, record.as_mut_ptr(), 0);
    abi_call5!(0x8016_C890, crate::platform::rel(0x807D_B238u32), 0, record.as_ptr(), 0, 0);
}

/// Runs the model-play-date screen's counter/icon ticker.
///
/// Guarded by the one-shot byte `+0x27A`, which the body clears on entry. It
/// binds `+0x288 + 1` into the digit layout at `+0x250`, then prints the
/// separate counter `+0x28C + 1` as decimal text while that counter is
/// `<= 19`, or swaps the icon pane to one of six styles once it passes 19. It
/// then drives the `"Wm_2d_movieopen"` 2D block, phases the three fade panels
/// on `+0x294`, and submits the coin message id from `0x807C6FB8`.
///
/// # Original
/// - Ghidra: `FUN_80626db0` at `0x80626DB0` (704 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626db0_FUN_80626db0.c`
///
/// # Arguments
/// * `this` - the screen object; trigger `+0x27A`, panes `+0x244..+0x270`,
///   trigger/variant/counter words `+0x284`/`+0x288`/`+0x28C`, phase `+0x294`,
///   coin index `+0x298`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a 16-byte stack number buffer, posts up to three window messages
/// through `0x800C9A60`, toggles the panes' visibility bit and writes two
/// `1.0` alphas plus two `0xFF` bytes into the fade panels.
///
/// # Safety
/// `this` must be the live screen with every pane pointer it uses non-null;
/// the binary dereferences each of them without a null test.
///
/// # Confidence
/// medium - every offset, both counters, the style ladder, the `{4,1,3,2}`
/// id table and all six callees are literal. The `style` value the binary
/// forwards for counters `25..=36` and above `37` is the volatile `r6`. This
/// translation uses `0` there (`// unknown:`, unreachable in the shipped
/// script) exactly as `docs/SPEC_WAVE150_BASES.md:499-505` prescribes.
pub unsafe fn tick_model_play_date_counter_80626db0(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    /// Message bank id shared by every `0x800C9A60` call in this body.
    const MSG_BANK: u32 = 302;

    // No instruction reloads f1 between the manager and the pane updates.
    #[cfg(feature = "guest-memory")]
    let (manager, f1) = {
        let ret = platform::call_registers(0x800C_DC60, &[], &[]).expect("message manager");
        (ret.r3, ret.f1)
    };
    #[cfg(not(feature = "guest-memory"))]
    let manager = call0_ret(0x800C_DC60);
    if model_play_date.unk_27a() == 0 {
        return;
    }
    model_play_date.set_unk_27a(0);

    let bound = crate::platform::GuestLocal::at_frame(8, model_play_date.unk_288().wrapping_add(1));
    #[cfg(feature = "guest-memory")]
    let f1 = platform::call_registers(
        0x800B_3BE0,
        &[bound.as_mut_ptr() as u32, model_play_date.unk_250(), 1],
        &[f1],
    )
    .expect("bound pane update")
    .f1;
    #[cfg(not(feature = "guest-memory"))]
    abi_call3!(
        0x800B_3BE0,
        bound.as_mut_ptr(),
        model_play_date.unk_250(),
        1
    );

    let counter = model_play_date.unk_28c();
    if (counter as i32) <= 19 {
        // Counter arm: show the text pane, hide the icon pane.
        pane_selected(model_play_date.unk_254() as usize, true);
        pane_selected(model_play_date.unk_258() as usize, false);

        let counter = model_play_date.unk_28c();
        let mut digits = 1u32;
        let mut v = counter.wrapping_add(1) as i32;
        while v >= 10 {
            v /= 10;
            digits += 1;
        }
        let buf = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u8; 16]);
        #[cfg(feature = "guest-memory")]
        let f1 = platform::call_registers(
            0x800C_DDB0,
            &[
                counter.wrapping_add(1),
                buf.as_mut_ptr() as u32,
                16,
                digits,
                0,
            ],
            &[f1],
        )
        .expect("format counter")
        .f1;
        #[cfg(not(feature = "guest-memory"))]
        abi_call5!(
            0x800C_DDB0,
            counter.wrapping_add(1),
            buf.as_mut_ptr(),
            16,
            digits,
            0
        );
        #[cfg(feature = "guest-memory")]
        platform::call_registers(
            0x800C_9A60,
            &[
                model_play_date.unk_254(),
                manager,
                MSG_BANK,
                22,
                1,
                buf.as_ptr() as u32,
            ],
            &[f1],
        )
        .expect("counter pane update");
        #[cfg(not(feature = "guest-memory"))]
        abi_call6!(
            0x800C_9A60,
            model_play_date.unk_254(),
            manager,
            MSG_BANK,
            22,
            1,
            buf.as_ptr()
        );
    } else {
        // Icon arm: hide the text pane, show the icon pane.
        pane_selected(model_play_date.unk_254() as usize, false);
        pane_selected(model_play_date.unk_258() as usize, true);

        let counter = model_play_date.unk_28c();
        // For 25..=36 and above 37 the REL keeps r6 from the previous call.
        // The guest call interface exposes only r3, r4 and f1.
        let mut style: u32 = 0;
        if counter.wrapping_sub(21) <= 1 {
            style = 23;
        }
        if counter.wrapping_sub(23) <= 1 {
            style = 24;
            if model_play_date.unk_288() == 7 {
                style = 27;
            }
        }
        if counter == 20 {
            style = 25;
        }
        if counter == 37 {
            style = 26;
        }
        #[cfg(feature = "guest-memory")]
        platform::call_registers(
            0x800C_9A60,
            &[model_play_date.unk_258(), manager, MSG_BANK, style, 0],
            &[f1],
        )
        .expect("icon pane update");
        #[cfg(not(feature = "guest-memory"))]
        abi_call5!(
            0x800C_9A60,
            model_play_date.unk_258(),
            manager,
            MSG_BANK,
            style,
            0
        );
    }

    // observed: the first argument is the address of `+0x284`, not its value.
    abi_call4!(
        0x800B_3B60,
        this + 0x284,
        crate::platform::rel(0x807D_B230u32), // "Wm_2d_movieopen" block
        model_play_date.unk_24c(),
        1
    );

    // Panel phasing. Phase 0 and 1 return before the coin message.
    if model_play_date.unk_294() == 0 {
        pane_selected(model_play_date.unk_244() as usize, false);
        return;
    }
    pane_selected(model_play_date.unk_244() as usize, true);
    if model_play_date.unk_294() == 1 {
        pane_selected(model_play_date.unk_260() as usize, true);
        return;
    }
    pane_selected(model_play_date.unk_260() as usize, false);
    if model_play_date.unk_294() == 3 {
        pane_selected(model_play_date.unk_264() as usize, false);
        pane_selected(model_play_date.unk_270() as usize, false);
    } else {
        let one = platform::read_f32(platform::rel(0x807C_6FC8));
        let scale = platform::GuestLocal::at_frame(0x10, [one; 2]);
        let _ = scale.as_ptr();
        pane_selected(model_play_date.unk_264() as usize, true);
        UirModelPlayDateA::at(model_play_date.unk_264() as usize).set_unk_b8(0xFF);
        pane_selected(model_play_date.unk_270() as usize, true);
        let child = ModelPlayDateChild::at(model_play_date.unk_270() as usize);
        child.set_unk_44(one);
        child.set_unk_48(one);
        ModelPlayDateChild::at(model_play_date.unk_270() as usize).set_unk_b8(0xFF);
    }

    // Coin message: ids {4, 1, 3, 2} at 0x807C6FB8.
    let offset = model_play_date.unk_298().wrapping_mul(4);
    let id = platform::read_u32(platform::rel(0x807C_6FB8u32).wrapping_add(offset) as usize);
    abi_call5!(
        0x800C_9A60,
        model_play_date.unk_248(),
        manager,
        MSG_BANK,
        id,
        0
    );
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80626900` at `0x80626900` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626900_FUN_80626900.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count carried in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - byte-identical to the twenty-one Wave 165 destructors after
/// normalising the single `bl` displacement.
pub unsafe fn free_object_when_flagged_80626900(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Deleting destructor that also clears the `+0x18` sub-object.
///
/// Fourth copy of the `0x80626`-screen destructor template, immediately after
/// [`free_object_when_flagged_806268c0`] and `0x80626900`/`0x80626940`. The extra duplicated
/// `cmpi cr0,3,r3,0` at `0x806269C4` only re-tests the outer null guard.
///
/// # Original
/// - Ghidra: `FUN_806269a0` at `0x806269A0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806269a0_FUN_806269a0.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, for a positive `free`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object with a `0x18`-byte sub-object.
///
/// # Confidence
/// high - the body matches [`destroy_member_then_free_when_flagged_806241d0`] instruction for instruction; the
/// class is `// unknown:`.
pub unsafe fn destroy_member_then_free_when_flagged_806269a0(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: `addic. r3,r3,24` is the `this + 0x18 != 0` test; it can
        // only fail when `this == -0x18`, already excluded by the first guard.
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Advances the model-play state byte `+0x27C` when it sits on the `3` arm.
///
/// # Original
/// - Ghidra: `FUN_80627350` at `0x80627350` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627350_FUN_80627350.c`
///
/// # Arguments
/// * `this` - model-play object: state word `+0x27C`, message flag `+0x27A`,
///   countdown `+0x284`, two flag bytes `+0x27B`/`+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On state `3`: raises `+0x27A`, decrements `+0x284` and refreshes the message
/// through [`tick_model_play_date_counter_80626db0`]. Then, unless the state is `0`/`5` with `+0x290 == 1`,
/// runs the state tick `0x80627240`. Always sets `+0x27B` to `1`.
///
/// # Safety
/// `this + 0x27A..+0x290` must be live; `0x80627240` must accept `this`.
///
/// # Confidence
/// high - the three branches (`cmpi 3`, `cmpi 0`/`cmpi 5`, `cmpi +0x290,1`), the
/// decrement and both byte stores are literal in `0x80627350..0x806273D4`. The
/// tick target has no Rust body yet (lane A adds `restart_model_play_date_layout_80627240`), so it is called
/// through `abi_call1!` with the raw address.
pub unsafe fn model_play_date_initialize_state_anime_end_wait(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    if (model_play_date.unk_27c() as i32) == 3 {
        let countdown = model_play_date.unk_284() as i32;
        model_play_date.set_unk_27a(1);
        model_play_date.set_unk_284((countdown - 1) as u32);
        crate::platform::in_frame(crate::platform::rel(0x8062_6DB0u32), || tick_model_play_date_counter_80626db0(this));
    }
    let state = model_play_date.unk_27c() as i32;
    if state == 0 || state == 5 {
        if (model_play_date.unk_290() as i32) != 1 {
            abi_call1!(crate::platform::rel(0x8062_7240), this);
        }
    } else {
        abi_call1!(crate::platform::rel(0x8062_7240), this);
    }
    model_play_date.set_unk_27b(1);
}

/// Commits the staged state word `+0x280` into the live `+0x27C` and enters its
/// state descriptor.
///
/// # Original
/// - Ghidra: `FUN_806273e0` at `0x806273e0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806273e0_FUN_806273e0.c`
///
/// # Arguments
/// * `this` - model-play object: staged state `+0x280`, live state `+0x27C`,
///   NW4R layout at `+0x70`, animation facade at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x280 != 8` it copies it to `+0x27C`, re-arms `+0x280` with `8`, and
/// runs `0x80627240` unless the state is `0`/`5` with `+0x290 == 1`. When
/// `0x800C9610(this + 0xAC, -1)` reports idle, it sends the state descriptor
/// `0x80825A08` through the layout vtable at `[this+0x70]+0x18`.
///
/// # Safety
/// `this + 0x27C..+0x290` and the NW4R layout/animation objects must be live.
///
/// # Confidence
/// high - the `8` sentinel, both state words, the `+0x290` guard, the `-1`
/// argument and the `+0x70`/`+0x18` vtable slot are literal; the export's
/// argument-less `FUN_80627240()` call keeps `r3 == this`, which the raw words
/// confirm (`mr r31,r3` and no clobber before `bl`).
pub unsafe fn model_play_date_execute_state_anime_end_wait(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    let next = model_play_date.unk_280() as i32;
    if next != 8 {
        model_play_date.set_unk_27c((next) as u32);
        model_play_date.set_unk_280((8) as u32);
        if next == 0 || next == 5 {
            if (model_play_date.unk_290() as i32) != 1 {
                abi_call1!(crate::platform::rel(0x8062_7240), this);
            }
        } else {
            abi_call1!(crate::platform::rel(0x8062_7240), this);
        }
    }
    if abi_call2!(0x800C_9610, this + DModelPlayDate::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        // observed: the layout vtable lives at `+0x70` while `this` is `+0x70`.
        let vtable = platform::read_u32(model_play_date.state_mgr_addr() as usize) as usize;
        let enter = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
        abi_call2!(enter, this + DModelPlayDate::OFFSET_STATE_MGR, crate::platform::rel(0x8082_5A08u32));
    }
}

/// Restarts the model-play-date layout for the current mode word.
///
/// The body stops the `+0xAC` layout, looks the mode word `+0x27C` up in the
/// 32-bit table at `0x807C_6FD0`, starts that animation when the mode is below
/// `6` (via `0x800C92F0`) or shows that entry otherwise (via `0x800C93D0`),
/// then runs the two screen builders [`spawn_model_play_movie_open_effect_80627080`] and `0x80627160`.
///
/// # Original
/// - Ghidra: `FUN_80627240` at `0x8062_7240` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627240_FUN_80627240.c`
///
/// # Arguments
/// * `this` - model-play-date screen object; layout `+0xAC` and mode word
///   `+0x27C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800C9500(+0xAC)`, one animation/pane call selected by the mode, then
/// [`spawn_model_play_movie_open_effect_80627080`] and `0x80627160` (the `Wm_2d_movieopen` and
/// `Wm_2d_moviecoinkira` builders).
///
/// # Safety
/// `this+0xAC` must be a live layout handle, `+0x27C` a valid table index and
/// `+0x274` a readable record whenever the mode reaches `4`.
///
/// # Confidence
/// high - the table address `0x807C_6FD0` (entries `0,1,2,3,4,5,0,5,...`), the
/// `< 6` boundary, the two animation calls and both builder calls are literal;
/// the table word is read at runtime exactly as the raw `lwzx` does.
pub unsafe fn restart_model_play_date_layout_80627240(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    abi_call1!(0x800C_9500, this + DModelPlayDate::OFFSET_LAYOUT);
    let index = model_play_date.unk_27c() as i32;
    let offset = (index as u32).wrapping_mul(4) as usize;
    let entry = platform::read_u32(crate::platform::rel(0x807C_6FD0) + offset);
    if index < 6 {
        abi_call3!(0x800C_92F0, this + DModelPlayDate::OFFSET_LAYOUT, entry, 0);
    } else {
        abi_call3!(0x800C_93D0, this + DModelPlayDate::OFFSET_LAYOUT, entry, 0);
    }
    crate::platform::in_frame(crate::platform::rel(0x8062_7080u32), || spawn_model_play_movie_open_effect_80627080(this));
    abi_call1!(crate::platform::rel(0x8062_7160), this);
}

/// Spawns the `Wm_2d_moviecoinkira` sparkle on the model-play screen.
///
/// This is the body already called from the model-play tick as
/// `abi_call1!(0x8062_7160, this)`, so its exact signature is
/// `spawn_model_play_coin_sparkle_80627160(this: usize)` - see the lane coverage note.
///
/// # Original
/// - Ghidra: `FUN_80627160` at `0x80627160` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80627160_FUN_80627160.c`
///
/// # Arguments
/// * `this` - model-play screen; mode word at `+0x27C`, transform source at
///   `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `+0x27C == 3`: builds the 16-word transform record from
/// `source+0x84..+0xB0` with the `0x807C6FCC` constant in slot 2 and the
/// translation words duplicated into slots 7/11, runs `0x800B37E0(record, 0)`
/// and spawns `Wm_2d_moviecoinkira` (`0x807DB248`) through `0x8016C890`.
///
/// # Safety
/// `this` must be live and `+0x268` must point at a readable `0xB4`-byte
/// block.
///
/// # Confidence
/// high - the `3` gate, every copied offset, the duplicated slots and both
/// call argument lists are literal; slot 3 is never written by the export
/// (`// unknown:`) and the `0x800B37E0` role stays `// unknown:`.
pub unsafe fn spawn_model_play_coin_sparkle_80627160(this: usize) {
    let model_play_date = DModelPlayDate::at(this);
    if model_play_date.unk_27c() != 3 {
        return;
    }
    let source = model_play_date.unk_268() as usize;

    // observed: 3x4 matrix record at r1+0x08; word 3 is never written.
    let mut record = crate::platform::GuestLocal::new( [0u32; 16]);
    record[0] = LytPane::at(source as usize).glb_mtx_03().to_bits();
    record[1] = LytPane::at(source as usize).glb_mtx_13().to_bits();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_6FCC));
    record[4] = LytPane::at(source as usize).glb_mtx_00().to_bits();
    record[5] = LytPane::at(source as usize).glb_mtx_01().to_bits();
    record[6] = LytPane::at(source as usize).glb_mtx_02().to_bits();
    record[7] = record[0];
    record[8] = LytPane::at(source as usize).glb_mtx_10().to_bits();
    record[9] = LytPane::at(source as usize).glb_mtx_11().to_bits();
    record[10] = LytPane::at(source as usize).glb_mtx_12().to_bits();
    record[11] = record[1];
    record[12] = LytPane::at(source as usize).glb_mtx_20().to_bits();
    record[13] = LytPane::at(source as usize).glb_mtx_21().to_bits();
    record[14] = LytPane::at(source as usize).glb_mtx_22().to_bits();
    record[15] = LytPane::at(source as usize).glb_mtx_23().to_bits();

    // unknown: 0x800B37E0 post-processes the transform record.
    abi_call2!(0x800B_37E0, record.as_mut_ptr(), 0);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807D_B248u32), // "Wm_2d_moviecoinkira"
        0,
        record.as_ptr(),
        0,
        0
    );
}

/// Loads the `dModelPlayDate_c` coin/date layout and binds its six pane groups.
///
/// # Original
/// - Ghidra: `FUN_80626b80` at `0x80626B80` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626b80_FUN_80626b80.c`
/// - Raw words: `lwz r0,0x130(r3)` gate; `lwz r12,0xb4(r3)` + `lwz r12,0x14(r12)`
///   with `r3 = this+0xAC`, `r4 = 0x807DB218`, `r5 = 0`; the string base is
///   `0x807DAFC0` with offsets `0xE0`/`0x108`/`0x160`/`0x1C8`/`0x224`/`0x244`/
///   `0x254`.
///
/// # Arguments
/// * `this` - `dModelPlayDate_c` instance; loaded flag at `+0x130`, the NW4R
///   layout object at `+0xAC` and its interface pointer at `+0xB4`.
///
/// # Returns
/// `true` when the layout was already loaded or loads successfully, `false`
/// when `+0x130` is zero.
///
/// # Side effects
/// Loads `modelPlayDate_09.brlyt`, its `onModel` animation and the six pane
/// groups; writes the root handle at `+0x244`, the pane words at
/// `+0x248`/`+0x25C` and the two single-pane words at `+0x270`/`+0x274`.
///
/// # Safety
/// `this`, its layout at `+0xAC` and the NW4R archive API must be valid.
///
/// # Confidence
/// high - the archive/layout/animation strings and every pane offset are read
/// out of the raw instruction stream; the `+0xB4` vtable slot `+0x14` is called
/// with the explicit slot address, as the layout object keeps its vtable at
/// `+0x00` only relative to `+0xAC`.
pub unsafe fn load_model_play_date_layout_80626b80(this: usize) -> bool {
    let model_play_date = DModelPlayDate::at(this);
    if model_play_date.layout().resource_accessor() == 0 {
        return false;
    }
    let load_layout = ptr_at(ptr_at(this + DModelPlayDate::OFFSET_LAYOUT + 0x8) + 0x14);
    abi_call3!(load_layout, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B218u32), 0);
    abi_call3!(0x800C_8FB0, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B0A0u32), 6);
    abi_call4!(
        0x800C_90F0,
        this + DModelPlayDate::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_B0C8u32),
        crate::platform::rel(0x807C_6F90u32),
        6
    );
    model_play_date.set_unk_244(abi_call1!(0x8000_7220, this + DModelPlayDate::OFFSET_LAYOUT));
    abi_call5!(
        0x800C_8F20,
        this + DModelPlayDate::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_B120u32),
        crate::platform::rel(0x807C_6FA8u32),
        0x12E,
        4
    );
    abi_call4!(0x800C_8EB0, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B188u32), this + 0x248, 5);
    abi_call4!(0x800C_8E40, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B1E4u32), this + 0x25C, 5);
    abi_call4!(0x800C_8D60, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B204u32), this + 0x270, 1);
    abi_call4!(0x800C_8DD0, this + DModelPlayDate::OFFSET_LAYOUT, crate::platform::rel(0x807D_B214u32), this + 0x274, 1);
    true
}


// ---------------------------------------------------------------------------
// Wave 13: more class-state tables, their destructors and constructors
// (0x80627660..0x807B48F0)
// ---------------------------------------------------------------------------

/// Registers the two `dModelPlayDate_c` state descriptors.
///
/// The states are `ActionWait` and `AnimeEndWait`. Both descriptors use the
/// shared state vtable `0x807DB458` and the destructor [`destroy_model_play_date_state_80627820`].
///
/// # Original
/// `FUN_80627660`, `0x80627660`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/80627660_FUN_80627660.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two 0x30-byte descriptors at `0x80825A08` and `0x80825A48` and pushes
/// two registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - both state strings, parameter blocks and the shared vtable are
/// explicit.
pub unsafe fn register_model_play_date_states_80627660() {
    register_state_desc(
        crate::platform::rel(0x8082_5A08),
        crate::platform::rel(0x807D_B408), // dModelPlayDate_c::StateID_ActionWait
        crate::platform::rel(0x807D_B458),
        crate::platform::rel(0x807D_B3C0),
        crate::platform::rel(0x8062_7820),
        crate::platform::rel(0x8082_59F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5A48),
        crate::platform::rel(0x807D_B430), // dModelPlayDate_c::StateID_AnimeEndWait
        crate::platform::rel(0x807D_B458),
        crate::platform::rel(0x807D_B3E4),
        crate::platform::rel(0x8062_7820),
        crate::platform::rel(0x8082_5A38),
    );
}

/// Destroys one registered `dModelPlayDate_c` state object.
///
/// # Original
/// `FUN_80627820`, `0x80627820`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80627820_FUN_80627820.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_model_play_date_state_80627820(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80627600` at `0x80627600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627600_FUN_80627600.c`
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
/// - Ghidra: `FUN_80627600` at `0x80627600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627600_FUN_80627600.c`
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
pub unsafe fn call_interface_slot_18_80627600(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80627630` at `0x80627630` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627630_FUN_80627630.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80627630` at `0x80627630` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627630_FUN_80627630.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_80627630(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
