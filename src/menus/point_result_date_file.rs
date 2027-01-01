//! `dPointResultDateFile_c`: 42 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{PointResultDateFileRelArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DPointResultDateFile};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{PointResultFileRow};
use crate::game::layouts::{PointResultLaneRow};
use crate::game::layouts::{PointResultNode};
use crate::game::layouts::{PointResultPanel};
use crate::game::layouts::{PointResultEntry};
use crate::game::layouts::{PointResultFollower};
use crate::game::layouts::{UirPointResultDateFileRecord};
use crate::game::layouts::{UirPointResultDateFileCell};
use crate::game::layouts::{UirPointResultDateFileBase};
use crate::game::layouts::{UirPointResultDateFileBlock};
use crate::game::layouts::{UirPointResultDateFileRecord2};
use crate::game::layouts::{UirPointResultDateFileOtherRecord};
use crate::game::layouts::{PointResultDateFileRow1, PointResultDateFileRow4, PointResultDateFileRow60};


/// Constructs a `dOtehonClear_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DF470` at `+0x60`, builds the NW4R layout at `+0x70`, and creates a
/// four-element helper array at `+0x208` with `0x802DC9A0` (element
/// constructor `0x8060F590`, handler `0x8060C0F0`, stride `0x128`). The
/// interface group at `+0x6A8..+0x6B4` is wrapped with context `0x80826AA0`;
/// `+0x8AC` is cleared and the final interface vtable is `0x807DF4C0`.
///
/// # Original
/// `FUN_80636900`, `0x80636900`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/80636900_FUN_80636900.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950`, `0x802DC9A0` and `0x8015FC90`; writes
/// `+0x60`, `+0x6A8..+0x6C0` and `+0x8AC`.
///
/// # Safety
/// `actor` must point to at least `0x8AD` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dOtehonClear_c` table and vtable family.
pub unsafe fn point_result_date_file_construct(actor: usize) -> usize {
    let point_result_date_file = DPointResultDateFile::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DPointResultDateFile::OFFSET_VPTR, crate::platform::rel(0x807D_F470));
    abi_call1!(0x800C_8950, actor + DPointResultDateFile::OFFSET_LAYOUT);
    // unknown: 0x802DC9A0 builds a fixed array of four 0x128-byte elements.
    abi_call5!(
        0x802D_C9A0,
        actor + 0x208,
        crate::platform::rel(0x8060_F590u32),
        crate::platform::rel(0x8060_C0F0u32),
        0x128,
        4
    );
    platform::write_u32(point_result_date_file.state_mgr_addr() as usize, crate::platform::rel(0x807D_F4F0));
    UiStateMgr::at(actor + DPointResultDateFile::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DPointResultDateFile::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_F520));
    UiStateMgr::at(actor + DPointResultDateFile::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_F538));
    UiStateMgr::at(actor + DPointResultDateFile::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DPointResultDateFile::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DPointResultDateFile::OFFSET_STATE_MGR + 0x18,
        actor + DPointResultDateFile::OFFSET_STATE_MGR + 0x4,
        actor + DPointResultDateFile::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_6AA0u32)
    );
    point_result_date_file.set_unk_8ac(0);
    platform::write_u32(point_result_date_file.state_mgr_addr() as usize, crate::platform::rel(0x807D_F4C0));
    actor
}

// ---------------------------------------------------------------------------
// Result-screen tail (0x80636CB0..0x80637050)
// ---------------------------------------------------------------------------
//
// These two bodies belong to the result screen whose state table is at
// `0x80636130`. The layout lives at `+0x70`, the pane handle at `+0x6E4`, the
// nine-entry `N_PRDateFile` array at `+0x6E8`, the four 0x3C-byte score panels
// at `+0x7D4` and the saved records at `+0x7C0`. `0x807C7E80` is the panel
// `y` used when the save board is filled.

/// Loads the `pointResultDateFile_29.brlyt` result layout and binds its panes.
///
/// # Original
/// - Ghidra: `FUN_80636cb0` at `0x80636CB0` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636cb0_FUN_80636cb0.c`
///
/// # Arguments
/// * `screen` - result screen; `+0x8AC` is its "already loaded" byte.
///
/// # Returns
/// `1` when the layout is already loaded or loads successfully, `0` when the
/// archive cannot be opened.
///
/// # Side effects
/// Loads the archive, layout, window animation and six pane groups; writes the
/// handle at `+0x6E4`, the nine-entry array at `+0x6E8`, the score panes at
/// `+0x70C`, `+0x71C`, `+0x72C`, `+0x73C` and the rank/date panes at
/// `+0x76C`/`+0x7AC`.
///
/// # Safety
/// `screen` must be a constructed result screen and the NW4R archive API must
/// be initialised.
///
/// # Confidence
/// high - the archive/layout/animation strings and every pane offset are
/// literal in the export.
pub unsafe fn load_point_result_date_layout_80636cb0(screen: usize) -> bool {
    let point_result_date_file = DPointResultDateFile::at(screen);
    if point_result_date_file.unk_8ac() != 0 {
        return true;
    }
    let loaded = abi_call3!(0x800C_8CB0, screen + DPointResultDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_F400u32), 0);
    if loaded == 0 {
        return false;
    }
    // observed: this layout keeps its vtable at +0x78 while `this` is +0x70.
    let layout_vtable = ptr_at(screen + DPointResultDateFile::OFFSET_LAYOUT + 0x8);
    let load_layout = ptr_at(layout_vtable + 0x14);
    abi_call3!(load_layout, screen + DPointResultDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_F42Cu32), 0);
    abi_call3!(0x800C_8FB0, screen + DPointResultDateFile::OFFSET_LAYOUT, crate::platform::rel(0x807D_EB18u32), 8);
    abi_call4!(
        0x800C_90F0,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_ECC0u32),
        crate::platform::rel(0x807C_7D4Cu32),
        0x2D
    );
    let handle = abi_call1!(0x8000_7220, screen + DPointResultDateFile::OFFSET_LAYOUT);
    point_result_date_file.set_unk_6e4(handle);
    abi_call4!(
        0x800C_8D60,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_EDF8u32),
        screen + 0x6E8,
        9
    );
    abi_call5!(
        0x800C_8F20,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_EEB0u32),
        crate::platform::rel(0x807C_7E00u32),
        0x65,
        8
    );
    abi_call5!(
        0x800C_8F20,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_F050u32),
        crate::platform::rel(0x807C_7E20u32),
        0x67,
        0x18
    );
    abi_call4!(
        0x800C_8EB0,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_F210u32),
        screen + 0x70C,
        0x18
    );
    abi_call4!(
        0x800C_8E40,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_F370u32),
        screen + 0x76C,
        0x10
    );
    abi_call4!(
        0x800C_8DD0,
        screen + DPointResultDateFile::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_F3F0u32),
        screen + 0x7AC,
        4
    );
    true
}

/// Writes the four score/star panels from the saved result records.
///
/// # Original
/// - Ghidra: `FUN_80637050` at `0x80637050` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637050_FUN_80637050.c`
///
/// # Arguments
/// * `screen` - result screen; the receiver comes from the `0x802DCD70`
///   register-save thunk.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four 0x3C-byte records it clamps the score and star values
/// to `999`, formats them into the eight local words, and writes them through
/// `0x800B3BE0` into the four panel records at `screen + 0x7D4 + i * 0x3C`.
///
/// # Safety
/// `screen` and the four `+0x7E0` panel indices must be live and in `0..4`.
///
/// # Confidence
/// medium - the loop, clamp and call offsets are literal; the score/star roles
/// of `+0x7C0`/`+0x7C8` are `// inferred:` from the panel destinations.
pub unsafe fn write_point_result_score_panels_80637050(screen: usize) {
    let mut destination = screen + 0x7D4;
    let mut record = screen;
    for _ in 0..4 {
        // observed: the export initialises only `local_24[0]`; the remaining
        // eight words are callee scratch, so they are zero-filled here.
        let mut scores = crate::platform::GuestLocal::new( [0i32; 9]);
        scores[0] = UirPointResultDateFileRecord::at(record).unk_7c0();
        let mut stars = crate::platform::GuestLocal::new( UirPointResultDateFileRecord::at(record).unk_7c8());
        if 0x3E6 < scores[0] {
            scores[0] = 999;
        }
        if 0x3E6 < *stars {
            *stars = 999;
        }
        let panel = screen + UirPointResultDateFileRecord::at(record).unk_7e0() as usize * 4;
        let panel_view = PointResultPanel::at(panel);
        abi_call3!(
            0x800B_3BE0,
            scores.as_mut_ptr() as u32,
            panel_view.unk_70c(),
            1
        );
        abi_call3!(
            0x800B_3BE0,
            scores.as_mut_ptr() as u32,
            panel_view.unk_71c(),
            1
        );
        abi_call3!(
            0x800B_3BE0,
            (stars.as_mut_ptr() as *mut i32) as u32,
            panel_view.unk_72c(),
            0
        );
        abi_call3!(
            0x800B_3BE0,
            destination as u32,
            panel_view.unk_73c(),
            1
        );
        destination += 0x3C;
        record += 0x3C;
    }
}

