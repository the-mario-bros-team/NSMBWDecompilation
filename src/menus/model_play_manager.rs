//! `dModelPlayManager_c`: 31 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DModelPlayManager};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{ModelPlayCell};
use crate::game::layouts::{ModelPlayBase};
use crate::game::layouts::{ModelPlayDestination};
use crate::game::layouts::{ModelPlayPane};
use crate::game::layouts::{ModelPlayActor};
use crate::game::layouts::{ModelPlayBoard};
use crate::game::layouts::{ModelPlaySave};
use crate::game::layouts::{ModelPlayPad};
use crate::game::layouts::{UirModelPlayManagerEntry};
use crate::game::layouts::{UirModelPlayManagerRecord};
use crate::game::layouts::{UirModelPlayManagerManager};
use crate::game::layouts::{ModelPlayManagerRow32, ModelPlayManagerRow4};


/// Constructs the large screen whose interface context is `0x80825AA0`.
///
/// Runs the actor base constructor, installs class vtable `0x807DB5E8`,
/// builds the interface group at `+0x74..+0x88`, the NW4R interface wrapper at
/// `+0x8C`, and the sub-object at `+0xE4` through `0x80006AA0`. Thirteen words
/// at `+0xB0..+0xE0` are cleared. The context `0x80825AA0` is the first
/// `dModelPlayManager_c` state descriptor, so the class is adjacent to that
/// family.
///
/// # Original
/// `FUN_80627C40`, `0x80627C40`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/80627c40_FUN_80627c40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x8015FC90` and `0x80006AA0`; writes `+0x60`,
/// `+0x74..+0x8C`, `+0xB0..+0xE0`, `+0xA7C` and `+0xA80`.
///
/// # Safety
/// `actor` must point to at least `0xA81` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:` and only the
/// shared descriptor context is inferred.
pub unsafe fn model_play_manager_construct(actor: usize) -> usize {
    let model_play_manager = DModelPlayManager::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModelPlayManager::OFFSET_VPTR, crate::platform::rel(0x807D_B5E8));
    platform::write_u32(model_play_manager.state_mgr_addr() as usize, crate::platform::rel(0x807D_B668));
    UiStateMgr::at(actor + DModelPlayManager::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DModelPlayManager::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_B698));
    UiStateMgr::at(actor + DModelPlayManager::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_B6B0));
    UiStateMgr::at(actor + DModelPlayManager::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DModelPlayManager::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DModelPlayManager::OFFSET_STATE_MGR + 0x18,
        actor + DModelPlayManager::OFFSET_STATE_MGR + 0x4,
        actor + DModelPlayManager::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5AA0u32)
    );
    platform::write_u32(model_play_manager.state_mgr_addr() as usize, crate::platform::rel(0x807D_B638));
    // unknown: 0x80006AA0 initialises the sub-object at `+0xE4`.
    abi_call1!(0x8000_6AA0, actor + 0xE4);
    model_play_manager.set_unk_a7c(0);
    model_play_manager.set_unk_a80(0);
    for offset in (0xB0..=0xE0).step_by(4) {
        DModelPlayManager::at(actor).set_unk_0(offset as usize, 0);
    }
    actor
}

// ---------------------------------------------------------------------------
// Wave 130 tail: the `+0xA80` nine-row board (planner bucket 0x80620000)
// ---------------------------------------------------------------------------

/// Returns the flat row index of the nine-row board.
///
/// # Original
/// - Ghidra: `FUN_80628770` at `0x80628770` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628770_FUN_80628770.c`
///
/// # Arguments
/// * `this` - board owner: column count `+0xA88`, row cursor `+0xA90`.
///
/// # Returns
/// `*(s32*)(this+0xA90) + *(s32*)(this+0xA88) * 5` - a row-major index into a
/// five-column, `0x20`-byte-per-cell table.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xA88..+0xA94` must be readable.
///
/// # Confidence
/// high - the two loads, the `rlwinm`/`add` pair and the return are literal.
pub unsafe fn calc_index_a90_plus_a88_times_5_80628770(this: usize) -> i32 {
    let model_play_manager = DModelPlayManager::at(this);
    (model_play_manager.unk_a90() as i32) + (model_play_manager.unk_a88() as i32) * 5
}

/// Marks the active board cell as finished and decrements the countdown.
///
/// # Original
/// - Ghidra: `FUN_80628740` at `0x80628740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628740_FUN_80628740.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0xB4`, countdown
///   `+0xA98`, field object `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `3` into `[this+0xB0]+0x284` and into the active cell's `+0x280`, then
/// decrements `+0xA98`.
///
/// # Safety
/// `this+0xB0`, the `+0xB4` cell table and `+0xA98` must be live.
///
/// # Confidence
/// high - both stores and the countdown are literal.
pub unsafe fn mark_board_cell_finished_80628740(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    platform::write_u32(ptr_at(this + 0xB0) + 0x284, 3);
    let cell = ptr_at(this + (model_play_manager.unk_a90() as i32) as usize * 4 + 0xB4);
    let actor_view = ModelPlayActor::at(cell);
    actor_view.set_unk_280(3);
    model_play_manager.set_unk_a98(((model_play_manager.unk_a98() as i32) - 1) as u32);
}

/// Adjusts a row index for the board's wrap and occupancy rules.
///
/// # Original
/// - Ghidra: `FUN_80628940` at `0x80628940` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628940_FUN_80628940.c`
///
/// # Arguments
/// * `this` - board owner: column count `+0xA88`, cell table `+0x1D4`.
/// * `index` - the proposed row index.
/// * `kind` - `2` wraps back one row, `1` skips one row forward when the next
///   cell is occupied.
///
/// # Returns
/// The adjusted row index.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xA88` and the `+0x1D4` cell table must be readable.
///
/// # Confidence
/// high - both tests (`cmplwi` against 1/2, `cmpwi` against 4) and the two
/// adjustments are literal.
pub unsafe fn adjust_board_row_index_80628940(this: usize, index: i32, kind: i32) -> i32 {
    let model_play_manager = DModelPlayManager::at(this);
    let mut row = index;
    if kind == 2 && row != 0 {
        row -= 1;
    }
    if kind == 1 && row < 4 {
        let cursor = row + (model_play_manager.unk_a88() as i32) * 5 + 1;
        let cell = this + (cursor as u32).wrapping_mul(0x20) as usize + 0x1D4;
        if platform::read_i32(cell) != 0 {
            row += 1;
        }
    }
    row
}

