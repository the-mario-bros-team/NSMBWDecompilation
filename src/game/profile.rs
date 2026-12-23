//! # Profile / yes-no window state registry (`d_profileNP`)
//!
//! ## What this module covers
//!
//! `d_profileNP` is REL module 1. The name suggests a "profile" module, but the
//! recovered code contains no actor descriptors. Its only named class is
//! `dYesNoWindow_c` (observed in `work/rels/d_profileNP.strings.txt`), together
//! with a `ControllerInformation` layout. This is the state registry and the
//! yes/no confirmation dialog used by the profile / file-select front end.
//!
//! The module has two jobs:
//!
//! 1. **Register UI state descriptors.** At boot it builds eight
//!    `dYesNoWindow_c` state objects in BSS, each with a name, a vtable and
//!    three callback triples, and links them into a global singly linked list.
//!    [`register_yes_no_states`] is the table initializer;
//!    [`register_state_descriptor`] and [`unregister_all_states`] operate the
//!    list.
//! 2. **Run the dialog.** Once registered, the state callbacks in this file
//!    drive the open/select/hit/close animation sequence and the
//!    controller-information overlay.
//!
//! There is no hash table or searched descriptor array. "Descriptor lookup"
//! here means that a state callback passes a fixed descriptor address to the
//! state manager, which then dispatches through the descriptor's vtable.
//!
//! ## Synthetic-address warning
//!
//! Every address in this module is an **analysis address**, not a runtime
//! address. The REL was relocated to the documented canonical slot
//! **`0x80500000`** by `tools/rel2elf.mjs`; see `docs/REL.md` and
//! `docs/REL2ELF.md`. The entry point is **`0x805000E0`**. The retail loader may
//! place the module anywhere, and every internal pointer would change.
//!
//! Most `0x80xxxxxx` addresses outside the `0x80500000..0x80503B08` slot are
//! `main.dol` imports. The descriptor block at `0x80502288` also contains
//! cross-REL pointers into `d_basesNP`, `d_enemiesNP` and `d_en_bossNP`. All of
//! them are file-absolute analysis addresses, not REL-relative ones and not
//! live-process addresses.
//!
//! ## Original address range
//!
//! | region | range | contents |
//! |---|---|---|
//! | text | `0x805000E0..0x80502098` | all 36 exported functions |
//! | data | `0x80502098..0x80503884` | strings, vtables, seed and lookup tables |
//! | BSS | `0x80503900..0x80503B08` | state list head and eight 0x40-byte state records |
//!
//! The evidence export is `work/ghidra/rel-d_profileNP/export/` (36 C files and
//! `functions.tsv`). Function addresses in this file are the Ghidra entry
//! addresses in that export.
//!
//! ## Why it exists
//!
//! The profile screens need a modal question: "yes / no / centre" with an
//! optional controller diagram. This module owns both the state machine for
//! that question and the controller-information layout that appears beside it.
//! Keeping the registry, the object lifecycle and the state callbacks in one
//! semantic file makes the sequence readable without walking a range lane.
//!
//! ## Start here
//!
//! 1. [`entry`] (`0x805000E0`) queues [`register_yes_no_states`] through a
//!    `main.dol` initializer table and installs the module descriptor table.
//! 2. [`register_yes_no_states`] (`0x80501980`) builds the eight descriptors
//!    and links them into `STATE_LIST_HEAD`.
//! 3. [`state_enter_open_wait`] (`0x80501050`) is the first dialog callback;
//!    the `state_enter_*` / `state_poll_*` pairs then walk the sequence
//!    open -> button-on -> button-change -> select -> hit -> close.
//! 4. [`state_poll_close`] (`0x80501700`) returns to the `InitWait` descriptor.
//!
//! ## Object layout used by the state callbacks
//!
//! The yes/no window object is at least `0x29B` bytes. All offsets below are
//! relative to that object; confidence is marked because the Ghidra C exposes
//! raw offsets rather than field names.
//!
//! | offset | width | observed use | confidence |
//! |---|---|---|---|
//! | `+0x60` | word | vtable `0x80503470` | observed |
//! | `+0x70` | object | embedded NW4R `lyt` layout (`0x800C8950` ctor) | observed |
//! | `+0x208` | word | state-manager interface vtable, finally `0x805034C0` | observed |
//! | `+0x20C` | word | secondary interface `0x80503580` | observed |
//! | `+0x210` | word | secondary interface `0x80503520` | observed |
//! | `+0x214` | word | secondary interface `0x80503538` | observed |
//! | `+0x218` | word | back-pointer to the window object | observed |
//! | `+0x21C` | word | zeroed by the constructor | observed |
//! | `+0x220` | object | state-manager object built by `0x8015FC90` | inferred |
//! | `+0x244..+0x280` | words | pointers to layout panes | observed |
//! | `+0x284` | word | current focused button, 0..2 | inferred |
//! | `+0x288` | word | previous button, or `-1` | inferred |
//! | `+0x28C` | word | profile/question index, 0..28 | inferred |
//! | `+0x290` | word | animation/layout binding used by `0x800B3B60` | unknown |
//! | `+0x294..+0x29A` | bytes | state-machine flags | observed |
//!
//! The flag bytes have these observed uses:
//!
//! * `+0x295` is cleared when the close animation finishes.
//! * `+0x296` distinguishes the normal open/select path from the short path.
//! * `+0x297` is set by the `state_enter_*` callbacks.
//! * `+0x298` selects `state_poll_hit`'s next descriptor.
//! * `+0x299` forces the close path when non-zero.
//! * `+0x29A` gates the two optional button animations.
//!
//! ## The state registry
//!
//! The list head is `STATE_LIST_HEAD` (`0x80503900`, BSS). A record occupies
//! `0x40` bytes:
//!
//! ```text
//! +0x00  next record             (list link)
//! +0x04  cleanup callback        (always state_cleanup 0x80501FB0)
//! +0x08  descriptor pointer      (record + 0x10)
//! +0x0C  padding
//! +0x10  descriptor: vtable 0x80503850
//! +0x1C..+0x2F  nine descriptor words copied from the seed table
//! ```
//!
//! The seed table at `0x805035D0` contains eight entries of nine words. Each
//! entry is three `{0, -1, callback}` triples. [`register_yes_no_states`]
//! reorders them into the descriptor's three callback slots.
//!
//! ## Dependencies
//!
//! * [`crate::platform`] - big-endian volatile loads/stores and indirect calls.
//! * `main.dol` - the constructors, allocator, NW4R layout helpers and event
//!   helper called by address. They are not part of this REL.
//!
//! No other `game` module is called. The data tables in this REL are referenced
//! by absolute address because they have no Rust owner yet.
//!
//! ## Status
//!
//! All 36 functions in `functions.tsv` are represented: 34 are `translated` and
//! 2 (`0x80501920`, `0x80501950`) are `partial` because their hidden `r12`
//! operand cannot be passed through [`crate::platform::call3`]. No function is a
//! stub. The 12 state callbacks that are referenced by the seed table but
//! missing from the export are listed in `docs/COVERAGE_REL_d_profileNP.md`.
//!
//! ## Glossary
//!
//! * **REL** - the Wii relocatable module format; see `docs/GLOSSARY.md`.
//! * **NW4R / lyt** - Nintendo's layout/animation library used for the dialog.
//! * **pane** - one drawable node in a `lyt` layout. `+0xBB` bit 0 is the
//!   visibility flag this module toggles.
//! * **descriptor** - a `dYesNoWindow_c` state object: name, vtable and three
//!   callback triples.
//! * **synthetic base** - the fixed analysis address chosen for a REL, here
//!   `0x80500000`.