/// Releases `this` through `0x802B9280` when both guards pass.
///
/// # Original
/// - Ghidra: `FUN_806369d0` at `0x806369D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806369d0_FUN_806369d0.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`, a `main.dol` release stub
/// (`work/ghidra/main-gb/export/802b9280_FUN_802b9280.c`).
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - the two guards, the `bl` and the return copy are the whole body.
pub unsafe fn free_object_when_flagged_806369d0(this: usize, free: i32) -> usize {
    // observed: 0x807DF540 holds this address in the registered vtable block.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Releases `this` through `0x802B9280` at a second registration site.
///
/// # Original
/// - Ghidra: `FUN_80636a10` at `0x80636A10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636a10_FUN_80636a10.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - 15 of the 16 words equal [`free_object_when_flagged_806369d0`]; only the `bl` displacement
/// differs.
pub unsafe fn free_object_when_flagged_80636a10(this: usize, free: i32) -> usize {
    // observed: 0x807DF528 holds this address, one slot above free_object_when_flagged_806369d0.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this`.
///
/// # Original
/// - Ghidra: `FUN_80636a50` at `0x80636A50` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636a50_FUN_80636a50.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` when the sub-object address is non-null,
/// then `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - both guards, both calls and the return copy are literal.
pub unsafe fn destroy_member_then_free_when_flagged_80636a50(this: usize, free: i32) -> usize {
    // observed: 0x807DF4F8 holds this address in the same vtable block.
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

/// Clears the `+0x18` sub-object, then releases `this` (deeper variant).
///
/// # Original
/// - Ghidra: `FUN_80636ab0` at `0x80636AB0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80636ab0_FUN_80636ab0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and skipped.
/// * `free` - signed flag; the release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live heap object of at least `0x1C` bytes.
///
/// # Confidence
/// high - the body is [`destroy_member_then_free_when_flagged_80636a50`] plus one redundant `bc 12,2` that the
/// stream repeats right after the null test (it can never be taken when the
/// first test has already fallen through).
pub unsafe fn destroy_member_then_free_when_flagged_80636ab0(this: usize, free: i32) -> usize {
    // observed: 0x807DF4C8 holds this address; the extra word is the duplicate
    // `beq` at entry + 0x24.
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

/// Clears animation slots 12..15 of the layout handle at `+0x70`.
///
/// # Original
/// - Ghidra: `FUN_80638000` at `0x80638000` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638000_FUN_80638000.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0x70` holds the NW4R animation object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x800C93D0(handle, slot, 0)` calls with slots `12..15`.
///
/// # Safety
/// `this+0x70` must be a live animation object.
///
/// # Confidence
/// high - the loop bound (`i < 4`) and the `+12` displacement are literal.
pub unsafe fn point_result_date_file_initialize_state_on_satge_anime_end_check(this: usize) {
    // observed: 0x807DF638 holds this address.
    for slot in 0..4u32 {
        abi_call3!(0x800C_93D0, this + DPointResultDateFile::OFFSET_LAYOUT, slot + 12, 0);
    }
}

/// Notifies the `+0x6A8` interface when the `+0x70` animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80638050` at `0x80638050` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638050_FUN_80638050.c`
///
/// # Arguments
/// * `this` - screen/actor; `+0x70` is the animation object, `+0x6A8` an NW4R
///   interface pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9610(handle, -1)`; when it reports 0, dispatches the interface's
/// `+0x18` virtual with the zero-fill descriptor `0x80826B60`.
///
/// # Safety
/// `this+0x70` must be a live animation object and `*(this+0x6A8)` a live
/// vtable.
///
/// # Confidence
/// medium - the call, the `-1` argument and the slot are literal; the meaning of
/// `0x800C9610` is inferred from its `(handle, tag)` shape.
pub unsafe fn point_result_date_file_execute_state_on_satge_anime_end_check(this: usize) {
    // observed: 0x807DF62C holds this address.
    let state = abi_call2!(0x800C_9610, this + DPointResultDateFile::OFFSET_LAYOUT, 0xFFFF_FFFFu32);
    if state == 0 {
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6B60));
    }
}

/// Four-slot staged sequence tick: a spawn arm and a despawn arm.
///
/// The body first asks the engine allocator for `0x900` bytes through a virtual
/// call made on every frame; a non-zero result selects the spawn arm (drain each
/// slot's pending count into its accumulator, latch the slot, start its channel,
/// note whether any slot still has a gate, play cue `150`), a zero result selects
/// the despawn arm (count down `+0x8C0` first, then per slot either advance or
/// release, play cue `150` or `151`, and call the screen's virtual `+0x18`).
/// Both arms end by calling `0x80637050(this)`.
///
/// # Original
/// - Ghidra: `FUN_80638120` at `0x80638120` (648 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638120_FUN_80638120.c`
///
/// # Arguments
/// * `this` - owner; four slots at `this + i * 0x3C`, channel owner `+0x70`,
///   vtable object `+0x6A8`, despawn delay `+0x8C0`.
///
/// # Returns
/// Nothing (the despawn arm returns early while `+0x8C0` is non-zero).
///
/// # Safety
/// `this` must be live and the allocator global `0x8042A468` initialised.
///
/// # Confidence
/// high - the allocator probe, the per-slot offsets, the `+25` channel index, both
/// cue ids and the two different cue operators are literal. `observed:` an active
/// slot adds to `idle` only on the frame its `+0x7E6` latch flips, while an
/// inactive slot adds on every frame, so the two contributions are not symmetric.
pub unsafe fn point_result_date_file_execute_state_coin_add(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let allocator = platform::read_u32(0x8042_A468) as usize;
    let block = vmethod1(allocator, 0x20, 0x900);

    if block != 0 {
        let mut busy = false;
        for i in 0..4 {
            let b = this + i * 0x3C;
            let row = PointResultFileRow::at(b);
            if row.unk_7e5() == 0 {
                continue;
            }
            let acc = row.unk_7c0() + (row.unk_7c8() as i32);
            row.set_unk_7c0(acc);
            row.set_unk_7c8((0) as u32);
            if row.unk_7e6() == 0 {
                row.set_unk_7e6(1);
                let index = row.unk_7e0() + 25;
                abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, index, 0);
            }
            if row.unk_7cc() != 0 {
                busy = true;
            }
        }
        abi_call1!(crate::platform::rel(0x8063_7050), this);
        if busy {
            abi_call3!(0x8019_53A0, platform::read_u32(0x8042_A488), 150, 1);
        }
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6BE0));
        return;
    }

    let delay = point_result_date_file.unk_8c0() as i32;
    if delay != 0 {
        point_result_date_file.set_unk_8c0((delay - 1) as u32);
        return;
    }
    point_result_date_file.set_unk_8c0((0) as u32);

    let mut idle = 0i32;
    for i in 0..4 {
        let b = this + i * 0x3C;
        let row_2 = PointResultFileRow::at(b);
        if row_2.unk_7e5() == 0 {
            idle += 1;
            continue;
        }
        let mut pending = row_2.unk_7c8() as i32;
        let channel = row_2.unk_7e0();
        if pending != 0 {
            row_2.set_unk_7c0(row_2.unk_7c0() + 1);
            pending -= 1;
        } else {
            if row_2.unk_7e6() == 0 {
                row_2.set_unk_7e6(1);
                abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, channel + 25, 0);
            }
            idle += 1;
        }
        row_2.set_unk_7c8((pending) as u32);
    }
    abi_call1!(crate::platform::rel(0x8063_7050), this);

    if idle < 4 {
        abi_call3!(0x8019_53A0, platform::read_u32(0x8042_A488), 150, 1);
        return;
    }

    let mut any = 0u32;
    for i in 0..4 {
        let b = this + i * 0x3C;
        let row_3 = PointResultFileRow::at(b);
        if row_3.unk_7e5() != 0 && row_3.unk_7cc() != 0 {
            any = 1;
        }
    }
    if any != 0 {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 151, 1);
    }
    vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6BE0));
}

/// Reorders the four `0x3C`-byte player records at `+0x7BC` into controller
/// order `{0,1,3,2}` when no record is pending.
///
/// A record is pending when its `+0x29` flag is set and its `+0x04` word, `+0x0C`
/// word and `+0x00` byte are not all zero. If any of the four is pending the
/// function returns without touching memory. Otherwise it gathers the records
/// into a `0xF0`-byte stack buffer in table order and writes them back in place.
///
/// # Original
/// - Ghidra: `FUN_80637a40` at `0x80637A40` (616 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637a40_FUN_80637a40.c`
///
/// # Arguments
/// * `this` - the page/state object; four records at `+0x7BC`, stride `0x3C`.
///
/// # Returns
/// Nothing; it is a pure leaf (no call, no global write).
///
/// # Safety
/// `this` must be live and all four records readable/writable.
///
/// # Confidence
/// high - the pending guard, the table at `0x807C7D18` and the two copy loops are
/// literal; the record id sort key is `+0x24`.
pub unsafe fn reorder_point_result_players_80637a40(this: usize) {
    for i in 0..4usize {
        let record = this + 0x7BC + i * 0x3C;
        let lane_row = PointResultLaneRow::at(record);
        let pending = lane_row.unk_29() != 0
            && !(lane_row.unk_4() == 0
                && lane_row.unk_c() == 0
                && lane_row.unk_0() == 0);
        if pending {
            return;
        }
    }

    let mut staging = crate::platform::GuestLocal::new( [0u8; 0xF0]);
    let staging_base = staging.as_mut_ptr() as usize;
    for k in 0..4usize {
        let want = PointResultDateFileRelArray::at(crate::platform::rel(0x807C_7D18)).unk_0(k as usize); // {0, 1, 3, 2}
        for i in 0..4usize {
            let record = this + 0x7BC + i * 0x3C;
            let lane_row_2 = PointResultLaneRow::at(record);
            if lane_row_2.unk_24() == want {
                copy_player_record(staging_base + k * 0x3C, record);
                break;
            }
        }
    }
    for k in 0..4usize {
        copy_player_record(this + 0x7BC + k * 0x3C, staging_base + k * 0x3C);
    }
}

/// Finds one of four `0x3C`-strided records keyed at `+0x7DC`.
///
/// # Original
/// - Ghidra: `FUN_80637380` at `0x80637380` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637380_FUN_80637380.c`
///
/// # Arguments
/// * `this` - table owner.
/// * `key` - value matched against `this + 0x7DC + index * 0x3C`.
///
/// # Returns
/// `this + index * 0x3C + 0x7E0`, or `3`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x7DC..+0x8D4` must be readable.
///
/// # Confidence
/// high - the four-iteration countdown, the `0x3C` stride, the `+0x7E0` result
/// and the `3` fallback are literal.
pub unsafe fn find_point_result_slot_by_key_80637380(this: usize, key: u32) -> u32 {
    for index in 0..4usize {
        if PointResultDateFileRow60::at(this + index * 0x3C).unk_7dc() == key {
            return PointResultDateFileRow60::at(this + index * 0x3C).unk_7e0();
        }
    }
    3
}

/// Builds the `Wm_2d_resultno1` transform from the selected lane record.
///
/// # Original
/// - Ghidra: `FUN_80637910` at `0x80637910` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637910_FUN_80637910.c`
///
/// # Arguments
/// * `this` - owner of the `+0x8D0` lane index and the `+0x6E8` record table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies twelve words from the selected record into a stack transform, runs
/// `0x800B37E0` on it and spawns `0x807DF460` through `0x8016C890`.
///
/// # Safety
/// The `+0x8D0` index must select an empty lane record and a valid `+0x6E8`
/// entry.
///
/// # Confidence
/// medium - the lane test, record offsets and spawn arguments are literal, but
/// the raw `srawi` on `2 - tag` maps the `>= 3` case to index `7` (not the
/// export's `7`/`8` ambiguity) and one transform word is left uninitialised by
/// the original body.
pub unsafe fn spawn_point_result_number_effect_80637910(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let slot = point_result_date_file.unk_8d0() as usize;
    let lane = this + slot * 0x3C;
    let row = PointResultFileRow::at(lane);
    if row.unk_7dc() != 0 {
        return;
    }
    let tag = row.unk_7e0();
    let index = match tag {
        0 => 5usize,
        1 => 6usize,
        2 => 7usize,
        _ => 8usize,
    };
    let record = PointResultDateFileRow4::at(this + index * 4).unk_6e8() as usize;
    let mut transform = crate::platform::GuestLocal::new( [0u32; 16]);
    transform[0] = LytPane::at(record as usize).glb_mtx_03().to_bits();
    transform[1] = LytPane::at(record as usize).glb_mtx_13().to_bits();
    transform[2] = platform::read_u32(crate::platform::rel(0x807C_7EB8));
    transform[4] = LytPane::at(record as usize).glb_mtx_00().to_bits();
    transform[5] = LytPane::at(record as usize).glb_mtx_01().to_bits();
    transform[6] = LytPane::at(record as usize).glb_mtx_02().to_bits();
    transform[7] = LytPane::at(record as usize).glb_mtx_03().to_bits();
    transform[8] = LytPane::at(record as usize).glb_mtx_10().to_bits();
    transform[9] = LytPane::at(record as usize).glb_mtx_11().to_bits();
    transform[10] = LytPane::at(record as usize).glb_mtx_12().to_bits();
    transform[11] = LytPane::at(record as usize).glb_mtx_13().to_bits();
    transform[12] = LytPane::at(record as usize).glb_mtx_20().to_bits();
    transform[13] = LytPane::at(record as usize).glb_mtx_21().to_bits();
    transform[14] = LytPane::at(record as usize).glb_mtx_22().to_bits();
    transform[15] = LytPane::at(record as usize).glb_mtx_23().to_bits();
    abi_call2!(0x800B_37E0, transform.as_mut_ptr() as u32, 0);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807D_F460u32),
        0,
        transform.as_ptr() as u32,
        0,
        0
    );
}