/// Records the selected board row and restarts its countdown.
///
/// # Original
/// - Ghidra: `FUN_80629770` at `0x80629770` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629770_FUN_80629770.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0x1D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fetches the sound handle `[0x8042A040]`, tells `0x800CE150` which row is
/// active, copies the row's `+0x1D0` word into `+0xA98` and sets `+0xAA0` to
/// `0x1E`.
///
/// # Safety
/// `[0x8042A040]` must be an initialised sound object and `+0x1D0` readable.
///
/// # Confidence
/// high - the callee arguments and both stores are literal; [`calc_index_a90_plus_a88_times_5_80628770`] is
/// the same body the export calls as `FUN_80628770()`.
pub unsafe fn model_play_manager_initialize_state_coin_count_down(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let handle = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    let row = calc_index_a90_plus_a88_times_5_80628770(this);
    abi_call2!(0x800C_E150, handle, row as u32);
    model_play_manager.set_unk_a98(platform::read_u32(this + (row as u32).wrapping_mul(0x20) as usize + 0x1D0));
    model_play_manager.set_unk_aa0(0x1E);
}

/// Clears the active cell after the board's message `0xA9` fires.
///
/// # Original
/// - Ghidra: `FUN_806298e0` at `0x806298E0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806298e0_FUN_806298e0.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts message `0xA9` through `0x80195380` and writes `4` into the active
/// cell's `+0x280`.
///
/// # Safety
/// `[0x8042A488]` must be the live message system and `+0xB4` the cell table.
///
/// # Confidence
/// high - the message id and the store are literal.
pub unsafe fn model_play_manager_initialize_state_coin_pay_out_anime_end_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xA9, 1);
    let cell = ptr_at(this + (model_play_manager.unk_a90() as i32) as usize * 4 + 0xB4);
    let actor_view = ModelPlayActor::at(cell);
    actor_view.set_unk_280(4);
}

/// Marks the active board cell as resolved.
///
/// # Original
/// - Ghidra: `FUN_80629980` at `0x80629980` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629980_FUN_80629980.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0x1D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `3` into the cell selected by [`calc_index_a90_plus_a88_times_5_80628770`].
///
/// # Safety
/// `this` must be a live board owner.
///
/// # Confidence
/// high - the index call, the `rlwinm` scale and the store are literal.
pub unsafe fn model_play_manager_finalize_state_coin_pay_out_anime_end_wait(this: usize) {
    let row = calc_index_a90_plus_a88_times_5_80628770(this);
    platform::write_u32(this + (row as u32).wrapping_mul(0x20) as usize + 0x1D4, 3);
}

/// Releases the active cell's pane and arms the "released" flag.
///
/// # Original
/// - Ghidra: `FUN_80628f20` at `0x80628F20` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628f20_FUN_80628f20.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0xB4`, flag `+0xA81`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B44D0(cell->+0x25C, 0, 0)` and sets `+0xA81` to `1`.
///
/// # Safety
/// The active cell's `+0x25C` handle must be valid.
///
/// # Confidence
/// high - both the call arguments and the store are literal.
pub unsafe fn model_play_manager_initialize_state_key_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let cell = ptr_at(this + (model_play_manager.unk_a90() as i32) as usize * 4 + 0xB4);
    let actor_view = ModelPlayActor::at(cell);
    abi_call3!(0x800B_44D0, actor_view.unk_25c(), 0, 0);
    model_play_manager.set_unk_a81(1);
}

/// Posts the board's completion message when both gates are clear.
///
/// # Original
/// - Ghidra: `FUN_80628ea0` at `0x80628EA0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628ea0_FUN_80628ea0.c`
///
/// # Arguments
/// * `this` - board owner: field object `+0xB0`, second object `+0xDC`,
///   sequence word `+0xAB8`, message object `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x80628610`, and when both `[this+0xB0]+0x27F` and `[this+0xDC]+0x256`
/// are zero clears `+0xAB8` and posts `0x80825EE0` through virtual `+0x18`.
///
/// # Safety
/// `+0xB0`, `+0xDC` and the `+0x74` object must be live.
///
/// # Confidence
/// medium - `0x80628610`'s export prints no parameters, so it is called with the
/// untouched receiver `r3 = this`; the two byte tests and the message are
/// literal.
pub unsafe fn model_play_manager_execute_state_on_stage_end_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    abi_call1!(crate::platform::rel(0x8062_8610), this);
    if platform::read_u8(ptr_at(this + 0xB0) + 0x27F) == 0
        && platform::read_u8(ptr_at(this + 0xDC) + 0x256) == 0
    {
        model_play_manager.set_unk_ab8(0);
        vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5EE0));
    }
}

/// Resets the board's released flag and reloads its default delay.
///
/// # Original
/// - Ghidra: `FUN_806291a0` at `0x806291A0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806291a0_FUN_806291a0.c`
///
/// # Arguments
/// * `this` - board owner: flag `+0xA81`, delay `+0xAB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8010C780([0x8042A2C8], 0)`, clears `+0xA81` and copies the default
/// delay from `0x807C7A10`.
///
/// # Safety
/// `[0x8042A2C8]` must be the live audio object.
///
/// # Confidence
/// high - the call arguments, the clear and the constant copy are literal.
pub unsafe fn model_play_manager_finalize_state_key_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
    model_play_manager.set_unk_a81(0);
    model_play_manager.set_unk_ab4(platform::read_u32(crate::platform::rel(0x807C_7A10)));
}

/// Destroys one `0x80627` screen object.
///
/// # Original
/// - Ghidra: `FUN_80627d70` at `0x80627D70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627d70_FUN_80627d70.c`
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
pub unsafe fn free_object_when_flagged_80627d70(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Deleting destructor of a second `0x80627` object, including the `+0x18`
/// sub-object clear.
///
/// # Original
/// - Ghidra: `FUN_80627db0` at `0x80627DB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627db0_FUN_80627db0.c`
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
pub unsafe fn destroy_member_then_free_when_flagged_80627db0(this: usize, free: i32) -> usize {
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

/// Sums the nine per-slot counts into `+0xAAC`.
///
/// # Original
/// - Ghidra: `FUN_80628790` at `0x80628790` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628790_FUN_80628790.c`
///
/// # Arguments
/// * `this` - board owner; output count `+0xAAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fetches the sound handle `0x800E0380([0x8042A040], -1)`, then calls
/// `0x800CE190(handle, slot)` for slots `0..9` and stores the sum.
///
/// # Safety
/// `[0x8042A040]` must be an initialised sound object.
///
/// # Confidence
/// high - the loop bound, both callees and the single store are literal.
pub unsafe fn sum_model_play_slot_counts_80628790(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let handle = abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFF
    );
    let mut total = 0u32;
    for slot in 0..9u32 {
        total = total.wrapping_add(abi_call2!(0x800C_E190, handle, slot));
    }
    model_play_manager.set_unk_aac(total);
}

/// Releases the active cell's `+0x25C` pane and arms the `+0xA81` flag.
///
/// # Original
/// - Ghidra: `FUN_806291f0` at `0x806291F0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806291f0_FUN_806291f0.c`
///
/// # Arguments
/// * `this` - board owner: cursor `+0xA90`, cell table `+0xB4`, flag `+0xA81`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B44D0(cell->+0x25C, 0, 0)` and writes `1` into `+0xA81`.
///
/// # Safety
/// The active cell's `+0x25C` handle must be valid.
///
/// # Confidence
/// high - the index scale, both call arguments and the store are literal; the
/// body is the same shape as [`model_play_manager_initialize_state_key_wait`].
pub unsafe fn model_play_manager_initialize_state_succession_key_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let cell = ptr_at(this + (model_play_manager.unk_a90() as i32) as usize * 4 + 0xB4);
    let actor_view = ModelPlayActor::at(cell);
    abi_call3!(0x800B_44D0, actor_view.unk_25c(), 0, 0);
    model_play_manager.set_unk_a81(1);
}