use crate::game::layouts::{LytPane, StateListNode};
pub(crate) use crate::game::bases::interface_call;
pub(crate) use crate::platform::{
    call0, call1, call2, call3, call4, call5, read_i32, read_u8, read_u32, write_u8, write_u32,
};

// ---------------------------------------------------------------------------
// Shared constants
// ---------------------------------------------------------------------------

/// Head of the intrusive state list in BSS (`DAT_80503900`).
///
/// A zero word means "no states registered". The list is only touched by
/// [`register_state_descriptor`] and [`unregister_all_states`].
pub(crate) const STATE_LIST_HEAD: usize = 0x8050_3900;

/// First 0x40-byte state record. The descriptor starts at record `+0x10`.
pub(crate) const STATE_RECORD_BASE: usize = 0x8050_3908;

/// Distance between two state records.
pub(crate) const STATE_RECORD_STRIDE: usize = 0x40;

/// Seed table for the eight descriptors: nine words per state.
///
/// Layout per entry is `{0, -1, callback}` three times. The `-1` is a state ID
/// placeholder; the callback words point at both exported and unexported text
/// addresses.
pub(crate) const STATE_SEED_TABLE: usize = 0x8050_35D0;

/// Distance between two seed entries.
pub(crate) const STATE_SEED_STRIDE: usize = 0x24;