/// Clamps the four score-panel slide offsets and hands the screen to the
/// `BigSmallAnimeEndWait` state once all four have settled.
///
/// Each of the four `0x3C`-strided records carries a panel index at `+0x7E0`, a
/// per-panel clamp bound at `+0x7E8` and a slide offset at `+0x7EC`. For every
/// record the panel pointer is read from the owner-relative pointer array at
/// `+0x6EC`, the panel's `+0x30` value is advanced by the record's offset, and
/// when the sum crosses the record's bound the offset is reset to `0.0` and the
/// sum is pinned to the bound. `+0x2C` and `+0x34` are rewritten with the values
/// they already hold.
///
/// # Original
/// - Ghidra: `FUN_80638960` at `0x80638960` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638960_FUN_80638960.c`
///
/// # Arguments
/// * `this` - results screen of the four-panel cluster at `0x80637..0x80639`
///   (the same layout as [`point_result_date_file_execute_state_coin_add`] and `0x80638820`); record index words
///   `+0x7E0`/`+0x81C`/`+0x858`/`+0x894`, bounds `+0x7E8..+0x8A4`, offsets
///   `+0x7EC..+0x8A8`, panel pointer array `+0x6EC`, state interface `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts cue `154` through `0x801953A0(0x8042A488, 154, 1)`, rewrites `+0x2C`,
/// `+0x30` and `+0x34` of the four panel objects, clears any offset it clamped,
/// and - only when all four offsets truncate to `0` - dispatches the state
/// interface's slot `+0x18` with the descriptor `0x80826D60`
/// (`dPointResultDateFile_c::StateID_BigSmallAnimeEndWait`, built by
/// [`register_point_result_date_states_806393f0`]).
///
/// # Safety
/// `this + 0x6EC..+0x8B0` must be readable, every `+0x7E0` index must select a
/// live panel pointer, and `*(this + 0x6A8)` must be a live vtable.
///
/// # Confidence
/// medium - the loop, the pointer array, both clamp branches and the descriptor
/// are literal; the panel role of `+0x30` and the class attribution are
/// `// inferred:` from `0x80638820`, which initialises the same three fields.
pub unsafe fn point_result_date_file_execute_state_rank_change(this: usize) {
    abi_call3!(0x8019_53A0, platform::read_u32(0x8042_A488), 154, 1);

    for slot in 0..4usize {
        let record = this + slot * 0x3C;
        let row = PointResultFileRow::at(record);
        let index = row.unk_7e0() as usize;
        let panel = PointResultDateFileRow4::at(this + index * 4).unk_6ec() as usize;

        // observed: the export loads the unchanged `+0x2C`/`+0x34` words into
        // locals and stores them back after the clamp; only `+0x30` can change.
        let before = LytPane::at(panel as usize).translate().x().to_bits();
        let after = LytPane::at(panel as usize).translate().z().to_bits();
        let bound = row.unk_7e8();
        let offset = row.unk_7ec();
        let mut value = LytPane::at(panel as usize).translate().y() + offset;

        // observed: `0.0 <= offset` uses `> bound`, the negative arm uses
        // `< bound`; both pin `+0x30` to the bound and zero the offset.
        if !(offset < 0.0) {
            if value > bound {
                row.set_unk_7ec(0.0);
                value = bound;
            }
        } else if value < bound {
            row.set_unk_7ec(0.0);
            value = bound;
        }

        let panel = PointResultDateFileRow4::at(this + index * 4).unk_6ec() as usize;
        LytPane::at(panel as usize).translate().set_x(f32::from_bits(before));
        LytPane::at(panel as usize).translate().set_y(value);
        LytPane::at(panel as usize).translate().set_z(f32::from_bits(after));
    }

    // observed: each guard is `fctiwz` + `cmpi`, i.e. the truncation of the
    // float to a signed integer, not a bit comparison.
    for slot in 0..4usize {
        let offset = PointResultDateFileRow60::at(this + slot * 0x3C).unk_7ec();
        if crate::rel_fill::fctiwz(offset) != 0 {
            return;
        }
    }
    vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6D60));
}

/// Spawns the `Wm_2d_result` effect for every lane record that is not occupied.
///
/// The per-record transform is the same sixteen-word build as [`spawn_point_result_number_effect_80637910`]
/// (word 0 from `+0x90`, word 1 from `+0xA0`, word 2 `0.0`, words 4..16 from
/// `+0x84..+0xB0`, word 3 never written); the difference is that this body walks
/// all four lane records (stride `0x3C`), reads the record table at `+0x7AC`
/// instead of `+0x6E8`, and clamps the record tag to `0..3` instead of
/// permuting it through `5/6/8/7`.
///
/// # Original
/// - Ghidra: `FUN_806377a0` at `0x806377A0` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806377a0_FUN_806377a0.c`
///
/// # Arguments
/// * `this` - owner of the report byte `+0x8B1`, the four interface objects at
///   `+0x208` (stride `0x128`), the four lane records at `+0x7DC` (stride
///   `0x3C`) and the four record pointers at `+0x7AC`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact; `r3` survives.
///
/// # Safety
/// `this` must be live, every `+0x7AC` entry must point at a valid lane record,
/// and each interface object must expose vtable slot `+0xA0` with the
/// spawn-style `(name, 0, transform, 0, 0)` signature.
///
/// # Confidence
/// high - the four-record loop, the transform word sources and the
/// `0x807C7EB8` (= `0.0f`) fill are literal; the tag clamp is the raw
/// `nor`/`srawi` pair, which yields `2` for tag `2` and `3` otherwise.
pub unsafe fn spawn_point_result_effects_806377a0(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    // observed: 0x807C7EB8 is 0.0f, the shared "no extra offset" word.
    let zero = platform::read_u32(crate::platform::rel(0x807C_7EB8));
    if point_result_date_file.unk_8b1() == 0 {
        return;
    }
    for lane in 0..4usize {
        let record_slot = this + lane * 0x3C;
        let panel_view = PointResultPanel::at(record_slot);
        if panel_view.unk_7dc() != 0 {
            continue;
        }
        // observed: the clamp is `~(tag - 2 | 2 - tag)` shifted right by 31,
        // plus 3, so tags 0/1/2 map to 0/1/2 and everything else to 3.
        let index = match panel_view.unk_7e0() as u32 {
            0 => 0usize,
            1 => 1,
            2 => 2,
            _ => 3,
        };
        let record = PointResultDateFileRow4::at(this + index * 4).unk_7ac() as usize;
        let node_view = PointResultNode::at(record);

        let mut transform = crate::platform::GuestLocal::new( [0u32; 16]);
        transform[0] = node_view.unk_90();
        transform[1] = node_view.unk_a0();
        transform[2] = zero;
        // observed: transform[3] is never written by the original body.
        for word in 0..12usize {
            transform[4 + word] = PointResultDateFileRow4::at(record + word * 4).unk_84();
        }
        abi_call2!(0x800B_37E0, transform.as_mut_ptr() as u32, 0);

        let interface = this + 0x208 + lane * 0x128;
        let spawn = ptr_at(ptr_at(interface) + 0xA0);
        abi_call6!(
            spawn,
            interface,
            crate::platform::rel(0x807D_F44Cu32), // observed: "Wm_2d_result"
            0,
            transform.as_ptr() as u32,
            0,
            0
        );
    }
}

/// Rebuilds the four `0x3C`-byte player records at `+0x7BC` from the live player
/// slots, then runs the page's five post-setup passes.
///
/// # Original
/// - Ghidra: `FUN_80637d20` at `0x80637D20` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637d20_FUN_80637d20.c`
///
/// The export calls `0x802DCD64` first and uses its result as the object base.
/// `0x802DCD64` is `_savegpr_23`, so the incoming `r3` survives; the raw words
/// show `mr r31,r3` straight after the call and every store is relative to
/// `r31`, so this translation restores the `this` argument.
///
/// # Arguments
/// * `this` - the page/state object; the four records from `reorder_point_result_players_80637a40` start at
///   `+0x7BC` with stride `0x3C`; the counter table `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x7BC..+0x7F0` of all four records, calls `0x800B4710` per lane and
/// `0x806373C0` per lane, then `0x80637A40`, twelve `0x800C93D0` calls on
/// `+0x70`, `0x80637050`, `0x80637310`, `0x80637610`, three flag bytes and the
/// `+0x6A8` slot with `0x80826AE0`.
///
/// # Safety
/// `this` must be live, the `main.dol` pointer at `0x80429FB0` must be valid, and
/// `0x806373C0`/`0x80637A40`/`0x80637050`/`0x80637310`/`0x80637610` must be
/// valid functions.
///
/// # Confidence
/// high - the record offsets match the already-translated `reorder_point_result_players_80637a40`
/// (`+0x00` byte, `+0x04..+0x24`, `+0x28..+0x2A` bytes, `+0x2C..+0x38` words).
/// Two export corrections from the raw words: (a) `0x80429FB0` is a *pointer*
/// that is dereferenced, and the `+0x48`/`+0x28`/`+0x08` words are read with a
/// four-byte lane stride from it while the `+0x58` byte is indexed by
/// `table[lane]` from `0x80354E60`; (b) the `+0x14` slot is written only when a
/// player exists, so it is deliberately not cleared in the zero branch.
pub unsafe fn point_result_date_file_execute_state_initial(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let base = platform::read_u32(0x8042_9FB0) as usize; // main.dol pointer
    let empty = platform::read_f32(crate::platform::rel(0x807C_7EB8)); // 0.0

    for lane in 0..4usize {
        let record = this + 0x7BC + lane * 0x3C;
        let lane_row = PointResultLaneRow::at(record);
        let slot = platform::read_u32(0x8035_4E60 + lane * 4) as usize;
        let entry = base + lane * 4;
        let entry_view = PointResultEntry::at(entry);

        lane_row.set_unk_20(lane as u32);
        lane_row.set_unk_24(slot as u32);

        if abi_call1!(0x800B_4710, lane) == 0 {
            lane_row.set_unk_0(0);
            lane_row.set_unk_4(0);
            lane_row.set_unk_8(0);
            lane_row.set_unk_29(0);
            lane_row.set_unk_2a(0);
            lane_row.set_unk_c(0);
            lane_row.set_unk_10(0);
            lane_row.set_unk_18(0);
            lane_row.set_unk_1c(0);
        } else {
            lane_row.set_unk_29(1);
            let word = entry_view.unk_48();
            lane_row.set_unk_14(word);
            lane_row.set_unk_4(word);
            lane_row.set_unk_8(word);
            lane_row.set_unk_0(PointResultDateFileRow1::at(base + slot).unk_58());
            let word = entry_view.unk_28();
            lane_row.set_unk_c(word);
            lane_row.set_unk_10(word);
            let word = entry_view.unk_8();
            lane_row.set_unk_18(word);
            lane_row.set_unk_1c(word);
        }

        lane_row.set_unk_34(empty);
        lane_row.set_unk_28(0);
        abi_call2!(crate::platform::rel(0x8063_73C0), this, lane);
    }

    abi_call1!(crate::platform::rel(0x8063_7A40), this);
    for index in 0x21..=0x2C {
        abi_call3!(0x800C_93D0, this + DPointResultDateFile::OFFSET_LAYOUT, index, 0);
    }
    abi_call1!(crate::platform::rel(0x8063_7050), this);
    abi_call1!(crate::platform::rel(0x8063_7310), this);
    abi_call2!(crate::platform::rel(0x8063_7610), this, 1);

    point_result_date_file.set_unk_8ae(0);
    point_result_date_file.set_unk_8ad(1);
    point_result_date_file.set_unk_8b0(0);
    vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6AE0));
}

