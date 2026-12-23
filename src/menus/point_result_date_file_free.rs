//! `dPointResultDateFileFree_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{PointResultDateFileFreeTableArray};
use crate::game::layouts::{PointResultDateFileFreeBaseArray, PointResultDateFileFreeRelArray};
use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DPointResultDateFileFree};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{PointResultFreeColumn};
use crate::game::layouts::{PointResultFreeSource};
use crate::game::layouts::{PointResultColumn};
use crate::game::layouts::{UirPointResultDateFileFreeRecord2};
use crate::game::layouts::{PointResultDateFileFreeRow28, PointResultDateFileFreeRow4};


/// Constructs a `dPointResultDateFile_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DFF60` at `+0x60`, builds the NW4R layout at `+0x70`, and wraps the
/// interface group at `+0x208..+0x214` with context `0x80826EA0`. `+0x33C` is
/// cleared and the final interface vtable is `0x807DFFB0`.
///
/// # Original
/// `FUN_8063a120`, `0x8063A120`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063a120_FUN_8063a120.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x208..+0x220` and `+0x33C`.
///
/// # Safety
/// `actor` must point to at least `0x33D` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dPointResultDateFile_c` table and vtable family.
pub unsafe fn point_result_date_file_free_construct(actor: usize) -> usize {
    let point_result_date_file_free = DPointResultDateFileFree::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DPointResultDateFileFree::OFFSET_VPTR, crate::platform::rel(0x807D_FF60));
    abi_call1!(0x800C_8950, actor + DPointResultDateFileFree::OFFSET_LAYOUT);
    platform::write_u32(point_result_date_file_free.state_mgr_addr() as usize, crate::platform::rel(0x807D_FFE0));
    UiStateMgr::at(actor + DPointResultDateFileFree::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DPointResultDateFileFree::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_0010));
    UiStateMgr::at(actor + DPointResultDateFileFree::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_0028));
    UiStateMgr::at(actor + DPointResultDateFileFree::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DPointResultDateFileFree::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DPointResultDateFileFree::OFFSET_STATE_MGR + 0x18,
        actor + DPointResultDateFileFree::OFFSET_STATE_MGR + 0x4,
        actor + DPointResultDateFileFree::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_6EA0u32)
    );
    point_result_date_file_free.set_unk_33c(0);
    platform::write_u32(point_result_date_file_free.state_mgr_addr() as usize, crate::platform::rel(0x807D_FFB0));
    actor
}