/// Vtable installed in every state descriptor (`DAT_80503850`).
pub(crate) const STATE_DESCRIPTOR_VTABLE: u32 = 0x8050_3850;

/// `main.dol` global that receives the module descriptor table
/// (`_DAT_8042A3B8`). Its consumer is outside this REL.
pub(crate) const PROFILE_DESCRIPTOR_SLOT: usize = 0x8042_A3B8;

/// The descriptor/vtable block at `DAT_80502288` (a run of relocated
/// `main.dol` and cross-REL function pointers).
pub(crate) const PROFILE_DESCRIPTOR_TABLE: u32 = 0x8050_2288;

/// `main.dol` global whose word is passed to the `0x80195380` event helper.
///
/// unknown: the owning subsystem is not identified. `0x80195380` forwards to
/// `0x80195090(manager, manager + 0x8F8, event_id, flag)`, which looks like an
/// event/sound cue but is not proven.
pub(crate) const EVENT_MANAGER: usize = 0x8042_A488;

/// First of two adjacent `main.dol` bytes compared against `7` and `0x17`.
/// inferred: controller/extension identity; the pair only selects one hint
/// layout at profile index `0x14`.
pub(crate) const HINT_VARIANT_A: usize = 0x8031_5B9C;

/// Second hint-variant byte; see [`HINT_VARIANT_A`].
pub(crate) const HINT_VARIANT_B: usize = 0x8031_5B9D;

/// 29-entry table of animation/frame ids indexed by the profile index
/// (`DAT_80502138`).
pub(crate) const PROFILE_ANIM_IDS: usize = 0x8050_2138;

/// 29 x 3 bytes of button-pane visibility flags (`DAT_805021AC`).
///
/// Entry `i` at `i*3` belongs to the three panes at `+0x248`, `+0x24C` and
/// `+0x250`. Observed values are only `0` and `1`.
pub(crate) const PROFILE_PANE_FLAGS: usize = 0x8050_21AC;

/// 29-entry table of the default focused button (`DAT_80502204`).
/// Observed values are `0`, `1` and `2`.
pub(crate) const PROFILE_DEFAULT_BUTTON: usize = 0x8050_2204;

/// Animation binding table used only for profile index `6`
/// (`DAT_80503384`). Its first word is `2`; the following words are text
/// pointers starting with `0x80501100` and `0x805010E4`.
pub(crate) const CONTROLLER_HIT_TABLE: usize = 0x8050_3384;

// ---------------------------------------------------------------------------
// Small helpers shared by several original functions
// ---------------------------------------------------------------------------