/// Advances the four per-panel score counters and cues the count-up sound.
///
/// Runs only while the layout animation query at `+0x70` reports "any" (the
/// export passes `0xFFFFFFFF`). For each of the four `0x3C`-strided records
/// that is idle (`+0x7DC == 0`) and has its enable byte `+0x7E5` set, the
/// record's panel index `+0x7E0` selects a word at `table + index * 4 + 0x3EC`
/// in the score table behind `0x80429F7C`. That word is incremented and pinned
/// at `999`; the record then plays one of five cue pairs depending on the panel
/// index and on how many records are still idle. Finally the `+0x8AF` byte is
/// cleared and the state interface advances.
///
/// # Original
/// - Ghidra: `FUN_80639000` at `0x80639000` (480 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80639000_FUN_80639000.c`
///
/// # Arguments
/// * `this` - results screen of the four-panel cluster at `0x80637..0x80639`
///   (same layout as [`point_result_date_file_execute_state_rank_change`]); record words `+0x7DC`/`+0x818`/`+0x854`/
///   `+0x890`, record indices `+0x7E0..`, enable bytes `+0x7E5..`, score-dirty
///   byte `+0x8AF`, state interface `+0x6A8`, layout object `+0x70`.
///   Ghidra declares the function `void(void)` because the `0x802DCD70`
///   register-save thunk hides `r3`; the raw words read `r3` immediately.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Increments up to four score words (capped at `999`), posts one cue per active
/// record through `0x80195380(0x8042A488, cue, 1)`, clears `+0x8AF`, and
/// dispatches slot `+0x18` of the interface at `+0x6A8` with the descriptor
/// `0x80826E60`.
///
/// # Safety
/// `this + 0x70..+0x8B0` must be readable, every `+0x7E0` index must select a
/// live score word, and `*(this + 0x6A8)` must be a live vtable.
///
/// # Confidence
/// high - the loop, both guards, the `999` cap, all eight cue ids and the
/// descriptor are read out of the raw words; the only inference is that the
/// `0x802DCD70` thunk forwards the incoming `r3` unchanged, which the brief
/// establishes for `0x802DCD40..0x802DCD74`.
pub unsafe fn point_result_date_file_execute_state_star_on_stage(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    // observed: 0x800C9610 queries the NW4R layout animation; -1 means "any".
    if abi_call2!(0x800C_9610, this + DPointResultDateFile::OFFSET_LAYOUT, 0xFFFF_FFFF) != 0 {
        return;
    }

    let table = platform::read_u32(0x8042_9F7C) as usize;

    // observed: `bVar8` counts the records whose `+0x7DC` word is zero.
    let mut active = 0u8;
    for slot in 0..4usize {
        if PointResultDateFileRow60::at(this + slot * 0x3C).unk_7dc() == 0 {
            active += 1;
        }
    }

    for slot in 0..4usize {
        let record = this + slot * 0x3C;
        let row = PointResultFileRow::at(record);
        if row.unk_7dc() != 0 || row.unk_7e5() == 0 {
            continue;
        }

        let index = row.unk_7e0() as usize;
        let cell = table + index * 4;
        let cell_fields = UirPointResultDateFileCell::at(cell);
        let counter = cell_fields.unk_3ec() + 1;
        // observed: `cmpwi 999` / `bge` only substitutes the cap, so the
        // counter saturates at 999.
        cell_fields.set_unk_3ec(if counter > 999 { 999 } else { counter });

        // observed: `cmpwi cr7, active, 2` / `blt` picks the quieter cue.
        let few = active < 2;
        let cue: u32 = match index {
            0 => {
                if few {
                    0x360
                } else {
                    0x35A
                }
            }
            1 => {
                if few {
                    0x3A7
                } else {
                    0x3A1
                }
            }
            2 => {
                if few {
                    0x3EE
                } else {
                    1000
                }
            }
            _ => {
                if few {
                    0x434
                } else {
                    0x42E
                }
            }
        };
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), cue, 1);
    }

    point_result_date_file.set_unk_8af(0);
    vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6E60));
}

/// Sorts one record of the four-entry `+0x7BC` table one pass toward the front.
///
/// Each record is `0x3C` bytes: flag byte `+0x00`, nine words `+0x04..+0x24`
/// (key word `+0x04`, payload words up to `+0x24`), three bytes `+0x28..+0x2A`
/// and four floats `+0x2C..+0x38`. Starting at record `index`, `3 - index`
/// passes compare the key of record `k` with record `k + 1`: a smaller follower
/// key, or a record whose `+0x29` byte is clear while the follower's is set,
/// swaps the two records field by field, while equal keys merely raise the
/// follower's `+0x28` byte. Every swapped pair leaves both `+0x28` bytes set.
///
/// # Original
/// - Ghidra: `FUN_80637120` at `0x80637120` (492 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637120_FUN_80637120.c`
///
/// # Arguments
/// * `this` - object holding the table at `+0x7BC`.
/// * `index` - first record to visit; the function returns immediately when it
///   is `3` or more.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Swaps records and writes the `+0x28` flag bytes.
///
/// # Safety
/// `this + 0x7BC` must hold four complete `0x3C`-byte records.
///
/// # Confidence
/// high - the `0x3C` stride, the `mulli r5,r4,60` start offset, the
/// `subfic`/`mtdbcr` pass count, both guard bytes (`+0x29` of each record), the
/// byte-at-a-time `+0x00` copy and the `lfs`/`stfs` float copies are literal in
/// `0x80637120..0x80637308`; the record layout agrees with the translated
/// sibling [`find_point_result_slot_by_key_80637380`] (`key +0x20`, payload `+0x24`). The export's
/// `func_0x802dcd6c()` split is the `_savegpr_27` prologue and its `3 - iVar4`
/// arithmetic is the loop counter, not an object offset.
pub unsafe fn bubble_point_result_record_80637120(this: usize, index: i32) {
    if index >= 3 {
        return;
    }

    let mut record = this + 0x7BC + index as usize * 0x3C;
    let mut remaining = 3 - index;
    while remaining != 0 {
        let follower = record + 0x3C;
        let follower_view = PointResultFollower::at(follower);
        let lane_row_2 = PointResultLaneRow::at(follower);
        let key = PointResultLaneRow::at(record).unk_4() as i32;
        let follower_key = lane_row_2.unk_4() as i32;
        let swap = key < follower_key
            || (PointResultLaneRow::at(record).unk_29() == 0
                && lane_row_2.unk_29() != 0);

        if swap {
            let flag = PointResultLaneRow::at(record).unk_0();
            let mut words = [0u32; 9];
            let mut i = 0;
            while i < 9 {
                words[i] = PointResultDateFileRow4::at(record + i * 4).unk_4();
                i += 1;
            }
            let gate = PointResultLaneRow::at(record).unk_29();
            let kind = PointResultLaneRow::at(record).unk_2a();
            let mut floats = [0f32; 4];
            let mut i = 0;
            while i < 4 {
                floats[i] = PointResultDateFileRow4::at(record + i * 4).unk_2c();
                i += 1;
            }

            PointResultLaneRow::at(record).set_unk_0(follower_view.unk_0());
            let mut i = 0;
            while i < 9 {
                PointResultDateFileRow4::at(record + i * 4).set_unk_4(PointResultDateFileRow4::at(follower + i * 4).unk_4());
                i += 1;
            }
            PointResultLaneRow::at(record).set_unk_28(1);
            PointResultLaneRow::at(record).set_unk_29(lane_row_2.unk_29());
            PointResultLaneRow::at(record).set_unk_2a(lane_row_2.unk_2a());
            let mut i = 0;
            while i < 4 {
                PointResultDateFileRow4::at(record + i * 4).set_unk_2c(PointResultDateFileRow4::at(follower + i * 4).unk_2c());
                i += 1;
            }

            follower_view.set_unk_0(flag);
            let mut i = 0;
            while i < 9 {
                PointResultDateFileRow4::at(follower + i * 4).set_unk_4(words[i]);
                i += 1;
            }
            lane_row_2.set_unk_28(1);
            lane_row_2.set_unk_29(gate);
            lane_row_2.set_unk_2a(kind);
            let mut i = 0;
            while i < 4 {
                PointResultDateFileRow4::at(follower + i * 4).set_unk_2c(floats[i]);
                i += 1;
            }
        } else if key == follower_key {
            lane_row_2.set_unk_28(1);
        }

        record = follower;
        remaining -= 1;
    }
}

/// Runs four full sort sweeps over the four `0x3C`-byte records at `+0x7BC`.
///
/// Calls [`bubble_point_result_record_80637120`] for record indices `0`, `1`, `2` four times; each call
/// is one bubble pass that moves a record toward the front. The results screen
/// reset `0x80637D20` calls this after `0x80637050`.
///
/// # Original
/// - Ghidra: `FUN_80637310` at `0x80637310` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637310_FUN_80637310.c`
///
/// # Arguments
/// * `this` - object holding the record table at `+0x7BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twelve [`bubble_point_result_record_80637120`] calls; they may swap record fields and set the
/// `+0x28`/`+0x29` flag bytes.
///
/// # Safety
/// `this + 0x7BC` must hold four complete `0x3C`-byte records; see
/// [`bubble_point_result_record_80637120`].
///
/// # Confidence
/// high - the outer `4` and inner `3` counters (`cmpi cr0,31,r31,4` /
/// `cmpi cr0,30,r30,3`), the `r3`/`r4` forwarding and the `0x80637120` target
/// are literal in `0x80637310..0x80637370`.
pub unsafe fn sort_point_result_records_80637310(this: usize) {
    for _pass in 0..4 {
        for index in 0..3i32 {
            crate::platform::in_frame(crate::platform::rel(0x8063_7120u32), || bubble_point_result_record_80637120(this, index));
        }
    }
}

/// Hides the four results-screen panes and rewinds their layout animations.
///
/// For each of the four entries of the pane array loaded at `+0x76C` (see
/// [`load_point_result_date_layout_80636cb0`]), starts layout animation id `index` with `0x800C93D0` and
/// clears bit 0 of the pane object's `+0xBB` byte. That bit is the visibility
/// flag raised by `0x80602B70` (`read_u8(+0xBB) & 0xFE | 1`), so clearing it
/// hides the pane.
///
/// # Original
/// - Ghidra: `FUN_80637cb0` at `0x80637CB0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637cb0_FUN_80637cb0.c`
///
/// # Arguments
/// * `this` - `dPointResultDateFile_c` results screen; layout object at `+0x70`
///   and four pane handles at `+0x76C..+0x77C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x800C93D0(this + 0x70, index, 0)` calls and four
/// `pane->+0xBB &= 0xFE` writes.
///
/// # Safety
/// `this + 0x70` must be a live NW4R layout and all four `+0x76C` words must
/// point to live pane objects with a writable `+0xBB` byte.
///
/// # Confidence
/// high - the four-iteration count, the `+0x76C` pointer load, the `+0x70`
/// layout argument and the `rlwinm r0,r0,0,24,30` mask (clear bit 0) are all
/// literal; the visibility meaning of `+0xBB` is taken from the translated
/// sibling `0x80602B70`.
pub unsafe fn point_result_date_file_initialize_state_initial(this: usize) {
    for index in 0..4usize {
        abi_call3!(0x800C_93D0, this + DPointResultDateFile::OFFSET_LAYOUT, index as u32, 0);
        let pane = PointResultDateFileRow4::at(this + index * 4).unk_76c() as usize;
        LytPane::at(pane as usize).set_flags_bb(LytPane::at(pane as usize).flags_bb() & 0xFE);
    }
}