/// Installs the animated cell mode chosen by the current row.
///
/// # Original
/// - Ghidra: `FUN_80629460` at `0x80629460` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629460_FUN_80629460.c`
///
/// # Arguments
/// * `this` - board owner: cell table `+0xB4`, owner object `+0xE0`, row index
///   from [`calc_index_a90_plus_a88_times_5_80628770`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `owner+0x295 = 1`, reads the row's `+0x1D4` word and writes either
/// `owner+0x28C = 6` plus `owner+0x290 = row[0x1D0]`, or `owner+0x28C = 4`.
///
/// # Safety
/// `this+0xE0` must address the owner object and the row table must be valid.
///
/// # Confidence
/// medium - every read and store is literal; the roles of `+0x28C`/`+0x290` are
/// inferred from the two mutually exclusive values.
pub unsafe fn model_play_manager_initialize_state_confirmation_window_on_stage_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let owner = model_play_manager.unk_e0() as usize;
    let owner_view = ModelPlayBase::at(owner);
    owner_view.set_unk_295(1);

    let row = calc_index_a90_plus_a88_times_5_80628770(this) as u32;
    let entry = this + row.wrapping_mul(0x20) as usize;
    let cell_view = ModelPlayCell::at(entry);
    if cell_view.unk_1d4() == 2 {
        let owner = model_play_manager.unk_e0() as usize;
        let owner_view_2 = ModelPlayBase::at(owner);
        owner_view_2.set_unk_28c(6);
        let owner = model_play_manager.unk_e0() as usize;
        let owner_view_3 = ModelPlayBase::at(owner);
        owner_view_3.set_unk_290(cell_view.unk_1d0());
    } else {
        let owner = model_play_manager.unk_e0() as usize;
        let owner_view_4 = ModelPlayBase::at(owner);
        owner_view_4.set_unk_28c(4);
    }
}

/// Publishes "released" on the current cell and fires message `0x7A`.
///
/// # Original
/// - Ghidra: `FUN_8062a040` at `0x8062A040` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062a040_FUN_8062a040.c`
///
/// # Arguments
/// * `this` - board owner: cell table `+0xB4`, cursor `+0xA90`, board `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `4` into `board+0x284`, `5` into the current cell's `+0x280`, then
/// calls `0x8010C780([0x8042A2C8], 0)`, `0x8019CC70([0x8042A4A8])` and
/// `0x80195380([0x8042A488], 0x7A, 1)`.
///
/// # Safety
/// All three main.dol globals must be live and the cell table valid.
///
/// # Confidence
/// high - both stores, the index scale and all three call sites are literal.
pub unsafe fn model_play_manager_initialize_state_exit_end_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    platform::write_u32(model_play_manager.unk_b0() as usize + 0x284, 4);
    let cell = ptr_at(this + (model_play_manager.unk_a90() as i32) as usize * 4 + 0xB4);
    let actor_view = ModelPlayActor::at(cell);
    actor_view.set_unk_280(5);

    abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
    abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
}

/// Builds the 65-entry course/date-file table and its page/weight counters.
///
/// Clears the state word of 70 `0x20`-byte records, resolves the save image with
/// `0x800E0380(*(u32*)0x8042A040, -1)`, copies the static entries from
/// `0x807C6FF0` until the `10` sentinel, classifies each as collected (3),
/// available (2) or locked (1) through the 16-way gate word, then publishes the
/// page count `ceil(count / 5)` and debits the collected weight once.
///
/// # Original
/// - Ghidra: `FUN_80628a00` at `0x80628A00` (972 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628a00_FUN_80628a00.c`
///
/// # Arguments
/// * `this` - table owner: records `+0x1B8 + i*0x20`, page count `+0xAB0`,
///   initialised flag `+0xABC`, progress `+0xAAC`, gate bytes `+0xA83`/`+0xA84`,
///   save-image base `+0xB0`.
///
/// # Returns
/// Nothing (`0x802DCDA4` restores `r20..r31`). The export's `void(void)` is a
/// lost-argument artifact: `0x802DCD58` is `__savegprlr_20` and leaves `r3`.
///
/// # Side effects
/// 70 state words, 65 records of 8 words each, the page count and, on first
/// call, `owner+0x280 = 1` and `owner+0x288 -= total weight`.
///
/// # Safety
/// `this` must be live and `this+0xB0` must hold the save-image record owner.
///
/// # Confidence
/// high - the table, the 16-way gate and the weight/page arithmetic are all
/// literal in the image.
pub unsafe fn model_play_manager_finalize_state_fade_in_end_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    // observed: two blocks of 32 state words at +0x1D4, stride 0x20 / 0x400.
    for block in 0..2usize {
        for index in 0..32usize {
            platform::write_i32(this + 0x1D4 + block * 0x400 + index * 0x20, 0);
        }
    }
    for index in 0..6usize {
        ModelPlayManagerRow32::at(this + index * 0x20).set_unk_9d4(0);
    }

    let record = abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFFu32
    ) as usize;
    let record_fields = UirModelPlayManagerRecord::at(record);

    let mut total = 0i32;
    let mut index = 0i32;
    let mut entry = crate::platform::rel(0x807C_6FF0usize);
    let mut destination = this + 0x1B8;
    loop {
        let key_a = UirModelPlayManagerEntry::at(entry).unk_0();
        if key_a == 10 {
            // observed: the table is terminated by a `10` in the first column.
            break;
        }
        let key_b = UirModelPlayManagerEntry::at(entry).unk_4();
        ModelPlayDestination::at(destination).set_unk_0(key_a);
        ModelPlayDestination::at(destination).set_unk_4(key_b);
        ModelPlayDestination::at(destination).set_unk_8(UirModelPlayManagerEntry::at(entry).unk_8());
        ModelPlayDestination::at(destination).set_unk_c(UirModelPlayManagerEntry::at(entry).unk_c());
        ModelPlayDestination::at(destination).set_unk_10(UirModelPlayManagerEntry::at(entry).unk_10());
        ModelPlayDestination::at(destination).set_unk_14(UirModelPlayManagerEntry::at(entry).unk_14());
        let weight = UirModelPlayManagerEntry::at(entry).unk_18();
        ModelPlayDestination::at(destination).set_unk_18(weight);
        ModelPlayDestination::at(destination).set_unk_1c(1);

        if abi_call2!(0x800C_E160, record as u32, index as u32) != 0 {
            // observed: already-collected entry - state 3 and weight accumulation.
            ModelPlayDestination::at(destination).set_unk_1c(3);
            total += weight;
        } else if abi_call4!(
            0x800C_E3C0,
            record as u32,
            key_a as u32,
            key_b as u32,
            0x30u32
        ) != 0
        {
            // observed: gate word `entry[7]`, threshold `entry[8]` (gate 1 only).
            let gate = UirModelPlayManagerEntry::at(entry).unk_1c();
            let available = match gate {
                1 => UirModelPlayManagerEntry::at(entry).unk_20() <= (model_play_manager.unk_aac() as i32),
                2 => record_fields.unk_2() & 0x02 != 0,
                3 => record_fields.unk_2() & 0x04 != 0,
                4 => record_fields.unk_2() & 0x08 != 0,
                5 => model_play_manager.unk_a84() != 0,
                6 => model_play_manager.unk_a83() != 0,
                7 => record_fields.unk_2() & 0x10 != 0,
                8 => record_fields.unk_2() & 0x20 != 0,
                9..=15 => abi_call2!(0x800B_4E80, (gate - 9) as u32, 0xFFFF_FFFFu32) != 0,
                _ => true,
            };
            if available {
                ModelPlayDestination::at(destination).set_unk_1c(2);
            }
        }

        index += 1;
        destination += 0x20;
        entry += 0x24;
        if index > 0x45 {
            break;
        }
    }

    // observed: the first record must end up at least "available".
    if (model_play_manager.unk_1d4() as i32) < 3 {
        model_play_manager.set_unk_1d4((2) as u32);
    }

    let pages = index / 5;
    model_play_manager.set_unk_ab0((pages) as u32);
    if index != pages * 5 {
        model_play_manager.set_unk_ab0((pages + 1) as u32);
    }

    // observed: the weight is debited exactly once.
    if model_play_manager.unk_abc() == 0 {
        let owner = model_play_manager.unk_b0() as usize;
        let owner_view = ModelPlayBase::at(owner);
        owner_view.set_unk_280(1);
        let remaining = owner_view.unk_288() - total;
        owner_view.set_unk_288(remaining);
        model_play_manager.set_unk_abc(1);
    }
}