/// Releases `this` through `0x802B9280` at a third registration site.
///
/// # Original
/// - Ghidra: `FUN_8063a1d0` at `0x8063A1D0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a1d0_FUN_8063a1d0.c`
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
/// high - identical shape to [`free_object_when_flagged_806369d0`]; the two `bl` words differ.
pub unsafe fn free_object_when_flagged_8063a1d0(this: usize, free: i32) -> usize {
    // observed: 0x807B7970 and 0x807E0030 both hold this address.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Releases `this` through `0x802B9280` at a fourth registration site.
///
/// # Original
/// - Ghidra: `FUN_8063a210` at `0x8063A210` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a210_FUN_8063a210.c`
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
/// high - identical shape to [`free_object_when_flagged_806369d0`]; only the `bl` word differs.
pub unsafe fn free_object_when_flagged_8063a210(this: usize, free: i32) -> usize {
    // observed: 0x807E0018 holds this address, one slot above free_object_when_flagged_8063a1d0.
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Clears the `+0x18` sub-object, then releases `this`.
///
/// # Original
/// - Ghidra: `FUN_8063a250` at `0x8063A250` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a250_FUN_8063a250.c`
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
/// high - identical shape to [`destroy_member_then_free_when_flagged_80636a50`]; only the two call words differ.
pub unsafe fn destroy_member_then_free_when_flagged_8063a250(this: usize, free: i32) -> usize {
    // observed: 0x807DFFE8 holds this address in the same vtable block.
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
/// - Ghidra: `FUN_8063a2b0` at `0x8063A2B0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a2b0_FUN_8063a2b0.c`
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
/// high - the body is [`destroy_member_then_free_when_flagged_8063a250`] plus the same redundant duplicate `beq`
/// that [`destroy_member_then_free_when_flagged_80636ab0`] carries.
pub unsafe fn destroy_member_then_free_when_flagged_8063a2b0(this: usize, free: i32) -> usize {
    // observed: 0x807DFFB8 holds this address.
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

/// Builds the four per-player records at `+0x2CC` and reorders them to
/// controller order `{0,1,3,2}`.
///
/// Reads the order table `0x80354E60` written by [`sc_crsin_execute_state_replay_res_wait_proc`], fills each
/// record from the player base cell `0x80429FB0` (or clears it when
/// `0x800B4710(i)` reports the player absent), then sorts the four records into
/// `{0,1,3,2}` through a `0x70`-byte stack buffer. It finishes by running the two
/// record finalisers, setting the `+0x33D`/`+0x33E`/`+0x340` bytes and sending
/// the `0x80826EE0` descriptor to virtual `+0x18` of `this + 0x208`.
///
/// # Original
/// - Ghidra: `FUN_8063a960` at `0x8063A960` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a960_FUN_8063a960.c`
///
/// # Arguments
/// * `this` - the owner (entry `r3`, preserved by the `0x802DCD64` prologue, so
///   Ghidra prints no parameter); records `+0x2CC`, interface object `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must be live, `0x80354E60` must hold a permutation of `0..3`, and the
/// player base cell must expose `+0x58` and `+0x08..+0x38`.
///
/// # Confidence
/// medium - every field, constant and callee is literal; the `0x1C`-byte record
/// is copied as `0x1A` bytes with `+0x1A`/`+0x1B` left from the stack in the
/// original (zero-filled here), and three callees stay address-only.
pub unsafe fn point_result_date_file_free_execute_state_initial(this: usize) {
    let point_result_date_file_free = DPointResultDateFileFree::at(this);
    let base = platform::read_u32(0x8042_9FB0) as usize;

    for i in 0..4usize {
        let id = platform::read_u32(0x8035_4E60 + i * 4) as usize;
        let record = this + 0x2CC + id * 0x1C;
        let column_row = PointResultFreeColumn::at(record);
        column_row.set_unk_14(id as u32);
        let present = abi_call1!(0x800B_4710, i as u32);
        if present == 0 {
            column_row.set_unk_0(0);
            column_row.set_unk_4(0);
            column_row.set_unk_19(0);
            column_row.set_unk_8(0);
            column_row.set_unk_c(0);
            column_row.set_unk_10(0);
        } else {
            column_row.set_unk_19(1);
            column_row.set_unk_4(PointResultDateFileFreeRow4::at(base + i * 4).unk_18());
            column_row.set_unk_0(PointResultDateFileFreeBaseArray::at(base).unk_58(id as usize));
            column_row.set_unk_8(PointResultDateFileFreeRow4::at(base + i * 4).unk_28());
            column_row.set_unk_10(PointResultDateFileFreeRow4::at(base + i * 4).unk_38());
            column_row.set_unk_c(PointResultDateFileFreeRow4::at(base + i * 4).unk_8());
        }
        column_row.set_unk_18(0);
        abi_call2!(crate::platform::rel(0x8063_A8C0), this, id as u32);
    }

    let mut staging = crate::platform::GuestLocal::new( [0u8; 0x70]);
    let staging_base = staging.as_mut_ptr() as usize;
    for k in 0..4usize {
        let want = PointResultDateFileFreeRelArray::at(crate::platform::rel(0x807C_7F70)).unk_0(k as usize); // {0, 1, 3, 2}
        for i in 0..4usize {
            let record = this + 0x2CC + i * 0x1C;
            let record_fields = UirPointResultDateFileFreeRecord2::at(record);
            if record_fields.unk_14() == want {
                // observed: the original leaves `+0x1A`/`+0x1B` from the stack;
                // they are never copied back, so zero-filled staging is exact.
                copy_player_record_short(staging_base + k * 0x1C, record);
                break;
            }
        }
    }
    for k in 0..4usize {
        copy_player_record_short(this + 0x2CC + k * 0x1C, staging_base + k * 0x1C);
    }

    abi_call1!(crate::platform::rel(0x8063_A680), this);
    abi_call1!(crate::platform::rel(0x8063_A850), this);
    point_result_date_file_free.set_unk_33e(0);
    point_result_date_file_free.set_unk_33d(1);
    point_result_date_file_free.set_unk_340(0);
    let object = point_result_date_file_free.state_mgr_addr() as usize;
    vmethod1(object, 0x18, crate::platform::rel(0x8082_6EE0));
}

/// Reports whether the pad query for this screen is idle.
///
/// Three probes in sequence: the scene query must succeed, the controller scan
/// for every pad (`-1`) must return `0`, and the screen probe at `0x80600510`
/// must also return `0`. The final answer is the `countLeadingZeros >> 5` fold
/// of that last probe, i.e. `1` exactly when it returned zero.
///
/// # Original
/// - Ghidra: `FUN_8063a560` at `0x8063A560` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a560_FUN_8063a560.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the scene query succeeds, the pad scan returns `0` and the
/// `0x80600510` probe returns `0`; `0` otherwise.
///
/// # Side effects
/// Reads the scene, controller and screen-probe state only.
///
/// # Safety
/// The main.dol scene and controller managers must be live.
///
/// # Confidence
/// high - the two guards, the `-1` scan argument and the
/// `cntlzw`/`rlwinm r3,r0,27,5,31` fold are literal; the fold is `1` only for a
/// zero probe value (identical in shape to `check_mode_select_pad_idle_80623260`).
pub unsafe fn check_point_result_pad_idle_8063a560(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    // unknown: 0x800B3B50 queries a controller record; -1 scans every pad.
    if abi_call1!(0x800B_3B50, 0xFFFF_FFFF) != 0 {
        return 0;
    }
    // unknown: 0x80600510 is the screen-side probe whose zero result is the
    // answer this routine reports.
    let value = call0_ret(crate::platform::rel(0x8060_0510));
    // observed: countLeadingZeros(value) >> 5 is 1 only when value == 0.
    if value == 0 {
        1
    } else {
        0
    }
}

/// Uploads the four-row, three-column record block.
///
/// The shipped double loop runs the outer counter four times and the inner
/// counter three times, but only the inner counter reaches the callee: the
/// outer register is never used in the body, so `0x8063A740(this, 0..3)` is
/// issued four times in a row. `0x8063A740` itself cascades the 28-byte record
/// at `this + column * 0x1C` through the higher columns.
///
/// # Original
/// - Ghidra: `FUN_8063a850` at `0x8063A850` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a850_FUN_8063a850.c`
///
/// # Arguments
/// * `this` - owner of the 28-byte record block at `+0x2CC`; forwarded as `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twelve calls to `0x8063A740`, three for each outer iteration.
///
/// # Safety
/// `this + 0x2CC + column * 0x1C` must be readable/writable for `column` in
/// `0..3`; `0x8063A740` also touches the flags at `+0x2E5` and `+0x301`.
///
/// # Confidence
/// high - the two loop bounds (`cmpi 3`/`cmpi 4`) and the single forwarded
/// column register are literal; the outer counter is provably dead in the raw
/// words (`r31` is only incremented and compared).
pub unsafe fn cascade_point_result_record_block_8063a850(this: usize) {
    for _row in 0..4usize {
        for column in 0..3usize {
            // unknown: 0x8063A740 is the per-column record upload; its body is
            // outside this lane and has no Rust body yet.
            abi_call2!(crate::platform::rel(0x8063_A740), this, column);
        }
    }
}

/// Rebinds the twelve player-pane animations from the four player records.
///
/// For each of the four `0x1C`-byte records at `this + 0x2CC`, the record's
/// player id at `+0x14` (absolute `+0x2E0`) selects one of the twelve pane
/// pointers at `this + 0x25C..+0x29C`. The four words read per record are poked
/// into the animation objects at `+0x2D0/+0x2D4/+0x2D8/+0x2DC` with blend
/// flags `1, 0, 0, 1` through `0x800B_3BE0`.
///
/// # Original
/// - Ghidra: `FUN_8063a680` at `0x8063A680` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a680_FUN_8063a680.c`
///
/// # Arguments
/// * `this` - the owner (entry `r3`, preserved by the `0x802DCD68` `_savegpr_24`
///   prologue, so Ghidra prints no parameter and reports the helper's return
///   value as the base).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twenty-four `0x800B_3BE0` calls on the four animation objects.
///
/// # Safety
/// `this` must expose the four records at `+0x2CC`, the twelve pane words at
/// `+0x25C` and four constructed animation objects at `+0x2D0`.
///
/// # Confidence
/// high - the stride arithmetic (`rlwinm ...,2` on the id, `0x1C` targets),
/// the four offsets `0x25C/0x26C/0x27C/0x28C`, and the flags `1,0,0,1` are
/// literal; the `_savegpr_24`/`_restgpr_24` calls are compiler helpers and are
/// not emitted.
pub unsafe fn rebind_point_result_player_anims_8063a680(this: usize) {
    for index in 0..4usize {
        let id = PointResultDateFileFreeRow28::at(this + index * 0x1C).unk_2e0() as usize;
        let source = this + id * 4;
        let source_view = PointResultFreeSource::at(source);
        let target = this + 0x2D0 + index * 0x1C;
        abi_call3!(0x800B_3BE0, target, source_view.unk_25c(), 1);
        abi_call3!(
            0x800B_3BE0,
            target + 4,
            source_view.unk_26c(),
            0
        );
        abi_call3!(
            0x800B_3BE0,
            target + 8,
            source_view.unk_27c(),
            0
        );
        abi_call3!(
            0x800B_3BE0,
            target + 0x0C,
            source_view.unk_28c(),
            1
        );
    }
}

/// Copies one record's three player bits onto its three pane objects.
///
/// The record `this + index * 0x1C` supplies the flag byte at `+0x2CC` and the
/// player id at `+0x2E0`. The id picks one column of the three literal grouping
/// tables (`0x807C_7FC0` = `{0,3,6,9}`, `0x807C_7FD0` = `{1,4,7,10}`,
/// `0x807C_7FE0` = `{2,5,8,11}`), yielding three of the twelve pane pointers at
/// `this + 0x29C`. Bit `n` of the flag byte is written into bit 0 of the
/// corresponding object's `+0xBB` byte.
///
/// # Original
/// - Ghidra: `FUN_8063a8c0` at `0x8063A8C0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a8c0_FUN_8063a8c0.c`
///
/// # Arguments
/// * `this` - screen/owner; records `+0x2CC`, pane pointers `+0x29C`.
/// * `index` - record slot `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears and rewrites bit 0 of `+0xBB` on three pane objects.
///
/// # Safety
/// `this` must be live, `index` below 4, and the three pane pointers non-null.
///
/// # Confidence
/// medium - the three tables and every displacement are literal and the table
/// shape (`id` selects a group of three consecutive objects) pins the bit order
/// to `0,1,2`; the three `rlwimi` inserts are encoded with `SH` values `0,31,30`,
/// which Ghidra folds to `>> 0/1/2 & 1` and are spelled that way here.
pub unsafe fn apply_point_result_player_bits_8063a8c0(this: usize, index: u32) {
    let entry = this + index as usize * 0x1C;
    let column_view = PointResultColumn::at(entry);
    let flags = column_view.unk_2cc();
    let id = column_view.unk_2e0() as usize;

    for member in 0..3usize {
        let table = [crate::platform::rel(0x807C_7FC0usize), crate::platform::rel(0x807C_7FD0), crate::platform::rel(0x807C_7FE0)][member];
        let slot = PointResultDateFileFreeTableArray::at(table).unk_0(id as usize) as usize;
        let object = PointResultDateFileFreeRow4::at(this + slot * 4).unk_29c() as usize;
        let bit = (flags >> member) & 1;
        LytPane::at(object as usize).set_flags_bb((LytPane::at(object as usize).flags_bb() & 0xFE) | bit);
    }
}

/// Registers the four player panes and clears their shared visibility bit.
///
/// Bit 0 of the `+0xBB` byte of the object at `[this + 0x244]` is forced to 1.
/// The four words at `this + 0x24C..+0x258` are then added to the manager at
/// `[this + 0x248]` with `0x802A_B810`, and each record's id word
/// (`+0x2E0`) selects one of those words for the per-slot `0x802A_B7C0` call.
///
/// # Original
/// - Ghidra: `FUN_8063abe0` at `0x8063ABE0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063abe0_FUN_8063abe0.c`
///
/// # Arguments
/// * `this` - screen/owner; object `+0x244`, manager `+0x248`, four handles
///   `+0x24C..+0x258`, records `+0x2CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One byte write and five manager calls.
///
/// # Safety
/// `this`, the object at `+0x244` and the manager at `+0x248` must be live.
///
/// # Confidence
/// high - the `rlwinm`/`ori` pair is `& 0xFE | 1`, the four unrolled `stw`
/// slots and the `rlwinm ...,2` id scaling are literal.
pub unsafe fn point_result_date_file_free_initialize_state_on_satge_wait(this: usize) {
    let point_result_date_file_free = DPointResultDateFileFree::at(this);
    let pane = point_result_date_file_free.unk_244() as usize;
    LytPane::at(pane as usize).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);

    let manager = point_result_date_file_free.unk_248();
    for offset in [0x24Cusize, 0x250, 0x254, 0x258] {
        abi_call2!(0x802A_B810, manager, platform::read_u32(this + offset));
    }

    for index in 0..4usize {
        let id = PointResultDateFileFreeRow28::at(this + index * 0x1C).unk_2e0() as usize;
        abi_call2!(
            0x802A_B7C0,
            point_result_date_file_free.unk_248(),
            PointResultDateFileFreeRow4::at(this + id * 4).unk_24c()
        );
    }
}

/// Loads the free-result arc and binds the five result panes.
///
/// Runs only while the `+0x33C` latch byte is clear. It first probes
/// `pointResultDateFileFree.arc` through `0x800C8CB0`; on failure it returns
/// `0`. On success it swaps the layout to
/// `pointResultDateFileFree_00.brlyt` through the `+0x78` vtable slot `+0x14`,
/// stores the `0x80007220` handle at `+0x244`, and binds five pane fields.
///
/// # Original
/// - Ghidra: `FUN_8063a470` at `0x8063A470` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063a470_FUN_8063a470.c`
///
/// # Arguments
/// * `this` - `dPointResult*` screen; the layout object is at `+0x70`, its
///   vtable word at `+0x78`, the pane handles at `+0x244`/`+0x248`/`+0x25C`/
///   `+0x29C`, and the "already loaded" latch at `+0x33C`.
///
/// # Returns
/// `1` when the screen is ready (already latched or just initialised), `0`
/// when the arc load failed.
///
/// # Side effects
/// Loads the arc, swaps the layout, stores the layout handle `+0x244`, binds
/// the `N_PRDateFile_00` (5 panes), `T_scoreTitle_00`, `T_score_00` (16) and
/// `P_cCoion_02` (12) records, and leaves `+0x33C` untouched.
///
/// # Safety
/// `this` must be a live screen whose `+0x70` layout object has the `+0x78`
/// vtable word; all listed fields must be writable.
///
/// # Confidence
/// high - the `lbz 0x33c` gate, the `bl`/`beq` to the zero return, the two
/// inline strings at `0x807DFF08`/`0x807DFF3C`, the indirect `+0x14` call, and
/// the four binder calls with the literal counts `5`/`0x65,0x10`/`0x10`/`0xC`
/// are all explicit in `0x8063A470..0x8063A55C`.
pub unsafe fn load_point_result_free_layout_8063a470(this: usize) -> u32 {
    let point_result_date_file_free = DPointResultDateFileFree::at(this);
    if point_result_date_file_free.unk_33c() != 0 {
        return 1;
    }
    if abi_call3!(0x800C_8CB0, this + DPointResultDateFileFree::OFFSET_LAYOUT, crate::platform::rel(0x807D_FF08u32), 0) == 0 {
        return 0;
    }
    // observed: the vtable word sits at this+0x78 and the slot at +0x14; the
    // receiver is the layout object at this+0x70.
    let vtable = point_result_date_file_free.layout().sub_vtable() as usize;
    let swap_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(swap_layout, this + DPointResultDateFileFree::OFFSET_LAYOUT, crate::platform::rel(0x807D_FF3Cu32), 0);
    let handle = abi_call1!(0x8000_7220, this + DPointResultDateFileFree::OFFSET_LAYOUT);
    point_result_date_file_free.set_unk_244(handle);
    abi_call4!(0x800C_8D60, this + DPointResultDateFileFree::OFFSET_LAYOUT, crate::platform::rel(0x807D_FBC0u32), this + 0x248, 5);
    abi_call5!(
        0x800C_8F20,
        this + DPointResultDateFileFree::OFFSET_LAYOUT,
        crate::platform::rel(0x807D_FCE8u32),
        crate::platform::rel(0x807C_7F80u32),
        0x65,
        0x10
    );
    abi_call4!(0x800C_8EB0, this + DPointResultDateFileFree::OFFSET_LAYOUT, crate::platform::rel(0x807D_FE08u32), this + 0x25C, 0x10);
    abi_call4!(0x800C_8E40, this + DPointResultDateFileFree::OFFSET_LAYOUT, crate::platform::rel(0x807D_FED8u32), this + 0x29C, 0x0C);
    1
}

/// Cascades one 28-byte result record through the higher columns.
///
/// # Original
/// - Ghidra: `FUN_8063a740` at `0x8063A740` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/8063a740_FUN_8063a740.c`
/// - Raw words: `mulli r6,r4,28` + `add r11,r3,r6`; `subfic r0,r4,3` +
///   `mtspr ctr`; `cmpi ...,4,r4,3` + `bc 4,0`; the seven `lwz` captures, the
///   twelve `stb`/`stw` shuffles, `lbz 0x8(r1)` (top byte of old `+0x2CC`),
///   `lbz 0x20(r1)` / `lbz 0x21(r1)` (top two bytes of old `+0x2E4`), and
///   `addi r11,r11,28` + `bdnz`.
///
/// # Arguments
/// * `this` - record owner; records start at `+0x2CC`.
/// * `column` - first column to touch, `0..3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each column `column..3`, when the record's `+0x2E5` byte is clear and
/// its `+0x301` byte is set it copies the next record's fields down (with the
/// two packed-byte extracts) and sets `+0x2E4 = 1`, `+0x300 = 1`; otherwise it
/// only sets `+0x300 = 1` when `+0x2D0` already equals `+0x2EC`.
///
/// # Safety
/// `this + column * 0x1C` must be writable through `+0x301`.
///
/// # Confidence
/// high - all captures happen before the stores in the raw words, the shift
/// sources (`+0x2CC >> 24`, `+0x2E4 >> 24`, `+0x2E4 >> 16`) are explicit, and
/// the final `+0x300 = 1` overwrites the earlier extract as shipped.
pub unsafe fn cascade_point_result_columns_8063a740(this: usize, column: i32) {
    if column >= 3 {
        return;
    }
    let mut record = (this as isize + column as isize * 0x1C) as usize;
    for _ in column..3 {
        if PointResultColumn::at(record).unk_2e5() == 0 && PointResultFreeColumn::at(record).unk_301() != 0 {
            let old_2cc = PointResultFreeColumn::at(record).unk_2cc();
            let old_2d0 = PointResultFreeColumn::at(record).unk_2d0();
            let old_2d4 = PointResultFreeColumn::at(record).unk_2d4();
            let old_2d8 = PointResultFreeColumn::at(record).unk_2d8();
            let old_2dc = PointResultFreeColumn::at(record).unk_2dc();
            let old_2e0 = PointResultFreeColumn::at(record).unk_2e0();
            let old_2e4 = PointResultFreeColumn::at(record).unk_2e4();
            PointResultColumn::at(record).set_unk_2cc(PointResultFreeColumn::at(record).unk_2e8());
            PointResultFreeColumn::at(record).set_unk_2d0(PointResultFreeColumn::at(record).unk_2ec());
            PointResultFreeColumn::at(record).set_unk_2d4(PointResultFreeColumn::at(record).unk_2f0());
            PointResultFreeColumn::at(record).set_unk_2d8(PointResultFreeColumn::at(record).unk_2f4());
            PointResultFreeColumn::at(record).set_unk_2dc(PointResultFreeColumn::at(record).unk_2f8());
            PointResultFreeColumn::at(record).set_unk_2e0(PointResultFreeColumn::at(record).unk_2fc());
            PointResultColumn::at(record).set_unk_2e5(PointResultFreeColumn::at(record).unk_301());
            PointResultColumn::at(record).set_unk_2e4(1);
            PointResultFreeColumn::at(record).set_unk_2e8((old_2cc >> 24) as u8);
            PointResultFreeColumn::at(record).set_unk_2ec(old_2d0);
            PointResultFreeColumn::at(record).set_unk_2f0(old_2d4);
            PointResultFreeColumn::at(record).set_unk_2f4(old_2d8);
            PointResultFreeColumn::at(record).set_unk_2f8(old_2dc);
            PointResultFreeColumn::at(record).set_unk_2fc(old_2e0);
            PointResultFreeColumn::at(record).set_unk_300((old_2e4 >> 24) as u8);
            PointResultFreeColumn::at(record).set_unk_301((old_2e4 >> 16) as u8);
            PointResultFreeColumn::at(record).set_unk_300(1);
        } else if PointResultFreeColumn::at(record).unk_2d0() == PointResultFreeColumn::at(record).unk_2ec() {
            PointResultFreeColumn::at(record).set_unk_300(1);
        }
        record += 0x1C;
    }
}


/// Registers the four `dPointResultDateFileFree_c` state descriptors.
///
/// The states are `Initial`, `OnSatgeWait`, `OnSatgeAnimeEndCheck` and
/// `GoalDeMoEndWait` (the `Satge` spelling is in the original strings). All use
/// state vtable `0x807E0220` and destructor [`destroy_point_result_free_state_8063b250`].
///
/// # Original
/// `FUN_8063af10`, `0x8063AF10`, 824 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063af10_FUN_8063af10.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds four descriptors at `0x80826EA0..0x80826F8C` and pushes four
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_point_result_free_states_8063af10() {
    register_state_desc(
        crate::platform::rel(0x8082_6EA0),
        crate::platform::rel(0x807E_0150), // dPointResultDateFileFree_c::StateID_Initial
        crate::platform::rel(0x807E_0220),
        crate::platform::rel(0x807E_00C0),
        crate::platform::rel(0x8063_B250),
        crate::platform::rel(0x8082_6E90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6EE0),
        crate::platform::rel(0x807E_0180), // dPointResultDateFileFree_c::StateID_OnSatgeWait
        crate::platform::rel(0x807E_0220),
        crate::platform::rel(0x807E_00E4),
        crate::platform::rel(0x8063_B250),
        crate::platform::rel(0x8082_6ED0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6F20),
        crate::platform::rel(0x807E_01B0), // dPointResultDateFileFree_c::StateID_OnSatgeAnimeEndCheck
        crate::platform::rel(0x807E_0220),
        crate::platform::rel(0x807E_0108),
        crate::platform::rel(0x8063_B250),
        crate::platform::rel(0x8082_6F10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6F60),
        crate::platform::rel(0x807E_01EC), // dPointResultDateFileFree_c::StateID_GoalDeMoEndWait
        crate::platform::rel(0x807E_0220),
        crate::platform::rel(0x807E_012C),
        crate::platform::rel(0x8063_B250),
        crate::platform::rel(0x8082_6F50),
    );
}

/// Destroys one registered `dPointResultDateFileFree_c` state object.
///
/// # Original
/// `FUN_8063b250`, `0x8063B250`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8063b250_FUN_8063b250.c`.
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
pub unsafe fn destroy_point_result_free_state_8063b250(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8063aeb0` at `0x8063AEB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063aeb0_FUN_8063aeb0.c`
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
/// - Ghidra: `FUN_8063aeb0` at `0x8063AEB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063aeb0_FUN_8063aeb0.c`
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
pub unsafe fn call_interface_slot_18_8063aeb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8063aee0` at `0x8063AEE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063aee0_FUN_8063aee0.c`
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
/// - Ghidra: `FUN_8063aee0` at `0x8063AEE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8063aee0_FUN_8063aee0.c`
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
pub unsafe fn call_interface_slot_c_8063aee0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