/// Starts the count-up animation of every enabled results panel.
///
/// Each of the four `0x3C`-strided records at `+0x7E0` carries a panel index
/// word at `+0x7E0`, an "occupied" byte at `+0x7E4` and an "animate" byte at
/// `+0x7E5`. When both bytes are non-zero the function starts layout animation
/// `panel_index + 8` on the `+0x70` layout object.
///
/// # Original
/// - Ghidra: `FUN_80638720` at `0x80638720` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80638720_FUN_80638720.c`
///
/// # Arguments
/// * `this` - results screen of the four-panel cluster at `0x80637..0x80639`
///   (record layout as in [`point_result_date_file_execute_state_rank_change`]: index `+0x7E0`, bytes `+0x7E4` and
///   `+0x7E5`, stride `0x3C`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x800C92F0(this + 0x70, index + 8, 0)` animation starts.
///
/// # Safety
/// `this + 0x70` must be a live layout and `this + 0x7E0..+0x8B0` readable.
///
/// # Confidence
/// high - the `0x3C` stride, both byte guards, the `+0x7E0` index load, the
/// `+8` animation offset and the `+0x70` argument are literal in
/// `0x80638720..0x8063879C`.
pub unsafe fn point_result_date_file_initialize_state_rank_exit_anime_end_wait(this: usize) {
    for index in 0..4usize {
        let record = this + index * 0x3C;
        let row = PointResultFileRow::at(record);
        if row.unk_7e4() != 0 && row.unk_7e5() != 0 {
            abi_call3!(
                0x800C_92F0,
                this + DPointResultDateFile::OFFSET_LAYOUT,
                row.unk_7e0() + 8,
                0
            );
        }
    }
}

/// Advances the results screen to `RankChange` once all four panel animations
/// are idle.
///
/// Probes animation ids `8..11` with `0x800C9610` in order and returns at the
/// first live handle. When every probe returns `0` it dispatches the `+0x18`
/// virtual of the state interface at `+0x6A8` with descriptor `0x8082_6D20`,
/// which `0x8063A000`'s registration block records as
/// `dPointResultDateFile_c::StateID_RankChange`.
///
/// # Original
/// - Ghidra: `FUN_806387a0` at `0x806387A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806387a0_FUN_806387a0.c`
///
/// # Arguments
/// * `this` - `dPointResultDateFile_c` results screen; layout object at `+0x70`
///   and state interface vtable at `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x800C9610(this + 0x70, id)` queries; when all are idle one
/// `+0x18` virtual dispatch on `this + 0x6A8`.
///
/// # Safety
/// `this + 0x70` must be a live layout and `*(this + 0x6A8)` a live vtable.
///
/// # Confidence
/// high - the four-iteration `+8` id range, the early return, the `+0x6A8`
/// vtable load, the `+0x18` slot and the descriptor `0x80826D20` are literal;
/// the descriptor name comes from the translated registration block at
/// `0x8063A000`.
pub unsafe fn point_result_date_file_execute_state_rank_exit_anime_end_wait(this: usize) {
    for index in 0..4u32 {
        if abi_call2!(0x800C_9610, this + DPointResultDateFile::OFFSET_LAYOUT, index + 8) != 0 {
            return;
        }
    }
    vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6D20));
}

/// Copies one ranking record's flag bits onto the three result panes.
///
/// # Original
/// - Ghidra: `FUN_806373c0` at `0x806373c0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806373c0_FUN_806373c0.c`
///
/// # Arguments
/// * `this` - results screen; four `0x3C`-byte records start at `+0x7BC` and the
///   four pane handles at `+0x76C`.
/// * `slot` - record index `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the record's flag byte (`record+0x00`) and its panel index
/// (`record+0x24`). The index selects one pane number from each of the three
/// tables `0x807C7E88`, `0x807C7E98`, `0x807C7EA8`; for each of the three, bit
/// `0`, `1`, `2` of the flag byte is written into bit `0` of that pane object's
/// `+0xBB` byte (the other bits are preserved).
///
/// # Safety
/// The record must exist and all three selected `+0x76C` pane handles must point
/// to live pane objects with a writable `+0xBB` byte.
///
/// # Confidence
/// high - the `mulli 0x3C`, the `lwz +0x7E0` panel index, the three
/// `lwzx` table loads, and the `rlwinm 0,24,30` + `rlwimi` pairs (insert flag
/// bits `0`,`1`,`2` into byte bit `0`) are literal; the pane byte semantics come
/// from the translated sibling `0x80637CB0`.
pub unsafe fn apply_point_result_flag_bits_806373c0(this: usize, slot: i32) {
    let record = this + slot as usize * 0x3C;
    let panel_view = PointResultPanel::at(record);
    let bits = panel_view.unk_7bc();
    let panel = panel_view.unk_7e0() as usize;
    let tables = [crate::platform::rel(0x807C_7E88usize), crate::platform::rel(0x807C_7E98), crate::platform::rel(0x807C_7EA8)];
    for (bit, table) in tables.iter().enumerate() {
        let pane_index = platform::read_i32(table + panel * 4) as usize;
        let pane = PointResultDateFileRow4::at(this + pane_index * 4).unk_76c() as usize;
        let state = (LytPane::at(pane as usize).flags_bb() & 0xFE) | ((bits >> bit) & 1);
        LytPane::at(pane as usize).set_flags_bb(state);
    }
}

/// Tests whether the four ranking records are in descending key order.
///
/// # Original
/// - Ghidra: `FUN_80637560` at `0x80637560` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637560_FUN_80637560.c`
///
/// # Arguments
/// * `this` - results screen; the four `0x3C`-byte records start at `+0x7BC`,
///   so their `+0x04` words are `+0x7C0`, `+0x7FC`, `+0x838` and `+0x874`.
///   Mode bytes: `+0x899`, `+0x85D`, `+0x821`.
///
/// # Returns
/// `1` when the active mode's key windows are ordered, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x7BC..+0x8A0` must be readable.
///
/// # Confidence
/// high - the three mode arms and every `cmpl` pair are literal; the four keys
/// are the `+0x04` word of records 0..3 (`0x7C0 + n*0x3C`). The comparisons are
/// signed `i32`: the raw instruction is `cmp` (`0x7C002000`), not `cmpl`.
pub unsafe fn check_point_result_records_ordered_80637560(this: usize) -> u32 {
    let point_result_date_file = DPointResultDateFile::at(this);
    let key = |offset: usize| DPointResultDateFile::at(this).unk_0(offset as usize) as i32;
    if point_result_date_file.unk_899() != 0 {
        let ordered = key(0x7FC) <= key(0x7C0) && key(0x838) <= key(0x7FC) && key(0x874) <= key(0x838);
        return ordered as u32;
    }
    if point_result_date_file.unk_85d() == 0 {
        let ordered = point_result_date_file.unk_821() != 0 && key(0x7FC) <= key(0x7C0);
        return ordered as u32;
    }
    let ordered = key(0x7FC) <= key(0x7C0) && key(0x838) <= key(0x7FC);
    ordered as u32
}

/// Steps the result-screen start cue sequence.
///
/// The counter at `+0x8D4` selects one of four sound cues (`0x9B..0x9E`) played
/// through the sound manager at `0x8042_A488`, and is then incremented whether
/// or not a cue was played.
///
/// # Original
/// - Ghidra: `FUN_806376e0` at `0x806376E0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806376e0_FUN_806376e0.c`
///
/// # Arguments
/// * `this` - owner of the step counter at `+0x8D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays at most one cue `(0x9B + counter, 1)` and increments `+0x8D4`.
///
/// # Safety
/// `this` must be writable and `0x8042_A488` must hold the sound manager.
///
/// # Confidence
/// high - the four compare/branch pairs and the four `li r4,0x9B..0x9E`
/// constants are literal, and the single reload/add/store at `0x80637778` is the
/// only write to `+0x8D4`.
pub unsafe fn step_point_result_start_cue_806376e0(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let step = point_result_date_file.unk_8d4() as i32;
    let cue = match step {
        0 => Some(0x9Bu32),
        1 => Some(0x9C),
        2 => Some(0x9D),
        3 => Some(0x9E),
        _ => None,
    };
    if let Some(cue) = cue {
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), cue, 1);
    }
    point_result_date_file.set_unk_8d4(step.wrapping_add(1) as u32);
}

/// Advances the four-player start countdown once the pane animation is idle.
///
/// The function polls the twelve pane handles in the literal table
/// `0x807C_7EF0` (values `0x21..0x2C`) through `0x800C_9610`; if any handle is
/// still animating it returns without touching the countdown. Otherwise it
/// increments `+0x8C4`; while the new count is below 4 it reloads the `0x1E`
/// frame delay into `+0x8C8` and dispatches `0x8082_6C20`, else it dispatches
/// `0x8082_6CA0`.
///
/// # Original
/// - Ghidra: `FUN_806385a0` at `0x806385A0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806385a0_FUN_806385a0.c`
///
/// # Arguments
/// * `this` - screen/owner; animation interface `+0x70`, countdown `+0x8C4`,
///   delay `+0x8C8`, interface object `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8C4` (and `+0x8C8` on the first three passes) and dispatches the
/// `+0x18` virtual of the object at `+0x6A8`.
///
/// # Safety
/// `this`, the interface at `+0x70` and the object at `+0x6A8` must be live.
///
/// # Confidence
/// high - the twelve-entry table is read out of the REL (a contiguous
/// `0x21..0x2C` word array), the loop bound is the raw `cmpli ...,12`, and the
/// `cmpi ...,3` + `bc 12,1` pair matches Ghidra's `count < 4`.
pub unsafe fn point_result_date_file_execute_state_star_coin_anime_end_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    for index in 0..12usize {
        let pane = PointResultDateFileRelArray::at(crate::platform::rel(0x807C_7EF0)).unk_0(index as usize);
        if abi_call2!(0x800C_9610, this + DPointResultDateFile::OFFSET_LAYOUT, pane) != 0 {
            return;
        }
    }

    let count = point_result_date_file.unk_8c4().wrapping_add(1);
    point_result_date_file.set_unk_8c4(count);
    // 806385F8 is a signed compare.
    if (count as i32) < 4 {
        point_result_date_file.set_unk_8c8(0x1E);
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6C20));
    } else {
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6CA0));
    }
}

/// Chooses the start or the abort descriptor once the start latch is set.
///
/// Runs only while the `+0x8AF` byte is non-zero. It asks
/// `0x8063_7560(this)` whether all four players are placed; on zero it refreshes
/// the four start positions with [`sort_point_result_records_80637310`] and dispatches `0x8082_6D20`,
/// otherwise it resets the sequence through `0x8063_7610(this, 0)` and
/// dispatches `0x8082_6D60`.
///
/// # Original
/// - Ghidra: `FUN_80638680` at `0x80638680` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638680_FUN_80638680.c`
///
/// # Arguments
/// * `this` - screen/owner; latch `+0x8AF`, interface object `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8063_7310`/`0x8063_7610` and dispatches the `+0x18` virtual of
/// the object at `+0x6A8`.
///
/// # Safety
/// `this` must be live and the object at `+0x6A8` must have a valid vtable.
///
/// # Confidence
/// high - both `bc 12,2` tests, the `li r4,0` argument and both descriptors are
/// literal; `0x8063_7560` and `0x8063_7610` only lose their `r3` in Ghidra
/// because of the `_savegpr` prologue, and the raw words never reload `r3`
/// before the calls.
pub unsafe fn point_result_date_file_execute_state_rank_change_start_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    if point_result_date_file.unk_8af() == 0 {
        return;
    }
    if abi_call1!(crate::platform::rel(0x8063_7560), this) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8063_7310u32), || sort_point_result_records_80637310(this));
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6D20));
    } else {
        abi_call2!(crate::platform::rel(0x8063_7610), this, 0);
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6D60));
    }
}