/// Steps the nine-row board cursor and pushes the next board state.
///
/// Reads the low nibble of the current pad word into `+0xAB8`. Nibbles `4`/`8`
/// move the column selector at `+0xA88` (bounded by `+0xAB0`) and push the
/// "cursor moved" descriptor; every other nibble re-evaluates the selected row
/// through [`adjust_board_row_index_80628940`] and then either pushes the "row changed" descriptor,
/// pushes the "accepted" descriptor, or opens the selected cell and plays one of
/// the sound ids `0x78`/`0x79`/`0x7B`.
///
/// # Original
/// - Ghidra: `FUN_80628f70` at `0x80628F70` (560 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628f70_FUN_80628f70.c`
///
/// # Arguments
/// * `board` - the board screen; state interface `+0x74`, cursor `+0xA88`,
///   target column `+0xA8C`, selected row `+0xA90`, pending direction `+0xA78`,
///   column count `+0xAB0`, last input `+0xAB8`, cell records `+0x1D0`/`+0x1D4`
///   (stride `0x20`) and owner `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the cursor/target/row/pending words, dispatches one of the four BSS
/// descriptors `0x80825E60`/`0x80825EE0`/`0x80825F20`/`0x80825BA0` through the
/// `+0x74` interface and plays at most one board sound.
///
/// # Safety
/// `board` must be live, `+0x74` must expose a callable `+0x18` slot, and the
/// `main.dol` cells `0x80429F50` (input), `0x8042A468` (window) and `0x8042A488`
/// (sound) must be live.
///
/// # Confidence
/// medium - every nibble, bound, sound id, descriptor and gate is literal; the
/// third argument of `0x80628940` is `r5`, which still holds the input nibble at
/// the call site `0x80629030` even though the export prints two arguments.
pub unsafe fn model_play_manager_execute_state_key_wait(board: usize) {
    let board_view = ModelPlayBoard::at(board);
    // observed: `*(int *)(_DAT_80429f50 + 4)` is the current pad record.
    let pad = platform::read_u32(platform::read_u32(0x8042_9F50) as usize + 4) as usize;
    let pad_view = ModelPlayPad::at(pad);
    let bits = pad_view.unk_1c() & 0xF;
    board_view.set_unk_ab8(bits);

    if bits == 4 && board_view.unk_a88() < board_view.unk_ab0() - 1 {
        board_view.set_unk_a8c(board_view.unk_a88() + 1);
        board_view.set_unk_a78(1);
        vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5E60));
        return;
    }

    if bits == 8 && board_view.unk_a88() > 0 {
        board_view.set_unk_a8c(board_view.unk_a88() - 1);
        board_view.set_unk_a78(2);
        vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5E60));
        return;
    }

    let row = platform::call3(
            crate::platform::rel(0x8062_8940usize),
            board as u32,
            board_view.unk_a90() as u32,
            bits as u32,
        ) as i32;

    if row != board_view.unk_a90() {
        board_view.set_unk_a90(row);
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x78,
            1
        );
        vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5EE0));
        return;
    }

    // observed: `*_DAT_8042a468` is the window/message object; slot `+0x20`
    // answers the "0x900" operation.
    let window = platform::read_u32(0x8042_A468);
    if vmethod1(window as usize, 0x20, 0x900) == 0 {
        // unknown: 0x800B53A0 is an input/message gate; the export reads r3
        // although `d_game_com_chk_cancel_button` declares no return value.
        if abi_call1!(0x800B_53A0, 0) != 0 {
            vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5F20));
        }
        return;
    }

    let cell = board + platform::call1(crate::platform::rel(0x8062_8770usize), board as u32) as usize * 0x20;
    let cell_view = ModelPlayCell::at(cell);
    let kind = cell_view.unk_1d4() as i32;
    if kind == 1 {
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x7B,
            1
        );
    } else if kind == 2 {
        if platform::read_i32(
            board_view.unk_b0() as usize + 0x288,
        ) < (cell_view.unk_1d0() as i32)
        {
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x7B,
                1
            );
        } else {
            vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5BA0));
            abi_call3!(
                0x8019_5380,
                platform::read_u32(0x8042_A488),
                0x79,
                1
            );
        }
    } else {
        vmethod1(board + 0x74, 0x18, crate::platform::rel(0x8082_5BA0));
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x79,
            1
        );
    }
}