/// Sets or clears bit 0 of a pane's flag byte at `+0xBB`.
///
/// This is the read-modify-write pattern repeated in `0x80500C70`,
/// `0x80501050` and `0x80501400`. The mask `0xFE` preserves every other flag
/// bit; bit 0 is the pane visibility/enable bit.
///
/// # Safety
/// `obj + field_offset` must hold a readable pane pointer, and `pane + 0xBB`
/// must be writable.
#[inline]
pub(crate) unsafe fn set_pane_bit0(obj: usize, field_offset: usize, on: bool) {
    let pane = read_u32(obj + field_offset) as usize;
    let pane_view = LytPane::at(pane);
    let flags = pane_view.flags_bb();
    let value = (flags & 0xfe) | u8::from(on);
    pane_view.set_flags_bb(value);
}

/// Changes the dialog state through the state-manager vtable at `obj + 0x208`.
///
/// The manager's vtable slot `+0x18` takes the interface pointer and the
/// descriptor address. Every `state_poll_*` callback uses this exact shape.
///
/// # Safety
/// `obj + 0x208` must be an initialized state-manager interface and
/// `descriptor` must point at a registered state descriptor.
#[inline]
pub(crate) unsafe fn switch_state(obj: usize, descriptor: usize) {
    let vtable = read_u32(obj + 0x208) as usize;
    let change = read_u32(vtable + 0x18) as usize;
    call2(change, (obj + 0x208) as u32, descriptor as u32);
}

// ---------------------------------------------------------------------------
// Boot and module install
// ---------------------------------------------------------------------------

/// REL entry point: queue the state-table initializer and install the module
/// descriptor table.
///
/// The first call receives `&PTR_FUN_80502098`. The word at `0x80502098` is
/// `0x80501980`, so the `main.dol` initializer runner ultimately calls
/// [`register_yes_no_states`]. The second call duplicates
/// `FUN_805001d0` (Ghidra emitted a separate thunk symbol for it).
///
/// # Original
/// - Ghidra: `entry` at `0x805000E0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805000e0_entry.c`
/// - synthetic base: 0x80500000
/// - observed: `func_0x80160a20(&PTR_FUN_80502098); thunk_FUN_805001d0();`
///
/// # Arguments
/// None.
///
/// # Side effects
/// Queues a `main.dol` static-initializer entry and stores
/// `0x80502288` into the global at `0x8042A3B8`.
///
/// # Safety
/// Must run in the REL's initialized image with the `main.dol` allocator and
/// initializer table available.
///
/// # Confidence
/// high - both calls and the table word are observed.
pub unsafe fn entry() {
    // unknown: 0x80160A20 is an initializer-table runner; only the call shape
    // is recovered. 0x80502098 holds 0x80501980 (register_yes_no_states).
    call1(0x8016_0A20, crate::platform::rel(0x8050_2098));
    thunk_install_profile_descriptor();
}

/// Installs the module's descriptor block at `0x80502288` into the
/// `main.dol` global `0x8042A3B8`.
///
/// # Original
/// - Ghidra: `FUN_805001d0` at `0x805001D0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805001d0_FUN_805001d0.c`
/// - synthetic base: 0x80500000
/// - observed: `_DAT_8042a3b8 = &DAT_80502288;`
///
/// # Arguments
/// None.
///
/// # Side effects
/// Writes one word at `0x8042A3B8`. The table is a list of `main.dol` function
/// pointers; its consumer is outside this REL.
///
/// # Safety
/// The `main.dol` global must be writable.
///
/// # Confidence
/// high - one observed store.
pub unsafe fn install_profile_descriptor() {
    write_u32(PROFILE_DESCRIPTOR_SLOT, crate::platform::rel(PROFILE_DESCRIPTOR_TABLE));
}

/// Four-byte branch thunk to [`install_profile_descriptor`].
///
/// Ghidra exported this as `thunk_FUN_805001d0` because the linker emitted a
/// separate symbol for the same body. It is kept as a real entry because
/// [`entry`] calls it.
///
/// # Original
/// - Ghidra: `thunk_FUN_805001d0` at `0x805001F0` (4 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/805001f0_thunk_FUN_805001d0.c`
/// - synthetic base: 0x80500000
///
/// # Side effects
/// Same as [`install_profile_descriptor`].
///
/// # Safety
/// Same as [`install_profile_descriptor`].
///
/// # Confidence
/// high - the C body is identical to the target function.
pub unsafe fn thunk_install_profile_descriptor() {
    install_profile_descriptor();
}