/// Binds the four controller-pane animations for the current layout.
///
/// Walks the four `0x3C`-byte records starting at `this + 0x7C0`. For every
/// record whose `+0x25` byte (absolute `+0x7E5`) is set, the animation pane word
/// at `+0x7E0` is bound through `0x800C_92F0(this + 0x70, pane, 0)`; when the
/// record is not the one matching the base record's `+0x7C0` word, the
/// alternate animation (`pane + 4`) is bound instead.
///
/// # Original
/// - Ghidra: `FUN_80638ad0` at `0x80638AD0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638ad0_FUN_80638ad0.c`
///
/// # Arguments
/// * `this` - screen/owner; animation interface `+0x70`, reference id `+0x7C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds up to four pane animations.
///
/// # Safety
/// `this` must be live and the four records at `+0x7C0..+0x8B3` readable.
///
/// # Confidence
/// high - the `0x3C` stride, the four-iteration bound, the `cmp`/`bc 4,2` pair
/// picking `pane` vs `pane + 4`, and the `+0x7E0`/`+0x7E5` displacements are all
/// visible in the raw words.
pub unsafe fn point_result_date_file_initialize_state_big_small_anime_end_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let reference = point_result_date_file.unk_7c0();
    for index in 0..4usize {
        let record = this + index * 0x3C;
        let row = PointResultFileRow::at(record);
        if row.unk_7e5() == 0 {
            continue;
        }
        let pane = row.unk_7e0();
        let pane = if reference == (row.unk_7c0() as u32) {
            pane
        } else {
            pane + 4
        };
        abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, pane, 0);
    }
}

/// Rebinds the four result-pane texts for the current layout.
///
/// # Original
/// - Ghidra: `FUN_80637610` at `0x80637610` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637610_FUN_80637610.c`
/// - Raw words: `mr r24,r3` / `mr r25,r4` after the `0x802DCD68` save thunk;
///   `bl 0x800CDC60`; `cmpi r25,0` gates the two `bl 0x800C9A60` calls;
///   `lwz r0,0x7e0(r30)` + `rlwinm r0,r0,2,0,29` + `add r29,r24,r0`;
///   `lwz r3,0x74c(r29)`/`0x75c(r29)`; `addi r6,r27,4` for the second call;
///   `cmpi r26,3` + `cmp` of `+0x7C0`/`+0x7FC`; `addi r30,r30,60` loop.
///
/// # Arguments
/// * `this` - results screen; four `0x3C`-byte records from `+0x7BC`.
/// * `flag` - incoming `r4`; only a non-zero value refreshes the two pane texts.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes each record's `+0x7DC` index and `+0x7E4` byte, and (when `flag` is
/// non-zero) retargets the `+0x74C`/`+0x75C` pane texts through `0x800C9A60`.
///
/// # Safety
/// `this` and the four records must be live; the `+0x74C`/`+0x75C` handles must
/// be valid panes.
///
/// # Confidence
/// high - the `0x3C` stride, four-iteration loop, `0x65` message id, the
/// `+4` second-slot offset and the `+0x7DC/+0x7E4` stores are literal; `r4` is
/// not the save thunk's return value, as the raw `cmpi r25,0` shows.
pub unsafe fn rebind_point_result_pane_texts_80637610(this: usize, flag: u32) {
    let token = call0_ret(0x800C_DC60);
    let mut message = 0u32;
    let mut index = 0u32;
    let mut base = this;
    while index < 4 {
        UirPointResultDateFileBase::at(base).set_unk_7dc(index);
        if flag != 0 {
            let slot = UirPointResultDateFileBase::at(base).unk_7e0() as usize;
            let record = this + slot * 4;
            let entry_view = PointResultEntry::at(record);
            abi_call5!(
                0x800C_9A60,
                entry_view.unk_74c(),
                token,
                0x65,
                message,
                0
            );
            abi_call5!(
                0x800C_9A60,
                entry_view.unk_75c(),
                token,
                0x65,
                message + 4,
                0
            );
        }
        if index != 3 && UirPointResultDateFileBase::at(base).unk_7c0() != UirPointResultDateFileBase::at(base).unk_7fc() {
            message = index + 1;
        }
        index += 1;
        UirPointResultDateFileBase::at(base).set_unk_7e4(0);
        base += 0x3C;
    }
}

/// Selects the four result-pane animation channels for the active layout.
///
/// # Original
/// - Ghidra: `FUN_80637ed0` at `0x80637ED0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80637ed0_FUN_80637ed0.c`
/// - Raw words: `lwz r4,0x6e4(r3)`, `lbz r0,0xbb(r4)`, `rlwinm r0,r0,0,24,30`
///   + `ori r0,r0,1` + `stb`; four `bl 0x802AB810` on
///   `this+0x6E8` with `+0x6EC/+0x6F0/+0x6F4/+0x6F8`; `bl 0x80637450`;
///   the four-record loop `stw r28,0x7dc(r29)`, `lwz r27,0x7e0(r29)`,
///   `bl 0x802AB7C0(manager, this+r27*4+0x6EC)`, `lwz r0,0x7c8(r29)`,
///   `addi r4,r27,25`, `stb r30/r31,0x7e6(r29)`.
///
/// # Arguments
/// * `this` - results screen; manager `+0x6E8`, channel ids `+0x6EC..+0x6F8`
///   and four `0x3C`-byte records from `+0x7BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bit `0` of the `+0x6E4` object's `+0xBB` byte, registers the four
/// channels with `0x802AB810`, runs `0x80637450(this)` and rebinds each record's
/// channel (`+0x19 + slot`) with either `0x800C92F0(...,1)` (record `+0x7C8`
/// zero) or `0x800C93D0(...,0)`.
///
/// # Safety
/// `this`, the manager and the four records must be live.
///
/// # Confidence
/// high - the `& 0xFE | 1` mask, the four channel slots, the `0x3C` stride and
/// both record-byte writes are literal; the Ghidra export is instruction-faithful
/// here, including the `+0x7C8` polarity.
pub unsafe fn point_result_date_file_initialize_state_on_satge_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let pane = point_result_date_file.unk_6e4() as usize;
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    let manager = point_result_date_file.unk_6e8();
    for offset in [0x6ECusize, 0x6F0, 0x6F4, 0x6F8] {
        abi_call2!(0x802A_B810, manager, platform::read_u32(this + offset));
    }

    abi_call1!(crate::platform::rel(0x8063_7450), this);

    for index in 0..4usize {
        let record = this + index * 0x3C;
        let row = PointResultFileRow::at(record);
        row.set_unk_7dc(index as u32);
        let slot = row.unk_7e0();
        abi_call2!(
            0x802A_B7C0,
            manager,
            PointResultDateFileRow4::at(this + slot as usize * 4).unk_6ec()
        );
        if row.unk_7c8() == 0 {
            row.set_unk_7e6(1);
            abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, slot + 0x19, 1);
        } else {
            row.set_unk_7e6(0);
            abi_call3!(0x800C_93D0, this + DPointResultDateFile::OFFSET_LAYOUT, slot + 0x19, 0);
        }
    }
}

/// Chooses the wait or start descriptor for the result panes.
///
/// # Original
/// - Ghidra: `FUN_80638b70` at `0x80638B70` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638b70_FUN_80638b70.c`
/// - Raw words: `addi r3,r3,112` + `bl 0x800C9640` returning early on non-zero;
///   four guards of the form `lbz +0x7E5/+0x821/+0x85D/+0x899` paired with
///   `lwz +0x7C0/+0x7FC/+0x838/+0x874` (the last two via `addi r3,r31,120`);
///   `lwz r12,0x6a8(r31)` + `lwz r12,0x18(r12)` with `0x80826DA0` or
///   `0x80826E60`, and `stb r0,0x8af(r31)` before the second dispatch.
///
/// # Arguments
/// * `this` - results screen; animation interface `+0x70`, latch `+0x8AF`,
///   interface object `+0x6A8` and four record flag/key pairs.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the interface is idle: dispatches `0x80826DA0` if any record is flagged
/// with a non-zero key, else clears `+0x8AF` and dispatches `0x80826E60`.
///
/// # Safety
/// `this + 0x70`, `this + 0x6A8` and the record fields must be live.
///
/// # Confidence
/// high - the idle guard, the four `flag && key` pairs, the `0x80826DA0`/
/// `0x80826E60` descriptors and the `+0x8AF` clear are literal (the `+0x78`
/// base register for the last two keys explains Ghidra's `0x838`/`0x899`/`0x874`).
pub unsafe fn point_result_date_file_execute_state_big_small_anime_end_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    if abi_call1!(0x800C_9640, this + DPointResultDateFile::OFFSET_LAYOUT) != 0 {
        return;
    }

    let mut waiting = false;
    if point_result_date_file.unk_7e5() != 0 && point_result_date_file.unk_7c0() != 0 {
        waiting = true;
    }
    if point_result_date_file.unk_821() != 0 && point_result_date_file.unk_7fc() != 0 {
        waiting = true;
    }
    if point_result_date_file.unk_85d() != 0 && point_result_date_file.unk_838() != 0 {
        waiting = true;
    }
    if point_result_date_file.unk_899() != 0 && point_result_date_file.unk_874() != 0 {
        waiting = true;
    }

    if waiting {
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6DA0));
    } else {
        point_result_date_file.set_unk_8af(0);
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6E60));
    }
}

/// Advances the result-screen page-selection countdown.
///
/// # Original
/// - Ghidra: `FUN_80638d90` at `0x80638D90` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638d90_FUN_80638d90.c`
/// - Raw words: `li r4,12/13/14/15` + four `bl 0x800C9610` with early
///   `bc 4,2` returns; `lwz r3,0x8d8(r31)` + `addi r0,r3,-1` decrement;
///   `li r0,30` reload; `lwz r3,0x8d0(r31)` + `mulli r0,r0,60` +
///   `lwz r4,0x7e0(r31+r0)` + `addi r4,r4,12` + `bl 0x800C92F0`;
///   `bl 0x806376E0`, `bl 0x80637910`; the `0x80826DE0` dispatch.
///
/// # Arguments
/// * `this` - results screen; animation interface `+0x70`, countdown `+0x8D8`,
///   page counter `+0x8D0` and interface object `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only acts when pane channels `12..15` are idle. Then either decrements the
/// `+0x8D8` delay, or reloads it with `0x1E` and either dispatches `0x80826DE0`
/// (no pages left) or steps `+0x8D0` down and rebinds channel
/// `record[+0x7E0]+12` before running `0x806376E0`/`0x80637910`.
///
/// # Safety
/// `this`, the interface and the four records must be live.
///
/// # Confidence
/// high - the four channel ids, the `0x1E` reload, the `0x3C` record stride, the
/// `+12` channel offset and the two tail calls are literal.
pub unsafe fn point_result_date_file_execute_state_rank_on_stage_anime_end_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    for pane in 0xCu32..=0xFu32 {
        if abi_call2!(0x800C_9610, this + DPointResultDateFile::OFFSET_LAYOUT, pane) != 0 {
            return;
        }
    }

    if point_result_date_file.unk_8d8() != 0 {
        point_result_date_file.set_unk_8d8(point_result_date_file.unk_8d8() - 1);
        return;
    }

    point_result_date_file.set_unk_8d8(0x1E);
    if point_result_date_file.unk_8d0() == 0 {
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6DE0));
    } else {
        let remaining = point_result_date_file.unk_8d0() - 1;
        point_result_date_file.set_unk_8d0(remaining);
        let slot = PointResultDateFileRow60::at(this + remaining as usize * 0x3C).unk_7e0();
        abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, slot + 0xC, 0);
        crate::platform::in_frame(crate::platform::rel(0x8063_76E0u32), || step_point_result_start_cue_806376e0(this));
        crate::platform::in_frame(crate::platform::rel(0x8063_7910u32), || spawn_point_result_number_effect_80637910(this));
    }
}