/// Reconciles the `+0xA9C` selector with the world flags and re-requests the
/// `0x900` object when it changed.
///
/// # Original
/// - Ghidra: `FUN_80629530` at `0x80629530` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629530_FUN_80629530.c`
///
/// # Arguments
/// * `this` - owner of `+0xA9C`, `+0xE0` state and the `+0x74` callback.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xA9C`, the state's `+0x284`/`+0x296`/`+0x299` and fire the
/// `0x80825C60` callback.
///
/// # Safety
/// The `0x8042A468` allocator and both state objects must be live.
///
/// # Confidence
/// high - the `0x4`/`0x8` flag rules, the `0x900` request, the `0x800B53A0`
/// fallback and the `0x80825C60` descriptor are literal.
pub unsafe fn model_play_manager_execute_state_confirmation_select(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let state = model_play_manager.unk_e0() as usize;
    let owner_view = ModelPlayBase::at(state);
    if owner_view.unk_297() != 0 {
        return;
    }
    let current = model_play_manager.unk_a9c() as i32;
    let mut next = current;
    let world = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let flags = platform::read_u32(ModelPlayManagerRow4::at(world + index * 4).unk_4() as usize + 0x1C);
    if flags & 4 != 0 && current == 1 {
        next = 0;
    }
    if flags & 8 != 0 && next == 0 {
        next = 1;
    }
    if next == current {
        let allocator = platform::read_u32(0x8042_A468) as usize;
        if vmethod1(allocator, 0x20, 0x900) == 0 {
            if abi_call1!(0x800B_53A0, 0) != 0 {
                // observed 0x8062962C: `+0xE0` is loaded again after the calls.
                let owner_view = ModelPlayBase::at(model_play_manager.unk_e0() as usize);
                owner_view.set_unk_299(1);
                owner_view.set_unk_284(1);
                model_play_manager.set_unk_a9c(1);
                vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5C60));
            }
        } else {
            // observed 0x806295F0: `+0xE0` is loaded again after the call.
            let owner_view = ModelPlayBase::at(model_play_manager.unk_e0() as usize);
            owner_view.set_unk_296(1);
            vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5C60));
        }
    } else {
        model_play_manager.set_unk_a9c(next as u32);
        owner_view.set_unk_284(next as u32);
    }
}

/// Repeats or re-evaluates the board cursor while the pad nibble is unchanged.
///
/// Low nibble of the current pad word (`[0x80429F50] + 4 + 0x14`) is compared
/// with the latched `+0xAB8`. A mismatch just pushes `0x80825B20`. On a match,
/// a pending repeat counter `+0xAB4` is decremented instead of acting. At zero
/// the nibble `4`/`8` steps the column selector `+0xA88` (into target `+0xA8C`,
/// bounded by `+0xAB0`) and pushes `0x80825E60`; every other nibble re-runs
/// [`adjust_board_row_index_80628940`] with the same nibble and, when the row changes, plays board
/// sound `0x78` and pushes `0x80825EE0`. Every acted-on path also silences the
/// driver `0x8010C780([0x8042A2C8], 0)` and clears the released flag `+0xA81`.
///
/// # Original
/// - Ghidra: `FUN_80629240` at `0x80629240` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629240_FUN_80629240.c`
///
/// # Arguments
/// * `this` - board screen; state interface `+0x74`, cursor `+0xA88`, target
///   column `+0xA8C`, selected row `+0xA90`, pending direction `+0xA78`,
///   released flag `+0xA81`, column count `+0xAB0`, repeat counter `+0xAB4`,
///   latched input `+0xAB8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA78`, `+0xA81`, `+0xA88`-driven `+0xA8C`, `+0xA90`, `+0xAB4`;
/// calls `0x8010C780`, `0x80195380` and either `0x80628940` or one of the three
/// BSS descriptors through the `+0x74` virtual slot `+0x18`.
///
/// # Safety
/// `this` must be live, `+0x74` must expose a callable `+0x18` slot, and the
/// `main.dol` cells `0x80429F50` (pad table), `0x8042A2C8` (driver) and
/// `0x8042A488` (sound) must be live.
///
/// # Confidence
/// high - the nibble `0x14` displacement, the `0xAB4` debounce, both step
/// bounds, the sound id and the three descriptor addresses are read straight
/// out of the words `0x80629264..0x806293C4`; the third argument of `0x80628940`
/// is the untouched `r5` nibble at `0x8062936c`, exactly as in the sibling
/// [`model_play_manager_execute_state_key_wait`].
pub unsafe fn model_play_manager_execute_state_succession_key_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    // observed: `*(int *)(_DAT_80429f50 + 4)` is the current pad record.
    let pad = platform::read_u32(platform::read_u32(0x8042_9F50) as usize + 4) as usize;
    let pad_view = ModelPlayPad::at(pad);
    let bits = pad_view.unk_14() & 0xF;

    if bits != model_play_manager.unk_ab8() {
        vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5B20));
        return;
    }

    let pending = model_play_manager.unk_ab4();
    if pending != 0 {
        model_play_manager.set_unk_ab4(pending - 1);
        return;
    }

    if bits == 4 && (model_play_manager.unk_a88() as i32) < (model_play_manager.unk_ab0() as i32) - 1 {
        model_play_manager.set_unk_a8c(((model_play_manager.unk_a88() as i32) + 1) as u32);
        model_play_manager.set_unk_a78(1);
        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
        model_play_manager.set_unk_a81(0);
        vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5E60));
        return;
    }

    if bits == 8 && (model_play_manager.unk_a88() as i32) > 0 {
        model_play_manager.set_unk_a8c(((model_play_manager.unk_a88() as i32) - 1) as u32);
        model_play_manager.set_unk_a78(2);
        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
        model_play_manager.set_unk_a81(0);
        vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5E60));
        return;
    }

    let row = adjust_board_row_index_80628940(
        this,
        model_play_manager.unk_a90() as i32,
        bits as i32,
    );
    if row != (model_play_manager.unk_a90() as i32) {
        model_play_manager.set_unk_a90((row) as u32);
        abi_call3!(
            0x8019_5380,
            platform::read_u32(0x8042_A488),
            0x78,
            1
        );
        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
        model_play_manager.set_unk_a81(0);
        vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5EE0));
    }
}

