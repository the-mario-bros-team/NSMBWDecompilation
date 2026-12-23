//! `dPanelObjMgr_c`: 5 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DPanelObjList, DPanelObjMgr};
pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::layouts::{DPanelObjList};
    use crate::game::layouts::DPanelObjMgr;
    use crate::game::actor::*;


/// Appends one node to the tail of an intrusive doubly-linked list.
///
/// The list stores its count at `+0x00`, head at `+0x04` and tail at `+0x08`.
/// A node stores its head-ward link at `+0x00` and tail-ward link at `+0x04`.
///
/// # Original
/// - Ghidra: `FUN_80014820` at `0x80014820` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014820_FUN_80014820.c`
///
/// # Arguments
/// * `list` - list header (`count`, `head`, `tail`).
/// * `node` - node to link; its two pointer words are overwritten.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four pointer/count word writes.
///
/// # Safety
/// `list` must be valid through `+0x08`, `node` through `+0x07`, and `node`
/// must not already be linked into this list.
///
/// # Confidence
/// high - the branches and link updates are explicit.
pub unsafe fn d_panel_obj_mgr_add_panel_obj_list(list: usize, node: usize) {
    let panel_obj_list = DPanelObjList::at(list);
    let tail = crate::game::layouts::RecDPanelObjMgrAddPanelObjListList::at(list as usize).unk_8() as usize;
    if tail == 0 {
        // observed 0x80014830..0x80014840: empty list, node is both ends.
        crate::game::layouts::RecDPanelObjMgrAddPanelObjListList::at(list as usize).set_unk_8( node as u32);
        DPanelObjList::at(list).set_unk_4(node as u32);
    } else {
        // observed 0x80014844..0x80014858.
        DPanelObjList::at(node).set_unk_0(tail as u32);
        DPanelObjList::at(tail as usize).set_unk_4(node as u32);
        crate::game::layouts::RecDPanelObjMgrAddPanelObjListList::at(list as usize).set_unk_8( node as u32);
    }
    // observed 0x8001485C..0x80014868.
    let count = panel_obj_list.unk_0();
    panel_obj_list.set_unk_0(count.wrapping_add(1));
}

/// Unlinks one node from an intrusive doubly-linked list.
///
/// The two neighbours are patched around `node`, the list head/tail are
/// repaired at the ends, and the count is decremented. The removed node's own
/// links are cleared where the original clears them (not both unconditionally).
///
/// # Original
/// - Ghidra: `FUN_80014860` at `0x80014860` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014860_FUN_80014860.c`
///
/// # Arguments
/// * `list` - list header.
/// * `node` - linked node to remove.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five pointer writes plus the count decrement.
///
/// # Safety
/// `node` must be currently linked in `list`.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_mgr_remove_panel_obj_list(list: usize, node: usize) {
    let panel_obj_list_view = DPanelObjList::at(list);
    let panel_obj_list = DPanelObjList::at(node);
    let next = panel_obj_list.unk_0() as usize;
    let prev = panel_obj_list.unk_4() as usize;

    if next == 0 {
        // observed 0x80014880: removing the head.
        DPanelObjList::at(list).set_unk_4(prev as u32);
    } else {
        DPanelObjList::at(next as usize).set_unk_4(prev as u32);
        panel_obj_list.set_unk_0(0);
    }

    if prev == 0 {
        // observed 0x8001489C: removing the tail.
        crate::game::layouts::RecDPanelObjMgrRemovePanelObjListList::at(list as usize).set_unk_8( next as u32);
    } else {
        DPanelObjList::at(prev).set_unk_0(next as u32);
        panel_obj_list.set_unk_4(0);
    }

    // observed 0x800148A0..0x800148AC.
    let count = panel_obj_list_view.unk_0();
    panel_obj_list_view.set_unk_0(count.wrapping_sub(1));
}

/// Removes every node from an intrusive list.
///
/// The original loop loads the tail, calls [`d_panel_obj_mgr_remove_panel_obj_list`] with that node and
/// repeats until the tail word is zero.
///
/// # Original
/// - Ghidra: `FUN_800148B0` at `0x800148B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800148b0_FUN_800148b0.c`
///
/// # Arguments
/// * `list` - list header to empty.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`d_panel_obj_mgr_remove_panel_obj_list`] once per node; clears head, tail and count.
///
/// # Safety
/// Every linked node must be valid for the unlink writes.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_mgr_remove_all_panel_obj_list(list: usize) {
    loop {
        // observed 0x800148D0..0x800148D8: load tail and test it.
        let tail = crate::game::layouts::RecDPanelObjMgrRemoveAllPanelObjListList::at(list as usize).unk_8() as usize;
        if tail == 0 {
            break;
        }
        // observed 0x800148C8..0x800148CC: r4 already holds the tail.
        d_panel_obj_mgr_remove_panel_obj_list(list, tail);
    }
}

/// Destroys a list object: empties it when non-empty, then optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80014910` at `0x80014910` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014910_FUN_80014910.c`
///
/// # Arguments
/// * `this` - list object, returned unchanged.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls [`d_panel_obj_mgr_remove_all_panel_obj_list`] when the count is non-zero and `0x802B9280(this)` when
/// `release > 0`.
///
/// # Safety
/// `this` must be a valid list header or zero; a positive `release` must be
/// freeable.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_mgr_destruct(this: usize, release: i32) -> usize {
    if this != 0 {
        if DPanelObjMgr::at(this).unk_0() != 0 {
            crate::platform::in_frame(0x8001_48B0, || d_panel_obj_mgr_remove_all_panel_obj_list(this));
        }
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::DPanelObjMgr;
    use crate::ui::hud::*;


/// Clears three consecutive words of a record.
///
/// # Original
/// - Ghidra: `FUN_800148f0` at `0x800148F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800148f0_FUN_800148f0.c`
///
/// # Arguments
/// - `this`: record to clear; `+0x00..+0x0C` are written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three word stores of `0`.
///
/// # Safety
/// `this..this+12` must be writable.
///
/// # Confidence
/// high - the three stores are literal.
pub unsafe fn d_panel_obj_mgr_construct(this: usize) {
    let panel_obj_mgr = DPanelObjMgr::at(this);
    panel_obj_mgr.set_unk_0(0);
    panel_obj_mgr.set_unk_4(0);
    panel_obj_mgr.set_unk_8(0);
}
}