/// Clears the module descriptor block installed by
/// [`install_profile_descriptor`].
///
/// # Original
/// - Ghidra: `FUN_80500200` at `0x80500200` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500200_FUN_80500200.c`
/// - synthetic base: 0x80500000
/// - observed: `_DAT_8042a3b8 = 0;`
///
/// # Arguments
/// None.
///
/// # Side effects
/// Writes zero to `0x8042A3B8`.
///
/// # Safety
/// The `main.dol` global must be writable.
///
/// # Confidence
/// high - one observed store.
pub unsafe fn clear_profile_descriptor() {
    write_u32(PROFILE_DESCRIPTOR_SLOT, 0);
}

// ---------------------------------------------------------------------------
// State / profile table registration
// ---------------------------------------------------------------------------

/// Pushes one state descriptor onto the global intrusive list.
///
/// The record is three words before the descriptor. The function links the
/// record at the head, stores the cleanup callback and a back-pointer to the
/// descriptor, then publishes the new head.
///
/// # Original
/// - Ghidra: `FUN_80500150` at `0x80500150` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500150_FUN_80500150.c`
/// - synthetic base: 0x80500000
/// - observed: `node[0] = DAT_80503900; node[1] = cleanup; node[2] = descriptor;
///   DAT_80503900 = node;`
///
/// # Arguments
/// - `descriptor`: state descriptor object (`record + 0x10`).
/// - `cleanup`: callback invoked by [`unregister_all_states`] with the
///   descriptor and `0xFFFFFFFF` as its delete flag.
/// - `node`: list record to link.
///
/// # Side effects
/// Writes four words: three record fields and the list head.
///
/// # Safety
/// `node..node+0x0C` and `STATE_LIST_HEAD` must be writable, and
/// `descriptor` must outlive the list entry.
///
/// # Confidence
/// high - all four stores are observed.
pub unsafe fn register_state_descriptor(descriptor: usize, cleanup: usize, node: usize) {
    let node_view = StateListNode::at(node);
    node_view.set_next(read_u32(crate::platform::rel(STATE_LIST_HEAD)));
    node_view.set_cleanup(cleanup as u32);
    node_view.set_descriptor(descriptor as u32);
    write_u32(crate::platform::rel(STATE_LIST_HEAD), node as u32);
}

/// Pops every state record and calls its cleanup callback with delete flag
/// `-1`.
///
/// The head is advanced *before* the callback so a callback that unlinks itself
/// cannot corrupt the traversal.
///
/// # Original
/// - Ghidra: `FUN_80500170` at `0x80500170` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_profileNP/export/80500170_FUN_80500170.c`
/// - synthetic base: 0x80500000
/// - observed: `while (DAT_80503900 != 0) { next = *head; head = next;
///   (*head[1])(head[2], 0xFFFFFFFF); }`
///
/// # Arguments
/// None.
///
/// # Side effects
/// Empties the list and calls one cleanup callback per record. With
/// [`state_cleanup`] as the callback and a negative delete flag, the objects are
/// not freed.
///
/// # Safety
/// Every list record must follow the layout written by
/// [`register_state_descriptor`].
///
/// # Confidence
/// high - traversal and callback order are observed.
pub unsafe fn unregister_all_states() {
    while read_u32(crate::platform::rel(STATE_LIST_HEAD)) != 0 {
        let node = read_u32(crate::platform::rel(STATE_LIST_HEAD)) as usize;
        let node_view = StateListNode::at(node);
        let next = node_view.next();
        let cleanup = node_view.cleanup() as usize;
        let descriptor = node_view.descriptor();
        write_u32(crate::platform::rel(STATE_LIST_HEAD), next);
        call2(cleanup, descriptor, 0xffff_ffff);
    }
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::menus::controller_information::*;
#[allow(unused_imports)]
pub use crate::menus::yes_no_window::*;