/// Copies the ten per-slot model transforms into their `+0x244` targets.
///
/// # Original
/// - Ghidra: `FUN_80628450` at `0x80628450` (444 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628450_FUN_80628450.c`
///
/// # Arguments
/// * `this` - screen object; manager `+0xB0` (flag byte `+0x27D`, source
///   transforms `+0x24C + i*4` for ten slots and `+0x274` for the single
///   target), owner array `+0xB4 + i*4`, single owner `+0xDC`. Ghidra drops the
///   `r3` argument because it mistakes the `0x802DCD74` save helper for a call;
///   the class is `// unknown:`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `manager[0x27D] != 0`, writes five words into each target's
/// `+0x2C..+0x34`/`+0x44`/`+0x48` from the source's `+0x90`, `+0xA0`, `0.0`,
/// `+0x84` and `+0x98`.
///
/// # Safety
/// `this`, the manager and all ten owner objects must be live.
///
/// # Confidence
/// high - every offset, the loop count and the `0x807C79D8` zero constant are
/// literal.
pub unsafe fn copy_model_play_slot_transforms_80628450(this: usize) {
    let manager = ptr_at(this + 0xB0);
    let manager_fields = UirModelPlayManagerManager::at(manager);
    if manager_fields.unk_27d() != 0 {
        for index in 0..10 {
            let source = ptr_at(manager + 0x24C + index * 4);
            let target = ptr_at(ptr_at(this + 0xB4 + index * 4) + 0x244);
            LytPane::at(target as usize).translate().set_x(LytPane::at(source as usize).glb_mtx_03());
            LytPane::at(target as usize).translate().set_y(LytPane::at(source as usize).glb_mtx_13());
            LytPane::at(target as usize).translate().set_z(platform::read_f32(crate::platform::rel(0x807C_79D8)));
            LytPane::at(target as usize).scale().set_x(LytPane::at(source as usize).glb_mtx_00());
            LytPane::at(target as usize).scale().set_y(LytPane::at(source as usize).glb_mtx_11());
        }

        let source = ptr_at(manager + 0x274);
        let target = ptr_at(ptr_at(this + 0xDC) + 0x244);
        LytPane::at(target as usize).translate().set_x(LytPane::at(source as usize).glb_mtx_03());
        LytPane::at(target as usize).translate().set_y(LytPane::at(source as usize).glb_mtx_13());
        LytPane::at(target as usize).translate().set_z(platform::read_f32(crate::platform::rel(0x807C_79D8)));
        LytPane::at(target as usize).scale().set_x(LytPane::at(source as usize).glb_mtx_00());
        LytPane::at(target as usize).scale().set_y(LytPane::at(source as usize).glb_mtx_11());
    }
}

/// Deleting destructor twin closing the `0x80627Dxx` block.
///
/// Byte-identical to its neighbour [`destroy_member_then_free_when_flagged_80627db0`] and to the whole
/// `+0x18`-teardown family; only the duplicated `cmpi` guard differs from the
/// 96-byte copies.
///
/// # Original
/// - Ghidra: `FUN_80627e10` at `0x80627E10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80627e10_FUN_80627e10.c`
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
/// high - identical to [`destroy_member_then_free_when_flagged_806269a0`]; the class is `// unknown:`.
pub unsafe fn destroy_member_then_free_when_flagged_80627e10(this: usize, free: i32) -> usize {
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

/// Checks the whole 8 x 13 save-slot grid before declaring the save data ready.
///
/// # Original
/// - Ghidra: `FUN_80628810` at `0x80628810` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80628810_FUN_80628810.c`
///
/// # Arguments
/// * `this` - save-screen object; the readiness byte is `+0xA84`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fetches the player handle `0x800E0380([0x8042A040], -1)`, clears `+0xA84`,
/// scans rows `0..7` and columns `0..12`, and sets `+0xA84` to `1` only when
/// every cell passes. Cells whose `0x800B4F40(row, column)` value is `0x2A` are
/// skipped; any other cell whose `0x800FD3B0(row, value)` returns `0` aborts the
/// scan (the flag stays clear).
///
/// # Safety
/// `this + 0xA84` must be writable and both callees must accept these keys.
///
/// # Confidence
/// high - the `0x2A` sentinel, the nested `13`/`8` counters (`cmpi 12`,
/// `cmpi 8`), the row/column argument order and the loading of `[0x8042A040]`
/// are literal in `0x80628810..0x806288AC`.
pub unsafe fn check_save_slot_grid_ready_80628810(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    // unknown: 0x800E0380 resolves the local player slot; the result is unused.
    abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    model_play_manager.set_unk_a84(0);
    let mut row = 0u32;
    while row < 8 {
        let mut column = 0u32;
        while column < 13 {
            let value = abi_call2!(0x800B_4F40, row, column);
            if value != 0x2A {
                // unknown: 0x800FD3B0 tests one save cell; 0 means "not ready".
                if abi_call2!(0x800F_D3B0, row, value) == 0 {
                    return;
                }
            }
            column += 1;
        }
        row += 1;
    }
    model_play_manager.set_unk_a84(1);
}

/// Opens the eight `0x30`-byte save blocks and latches the readiness byte.
///
/// # Original
/// - Ghidra: `FUN_806288b0` at `0x806288b0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806288b0_FUN_806288b0.c`
///
/// # Arguments
/// * `this` - save-screen object; the readiness byte is `+0xA83`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fetches the handle `0x800E0380([0x8042A040], -1)`, clears `+0xA83`, then
/// asks `0x800CE3C0(handle, 8, index, 0x30)` for blocks `0..7`. The first block
/// that is not available aborts with the flag left at `0`; otherwise it is set
/// to `1`.
///
/// # Safety
/// `this + 0xA83` must be writable and the handle must be a live save device.
///
/// # Confidence
/// high - the `8`/`0x30` immediates, the eight-iteration `cmpi 7` counter and the
/// `mr r31,r3` handle reuse are literal in `0x806288B0..0x80628934`.
pub unsafe fn check_model_play_save_flags_806288b0(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    // unknown: 0x800E0380 resolves the local player slot; its result is the
    // handle forwarded to the block query.
    let handle = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    model_play_manager.set_unk_a83(0);
    let mut index = 0u32;
    while index < 8 {
        // unknown: 0x800CE3C0 checks that save block `index` (size 0x30) exists.
        if abi_call4!(0x800C_E3C0, handle, 8, index, 0x30) == 0 {
            return;
        }
        index += 1;
    }
    model_play_manager.set_unk_a83(1);
}

/// Sends the state descriptor for the current model-play row to the interface.
///
/// # Original
/// - Ghidra: `FUN_806296a0` at `0x806296a0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806296a0_FUN_806296a0.c`
///
/// # Arguments
/// * `this` - model-play object: gate byte `[[this+0xE0]+0x295]`, `+0xA9C`
///   variant word, row cell table `+0x1D4` (stride `0x20`), and the interface
///   facade at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns while the `+0xE0` object's `+0x295` byte is non-zero. Otherwise it
/// invokes vtable slot `+0x18` of `[this+0x74]` with one of three descriptors:
/// `0x80825B20` (KeyWait) when `+0xA9C == 1`, `0x80825CA0` (CoinCountDown) when
/// the active row's `+0x1D4` word is `2`, else `0x80825D60` (WipeWait).
///
/// # Safety
/// `this + 0x74`, `this + 0xE0` and the `+0x1D4` row table must be live.
///
/// # Confidence
/// high - the three descriptor addresses (`r31 = 0x80825A78` plus `0xA8`/`0x228`/
/// `0x2E8`), the `+0x74`/`+0x18` vtable slot and the `calc_index_a90_plus_a88_times_5_80628770` row index are
/// literal; the descriptor identities come from the translated registration
/// table in `register_model_play_manager_states_8062a2c0`.
pub unsafe fn model_play_manager_execute_state_confirmation_select_decision_wait(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    if platform::read_u8(model_play_manager.unk_e0() as usize + 0x295) != 0 {
        return;
    }
    let receiver = model_play_manager.state_mgr_addr() as usize;
    let vtable = platform::read_u32(receiver) as usize;
    let enter = platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize;
    let descriptor: u32 = if (model_play_manager.unk_a9c() as i32) == 1 {
        crate::platform::rel(0x8082_5B20)
    } else {
        let row = calc_index_a90_plus_a88_times_5_80628770(this);
        let cell = this + (row as u32).wrapping_mul(0x20) as usize + 0x1D4;
        if platform::read_i32(cell) == 2 {
            crate::platform::rel(0x8082_5CA0)
        } else {
            crate::platform::rel(0x8082_5D60)
        }
    };
    abi_call2!(enter, receiver, descriptor);
}

/// Publishes the selected row's course-difficulty bytes and sound setup.
///
/// # Original
/// - Ghidra: `FUN_80629a30` at `0x80629A30` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80629a30_FUN_80629a30.c`
/// - Raw words: `mr r31,r3` after the `0x802DCD74` save thunk; `bl 0x80628770`
///   gives the row, `rlwinm r0,r3,5,0,26` is the `0x20` stride; the six `lwz`
///   at `0x1B8..0x1CC` feed the `0x80373D60..0x80373D6C` block and the
///   `stb 0x14/0x15/0x16/0x17(r1)` + `lwz` pair builds `0x80373D6C` as
///   `b(0x1B8),b(0x1BC),b(0x1B8),b(0x1BC)`; `bl 0x80102260(6,0,2,1)`;
///   `lwz r12,0x74(r31)` + `lwz r12,0x18(r12)` + `bcctr`.
///
/// # Arguments
/// * `this` - select-screen owner; row table base `+0x1B8` (stride `0x20`),
///   save words `+0xA88`/`+0xA90` and the interface object at `+0x74`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the `0x80373D60..0x80373D70` descriptor block, sets the byte
/// `0x8042A1B0` and the low bytes of the `0x80429F7C` singleton `+0xAEC`/`+0xAF0`,
/// calls `0x80102260(6,0,2,1)` and dispatches `+0x18` of `[this+0x74]` with
/// `0x80825DE0`.
///
/// # Safety
/// `this + 0x74`, the row cell and both globals must be live.
///
/// # Confidence
/// high - every load offset, the byte packing, the four call arguments and the
/// `+0x74`/`+0x18` vtable slot are literal in the raw words.
pub unsafe fn model_play_manager_execute_state_model_play_start_setup(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let row = calc_index_a90_plus_a88_times_5_80628770(this);
    let cell = this + (row as u32).wrapping_mul(0x20) as usize;
    let cell_view = ModelPlayCell::at(cell);

    let field_1b8 = cell_view.unk_1b8();
    let field_1bc = cell_view.unk_1bc();
    let field_1c0 = cell_view.unk_1c0();
    let field_1c4 = cell_view.unk_1c4();
    let field_1c8 = cell_view.unk_1c8();
    let field_1cc = cell_view.unk_1cc();

    platform::write_u8(0x8042_A1B0, 1);
    platform::write_u32(0x8037_3D60, field_1c8);
    platform::write_u8(0x8037_3D64, field_1c0 as u8);
    platform::write_u8(0x8037_3D65, field_1c4 as u8);
    platform::write_u8(0x8037_3D66, field_1cc as u8);
    platform::write_u8(0x8037_3D67, 1);
    platform::write_u32(0x8037_3D68, 4);
    let packed = ((field_1b8 as u8 as u32) << 24)
        | ((field_1bc as u8 as u32) << 16)
        | ((field_1b8 as u8 as u32) << 8)
        | (field_1bc as u8 as u32);
    platform::write_u32(0x8037_3D6C, packed);

    abi_call4!(0x8010_2260, 6, 0, 2, 1);

    let save = platform::read_u32(0x8042_9F7C) as usize;
    let save_view = ModelPlaySave::at(save);
    save_view.set_unk_aec(model_play_manager.unk_a88());
    save_view.set_unk_af0(model_play_manager.unk_a90());
    vmethod1(this + DModelPlayManager::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5DE0));
}