/// Marks the selected result panes and enables the continue prompt.
///
/// # Original
/// - Ghidra: `FUN_80638f00` at `0x80638F00` (248 bytes)
/// - Extent: `0x80638F00..0x80638FF8` (248 bytes), closing `blr` at `0x80638FF4`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638f00_FUN_80638f00.c`
/// - Raw words: `mr r5,r3`, `li r0,2` + `mtspr ctr`; two blocks per pass reading
///   `+0x7DC/+0x7E0` and `+0x818/+0x81C`, each doing `lwz r4,0x76c(this+slot*4)`,
///   `rlwinm r0,r0,0,24,30` (`& 0xFE`) optionally `ori r0,r0,1`, and a
///   `stw r4,0x8b4(r3)` in the zero arm; `addi r5,r5,120` loop tail;
///   `li r4,16` + `bl 0x800C92F0(r3+0x70,16,0,r6)`; `li r4,159` +
///   `bl 0x80195380` on `0x8042A488`.
///
/// # Arguments
/// * `this` - results screen; two `0x78`-byte blocks from `+0x7BC` with pane
///   index words at `+0x7E0`/`+0x81C`, plus the pane handles at `+0x76C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each block and sub-block: writes the pane index into `+0x8B4` and sets
/// bit `0` of the pane's `+0xBB` byte when the block is unselected, else clears
/// it. Finishes with `0x800C92F0(this+0x70, 0x10, 0, 2)` and sound `0x9F`.
///
/// # Safety
/// `this`, the two blocks and every referenced `+0x76C` pane must be live.
///
/// # Confidence
/// high - the two `0x78` blocks, the four sub-blocks, the `& 0xFE`/`| 1` pair,
/// the `0x10` channel and the `0x9F` sound id are literal.
pub unsafe fn point_result_date_file_initialize_state_star_on_stage(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let mut block = this;
    for _ in 0..2usize {
        let active = UirPointResultDateFileBlock::at(block).unk_7dc();
        let first_slot = UirPointResultDateFileBlock::at(block).unk_7e0() as usize;
        let first_pane = PointResultDateFileRow4::at(this + first_slot * 4).unk_76c() as usize;
        if active == 0 {
            point_result_date_file.set_unk_8b4(first_slot as u32);
            LytPane::at(first_pane as usize).set_flags_bb((LytPane::at(first_pane as usize).flags_bb() & 0xFE) | 1);
        } else {
            LytPane::at(first_pane as usize).set_flags_bb(LytPane::at(first_pane as usize).flags_bb() & 0xFE);
        }

        let active = UirPointResultDateFileBlock::at(block).unk_818();
        let second_slot = UirPointResultDateFileBlock::at(block).unk_81c() as usize;
        let second_pane = PointResultDateFileRow4::at(this + second_slot * 4).unk_76c() as usize;
        if active == 0 {
            point_result_date_file.set_unk_8b4(second_slot as u32);
            LytPane::at(second_pane as usize).set_flags_bb((LytPane::at(second_pane as usize).flags_bb() & 0xFE) | 1);
        } else {
            LytPane::at(second_pane as usize).set_flags_bb(LytPane::at(second_pane as usize).flags_bb() & 0xFE);
        }

        block += 0x78;
    }

    abi_call4!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, 0x10, 0, 2);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x9F, 1);
}

/// Raises the four result-pane nodes to `y = 11` and re-applies their vectors.
///
/// # Original
/// - Ghidra: `FUN_80636f30` at `0x80636F30` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80636f30_FUN_80636f30.c`
/// - Raw words: `bl 0x800B4610` then `addi r0,r3,253` + `rlwinm 0,24,31` +
///   `cmpli 2`; four iterations with `r29 += 4`; slot `+0x24` called twice with
///   `r3 = &word`, `r4 = [this+0x74C]`, `r5 = 0` then `2`; `lfs 0x2C/0x34`,
///   `stfs` back plus `stfs f31,0x30`; `lfs f31,0x7E80(0x807C)` = `11.0`;
///   slot `+0x28` called with `r5 = r1+0xC` (index `0`) and `r1+0x8`
///   (index `2`).
///
/// # Arguments
/// * `this` - results screen; four source objects at `+0x74C..+0x758` and four
///   destination nodes at `+0x75C..+0x768`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800B4610()` returns `3..=5`, for each of the four pairs it obtains
/// two words from the source's slot `+0x24` (indices `0` and `2`), rewrites the
/// node's translate at `+0x2C..+0x34` with `y = 11.0`, and calls the node's
/// slot `+0x28` twice.
///
/// # Safety
/// The four source objects, the four nodes and their vtables must be live.
///
/// # Confidence
/// medium - every offset, slot and the `11.0` constant are literal, but the
/// source slot `+0x24` yields one raw word per call (the two stack buffers are
/// four bytes apart in the frame), so the two virtuals are modelled by their
/// observed interface (`out` word, receiver, index) rather than by a named
/// NW4R method.
pub unsafe fn raise_point_result_pane_nodes_80636f30(this: usize) {
    let kind = call0_ret(0x800B_4610) as u8;
    if kind.wrapping_sub(3) >= 3 {
        return;
    }
    for slot in 0..4usize {
        let source = PointResultDateFileRow4::at(this + slot * 4).unk_74c() as usize;
        let getter = ptr_at(ptr_at(source) + 0x24);
        let mut first = crate::platform::GuestLocal::<u32>::new( 0u32);
        let mut second = crate::platform::GuestLocal::<u32>::new( 0u32);
        abi_call3!(getter, (first.as_mut_ptr() as *mut u32) as u32, source, 0);
        abi_call3!(getter, (second.as_mut_ptr() as *mut u32) as u32, source, 2);

        let node = PointResultDateFileRow4::at(this + slot * 4).unk_75c() as usize;
        let node_view = PointResultNode::at(node);
        let x = node_view.unk_2c();
        let z = node_view.unk_34();
        node_view.set_unk_2c(x);
        node_view.set_unk_30(11.0);
        node_view.set_unk_34(z);

        let mut vector_zero = crate::platform::GuestLocal::new( [*first, *second, *first]);
        let mut vector_two = crate::platform::GuestLocal::new( [*second, *first, *second]);
        let setter = ptr_at(ptr_at(node) + 0x28);
        abi_call3!(setter, node, 0, vector_zero.as_mut_ptr() as u32);
        abi_call3!(setter, node, 2, vector_two.as_mut_ptr() as u32);
    }
}

/// Pushes each live result record forward when its saved copy is behind.
///
/// # Original
/// - Ghidra: `FUN_80637450` at `0x80637450` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80637450_FUN_80637450.c`
/// - Raw words: `_savegpr`/`_restgpr` thunks only; three iterations with
///   `r31 += 0x3C`; per record `lwz 0x7C0` / `lwz 0x7FC` + `cmp` + `bc 4,0`;
///   the copy chain `0x7BC..0x7F4 <- 0x7F8..0x830`; four `lfs`/`frsp`/`stfs`
///   pairs on `0x824..0x830`; recursive `bl 0x80637450` with `r3 = this`.
///
/// # Arguments
/// * `this` - results screen; three `0x3C`-byte records from `+0x7BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each record whose `+0x7C0` word is smaller than `+0x7FC`, copies the
/// whole `+0x7F8` block into `+0x7BC` and recurses once on `this`.
///
/// # Safety
/// `this + 0x7BC + i * 0x3C` must be readable/writable through `+0x830`; the
/// recursion is bounded only by the record comparison, exactly as shipped.
///
/// # Confidence
/// high - the copy chain, the three-iteration bound and the recursive `bl` are
/// literal; the four `frsp` round-trips are preserved as `f32` read/write
/// pairs.
pub unsafe fn push_point_result_records_forward_80637450(this: usize) {
    for slot in 0..3usize {
        let record = this + slot * 0x3C;
        let row = PointResultFileRow::at(record);
        if row.unk_7c0() < row.unk_7fc() {
            row.set_unk_7bc(row.unk_7f8());
            row.set_unk_7c0(row.unk_7fc());
            row.set_unk_7c4(row.unk_800());
            row.set_unk_7c8(row.unk_804());
            row.set_unk_7cc(row.unk_808());
            row.set_unk_7d0(row.unk_80c());
            row.set_unk_7d4(row.unk_810());
            row.set_unk_7d8(row.unk_814());
            row.set_unk_7dc(row.unk_818());
            row.set_unk_7e0(row.unk_81c());
            row.set_unk_7e4(row.unk_820());
            row.set_unk_7e5(row.unk_821());
            row.set_unk_7e6(row.unk_822());
            row.set_unk_7e8(row.unk_824());
            row.set_unk_7ec(row.unk_828());
            row.set_unk_7f0(row.unk_82c());
            row.set_unk_7f4(row.unk_830());
            // observed: the shipped code round-trips the four floats through
            // `frsp` before storing them back.
            row.set_unk_824(row.unk_824());
            row.set_unk_828(row.unk_828());
            row.set_unk_82c(row.unk_82c());
            row.set_unk_830(row.unk_830());
            crate::platform::in_frame(crate::platform::rel(0x8063_7450u32), || push_point_result_records_forward_80637450(this));
        }
    }
}

/// Applies the active player's bit to the four start-panel records.
///
/// # Original
/// - Ghidra: `FUN_80638440` at `0x80638440` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80638440_FUN_80638440.c`
/// - Raw words: `lwz r4,0x8C8` delay branch; `lwz r4,0x8C4` + `li r5,1` +
///   `slw` + `rlwinm 0,24,31` mask; `mtspr ctr,4` four-record scan with
///   `lbz 0x7BC`; hit block `addi r0,r4,10` + `stw`, `lwz r30,0x7E0`,
///   `addi r4,r30,29`, `lwzx r4,r4,0x807C7EC0+pane*12+count*4`;
///   `bl 0x80637050`; `lwz r12,0x6A8` + `0x18`, message `0x80826C60` /
///   `0x80826CA0`.
///
/// # Arguments
/// * `this` - results screen; delay `+0x8C8`, player index `+0x8C4`, four
///   `0x3C`-byte records from `+0x7BC`, interface object at `+0x6A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the delay runs it only decrements `+0x8C8`. Otherwise the first
/// record whose `+0x7BC` byte matches bit `+0x8C4` gets `+0x7C0 += 10`, two
/// pane channels rebound through `0x800C92F0`, a score refresh via
/// [`write_point_result_score_panels_80637050`] and the `0x80826C60` dispatch. If no record matches, the
/// index increments and the `0x80826CA0` dispatch runs when it exceeds `3`.
///
/// # Safety
/// `this`, its four records and the `+0x6A8` object must be live; the
/// `+0x7E0` pane index must stay in range for the `0x807C7EC0` table.
///
/// # Confidence
/// high - the mask construction, the four-record `ctr` loop, the `+10` step,
/// the `0x807C7EC0 + pane*12 + count*4` table read and both branch polarities
/// are literal (`bc 4,1` after `cmpi 3` branches when the count exceeds `3`).
pub unsafe fn point_result_date_file_execute_state_star_coin_add(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    if (point_result_date_file.unk_8c8() as i32) != 0 {
        point_result_date_file.set_unk_8c8(((point_result_date_file.unk_8c8() as i32) - 1) as u32);
        return;
    }

    let count = point_result_date_file.unk_8c4();
    let mask = 1u32.checked_shl(count & 63).unwrap_or(0) & 0xFF;
    for slot in 0..4usize {
        let record = this + slot * 0x3C;
        let row = PointResultFileRow::at(record);
        if row.unk_7bc() as u32 & mask == 0 {
            continue;
        }
        row.set_unk_7c0(row.unk_7c0() + 10);
        let pane = row.unk_7e0();
        abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, pane + 0x1D, 0);
        // observed 0x806384C8: `+0x8C4` is loaded again after the first call.
        let column = point_result_date_file.unk_8c4();
        let channel = platform::read_u32(crate::platform::rel(0x807C_7EC0) + pane as usize * 12 + column as usize * 4);
        abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, channel, 0);
        crate::platform::in_frame(crate::platform::rel(0x8063_7050u32), || write_point_result_score_panels_80637050(this));
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6C60));
        return;
    }

    let advanced = count.wrapping_add(1);
    point_result_date_file.set_unk_8c4(advanced);
    if (advanced as i32) > 3 {
        vmethod1(this + DPointResultDateFile::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_6CA0));
    }
}