/// Copies one layout transform into the ten player panes, in two passes.
///
/// # Original
/// - Ghidra: `FUN_80628610` at `0x80628610` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80628610_FUN_80628610.c`
/// - Raw words: `lwz r6,0xb0(r3)`, `lwz r4,0x278(r6)`, `addi r3,r6,0xac`,
///   `bl 0x800C9680` with `r5 = r1+8`; two passes of five objects at
///   `+0xB4/+0xB8/+0xBC/+0xC0/+0xC4`, each writing `0x13C..0x148` (`stfs`) and
///   the byte `0x14C`; `addi r31,r31,20` and `bdnz`.
///
/// # Arguments
/// * `this` - owner; transform source object at `+0xB0` and ten pane pointers
///   at `+0xB4..+0xD8` (five per pass).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads `0x800C9680`(source layout, `source[+0x278]`) into a 17-byte stack
/// buffer and writes its four words plus tail byte into every pane's
/// `+0x13C..+0x14C` block.
///
/// # Safety
/// `this`, the five pointers of each pass and the source at `+0xB0` must be
/// live; `0x800C9680` must be able to write 17 bytes to the buffer.
///
/// # Confidence
/// high - the five offsets, the `0x14` owner stride, the two-iteration `bdnz`
/// and the two-pass structure are literal; the stack result reuses the
/// existing private `LayoutTransform` helper type.
pub unsafe fn copy_layout_transform_to_player_panes_80628610(this: usize) {
    let model_play_manager = DModelPlayManager::at(this);
    let mut transform = crate::platform::GuestLocal::new( LayoutTransform {
        words: [0; 4],
        tail: 0,
    });
    let source = model_play_manager.unk_b0() as usize;
    let owner_view = ModelPlayBase::at(source);
    // unknown: 0x800C9680 reads an NW4R pane transform into a caller buffer.
    abi_call3!(
        0x800C_9680,
        source + 0xAC,
        owner_view.unk_278(),
        (transform.as_mut_ptr() as *mut LayoutTransform) as u32,
    );

    let mut base = this;
    for _ in 0..2usize {
        for offset in [0xB4usize, 0xB8, 0xBC, 0xC0, 0xC4] {
            let pane = platform::read_u32(base + offset) as usize;
            let pane_view = ModelPlayPane::at(pane);
            pane_view.set_unk_13c(transform.words[0]);
            pane_view.set_unk_140(transform.words[1]);
            pane_view.set_unk_144(transform.words[2]);
            pane_view.set_unk_148(transform.words[3]);
            pane_view.set_unk_14c(transform.tail);
        }
        base += 0x14;
    }
}


/// Registers the nineteen `dModelPlayManager_c` state descriptors.
///
/// The manager drives the model-play date screen: fade/on-stage waits, key
/// and coin states, the confirmation window, the model-play start and the
/// left/right move and exit states. All use the shared state vtable
/// `0x807DBD9C` and the destructor [`destroy_model_play_manager_state_8062b1b0`].
///
/// The prelude copies two main.dol configuration words and one three-word
/// REL block, pushes a descriptor-less registry node, and runs a guarded
/// one-time initialiser that stores four 16-bit defaults.
///
/// # Original
/// `FUN_8062a2c0`, `0x8062A2C0`, 3,788 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062a2c0_FUN_8062a2c0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds 19 0x30-byte descriptors from `0x80825AA0` through
/// `0x80825F20` (stride 0x40) and pushes each registry node with
/// [`push_registry_node_80600160`].
/// The first node is `descriptor - 0x0C` (`0x80825A94`);
/// the other nodes sit at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block, the prelude stores and
/// the shared vtable are explicit.
pub unsafe fn register_model_play_manager_states_8062a2c0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    // observed: 0x807DB55C and 0x807DB568..0x807DB570 are copied with
    // lfs/stfs in the instruction stream; copy the same four bytes.
    platform::write_u32(crate::platform::rel(0x807D_B55C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807D_B568), platform::read_u32(crate::platform::rel(0x807C_79DC)));
    platform::write_u32(crate::platform::rel(0x807D_B56C), platform::read_u32(crate::platform::rel(0x807C_79E0)));
    platform::write_u32(crate::platform::rel(0x807D_B570), platform::read_u32(crate::platform::rel(0x807C_79E4)));
    // observed: registry node with no descriptor (context 0) and callback
    // 0x8062B190; then a second main.dol configuration word.
    push_registry_node_80600160(0, crate::platform::rel(0x8062_B190), crate::platform::rel(0x8082_5A78));
    platform::write_u32(crate::platform::rel(0x8082_5A84), platform::read_u32(0x8042_CF84));
    // observed: one-time 16-bit defaults guarded by the byte at 0x80825F50.
    if platform::read_u8(crate::platform::rel(0x8082_5F50)) == 0 {
        platform::write_u16(crate::platform::rel(0x8082_5A8A), 0x1E);
        platform::write_u16(crate::platform::rel(0x8082_5A8C), 5);
        platform::write_u16(crate::platform::rel(0x8082_5A8E), 0x1E);
        platform::write_u16(crate::platform::rel(0x8082_5A90), 0x0F);
        platform::write_u8(crate::platform::rel(0x8082_5F50), 1);
    }
    register_state_desc(
        crate::platform::rel(0x8082_5AA0),
        crate::platform::rel(0x807D_B9F4), // dModelPlayManager_c::StateID_FadeInEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B748),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5A94),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5AE0),
        crate::platform::rel(0x807D_BA20), // dModelPlayManager_c::StateID_OnStageEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B76C),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5AD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5B20),
        crate::platform::rel(0x807D_BA4C), // dModelPlayManager_c::StateID_KeyWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B790),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5B10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5B60),
        crate::platform::rel(0x807D_BA74), // dModelPlayManager_c::StateID_SuccessionKeyWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B7B4),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5B50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5BA0),
        crate::platform::rel(0x807D_BAA4), // dModelPlayManager_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B7D8),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5B90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5BE0),
        crate::platform::rel(0x807D_BAD4), // dModelPlayManager_c::StateID_ConfirmationWindowOnStageWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B7FC),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5BD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5C20),
        crate::platform::rel(0x807D_BB10), // dModelPlayManager_c::StateID_ConfirmationSelect
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B820),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5C10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5C60),
        crate::platform::rel(0x807D_BB40), // dModelPlayManager_c::StateID_ConfirmationSelectDecisionWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B844),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5C50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5CA0),
        crate::platform::rel(0x807D_BB7C), // dModelPlayManager_c::StateID_CoinCountDown
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B868),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5C90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5CE0),
        crate::platform::rel(0x807D_BBA8), // dModelPlayManager_c::StateID_CoinPayOutAnimeStartWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B88C),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5CD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5D20),
        crate::platform::rel(0x807D_BBE0), // dModelPlayManager_c::StateID_CoinPayOutAnimeEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B8B0),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5D10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5D60),
        crate::platform::rel(0x807D_BC14), // dModelPlayManager_c::StateID_WipeWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B8D4),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5D50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5DA0),
        crate::platform::rel(0x807D_BC3C), // dModelPlayManager_c::StateID_ModelPlayStartSetup
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B8F8),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5D90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5DE0),
        crate::platform::rel(0x807D_BC70), // dModelPlayManager_c::StateID_ModelPlayStartWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B91C),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5DD0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5E20),
        crate::platform::rel(0x807D_BCA0), // dModelPlayManager_c::StateID_MoveBeforeActiveOff
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B940),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5E10),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5E60),
        crate::platform::rel(0x807D_BCD4), // dModelPlayManager_c::StateID_LeftRightMoveEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B964),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5E50),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5EA0),
        crate::platform::rel(0x807D_BD08), // dModelPlayManager_c::StateID_LeftRightMoveEndAfter
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B988),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5E90),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5EE0),
        crate::platform::rel(0x807D_BD40), // dModelPlayManager_c::StateID_ButtonAnimeEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B9AC),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5ED0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5F20),
        crate::platform::rel(0x807D_BD70), // dModelPlayManager_c::StateID_ExitEndWait
        crate::platform::rel(0x807D_BD9C),
        crate::platform::rel(0x807D_B9D0),
        crate::platform::rel(0x8062_B1B0),
        crate::platform::rel(0x8082_5F10),
    );
}

/// Destroys one registered `dModelPlayManager_c` state object.
///
/// # Original
/// `FUN_8062b1b0`, `0x8062B1B0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062b1b0_FUN_8062b1b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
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
pub unsafe fn destroy_model_play_manager_state_8062b1b0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8062a260` at `0x8062A260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062a260_FUN_8062a260.c`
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
/// - Ghidra: `FUN_8062a260` at `0x8062A260` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062a260_FUN_8062a260.c`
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
pub unsafe fn call_interface_slot_18_8062a260(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_8062a290` at `0x8062A290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062a290_FUN_8062a290.c`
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
/// - Ghidra: `FUN_8062a290` at `0x8062A290` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062a290_FUN_8062a290.c`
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
pub unsafe fn call_interface_slot_c_8062a290(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