/// Initialises the four result-pane texts and starts the first page sequence.
///
/// # Original
/// - Ghidra: `FUN_80638c80` at `0x80638C80` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80638c80_FUN_80638c80.c`
/// - Raw words: `bl 0x800CDC60` token; `stw 0,0x8D0`; four-iteration loop with
///   `stw 0x7DC`, `lbz 0x7E5`, `lwz 0x7E0`, `rlwinm ...,2,0,29`, `lwz 3,0x74C`
///   / `lwz 3,0x75C` and `bl 0x800C9A60` (`0x65`, message, message+4);
///   `cmpi ...,3` guard and `cmp` of `+0x7C0`/`+0x7FC`; tail `mulli 60`,
///   `lwz 0x7E0`, `addi 12`, `stw 0x8D4/0x8D8`, two `bl` to `0x806376E0` /
///   `0x80637910`.
///
/// # Arguments
/// * `this` - results screen; four `0x3C`-byte records from `+0x7BC`, page
///   counter `+0x8D0`, step `+0x8D4` and delay `+0x8D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets `+0x8D0`, rebinds the `+0x74C`/`+0x75C` texts of every record whose
/// `+0x7E5` byte is set, selects the next animation channel through
/// `0x800C92F0`, sets `+0x8D4 = 0` / `+0x8D8 = 0x1E` and runs
/// [`step_point_result_start_cue_806376e0`] then [`spawn_point_result_number_effect_80637910`].
///
/// # Safety
/// `this` and its four records must be live; the `+0x74C`/`+0x75C` handles
/// must be valid text panes and `+0x7E0` a valid table index.
///
/// # Confidence
/// high - the loop, the `0x65` message id, the `+4` second-slot offset, the
/// `index+1` message promotion, the `0x3C` stride and the `+0x1E` delay are
/// literal; unlike the exported Ghidra body this loop does not clear `+0x7E4`.
pub unsafe fn point_result_date_file_initialize_state_rank_on_stage_anime_end_wait(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    let token = call0_ret(0x800C_DC60);
    point_result_date_file.set_unk_8d0(0);

    let mut message = 0u32;
    for index in 0..4usize {
        let record = this + index * 0x3C;
        let row = PointResultFileRow::at(record);
        row.set_unk_7dc(message);
        if row.unk_7e5() != 0 {
            point_result_date_file.set_unk_8d0(index as u32);
            let pane = row.unk_7e0() as usize;
            let handles = this + pane * 4;
            let entry_view = PointResultEntry::at(handles);
            abi_call5!(
                0x800C_9A60,
                entry_view.unk_74c(),
                token,
                0x65,
                message,
                0
            );
            abi_call5!(
                0x800C_9A60,
                entry_view.unk_75c(),
                token,
                0x65,
                message + 4,
                0
            );
        }
        if index != 3 && (row.unk_7c0() as u32) != (row.unk_7fc() as u32)
        {
            message = index as u32 + 1;
        }
    }

    let page = point_result_date_file.unk_8d0() as usize;
    let pane = PointResultDateFileRow60::at(this + page * 0x3C).unk_7e0();
    abi_call3!(0x800C_92F0, this + DPointResultDateFile::OFFSET_LAYOUT, pane + 0xC, 0);
    point_result_date_file.set_unk_8d4(0);
    point_result_date_file.set_unk_8d8(0x1E);
    crate::platform::in_frame(crate::platform::rel(0x8063_76E0u32), || step_point_result_start_cue_806376e0(this));
    crate::platform::in_frame(crate::platform::rel(0x8063_7910u32), || spawn_point_result_number_effect_80637910(this));
}

/// Rebuilds the four `0x3C`-strided track-tilt words from the geometry table.
///
/// Writes `10.0` into `+0x8DC`, then for each of the four slots copies the
/// `+0x30` float of the geometry record selected by [`find_point_result_slot_by_key_80637380`] into
/// `+0x7E8 + slot * 0x3C` and compares its rounded value against the rounded
/// value of the record named by the slot's `+0x7E0` index, storing `-10.0`,
/// `+10.0` or `0.0` into `+0x7EC + slot * 0x3C`.
///
/// # Original
/// - Ghidra: `FUN_80638820` at `0x8068_8820` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80638820_FUN_80638820.c`
/// - Raw words: `lfs`/`stfs` of `0x807C7F20` (= `10.0`) into `+0x8DC`;
///   `lfs f31,0x1A0(r4)`/`lfs f30,0x20C(r4)` off `0x807C7D18` load `0.0`
///   (`0x807C7EB8`) and `0.5` (`0x807C7F24`); `fadds` + `fctiwz` are the two
///   rounded comparisons; `fneg` supplies the negative arm.
///
/// # Arguments
/// * `this` - table owner; records at `+0x6EC` (pointer array), keys/results at
///   `+0x7DC..+0x8D4`, tilt words at `+0x7EC..+0x8DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8DC`, and for four slots `+0x7E8` and `+0x7EC`.
///
/// # Safety
/// `this + 0x6EC..+0x8E0` and every `+0x6EC` element must be readable.
///
/// # Confidence
/// high - the four-slot loop, the `0x3C` stride, the `+0x30` source field, the
/// `0.5` rounding bias (`fctiwz` truncates toward zero) and the `10.0`/`-10.0`/
/// `0.0` arms are literal. `0x807C7F20`/`0x807C7F24`/`0x807C7EB8` were read out
/// of the REL as `10.0`/`0.5`/`0.0`.
pub unsafe fn point_result_date_file_initialize_state_rank_change(this: usize) {
    let point_result_date_file = DPointResultDateFile::at(this);
    point_result_date_file.set_unk_8dc(platform::read_f32(crate::platform::rel(0x807C_7F20))); // observed: 10.0

    let bias = platform::read_f32(crate::platform::rel(0x807C_7F24)); // observed: 0.5
    for index in 0..4usize {
        let key = find_point_result_slot_by_key_80637380(this, index as u32) as usize;
        let record = PointResultDateFileRow4::at(this + key * 4).unk_6ec() as usize;
        let record_fields = UirPointResultDateFileRecord2::at(record);
        let height = record_fields.unk_30();
        PointResultDateFileRow60::at(this + index * 0x3C).set_unk_7e8(height);

        let other = PointResultDateFileRow60::at(this + index * 0x3C).unk_7e0() as usize;
        let other_record = PointResultDateFileRow4::at(this + other * 4).unk_6ec() as usize;
        let other_record_fields = UirPointResultDateFileOtherRecord::at(other_record);
        // observed: `fadds` then `fctiwz` - single-precision add, truncating cast.
        let left = crate::rel_fill::fctiwz(bias + height) as i32;
        let right = crate::rel_fill::fctiwz(bias + other_record_fields.unk_30()) as i32;

        if left < right {
            PointResultDateFileRow60::at(this + index * 0x3C).set_unk_7ec(-point_result_date_file.unk_8dc());
        } else if right < left {
            PointResultDateFileRow60::at(this + index * 0x3C).set_unk_7ec(point_result_date_file.unk_8dc());
        } else {
            PointResultDateFileRow60::at(this + index * 0x3C).set_unk_7ec(platform::read_f32(crate::platform::rel(0x807C_7EB8))); // observed: 0.0
        }
    }
}


/// Registers the sixteen `dPointResultDateFile_c` state descriptors.
///
/// The states are `Initial`, `OnSatgeWait`, `OnSatgeAnimeEndCheck` (the
/// `Satge` spelling is in the original strings), `ScoreCalcStartWait`,
/// `CoinAdd`, `StarCoinToScoreStartWait`, `StarCoinAdd`,
/// `StarCoinAnimeEndWait`, `RankChangeStartWait`, `RankExitAnimeEndWait`,
/// `RankChange`, `BigSmallAnimeEndWait`, `RankOnStageAnimeEndWait`,
/// `StarDispWait`, `StarOnStage` and `GoalDeMoEndWait`. All use the shared
/// state vtable `0x807DFB30` and the destructor [`destroy_point_result_date_state_8063a000`].
///
/// # Original
/// `FUN_806393f0`, `0x806393F0`, 3,080 bytes,
/// `work/ghidra/rel-d_basesNP/export/806393f0_FUN_806393f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds sixteen 0x30-byte descriptors from `0x80826AA0` through
/// `0x80826E60` (stride 0x40) and pushes each registry node at
/// `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_point_result_date_states_806393f0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_6AA0),
        crate::platform::rel(0x807D_F810), // dPointResultDateFile_c::StateID_Initial
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F5D0),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6A90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6AE0),
        crate::platform::rel(0x807D_F838), // dPointResultDateFile_c::StateID_OnSatgeWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F5F4),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6AD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6B20),
        crate::platform::rel(0x807D_F864), // dPointResultDateFile_c::StateID_OnSatgeAnimeEndCheck
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F618),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6B10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6B60),
        crate::platform::rel(0x807D_F89C), // dPointResultDateFile_c::StateID_ScoreCalcStartWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F63C),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6B50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6BA0),
        crate::platform::rel(0x807D_F8D0), // dPointResultDateFile_c::StateID_CoinAdd
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F660),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6B90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6BE0),
        crate::platform::rel(0x807D_F8F8), // dPointResultDateFile_c::StateID_StarCoinToScoreStartWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F684),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6BD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6C20),
        crate::platform::rel(0x807D_F934), // dPointResultDateFile_c::StateID_StarCoinAdd
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F6A8),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6C10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6C60),
        crate::platform::rel(0x807D_F960), // dPointResultDateFile_c::StateID_StarCoinAnimeEndWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F6CC),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6C50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6CA0),
        crate::platform::rel(0x807D_F998), // dPointResultDateFile_c::StateID_RankChangeStartWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F6F0),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6C90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6CE0),
        crate::platform::rel(0x807D_F9CC), // dPointResultDateFile_c::StateID_RankExitAnimeEndWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F714),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6CD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6D20),
        crate::platform::rel(0x807D_FA04), // dPointResultDateFile_c::StateID_RankChange
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F738),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6D10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6D60),
        crate::platform::rel(0x807D_FA30), // dPointResultDateFile_c::StateID_BigSmallAnimeEndWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F75C),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6D50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6DA0),
        crate::platform::rel(0x807D_FA68), // dPointResultDateFile_c::StateID_RankOnStageAnimeEndWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F780),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6D90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6DE0),
        crate::platform::rel(0x807D_FAA0), // dPointResultDateFile_c::StateID_StarDispWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F7A4),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6DD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6E20),
        crate::platform::rel(0x807D_FAD0), // dPointResultDateFile_c::StateID_StarOnStage
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F7C8),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6E10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6E60),
        crate::platform::rel(0x807D_FB00), // dPointResultDateFile_c::StateID_GoalDeMoEndWait
        crate::platform::rel(0x807D_FB30),
        crate::platform::rel(0x807D_F7EC),
        crate::platform::rel(0x8063_A000),
        crate::platform::rel(0x8082_6E50),
    );
}

/// Destroys one registered `dPointResultDateFile_c` state object.
///
/// # Original
/// `FUN_8063a000`, `0x8063A000`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063a000_FUN_8063a000.c`.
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
pub unsafe fn destroy_point_result_date_state_8063a000(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80639390` at `0x80639390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80639390_FUN_80639390.c`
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
/// - Ghidra: `FUN_80639390` at `0x80639390` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80639390_FUN_80639390.c`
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
pub unsafe fn call_interface_slot_18_80639390(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806393c0` at `0x806393C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806393c0_FUN_806393c0.c`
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
/// - Ghidra: `FUN_806393c0` at `0x806393C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806393c0_FUN_806393c0.c`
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
pub unsafe fn call_interface_slot_c_806393c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
