//! `dStockItem_c`: 40 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80641e10Element, ActUnk80642340LayoutVtable, ActUnk80642df0Interface, ActUnk80643260Cursor};
use crate::game::layouts::{ActUnk80641f30, ActUnk80642340, DStockItemC};
use crate::game::bases::*;
use crate::game::layouts::{DStockItem};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DBaseActor, DStockItemBlock, DStockItemDest, DStockItemFirst, DStockItemFlags, DStockItemLatch, DStockItemLink, DStockItemModel, DStockItemObj, DStockItemOutput, DStockItemPointer, DStockItemRecord, DStockItemRoot, DStockItemSecond, DStockItemSource, Unk80429F7C};


/// Constructs a `dStockItem_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807E2660` at
/// `+0x60`, initialises the layout at `+0x74`, builds the NW4R interface group,
/// creates the 4-element array at `+0x32C` and the element at `+0x77C`.
///
/// # Original
/// `FUN_80641d20`, `0x80641D20`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/80641d20_FUN_80641d20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x800C8950`, `0x8015FC90`, `0x802DC9A0` (array builder) and
/// `0x802D7AA0` (element constructor); writes the two interface vtables and
/// clears `+0x8DC`.
///
/// # Safety
/// `actor` must point to a whole allocated object; the array builder and
/// element constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is the one the name table and
/// the `dStockItem_c::StateID_*` descriptors give.
pub unsafe fn d_stock_item_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_2660));
    abi_call1!(0x800C_8950, actor + DStockItem::OFFSET_LAYOUT_CONTEXT);
    platform::write_u32(actor + DStockItem::OFFSET_INTERFACE, crate::platform::rel(0x807E_26E0));
    DStockItem::at(actor).set_unk_210(crate::platform::rel(0x807D_1018));
    DStockItem::at(actor).set_unk_214(crate::platform::rel(0x807E_2710));
    DStockItem::at(actor).set_unk_218(crate::platform::rel(0x807E_2728));
    DStockItem::at(actor).set_self_pointer(actor as u32);
    DStockItem::at(actor).set_unk_220(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DStockItem::OFFSET_INTERFACE_WRAPPER,
        actor + DStockItem::OFFSET_UNK_210,
        actor + DStockItem::OFFSET_UNK_214,
        crate::platform::rel(0x8082_78E8u32)
    );
    platform::write_u32(actor + DStockItem::OFFSET_INTERFACE, crate::platform::rel(0x807E_26B0));
    // unknown: 0x802DC9A0 builds a fixed array of 4 elements of 0x114 bytes.
    abi_call5!(
        0x802D_C9A0,
        actor + DStockItem::OFFSET_ITEM_ELEMENT_ARRAY,
        crate::platform::rel(0x8064_1E10u32),
        crate::platform::rel(0x8064_1E50u32),
        0x114,
        4
    );
    abi_call1!(0x802D_7AA0, actor + DStockItem::OFFSET_ITEM_ELEMENT);
    DStockItem::at(actor).set_window_initialised(0);
    DStockItem::at(actor).set_item_element(crate::platform::rel(0x807E_2740));
    actor
}

// ---------------------------------------------------------------------------
// `dStockItem_c` item window (0x80641E10..0x806437B0)
// ---------------------------------------------------------------------------

/// Constructs one `0x114`-byte element of a `dStockItem_c` inline array.
///
/// The element is a base object plus class vtable `0x807E2740`: the shared
/// element pair `0x80641E10`/`0x80641E50` is installed by the `0x802DC9A0`
/// array builder in [`d_stock_item_c`] (four elements at `+0x32C`) and by the
/// larger item actors at `0x8065BE80`, `0x80683750`, `0x806B6DE0` and
/// `0x8070F270` (one, two, four and twelve elements).
///
/// # Original
/// - Ghidra: `FUN_80641E10` at `0x80641E10` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641e10_FUN_80641e10.c`
///
/// # Arguments
/// * `element` - caller-allocated `0x114`-byte element storage.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Runs the base constructor `0x802D7AA0` and stores the vtable word.
///
/// # Safety
/// `element` must point to `0x114` writable bytes.
///
/// # Confidence
/// high - both stores are literal; Ghidra drops the `this` argument of
/// `0x802D7AA0` exactly as it does in [`d_stock_item_c`], which passes `+0x77C`.
pub unsafe fn construct_item_element(element: usize) -> usize {
    abi_call1!(0x802D_7AA0, element);
    ActUnk80641e10Element::at(element).set_unk_0(crate::platform::rel(0x807E_2740));
    element
}

/// Destroys one `0x114`-byte element of a `dStockItem_c` inline array.
///
/// This is the element destructor handed to the `0x802DC9A0` array builder in
/// [`d_stock_item_c`] and in the four larger item actors listed on
/// [`construct_item_element`].
///
/// # Original
/// - Ghidra: `FUN_80641E50` at `0x80641E50` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641e50_FUN_80641e50.c`
///
/// # Arguments
/// * `element` - element storage; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `element`.
///
/// # Side effects
/// Always runs the base destructor `0x802D7B20(element, 0)` when `element` is
/// non-null, then frees it when `free > 0`. The C folds both into one comma
/// expression, so the base destructor runs even when `free <= 0`.
///
/// # Safety
/// `element` must be null or a live element of this class.
///
/// # Confidence
/// high - the comma expression and both calls are literal.
pub unsafe fn destroy_item_element(element: usize, free: i32) -> usize {
    if element != 0 {
        abi_call2!(0x802D_7B20, element, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, element);
        }
    }
    element
}

/// Releases an item-window helper block without running a base destructor.
///
/// Same free gate as [`destroy_item_element`], but the block has no `0x802D7B20` base
/// destructor; the export shows only the optional `0x802B9280` release. No
/// direct caller survives in the REL, so only the release shape is known.
///
/// # Original
/// - Ghidra: `FUN_80641EF0` at `0x80641EF0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641ef0_FUN_80641ef0.c`
///
/// # Arguments
/// * `block` - helper storage; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `block`.
///
/// # Side effects
/// Frees `block` when `free > 0`.
///
/// # Safety
/// `block` must be null or a live block from this class.
///
/// # Confidence
/// high - the guard and the single call are literal; only the callers and the
/// block layout are unknown.
pub unsafe fn free_block_if_requested(block: usize, free: i32) -> usize {
    if block != 0 && free > 0 {
        abi_call1!(0x802B_9280, block);
    }
    block
}

/// Opens the `stockItem` window once and seeds the seven item slots.
///
/// The body is guarded by the `+0x8DC` "already initialised" byte. It mounts
/// `stockItem/stockItem.arc` through [`create_layout`], then for each of the
/// seven ids in the table at `0x807C8264` (values `0..6`) asks the main.dol
/// manager at `0x80429F7C` whether the player already owns the item, and keeps
/// the answer in the `+0x8B4` word array. It then hides the eight item panes
/// (`+0x280` plus `+0x284..+0x29C`), clears `+0x8A8`, sets the per-player slot
/// words `+0x890..+0x89C` to `4` ("unused"), latches the window state `0xE` and
/// the class byte `+0x80 = 0xF`.
///
/// # Original
/// - Ghidra: `FUN_806420B0` at `0x806420B0` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806420b0_FUN_806420b0.c`
///
/// # Arguments
/// * `this` - live `dStockItem_c` screen.
///
/// # Returns
/// `1` when the window is ready (already initialised or just loaded), `0` when
/// the layout failed to mount.
///
/// # Side effects
/// Mounts the archive/layout, writes the seven owned-item words, the eight pane
/// visibility bytes, the initialisation bytes and the slot words.
///
/// # Safety
/// `this` must be a live screen with the layout context at `+0x74` and a valid
/// main.dol manager pointer at `0x80429F7C`.
///
/// # Confidence
/// medium - every store, the loop bound and the id table are literal; the
/// manager pointer at `0x80429F7C` and the query `0x800BB380` are `// inferred:`
/// from their use (the manager is dereferenced, not used as an address).
pub unsafe fn open_item_window(this: usize) -> u32 {
    if DStockItem::at(this).window_initialised() != 0 {
        return 1;
    }

    let loaded = crate::platform::in_frame(crate::platform::rel(0x8064_2250u32), || create_layout(this));
    if !loaded {
        return 0;
    }

    // observed: 0x80429F7C holds a pointer (the export's `_DAT_` symbol), the
    // `0x800BB380` query takes it as its first argument.
    let manager = platform::read_u32(0x8042_9F7C);
    for index in 0..7 {
        let item = item_id_for_slot(this, index);
        // observed: the callee returns a `char`, so the store keeps the
        // sign-extended value the C casts to `int`.
        let owned = abi_call2!(0x800B_B380, manager, item) as u8 as i8 as i32;
        crate::game::layouts::DStockItem::at(this).set_arr_8b4(index, owned as u32);
    }

    // observed: the export clears the panes in this order - seven icons from
    // `+0x284` up, then the `+0x280` pane.
    for pane in 1..8 {
        let pointer = crate::game::layouts::DStockItem::at(this).arr_280(pane) as usize;
        DStockItemPointer::at(pointer).set_unk_bb(DStockItemPointer::at(pointer).unk_bb() & 0xFE);
    }
    let first = ActUnk80641f30::at(this).unk_280() as usize;
    DStockItemFirst::at(first).set_unk_bb(DStockItemFirst::at(first).unk_bb() & 0xFE);

    DStockItem::at(this).set_confirm_cooldown((0) as i32);
    DStockItem::at(this).set_window_initialised(1);
    DStockItem::at(this).set_window_active(0);
    platform::write_u32(this + DStockItem::OFFSET_PLAYER_SLOT, 4);
    ActUnk80641f30::at(this).set_unk_894(4);
    ActUnk80641f30::at(this).set_unk_898(4);
    ActUnk80641f30::at(this).set_unk_89c(4);
    DStockItem::at(this).set_cached_column((0xE) as i32);
    DStockItem::at(this).set_unk_80(0xF);

    let root = DStockItem::at(this).root_pane() as usize;
    DStockItemRoot::at(root).set_unk_bb(DStockItemRoot::at(root).unk_bb() & 0xFE);
    1
}

/// Returns one entry of the seven-item id table at `0x807C8264`.
///
/// The table holds `0..6`; the ids are passed to the ownership query
/// `0x800BB380` by [`open_item_window`]. The first C argument is unused.
///
/// # Original
/// - Ghidra: `FUN_80642230` at `0x80642230` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642230_FUN_80642230.c`
///
/// # Arguments
/// * `_this` - unused screen pointer kept so the call sites match the export.
/// * `index` - item slot, `0..6`.
///
/// # Returns
/// The item id at `0x807C8264 + index * 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `index` must be below `7`.
///
/// # Confidence
/// high - one table read, table contents verified in the REL image.
pub unsafe fn item_id_for_slot(_this: usize, index: usize) -> u32 {
    crate::game::layouts::Rel807C8264Record::at(crate::platform::rel(0x807C_8264)).entry(index)
}

/// Mounts `stockItem/stockItem.arc` and binds the item-window panes.
///
/// Loads `stockItem_27.brlyt`, the six `stockItem_27_inWindow` animations, the
/// `0x1E`-entry `A00_Window` pane group with the value ladder `0x807C8280`
/// (0, then seven each of 1..4, then 5), the fourteen `N_forUse_1PPos` panes at
/// `+0x24C`, the two `T_titleStock_00` fields with `0x807C82F8` (`0x1E`,
/// `0x2F`) and the twenty-four `P_iconKinoko_00` panes at `+0x284`. The root
/// pane goes to `+0x248`.
///
/// # Original
/// - Ghidra: `FUN_80642250` at `0x80642250` (240 bytes)
/// - Symbol: `dStockItem_c::createLayout()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642250_FUN_80642250.c`
///
/// # Arguments
/// * `this` - live screen; layout context at `+0x74`.
///
/// # Returns
/// `true` when the archive opened, matching the C's `iVar1 != 0`.
///
/// # Side effects
/// Opens and loads layout resources and writes `+0x248..`, `+0x24C..` and
/// `+0x284..`.
///
/// # Safety
/// The NW4R layout manager must be initialised and `this` must be a live
/// screen.
///
/// # Confidence
/// medium - every string, count and store is literal; the roles of the
/// unprototyped layout calls `0x800C8D60`/`0x800C8E40`/`0x800C8F20` are
/// `// inferred:` from the neighbouring loaders in this file.
pub unsafe fn create_layout(this: usize) -> bool {
    // unknown: 0x800C8CB0 mounts an archive; the first argument is the layout
    // context, the second the archive name, the third a load-mode word.
    let loaded = abi_call3!(0x800C_8CB0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_2610u32), 0);
    if loaded != 0 {
        // observed: the layout vtable lives at `+0x7C`, eight bytes past the
        // context, so the receiver stays `this + 0x74`.
        let vtable = DStockItem::at(this).layout_vtable() as usize;
        let load_layout = platform::read_u32(vtable + 0x14) as usize;
        abi_call3!(load_layout, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_2628u32), 0);
        // observed: 0x807E21E0 is the first of six `stockItem_27_inWindow`
        // animation names.
        abi_call3!(0x800C_8FB0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_21E0u32), 6);
        abi_call4!(0x800C_90F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_2278u32), crate::platform::rel(0x807C_8280u32), 0x1E);
        DStockItem::at(this).set_root_pane(abi_call1!(0x8000_7220, this + DStockItem::OFFSET_LAYOUT_CONTEXT));
        abi_call4!(0x800C_8D60, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_23D0u32), this + DStockItem::OFFSET_USE_PANE, 0xE);
        abi_call5!(
            0x800C_8F20,
            this + DStockItem::OFFSET_LAYOUT_CONTEXT,
            crate::platform::rel(0x807E_2428u32),
            crate::platform::rel(0x807C_82F8u32),
            2,
            2
        );
        abi_call4!(0x800C_8E40, this + DStockItem::OFFSET_LAYOUT_CONTEXT, crate::platform::rel(0x807E_25B0u32), this + DStockItem::OFFSET_ICON_PANE, 0x18);
    }
    loaded != 0
}

/// Reports whether any player still has an item window open.
///
/// `0x8006C5C0` is a scene query on the screen; when it reports "no", the result
/// is `0`. Otherwise the body asks `0x800B3B50` for the first free player id
/// (`0xFFFFFFFF` as the excluded value) and turns "id was `0xFFFFFFFF`" into
/// `1` with a leading-zero count shifted right by five. That is the compiler's
/// branch-free `id == -1` test.
///
/// # Original
/// - Ghidra: `FUN_80642340` at `0x80642340` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642340_FUN_80642340.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when no free player id was found, otherwise `0`.
///
/// # Side effects
/// Calls the two main.dol queries `0x8006C5C0` and `0x800B3B50`.
///
/// # Safety
/// Both queries must be initialised (they are main.dol helpers).
///
/// # Confidence
/// medium - the count-leading-zeros trick is literal; the identity of the two
/// queries is `// inferred:` from their call sites in this class.
pub unsafe fn pre_execute_unless_game_stopped_80642340(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    let free_id = abi_call1!(0x800B_3B50, 0xFFFF_FFFF);
    free_id.leading_zeros() >> 5
}

/// Runs one frame of the item window.
///
/// Guarded by both initialisation bytes `+0x8DC`/`+0x8DD`. The body raises the
/// interface slot `+0x10`, recalculates the layout, resets the pane alpha
/// through [`reset_icon_scale_when_anim_done`], draws the layout, and then runs the three hidden
/// helpers: the seven-pane rebuild `0x80642540`, the paired-single draw pass
/// `0x80642D20` and the column transform [`apply_column_transform`].
///
/// # Original
/// - Ghidra: `FUN_80642380` at `0x80642380` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642380_FUN_80642380.c`
///
/// # Arguments
/// * `this` - live `dStockItem_c` screen.
///
/// # Returns
/// `1` unconditionally.
///
/// # Side effects
/// Layout animation/draw calls, an interface transition, and three helper
/// passes that rewrite the item panes.
///
/// # Safety
/// `this` must be a live screen whose layout and interface objects are bound.
///
/// # Confidence
/// medium - the guard, the call order and the fall-through `1` are literal;
/// the interface slot is printed without arguments in the export and the two
/// big helpers are address-only calls.
pub unsafe fn run_item_window_frame(this: usize) -> u32 {
    if DStockItem::at(this).window_initialised() != 0 && DStockItem::at(this).window_active() != 0 {
        // observed: the export prints this interface slot without arguments;
        // vmethod0 still passes the interface receiver, like every other call
        // into `+0x20C` in this class.
        vmethod0(this + DStockItem::OFFSET_INTERFACE, 0x10);
        // unknown: 0x800C9560 recalculates the NW4R layout.
        abi_call1!(0x800C_9560, this + DStockItem::OFFSET_LAYOUT_CONTEXT);
        crate::platform::in_frame(crate::platform::rel(0x8064_2470u32), || reset_icon_scale_when_anim_done(this));
        let layout_vtable = DStockItem::at(this).layout_vtable() as usize;
        let draw = ActUnk80642340LayoutVtable::at(layout_vtable).unk_10() as usize;
        abi_call1!(draw, this + DStockItem::OFFSET_LAYOUT_CONTEXT);
        // unknown: 0x80642540 (1,236 bytes) rebuilds the seven item panes;
        // 0x80642D20 is the paired-single draw pass and stays address-only.
        abi_call1!(crate::platform::rel(0x8064_2540), this);
        abi_call1!(crate::platform::rel(0x8064_2D20), this);
        // address-only: the effect spawn is not reconstructed in this pass.
        abi_call1!(crate::platform::rel(0x8064_2F30), this);
    }
    1
}

/// Resets the selected-icon pane alpha once the window animation has stopped.
///
/// The `+0x8D4` timer word is a one-shot latch: when it is already `0x1E` the
/// body returns immediately. Otherwise, as soon as layout animation
/// named by `+0x8D4` reports "finished", it stores `0x1E`, reads the icon pane at
/// `+0x2A0` and restores its two scale/alpha fields at `+0x44`/`+0x48` to the
/// constant `1.0` (`0x807C8300`) - but only when one of them differs.
///
/// # Original
/// - Ghidra: `FUN_80642470` at `0x80642470` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642470_FUN_80642470.c`
///
/// # Arguments
/// * `this` - live screen; icon pane at `+0x2A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8D4` and the pane floats at `+0x44`/`+0x48`.
///
/// # Safety
/// The pane pointer at `+0x2A0` must be live when the animation has finished.
///
/// # Confidence
/// medium - the guard, the latch value and the float compares are literal;
/// the two field names are `// inferred:` from their use elsewhere in this
/// class.
pub unsafe fn reset_icon_scale_when_anim_done(this: usize) {
    if DStockItem::at(this).anim_latch() == 0x1E {
        return;
    }
    // unknown: 0x800C9610 queries an NW4R layout animation; 0xFFFFFFFF means
    // "any animation" and a zero result means it has finished.
    if abi_call2!(0x800C_9610, this + DStockItem::OFFSET_LAYOUT_CONTEXT, DStockItem::at(this).anim_latch() as u32) != 0 {
        return;
    }

    DStockItem::at(this).set_anim_latch((0x1E) as i32);
    let one = platform::read_f32(crate::platform::rel(0x807C_8300));
    let pane = ActUnk80642340::at(this).unk_2a0() as usize;
    if f32::from_bits(FBase::at(pane).manager().search_node().prev()) != one || f32::from_bits(FBase::at(pane).manager().search_node().next()) != one {
        FBase::at(pane).manager().search_node().set_prev(one.to_bits());
        FBase::at(pane).manager().search_node().set_next(one.to_bits());
    }
}

/// Returns the message id for one item slot of the current player count.
///
/// The table at `0x807C8308` holds four words per row (`0x10` bytes). Row
/// `0` is `0x17, 0x18, 0x18, 0x18` and row `1` is `0x15, 0x16, 0x18, 0x18`;
/// the row is `+0x8B0 - 1`, the number of players that own an item. The
/// `0x18` entries are the empty-slot id.
///
/// # Original
/// - Ghidra: `FUN_80642510` at `0x80642510` (36 bytes)
/// - Symbol: `dStockItem_c::getIconPictureIDforPlayer( int )`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642510_FUN_80642510.c`
///
/// # Arguments
/// * `this` - live screen; player count at `+0x8B0`.
/// * `index` - item slot, `0..3`.
///
/// # Returns
/// The message id word for that cell.
///
/// # Side effects
/// None.
///
/// # Safety
/// `+0x8B0` must be `1..4` and `index` below `4`.
///
/// # Confidence
/// medium - the stride and offset are literal; that the words are message ids
/// is `// inferred:` from the `0x800C9A60` text writers in this class.
pub unsafe fn get_icon_picture_i_dfor_player(this: usize, index: usize) -> u32 {
    let row = DStockItem::at(this).used_slot_count() - 1;
    let address = crate::platform::rel(0x807C_8308u32) as isize + row as isize * 0x10 + index as isize * 4;
    platform::read_u32(address as usize)
}

/// Stores one slot value into the item-window block and marks it dirty.
///
/// The screen's `+0x310` word points at the seven-slot block: byte `+0x262`
/// is its dirty flag and `+0x264 + index * 4` its values.
///
/// # Original
/// - Ghidra: `FUN_80642CC0` at `0x80642CC0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642cc0_FUN_80642cc0.c`
///
/// # Arguments
/// * `this` - live screen; block pointer at `+0x310`.
/// * `value` - slot value, normally an item id from `+0x8B4`.
/// * `index` - slot, `0..6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the dirty byte and one block word.
///
/// # Safety
/// `+0x310` must point to the live block and `index` must be below `7`.
///
/// # Confidence
/// medium - both stores are literal; the block/pane split is `// inferred:`
/// from the two callers [`execute_state_window_open_init`] and `0x80642A20`.
pub unsafe fn set_window_slot_value(this: usize, value: u32, index: usize) {
    let block = DStockItem::at(this).model_block() as usize;
    DStockItemBlock::at(block).set_unk_262(1);
    crate::game::layouts::DStockItemBlock::at(block).set_arr_264(index, value);
}

/// Reopens the item window after the close animation.
///
/// Clears the one-shot timer to `0x1E`, restarts layout animation `0` and marks
/// the window block dirty at `+0x261`.
///
/// # Original
/// - Ghidra: `FUN_80643300` at `0x80643300` (76 bytes)
/// - Symbol: `dStockItem_c::initializeState_WindowOpenInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643300_FUN_80643300.c`
///
/// # Arguments
/// * `this` - live screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8D4`, starts a layout animation and sets the block dirty byte.
///
/// # Safety
/// `+0x310` must point to the live window block.
///
/// # Confidence
/// high - the latch value, the animation index and the dirty store are literal.
pub unsafe fn initialize_state_window_open_init(this: usize) {
    DStockItem::at(this).set_anim_latch((0x1E) as i32);
    abi_call3!(0x800C_93D0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0, 0);
    let block = DStockItem::at(this).model_block() as usize;
    DStockItemBlock::at(block).set_unk_261(1);
}

/// Seeds the window from the four player slots and publishes the first entry.
///
/// For each of the four players the body asks `0x800B4710` whether the slot is
/// in use, records the answer in the `+0x8D8` byte array, and for a used slot
/// re-maps it through the main.dol table `0x80354E60` to reach that player's
/// pane wrapper at `+0x2E4`, setting its two dirty bytes. `+0x8B0` counts the
/// used slots. Every `+0x8B4` item word is then copied into the window block
/// through [`set_window_slot_value`], the interface slot `+0x18` is raised.
///
/// # Original
/// - Ghidra: `FUN_80643350` at `0x80643350` (248 bytes)
/// - Symbol: `dStockItem_c::executeState_WindowOpenInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643350_FUN_80643350.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the screen, so `r3` is the incoming
///   argument rather than a registry getter.
///
/// # Arguments
/// - `screen`: the `dStockItem_c` window, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the byte `+0xAFC` of the manager at `0x80429F7C`, the screen slot/byte arrays, the pane
/// dirty bytes and the window block, then dispatches one state transition.
///
/// # Safety
/// `screen` must be live and the main.dol player table `0x80354E60`
/// initialised.
///
/// # Confidence
/// medium - all stores, the loop bounds and the transition pointer are literal;
/// the identity of the `0x80354E60` table is `// inferred:` from the
/// surrounding class.
pub unsafe fn execute_state_window_open_init(screen: usize) {
    // unknown: 0x800CDC60 returns the text-encoding object; discarded here.
    call0_ret(0x800C_DC60);
    // observed: 0x80429F7C holds a pointer; the export's `_DAT_` name hides it.
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    Unk80429F7C::at(manager).set_unk_afc(1);
    DStockItem::at(screen).set_used_slot_count((0) as i32);

    for player in 0..4 {
        // observed: 0x80354E60 is the main.dol player-index table.
        let slot = platform::read_i32(0x8035_4E60 + player * 4) as isize;
        if abi_call1!(0x800B_4710, player as u32) == 0 {
            platform::write_u8(screen + DStockItem::OFFSET_PLAYER_ACTIVE + player, 0);
        } else {
            platform::write_u8(screen + DStockItem::OFFSET_PLAYER_ACTIVE + player, 1);
            let record = (screen as isize + slot * 4) as usize;
            let pane = DStockItemRecord::at(record).unk_2e4() as usize;
            platform::write_u8(pane + DStockItem::OFFSET_USE_PANE + 0x15, 1);
            platform::write_u8(pane + DStockItem::OFFSET_USE_PANE + 0x1B, 1);
            let count = DStockItem::at(screen).used_slot_count() as u32 + 1;
            DStockItem::at(screen).set_used_slot_count((count) as i32);
        }
    }

    for index in 0..7 {
        let value = crate::game::layouts::DStockItem::at(screen).arr_8b4(index);
        set_window_slot_value(screen, value, index);
    }

    vmethod1(screen + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7928));
}

/// Selects the item slot the current player may use.
///
/// If the player the manager reports at `+0xAF8` currently owns an item, that
/// slot is selected and the "item available" transition is raised. Otherwise
/// the slot word is set to `-1` and the body picks the first slot with a
/// non-zero `+0x8B4` entry: no entry means the "no item" transition at
/// `0x808279A8`, any entry means the success transition at `0x80827968`.
///
/// # Original
/// - Ghidra: `FUN_80643560` at `0x80643560` (388 bytes)
/// - Symbol: `dStockItem_c::executeState_WindowOpenAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643560_FUN_80643560.c`
///
/// # Arguments
/// * `this` - live screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8A0` and dispatches one interface transition.
///
/// # Safety
/// The manager pointer at `0x80429F7C` and the screen must be live.
///
/// # Confidence
/// medium - the manager read, the seven slot probes and both transition
/// pointers are literal; `+0xAF8` is `// inferred:` to be the current player.
pub unsafe fn execute_state_window_open_anime_end_wait(this: usize) {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    if abi_call2!(0x800C_9610, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0xFFFF_FFFF) != 0 {
        return;
    }

    let current = Unk80429F7C::at(manager).unk_af8();
    if current >= 0 && crate::game::layouts::DStockItem::at(this).arr_8b4_i32(current as usize) != 0 {
        DStockItem::at(this).set_selected_column((current as u32) as i32);
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7968));
        return;
    }

    DStockItem::at(this).set_selected_column((0xFFFF_FFFF as u32) as i32);
    // observed: the export spells this as a seven-deep `if` chain that keeps
    // the index of the first owned item; this loop is the same walk and the
    // same `-1` result when no slot is owned.
    let mut selected: i32 = -1;
    for index in 0..7 {
        if crate::game::layouts::DStockItem::at(this).arr_8b4_i32(index) != 0 {
            selected = index as i32;
            break;
        }
    }
    DStockItem::at(this).set_selected_column((selected as u32) as i32);

    if selected < 0 {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79A8));
    } else {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7968));
    }
}

/// Moves the highlight onto the selected slot and starts its idle animation.
///
/// When a previous slot is still recorded at `+0x8A4`, its close animation
/// `+0x16` is started, sound cue `0x78` is played, the `0x8010C780` object is
/// reset, and slot `0` also arms the `0x16` timer. The new slot is then opened
/// with animation `+0x16` and its idle animation `+1`.
///
/// # Original
/// - Ghidra: `FUN_80643710` at `0x80643710` (160 bytes)
/// - Symbol: `dStockItem_c::initializeState_ButtonChangeAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643710_FUN_80643710.c`
///
/// # Arguments
/// * `this` - live screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts three layout animations, plays sound cue `0x78`, resets one
/// main.dol object and may write `+0x8D4`.
///
/// # Safety
/// The layout animation table and the two main.dol objects must be live.
///
/// # Confidence
/// high - every index, call and store is literal.
pub unsafe fn initialize_state_button_change_anime_end_wait(this: usize) {
    let previous = DStockItem::at(this).committed_column();
    if previous >= 0 {
        abi_call3!(0x800C_92F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, (previous + 0x16) as u32, 0);
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x78, 1);
        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
        if previous == 0 {
            DStockItem::at(this).set_anim_latch((0x16) as i32);
        }
    }

    let selected = DStockItem::at(this).selected_column();
    abi_call2!(0x800C_9490, this + DStockItem::OFFSET_LAYOUT_CONTEXT, (selected + 0x16) as u32);
    abi_call3!(0x800C_92F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, (selected + 1) as u32, 0);
}

/// Commits the highlighted slot once the button animation has finished.
///
/// The new slot is copied from `+0x8A0` to `+0x8A4`, then the interface slot
/// `+0x18` is raised with `0x808279A8` or, when the `+0x8DE` byte is set, with
/// `0x808279E8`.
///
/// # Original
/// - Ghidra: `FUN_806437B0` at `0x806437B0` (140 bytes)
/// - Symbol: `dStockItem_c::executeState_ButtonChangeAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806437b0_FUN_806437b0.c`
///
/// # Arguments
/// * `this` - live screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8A4` and dispatches one interface transition.
///
/// # Safety
/// `this` must be a live screen.
///
/// # Confidence
/// high - the animation gate, the copy and both transition pointers are
/// literal.
pub unsafe fn execute_state_button_change_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0xFFFF_FFFF) != 0 {
        return;
    }
    DStockItem::at(this).set_committed_column((DStockItem::at(this).selected_column()) as i32);
    if DStockItem::at(this).succession_flag() == 0 {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79A8));
    } else {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79E8));
    }
}

// ---------------------------------------------------------------------------
// Score-screen member tail (0x80642DF0..0x80643F30)
//
// These bodies belong to the screen whose state table, destructor and
// constructor were recorded in wave 13 as `dStaffCreditScore_c`
// (`0x806415D0`, destructor `0x80641C00`, constructor [`d_stock_item_c`]): layout
// at `+0x70` with its animator at `+0x74`, the interface vtable group at
// `+0x208`/`+0x20C`, the selected column at `+0x8A0`, seven column records at
// `+0x8B4`, a timer at `+0x8A8`, the scroll direction at `+0x314` and four
// per-player marks at `+0x8D8..+0x8DB`. The class attribution stays
// `// inferred:` - no export in this run names the class.
// ---------------------------------------------------------------------------

/// Spawns the `Wm_2d_stockitem` effect at the selected column's item position.
///
/// # Original
/// - Ghidra: `FUN_80642df0` at `0x80642DF0` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642df0_FUN_80642df0.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8A0` is the selected column.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies twelve words of the column's item transform (`source + 0x84..+0xB0`)
/// into a fifteen-word stack block, converts it through `0x800B32E0`, spawns
/// `Wm_2d_stockitem` (`0x807E2650`) at the resulting position with
/// `0x8008FBF0`, and caches the column's table word at `+0x8D0`.
///
/// # Safety
/// `this` must be a live screen and `+0x8A0` must be a column index that
/// resolves through the `0x807C8370` table to a live item record.
///
/// # Confidence
/// medium - every store and call is literal; the matrix field order and the
/// role of the `0x800B32E0` conversion are `// inferred:` from the shape of the
/// block, and the twelve source words are kept in the export's order.
pub unsafe fn spawn_column_effect(this: usize) {
    let column = DStockItem::at(this).selected_column();
    let table = crate::game::layouts::Rel807C8370Record::at(crate::platform::rel(0x807C_8370)).entry(column as usize);
    let source = crate::game::layouts::DStockItem::at(this).arr_24c(table as usize) as usize;
    // observed: the export fills the block at fixed stack slots; the order is
    // preserved verbatim (index 3 is `local_4c`, index 17 is `local_14`).
    let mut block = crate::platform::GuestLocal::new( [0u32; 18]);
    block[3] = DStockItemSource::at(source).unk_90();
    block[4] = DStockItemSource::at(source).unk_a0();
    block[6] = DStockItemSource::at(source).unk_84();
    block[7] = DStockItemSource::at(source).unk_88();
    block[8] = DStockItemSource::at(source).unk_8c();
    block[10] = DStockItemSource::at(source).unk_94();
    block[11] = DStockItemSource::at(source).unk_98();
    block[12] = DStockItemSource::at(source).unk_9c();
    block[14] = DStockItemSource::at(source).unk_a4();
    block[15] = DStockItemSource::at(source).unk_a8();
    block[16] = DStockItemSource::at(source).unk_ac();
    block[17] = DStockItemSource::at(source).unk_b0();
    block[5] = platform::read_u32(crate::platform::rel(0x807C_834C));
    block[9] = block[3];
    block[13] = block[4];
    // unknown: 0x800B32E0 converts the matrix at `&block[3]` into the three-word
    // position at `&block[0]`.
    abi_call2!(
        0x800B_32E0,
        block.as_mut_ptr() as u32,
        block.as_mut_ptr().add(3) as u32
    );
    block[3] = block[0];
    block[4] = block[1];
    block[5] = block[2];
    // unknown: 0x8008FBF0 is the main.dol effect spawner.
    platform::call7(
        0x8008_FBF0,
        0,
        (this + DStockItem::OFFSET_ITEM_ELEMENT) as u32,
        crate::platform::rel(0x807E_2650),
        0,
        block.as_mut_ptr().add(3) as u32,
        0,
        0,
    );
    DStockItem::at(this).set_cached_column((crate::game::layouts::Rel807C8370Record::at(crate::platform::rel(0x807C_8370)).entry_u32(column as usize)) as i32);
}

/// Applies the cached column transform to the screen's item interface.
///
/// # Original
/// - Ghidra: `FUN_80642f30` at `0x80642F30` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642f30_FUN_80642f30.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8D0` is the cached column, `0xE` meaning
///   "nothing selected".
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the same twelve transform words as [`spawn_column_effect`], runs them through
/// `0x800B32E0`, and forwards the result to the item interface at `+0x77C`
/// virtual slot `+0xB0`.
///
/// # Safety
/// `this` must be live and `+0x8D0` must be a valid column or `0xE`.
///
/// # Confidence
/// medium - every store and the virtual dispatch are literal; the block field
/// order is preserved from the export and its meaning is `// inferred:`.
pub unsafe fn apply_column_transform(this: usize) {
    let column = DStockItem::at(this).cached_column();
    if column == 0xE {
        return;
    }
    let source = crate::game::layouts::DStockItem::at(this).arr_24c(column as usize) as usize;
    let mut block = crate::platform::GuestLocal::new( [0u32; 18]);
    block[3] = DStockItemSource::at(source).unk_90();
    block[4] = DStockItemSource::at(source).unk_a0();
    block[6] = DStockItemSource::at(source).unk_84();
    block[7] = DStockItemSource::at(source).unk_88();
    block[8] = DStockItemSource::at(source).unk_8c();
    block[10] = DStockItemSource::at(source).unk_94();
    block[11] = DStockItemSource::at(source).unk_98();
    block[12] = DStockItemSource::at(source).unk_9c();
    block[14] = DStockItemSource::at(source).unk_a4();
    block[15] = DStockItemSource::at(source).unk_a8();
    block[16] = DStockItemSource::at(source).unk_ac();
    block[17] = DStockItemSource::at(source).unk_b0();
    block[5] = platform::read_u32(crate::platform::rel(0x807C_834C));
    block[9] = block[3];
    block[13] = block[4];
    abi_call2!(
        0x800B_32E0,
        block.as_mut_ptr() as u32,
        block.as_mut_ptr().add(3) as u32
    );
    block[3] = block[0];
    block[4] = block[1];
    block[5] = block[2];
    let interface = DStockItem::at(this).item_element() as usize;
    let apply = ActUnk80642df0Interface::at(interface).unk_b0() as usize;
    abi_call4!(
        apply,
        this + DStockItem::OFFSET_ITEM_ELEMENT,
        block.as_mut_ptr().add(3) as u32,
        0,
        0
    );
}

/// Confirms the selected column and plays one of the six "column" sound cues.
///
/// # Original
/// - Ghidra: `FUN_80643040` at `0x80643040` (532 bytes)
/// - Symbol: `dStockItem_c::checkItemSelect()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643040_FUN_80643040.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r25,r3` right after it is the screen, so `r3` is the incoming
///   argument. The epilogue `bl` was also being passed `result`, which is not a
///   call argument at all: the value is simply the routine's `r3` return.
///
/// # Arguments
/// * `owner`: the screen, incoming `r3`; mode word `+0x8A0`, table slot
///   `+0x328`, per-slot flags `+0x8D8`.
///
/// # Returns
/// `1` when a marked player's pad word changed, `0` otherwise.
///
/// # Safety
/// `owner` must be a live screen and `0x8042A488` a live sound object.
///
/// # Confidence
/// medium - the guards, table indices and sound ids are literal; the role of
/// the `0x800FC850` query and of the two `0x80354E70`/`0x80354E80` arrays is
/// `// inferred:` from their use as pad and player status words.
pub unsafe fn check_item_select(owner: usize) -> u32 {
    let mode = DStockItem::at(owner).selected_column() as usize;
    // observed: every query below takes this value (`r27`), not the word read
    // back from `+0x328`.
    let kind = crate::game::layouts::Rel807C838CRecord::at(crate::platform::rel(0x807C_838C)).entry(mode);
    DStockItem::at(owner).set_query_kind(kind);
    let mut result = 0u32;
    if mode == 6 {
        let mut first_player_won = false;
        if platform::read_u8(owner + DStockItem::OFFSET_PLAYER_ACTIVE) != 0 {
            let first = platform::read_i32(0x8035_4E60) as usize;
            if platform::read_i32(0x8035_4E70 + first * 4) == 3 {
                first_player_won = true;
            }
        }
        for slot in 0..4usize {
            let seat = platform::read_i32(0x8035_4E60 + slot * 4) as usize;
            if platform::read_u32(0x8035_4E80 + seat * 4) & 1 == 0
                && platform::read_u8(owner + slot + 0x8D8) != 0
            {
                // unknown: 0x80195380 is the main.dol sound-cue helper.
                abi_call3!(
                    0x8019_5380,
                    platform::read_u32(0x8042_A488),
                    if first_player_won { 0x66E } else { 0x66D },
                    1
                );
                result = 1;
                break;
            }
        }
    } else {
        let mut status = crate::platform::GuestLocal::new( [0u8; 40]);
        for slot in 0..4usize {
            let seat = platform::read_i32(0x8035_4E60 + slot * 4) as usize;
            status[0] = (platform::read_u32(0x8035_4E80 + seat * 4) & 1) as u8;
            let element = platform::read_i32(0x8035_4E70 + seat * 4);
            let mapped = abi_call3!(0x800F_C850, kind, element, status.as_mut_ptr());
            // observed: the index is loaded again after the call (0x80643178).
            if mapped != platform::read_u32(0x8035_4E70 + seat * 4) && platform::read_u8(owner + slot + 0x8D8) != 0 {
                match DStockItem::at(owner).query_kind() {
                    0 | 1 | 3 => abi_call3!(
                        0x8019_5380,
                        platform::read_u32(0x8042_A488),
                        0x669,
                        1
                    ),
                    2 => abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x66A, 1),
                    4 => abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x66B, 1),
                    5 => abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x66C, 1),
                    _ => 0,
                };
                result = 1;
                break;
            }
        }
    }
    result
}

/// Moves the column cursor and confirms or rejects the selection.
///
/// # Original
/// - Ghidra: `FUN_80643880` at `0x80643880` (520 bytes)
/// - Symbol: `dStockItem_c::executeState_ItemSelectWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643880_FUN_80643880.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8A0` is the selected column.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the `0x800B53A0` pause flag, scans the pad word at
/// `0x80429F50 + index * 4 + 4` and, on a change, stores the direction in
/// `+0x314` and calls the truncated cursor scanner `0x80643260`. On confirm it
/// runs [`check_item_select`] and sends `0x80827A68` to the interface at `+0x20C`
/// (a cursor move sends `0x80827968`); the cancel path sends `0x80827A28`.
///
/// # Safety
/// The `0x80429F50` pad table, `0x8042A2C8` driver and `0x8042A488` sound
/// object must be live.
///
/// # Confidence
/// medium - every guard, sound id and dispatch is literal; `0x80643260` is
/// truncated by `halt_baddata` in its own export and stays an address call
/// (`// partial:`), and the pad-word role is `// inferred:`.
pub unsafe fn execute_state_item_select_wait(this: usize) {
    let pad_base = platform::read_u32(0x8042_9F50) as usize;
    let mut cursor = crate::platform::GuestLocal::new( [DStockItem::at(this).selected_column()]);
    let paused = abi_call1!(0x800B_53A0, 0);
    if paused == 0 {
        if cursor[0] < 0 {
            if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900) != 0 {
                abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7B, 1);
            }
        } else {
            let index = platform::read_u32(0x8042_A464) as usize;
            let flags =
                platform::read_u32(platform::read_u32(pad_base + index * 4 + 4) as usize + 0x1C);
            if flags & 8 != 0 {
                DStockItem::at(this).set_scroll_direction((1) as i32);
                // partial: 0x80643260 ends in `halt_baddata`; the scan is kept
                // as an address call.
                abi_call2!(crate::platform::rel(0x8064_3260), this, cursor.as_mut_ptr());
            }
            if flags & 4 != 0 {
                DStockItem::at(this).set_scroll_direction((2) as i32);
                abi_call2!(crate::platform::rel(0x8064_3260), this, cursor.as_mut_ptr());
            }
            if cursor[0] == DStockItem::at(this).selected_column() {
                if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900) != 0 {
                    if crate::platform::in_frame(crate::platform::rel(0x8064_3040u32), || check_item_select(this)) == 0 {
                        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7B, 1);
                    } else {
                        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
                        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x79, 1);
                        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7A68));
                    }
                }
            } else {
                DStockItem::at(this).set_selected_column(cursor[0]);
                vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7968));
            }
        }
    } else {
        abi_call2!(0x8010_C780, platform::read_u32(0x8042_A2C8), 0);
        abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7A28));
    }
}

/// Repeats the previous cursor step while a column slot is still empty.
///
/// # Original
/// - Ghidra: `FUN_80643ac0` at `0x80643AC0` (432 bytes)
/// - Symbol: `dStockItem_c::executeState_SuccessionItemSelectWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643ac0_FUN_80643ac0.c`
///
/// # Arguments
/// * `this` - score screen; `+0x314` is the direction and `+0x8AC` a repeat
///   counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Abandons a held direction when its pad bit clears, otherwise steps the
/// cursor through the `+0x8B4` array with the truncated scanner `0x80643260`
/// and dispatches `0x808279A8` or `0x80827968` to the interface at `+0x20C`.
///
/// # Safety
/// `this` and the `0x80429F50` pad table must be live; the `+0x8B4` array must
/// hold seven words.
///
/// # Confidence
/// medium - the pad masks, counter and dispatches are literal; `0x80643260`
/// stays an address call because its export is truncated (`// partial:`).
pub unsafe fn execute_state_succession_item_select_wait(this: usize) {
    let pad_base = platform::read_u32(0x8042_9F50);
    let flags = || {
        let index = platform::read_u32(0x8042_A464);
        let entry = pad_base.wrapping_add(index << 2).wrapping_add(4);
        let pad = platform::read_u32(entry as usize);
        platform::read_u32(pad.wrapping_add(0x14) as usize)
    };
    if DStockItem::at(this).scroll_direction() == 1 {
        if flags() & 8 == 0 {
            vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79A8));
            DStockItem::at(this).set_succession_flag(0);
            return;
        }
    } else if DStockItem::at(this).scroll_direction() == 2 && flags() & 4 == 0 {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79A8));
        DStockItem::at(this).set_succession_flag(0);
        return;
    }
    if DStockItem::at(this).repeat_counter() == 0 {
        let mut cursor = crate::platform::GuestLocal::at_frame(8, [DStockItem::at(this).selected_column()]);
        if flags() & 8 != 0 {
            DStockItem::at(this).set_scroll_direction((1) as i32);
            abi_call2!(crate::platform::rel(0x8064_3260), this, cursor.as_mut_ptr());
        }
        if flags() & 4 != 0 {
            DStockItem::at(this).set_scroll_direction((2) as i32);
            abi_call2!(crate::platform::rel(0x8064_3260), this, cursor.as_mut_ptr());
        }
        if cursor[0] == DStockItem::at(this).selected_column() {
            vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_79A8));
        } else {
            DStockItem::at(this).set_selected_column(cursor[0]);
            vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7968));
        }
    } else {
        DStockItem::at(this).set_repeat_counter(DStockItem::at(this).repeat_counter().wrapping_sub(1));
    }
}

/// Stops every running column animation and rewinds the animator.
///
/// # Original
/// - Ghidra: `FUN_80643c90` at `0x80643C90` (64 bytes)
/// - Symbol: `dStockItem_c::initializeState_WindowCloseAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643c90_FUN_80643c90.c`
///
/// # Arguments
/// * `this` - score screen; `+0x74` is the layout animator.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500` (stop all) and `0x800C92F0` (start clip `0x1D`) on the
/// animator.
///
/// # Safety
/// `this` must own a live layout animator.
///
/// # Confidence
/// high - both calls and the clip index are literal.
pub unsafe fn initialize_state_window_close_anime_end_wait(this: usize) {
    // unknown: 0x800C9500/0x800C92F0 are the NW4R layout stop/start pair.
    abi_call1!(0x800C_9500, this + DStockItem::OFFSET_LAYOUT_CONTEXT);
    abi_call3!(0x800C_92F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0x1D, 0);
}

/// Runs the closing step once the outgoing column animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80643cd0` at `0x80643CD0` (108 bytes)
/// - Symbol: `dStockItem_c::executeState_WindowCloseAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643cd0_FUN_80643cd0.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8DD` is the close latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610` reports the clip finished, clears the save-block flag at
/// `0x80429F7C + 0xAFC` and `+0x8DD`, then sends `0x808278E8` to the interface
/// at `+0x20C`.
///
/// # Safety
/// `this` must own a live animator and the save block behind `0x80429F7C` must
/// be initialised.
///
/// # Confidence
/// high - the guard, both stores and the dispatch are literal.
pub unsafe fn execute_state_window_close_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0xFFFF_FFFF) == 0 {
        // observed: the C adds the offset to the symbol address directly.
        platform::write_u8(platform::read_u32(0x8042_9F7C) as usize + 0xAFC, 0);
        DStockItem::at(this).set_window_active(0);
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_78E8));
    }
}

/// Rebuilds the item transform, then starts the next column animation.
///
/// # Original
/// - Ghidra: `FUN_80643e50` at `0x80643E50` (72 bytes)
/// - Symbol: `dStockItem_c::initializeState_HitAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643e50_FUN_80643e50.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8A0` is the selected column.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the untranslated table refresher `0x80642A20`, then [`spawn_column_effect`]
/// (the `Wm_2d_stockitem` spawn), and starts clip `selected + 0xF` on the
/// animator at `+0x74`.
///
/// # Safety
/// `this` must be a live screen with an initialised animator.
///
/// # Confidence
/// medium - the three calls and the clip arithmetic are literal; `0x80642A20`
/// is left as an address call because its 660-byte body was not reconstructed
/// in this pass.
pub unsafe fn initialize_state_hit_anime_end_wait(this: usize) {
    // unknown: 0x80642A20 rebuilds the screen's column table.
    platform::call1(crate::platform::rel(0x8064_2A20), this as u32);
    crate::platform::in_frame(crate::platform::rel(0x8064_2DF0u32), || spawn_column_effect(this));
    abi_call3!(0x800C_92F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, DStockItem::at(this).selected_column() + 0xF, 0);
}

/// Runs the item-close step once its animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80643ea0` at `0x80643EA0` (88 bytes)
/// - Symbol: `dStockItem_c::executeState_HitAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643ea0_FUN_80643ea0.c`
///
/// # Arguments
/// * `this` - score screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610` reports the clip finished, sends `0x80827AA8` to the
/// interface at `+0x20C`.
///
/// # Safety
/// `this` must own a live animator and interface object.
///
/// # Confidence
/// high - the guard and the dispatch are literal.
pub unsafe fn execute_state_hit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7AA8));
    }
}

/// Counts down the post-confirmation cooldown and fires its final message.
///
/// # Original
/// - Ghidra: `FUN_80643f30` at `0x80643F30` (208 bytes)
/// - Symbol: `dStockItem_c::executeState_WindowCloseWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643f30_FUN_80643f30.c`
///
/// # Arguments
/// * `this` - score screen; `+0x8A8` is the cooldown word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the four-player slot list is empty a `0x100` press clears the
/// cooldown, otherwise a `0x800` press does; when the cooldown is zero it sends
/// `0x80827A28` to the interface at `+0x20C`, otherwise it decrements `+0x8A8`.
///
/// # Safety
/// `this`, `0x8042A028` and the `0x8042A468` pad manager must be live.
///
/// # Confidence
/// medium - the button masks, the counter and the dispatch are literal; the
/// `+0x8A8` role as a cooldown is `// inferred:` from its decrement.
pub unsafe fn execute_state_window_close_wait(this: usize) {
    let first = platform::read_u32(platform::read_u32(0x8042_A028) as usize + 4) as usize;
    if DStockItemFirst::at(first).unk_10() == 0 {
        if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x100) != 0 {
            DStockItem::at(this).set_confirm_cooldown((0) as i32);
        }
    } else if vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x800) != 0 {
        DStockItem::at(this).set_confirm_cooldown((0) as i32);
    }
    if DStockItem::at(this).confirm_cooldown() == 0 {
        vmethod1(this + DStockItem::OFFSET_INTERFACE, 0x18, crate::platform::rel(0x8082_7A28));
    } else {
        DStockItem::at(this).set_confirm_cooldown(DStockItem::at(this).confirm_cooldown() - 1);
    }
}

// ---------------------------------------------------------------------------
// Deleting-destructor wrappers (0x80641F30..0x80645DB0, 0x8064E6C0)
//
// The compiler instantiates the same two shapes for every class in the file:
// a plain `0x802B9280` release, and a release preceded by the `0x8015F9F0`
// sub-object destructor at `+0x18`. Each returns its first argument so it can
// be used as a destructor expression.
// ---------------------------------------------------------------------------

/// Releases a screen object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80641f30` at `0x80641F30` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641f30_FUN_80641f30.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object whose `+0x18` member is destructible.
///
/// # Confidence
/// high - both guards and both calls are explicit.
pub unsafe fn delete_object_80641f30(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the C also tests `this + 0x18 != 0`, which is dead for a
        // non-null base.
        abi_call2!(0x8015_F9F0, this + FBase::OFFSET_MANAGER + 8, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Releases a screen object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80641f90` at `0x80641F90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641f90_FUN_80641f90.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// Same as [`delete_object_80641f30`].
///
/// # Confidence
/// high - identical body to [`delete_object_80641f30`], only the allocation size differs.
pub unsafe fn destroy_state_mgr_80641f90(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + FBase::OFFSET_MANAGER + 8 != 0 {
            abi_call2!(0x8015_F9F0, this + FBase::OFFSET_MANAGER + 8, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Item menu: takes the positions and scales of its items from the layout panes.
///
/// # Original
/// - Ghidra: `FUN_80642540` at `0x80642540` (1236 bytes)
/// - Symbol: `dStockItem_c::calcPosScale()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642540_FUN_80642540.c`
///
/// # Arguments
/// * `this` - model-stage owner: player flag bytes at `+0x8D8`, source
///   matrix table at `+0x284`, render objects at `+0x2E4`/`+0x2F4`, seven-pane
///   source table at `+0x25C`, link block at `+0x2A0` and the output block at
///   `+0x310`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three position floats and three `0.9` scale floats into every render
/// object, a `26.0` into `+0x25C` for the players, `1.0` into `+0x1FC` for the
/// panes, and copies the seven `+0x44`/`+0x48` link pairs into the `+0x244`
/// block.
///
/// # Safety
/// `this` must be a live owner whose tables and render objects are valid.
///
/// # Confidence
/// high - every store offset, both `0x800B32E0` staging blocks and the
/// `0x80354E60` player table index are literal; the twelve-word matrix shadow
/// copies the export keeps at `r1+0x138`/`r1+0x108` are dead stack traffic and
/// are not reproduced.
pub unsafe fn calc_pos_scale(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_834C));
    let scale = platform::read_f32(crate::platform::rel(0x807C_8348)); // 0.9
    let height = platform::read_f32(crate::platform::rel(0x807C_8350)); // 26.0
    let one = platform::read_f32(crate::platform::rel(0x807C_8300)); // 1.0

    // observed: dead load kept for fidelity - the export reads
    // `*(*(this + (*(this + 0x8B0) - 1) * 4 + 0x24C) + 0x44)` into a local that
    // no later instruction reads.
    let _dead = platform::read_u32(
        platform::read_u32(
            // `addi r0,r4,-1` / `rlwinm r0,r0,2,0,29`: 32-bit arithmetic.
            (this as u32)
                .wrapping_add((DStockItem::at(this).used_slot_count() as u32).wrapping_sub(1) << 2)
                .wrapping_add(0x24C) as usize,
        ) as usize
            + 0x44,
    );

    let mut count = 0usize;
    let mut slot = 0usize;
    while slot < 4 {
        if platform::read_u8(this + slot + 0x8D8) != 0 {
            // observed: the main.dol table 0x80354E60 holds the render-object
            // index; `count` (set slots only) selects the source matrix.
            let table_index = platform::read_u32(0x8035_4E60 + slot * 4) as usize;
            let source_index = abi_call2!(crate::platform::rel(0x8064_2510), this, count) as usize;
            if source_index != 0x18 {
                let source = crate::game::layouts::DStockItem::at(this).arr_284(source_index) as usize;
                let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
                let mut input = crate::platform::GuestLocal::new( [0u32; 3]);
                // observed: the export stages only two matrix words plus a zero
                // height and hands that vector to 0x800B32E0.
                input[0] = DStockItemSource::at(source).unk_90();
                input[1] = DStockItemSource::at(source).unk_a0();
                input[2] = zero.to_bits();
                abi_call2!(
                    0x800B_32E0,
                    position.as_mut_ptr() as u32,
                    input.as_ptr() as u32
                );
                let dest = crate::game::layouts::DStockItem::at(this).arr_2e4(table_index) as usize;
                DStockItemDest::at(dest).set_unk_ac(position[0]);
                DStockItemDest::at(dest).set_unk_b0(position[1]);
                DStockItemDest::at(dest).set_unk_b4(position[2]);
                DStockItemDest::at(dest).set_unk_220(scale.to_bits());
                DStockItemDest::at(dest).set_unk_224(scale.to_bits());
                DStockItemDest::at(dest).set_unk_228(scale.to_bits());
                DStockItemDest::at(dest).set_unk_25c(height.to_bits());
            }
            count += 1;
        }
        slot += 1;
    }

    let mut pane = 0usize;
    while pane < 7 {
        let source = crate::game::layouts::DStockItem::at(this).arr_25c(pane) as usize;
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let mut input = crate::platform::GuestLocal::new( [0u32; 3]);
        input[0] = DStockItemSource::at(source).unk_90();
        input[1] = DStockItemSource::at(source).unk_a0();
        input[2] = zero.to_bits();
        // observed 0x80642710..0x8064272C: both words are read before the call.
        let link = crate::game::layouts::DStockItem::at(this).arr_2a0(pane) as usize;
        let link_x = DStockItemLink::at(link).unk_44();
        let link_y = DStockItemLink::at(link).unk_48();
        abi_call2!(
            0x800B_32E0,
            position.as_mut_ptr() as u32,
            input.as_ptr() as u32
        );
        let dest = crate::game::layouts::DStockItem::at(this).arr_2f4(pane) as usize;
        DStockItemDest::at(dest).set_unk_ac(position[0]);
        DStockItemDest::at(dest).set_unk_b0(position[1]);
        DStockItemDest::at(dest).set_unk_b4(position[2]);
        DStockItemDest::at(dest).set_unk_1f4(link_x);
        DStockItemDest::at(dest).set_unk_1f8(link_y);
        DStockItemDest::at(dest).set_unk_1fc(one.to_bits());
        pane += 1;
    }

    let first = DStockItemC::at(this).unk_278() as usize;
    let second = DStockItemC::at(this).unk_27c() as usize;
    let output = platform::read_u32(DStockItem::at(this).model_block() as usize + 0x208) as usize;
    DStockItemOutput::at(output).set_unk_2c(DStockItemFirst::at(first).unk_90());
    DStockItemOutput::at(output).set_unk_30(DStockItemFirst::at(first).unk_a0());
    DStockItemOutput::at(output).set_unk_34(zero.to_bits());
    DStockItemOutput::at(output).set_unk_44(DStockItemSecond::at(second).unk_84());
    DStockItemOutput::at(output).set_unk_48(DStockItemSecond::at(second).unk_98());

    // observed: the export unrolls this seven-step copy; the stride is four
    // bytes on both sides.
    let mut step = 0usize;
    while step < 7 {
        let source = crate::game::layouts::DStockItem::at(this).arr_2a0(step) as usize;
        let dest =
            platform::read_u32(DStockItem::at(this).model_block() as usize + 0x244 + step * 4)
                as usize;
        DStockItemDest::at(dest).set_unk_44(DStockItemSource::at(source).unk_44());
        DStockItemDest::at(dest).set_unk_48(DStockItemSource::at(source).unk_48());
        step += 1;
    }
}

/// Refreshes the four player models carried by this base actor.
///
/// Mode `6` in `+0x8A0` means "all four active": the per-player claimed flags
/// at `0x80354E80` are set and the model's `+0x40`/`+0x48` virtuals are run.
/// Every other mode asks `0x800FC850` for the current index of each player's
/// object and re-publishes the model only when it changed. Both arms finish with
/// the shared counter decrement at `+0x8B4` and the `+0x204` completion latch.
///
/// # Original
/// - Ghidra: `FUN_80642a20` at `0x80642A20` (660 bytes)
/// - Symbol: `dStockItem_c::calc2DPlayerItemUpdate()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642a20_FUN_80642a20.c`
///
/// # Arguments
/// * `this` - base actor: mode `+0x8A0`, per-player object pointers
///   `+0x2E4 + 4*id`, per-player counters `+0x8B4 + 4*mode`, latch pointers
///   `+0x2F4 + 4*mode`, active byte `+0x8D8 + player`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three `.bss` player tables, the actor's `+0x890` slot, each
/// model's `+0x204` latch, and calls `0x80101110`, `0x800FC850`, `0x80759770`,
/// `0x80642CE0`, `0x800BB330` and `0x80642CC0` as the arms demand.
///
/// # Safety
/// `this` must be a live base actor and the `.bss` player tables must be loaded.
///
/// # Confidence
/// medium - every operand and call is explicit; the three `0x80354E6x/7x/8x`
/// tables are `.bss` and their element meaning is inferred.
pub unsafe fn calc2_d_player_item_update(this: usize) {
    // unknown: three main.dol .bss player tables, four words each, filled at
    // run time: `0x80354E60` = player -> object id, `0x80354E70` = per-player
    // current index, `0x80354E80` = per-player claimed flag.
    const PLAYER_ID: usize = 0x8035_4E60;
    const PLAYER_INDEX: usize = 0x8035_4E70;
    const PLAYER_CLAIMED: usize = 0x8035_4E80;

    let mut wrote_any = false;
    if DStockItem::at(this).selected_column() as u32 == 6 {
        let mut player = 0usize;
        while player < 4 {
            let id = crate::game::layouts::PlayerIdRecord::at(PLAYER_ID).entry(player) as usize;
            if (crate::game::layouts::PlayerClaimedRecord::at(PLAYER_CLAIMED).entry(id) & 1) == 0
                && platform::read_u8(this + player + 0x8D8) != 0
            {
                if !wrote_any {
                    platform::call0(0x8010_1110);
                }
                // observed: the id is loaded again after the call (0x80642A94),
                // the object after each virtual call (0x80642AD8, 0x80642B20).
                let id = crate::game::layouts::PlayerIdRecord::at(PLAYER_ID).entry(player) as usize;
                crate::game::layouts::PlayerClaimedRecord::at(PLAYER_CLAIMED).set_entry(id, 1);
                let obj = crate::game::layouts::DStockItem::at(this).arr_2e4(id) as usize;
                let vec = crate::platform::GuestLocal::new( [
                    DStockItemObj::at(obj).unk_ac(),
                    DStockItemObj::at(obj).unk_b0(),
                    DStockItemObj::at(obj).unk_b4(),
                ]);
                let sub = ptr_at(ptr_at(obj + 0x128) + 4);
                vmethod1(sub, 0x40, obj as u32);
                let obj = crate::game::layouts::DStockItem::at(this).arr_2e4(id) as usize;
                let sub = ptr_at(ptr_at(obj + 0x128) + 4);
                // observed: `r4` is not reloaded before this call, so slot
                // `+0x48` takes no argument.
                vmethod0(sub, 0x48);
                let obj = crate::game::layouts::DStockItem::at(this).arr_2e4(id) as usize;
                crate::game::layouts::DStockItem::at(this).set_arr_890(player, id as u32);
                wrote_any = true;
                abi_call4!(
                    crate::platform::rel(0x8064_2CE0),
                    this,
                    DStockItemObj::at(obj).unk_4() & 0xF,
                    ((vec.as_ptr() as *const [f32; 3])) as u32,
                    player
                );
            }
            player += 1;
        }
    } else {
        let table = DStockItem::at(this).query_kind() as usize;
        let mut player = 0usize;
        while player < 4 {
            let id = crate::game::layouts::PlayerIdRecord::at(PLAYER_ID).entry(player) as usize;
            let offset = id * 4;
            let flag = crate::platform::GuestLocal::new( (platform::read_u32(PLAYER_CLAIMED + offset) & 1) as u8);
            let value = abi_call3!(
                0x800F_C850,
                table,
                platform::read_u32(PLAYER_INDEX + offset),
                ((flag.as_ptr() as *const u8)) as u32
            );
            if value != platform::read_u32(PLAYER_INDEX + offset)
                && platform::read_u8(this + player + 0x8D8) != 0
            {
                platform::write_u32(PLAYER_INDEX + offset, value);
                let obj = platform::read_u32(this + offset + 0x2E4) as usize;
                abi_call2!(
                    crate::platform::rel(0x8075_9770),
                    obj,
                    platform::read_u32(
                        crate::platform::rel(0x807C_8358) + DStockItem::at(this).selected_column() as u32 as usize * 4
                    )
                );
                // observed: loaded again after the call (0x80642BD0).
                let obj = platform::read_u32(this + offset + 0x2E4) as usize;
                let vec = crate::platform::GuestLocal::new( [
                    DStockItemObj::at(obj).unk_ac(),
                    DStockItemObj::at(obj).unk_b0(),
                    DStockItemObj::at(obj).unk_b4(),
                ]);
                crate::game::layouts::DStockItem::at(this).set_arr_890(player, id as u32);
                wrote_any = true;
                abi_call4!(
                    crate::platform::rel(0x8064_2CE0),
                    this,
                    DStockItemObj::at(obj).unk_4() & 0xF,
                    ((vec.as_ptr() as *const [f32; 3])) as u32,
                    player
                );
            }
            player += 1;
        }
    }

    if wrote_any {
        abi_call2!(
            0x800B_B330,
            platform::read_u32(0x8042_9F7C),
            DStockItem::at(this).selected_column() as u32
        );
        let mode = DStockItem::at(this).selected_column() as u32 as usize;
        let counter = crate::game::layouts::DStockItem::at(this).arr_8b4_i32(mode) - 1;
        crate::game::layouts::DStockItem::at(this).set_arr_8b4_i32(mode, counter);
        abi_call3!(crate::platform::rel(0x8064_2CC0), this, counter as u32, mode as u32);
        // observed: the mode is loaded again after the call (0x80642C78).
        let mode = DStockItem::at(this).selected_column() as u32 as usize;
        if crate::game::layouts::DStockItem::at(this).arr_8b4_i32(mode) == 0 {
            let latch = crate::game::layouts::DStockItem::at(this).arr_2f4(mode) as usize;
            DStockItemLatch::at(latch).set_unk_204(1);
        }
    }
}

/// Marks the four pane-contact bytes, clears seven slot flags and the model
/// flag.
///
/// For each of the four bytes at `this+0x8D8..+0x8DB`, a non-zero value selects
/// an index from the main.dol table `0x80354E60` and sets `+0x269` on the pane
/// at `this+0x2E4+4*index`. The seven slot panes at `this+0x2F4` get `+0x209`
/// cleared and `0x807678C0` called with the pane pointer; finally the model at
/// `+0x310` has `+0x261` cleared and `0x8019CC70` gets the singleton.
///
/// # Original
/// - Ghidra: `FUN_80643d40` at `0x80643D40` (268 bytes)
/// - Symbol: `dStockItem_c::finalizeState_WindowCloseAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643d40_FUN_80643d40.c`
///
/// # Arguments
/// * `this` - actor: contact bytes `+0x8D8`, pane arrays `+0x2E4`/`+0x2F4`,
///   model `+0x310`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four pane writes, seven clears plus seven `0x807678C0` calls, one model
/// clear and one `0x8019CC70` call.
///
/// # Safety
/// `this` must be live, the index words in `0x80354E60..0x80354E6C` must be
/// 0..3 and every selected pane pointer must be valid.
///
/// # Confidence
/// high - the four guards, both strides and all stores are literal. Note that
/// `0x807678C0` receives the pane pointer in `r3` even though Ghidra prints no
/// argument.
pub unsafe fn finalize_state_window_close_anime_end_wait(this: usize) {
    let mut index = 0usize;
    while index < 4 {
        if platform::read_u8(this + DStockItem::OFFSET_PLAYER_ACTIVE + index) != 0 {
            let slot = platform::read_u32(0x8035_4E60 + index * 4) as usize;
            let pane = crate::game::layouts::DStockItem::at(this).arr_2e4(slot) as usize;
            platform::write_u8(pane + DStockItem::OFFSET_USE_PANE + 0x1D, 1);
        }
        index += 1;
    }

    let mut slot = 0usize;
    while slot < 7 {
        let pane = crate::game::layouts::DStockItem::at(this).arr_2f4(slot) as usize;
        DStockItem::at(pane).set_unk_209(0);
        // observed: r3 holds the pane pointer; the export shows no parameter.
        abi_call1!(crate::platform::rel(0x8076_78C0), pane);
        slot += 1;
    }

    let model = DStockItem::at(this).model_block() as usize;
    DStockItemModel::at(model).set_unk_261(0);
    abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
}

/// Resets every animation channel of a seven-pane object.
///
/// Clears the channel array at `+0x74`, applies channels `1..=7` with offset
/// `0`, starts channel `0`, sets flag bit `0` of `[+0x248]+0xBB`, resets the
/// seven records at `+0x2F4` (flag `+0x209 = 1`, a `0x807678C0` call, and
/// `+0x204 = ([+0x8B4+4i] == 0)`), then posts cue `4`.
///
/// # Original
/// - Ghidra: `FUN_80643470` at `0x80643470` (228 bytes)
/// - Symbol: `dStockItem_c::initializeState_WindowOpenAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80643470_FUN_80643470.c`
///
/// # Arguments
/// * `this` - screen object: channel array `+0x74`, flag object `+0x248`,
///   records `+0x2F4`, condition array `+0x8B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine channel calls, seven actor calls, one cue post and the flag/record
/// writes.
///
/// # Safety
/// `this` and every pointer it publishes must be live.
///
/// # Confidence
/// high - all 57 words decode, both loops and all five call sites are literal,
/// and the three channel helpers are already translated with this signature.
pub unsafe fn initialize_state_window_open_anime_end_wait(this: usize) {
    // unknown: 0x800C9500 clears and rewinds the animation-channel array.
    abi_call1!(0x800C_9500, this + DStockItem::OFFSET_LAYOUT_CONTEXT);
    // observed: `li r30,1` / `cmpwi r30,7` / `ble` -> channels 1 through 7.
    for i in 1..=7u32 {
        // unknown: 0x800C93D0 applies channel `i` with descriptor offset 0.
        abi_call3!(0x800C_93D0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, i, 0);
    }
    // unknown: 0x800C92F0 starts channel 0.
    abi_call3!(0x800C_92F0, this + DStockItem::OFFSET_LAYOUT_CONTEXT, 0, 0);

    let flags = DStockItem::at(this).root_pane() as usize;
    // observed: `lbz` / `rlwinm ...,0,24,30` / `ori ...,1` / `stb`.
    DStockItemFlags::at(flags).set_unk_bb((DStockItemFlags::at(flags).unk_bb() & 0xFE) | 1);

    for i in 0..7usize {
        let record = crate::game::layouts::DStockItem::at(this).arr_2f4(i) as usize;
        DStockItemRecord::at(record).set_unk_209(1);
        // unknown: 0x807678C0 resets the actor behind one record.
        crate::platform::in_frame(crate::platform::rel(0x8076_78C0u32), || da_wm_item_update_visiblity(record));
        DStockItemRecord::at(record).set_unk_204((crate::game::layouts::DStockItem::at(this).arr_8b4(i) == 0) as u32);
    }

    // unknown: 0x8019CA00([0x8042A4A8], 4) posts cue id 4.
    abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 4);
}

/// Submits each active pane's actor position raised by 26 units.
///
/// For `i` in `0..4` the state word at `+0x890+4i` selects the actor from
/// `+0x2E4+4*state`; state `4` skips the pane. Each active pane object at
/// `+0x32C+0x114*i` receives virtual slot `+0xB0` with the lifted position and
/// two zero arguments.
///
/// # Original
/// - Ghidra: `FUN_80642d20` at `0x80642D20` (204 bytes)
/// - Symbol: `dStockItem_c::calcUseEffects()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642d20_FUN_80642d20.c`
///
/// # Arguments
/// * `this` - pane owner: state array `+0x890`, actor array `+0x2E4`, pane
///   objects `+0x32C` (stride `0x114`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four virtual submissions (`0x807C8350` = `26.0` lift).
///
/// # Safety
/// `this` and every selected actor and pane object must be live.
///
/// # Confidence
/// medium - the loop, the state skip, the actor indirection and the lift are
/// literal; only the contract of vtable slot `0xB0` is unknown.
pub unsafe fn calc_use_effects(this: usize) {
    let lift = platform::read_f32(crate::platform::rel(0x807C_8350)); // observed: 26.0
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);

    for i in 0..4usize {
        let state = crate::game::layouts::DStockItem::at(this).arr_890(i);
        // observed: `cmpi cr0,0,r0,4` + `beq` skips the pane when state == 4.
        if state == 4 {
            continue;
        }

        // observed: the actor array is indexed by the *state* value, not by `i`.
        let actor = crate::game::layouts::DStockItem::at(this).arr_2e4(state as usize) as usize;
        position[0] = DBaseActor::at(actor).pos().x();
        position[1] = DBaseActor::at(actor).pos().y() + lift;
        position[2] = DBaseActor::at(actor).pos().z();

        let pane = this + DStockItem::OFFSET_ITEM_ELEMENT_ARRAY + 0x114 * i;
        // unknown: vmethod(pane, 0xB0)(pane, &[f32; 3], 0, 0) submits a position.
        let submit = ptr_at(ptr_at(pane) + 0xB0);
        abi_call4!(submit, pane, position.as_ptr(), 0, 0);
    }
}

/// Advances one `+4` float by `26.0` and forwards a seven-argument loader call.
///
/// # Original
/// - Ghidra: `FUN_80642ce0` at `0x80642CE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80642ce0_FUN_80642ce0.c`
///
/// # Arguments
/// * `this` - table base for the `0x114`-strided sub-record.
/// * `owner` - forwarded as `r3` to `0x8008FBF0`.
/// * `record` - float record whose `+4` is advanced and then passed as `r7`.
/// * `slot` - index into the `0x114`-strided table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `record + 4`, then calls
/// `0x8008FBF0(owner, this + slot * 0x114 + 0x32C, 0x807E263C, 0, record,
/// 0, 0)`.
///
/// # Safety
/// `record + 4` must be writable and `slot` must stay in range.
///
/// # Confidence
/// high - the `26.0` constant (`0x807C8350`), the `mulli 0x114`, the five
/// register moves and the seven call arguments are raw-byte verified.
pub unsafe fn create_follow_effect_raised_80642ce0(this: usize, owner: u32, record: usize, slot: u32) {
    let value = DStockItemRecord::at(record).unk_4() + 26.0;
    DStockItemRecord::at(record).set_unk_4(value);
    platform::call7(
        0x8008_FBF0,
        owner,
        (this + slot as usize * 0x114 + 0x32C) as u32,
        crate::platform::rel(0x807E_263C),
        0,
        record as u32,
        0,
        0,
    );
}

/// Walks the seven-entry visibility table in one direction and cues `0x7B` on
/// exhaustion.
///
/// When `+0x314` is `1` the index at `*cursor` is stepped down while it stays
/// `>= 0`; otherwise it is stepped up while it stays `< 7`. Every step stores
/// the new index and, while it is still in range, probes the word table at
/// `+0x8B4 + index * 4`; a non-zero entry keeps that index and returns. When the
/// scan runs off the end the index is reloaded from `+0x8A0` and sound
/// `(0x7B, 1)` is queued on the sound manager.
///
/// # Original
/// - Ghidra: `FUN_80643260` at `0x80643260` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80643260_FUN_80643260.c`
///
/// # Arguments
/// * `this` - owner; direction word `+0x314`, table base `+0x8B4`,
///   wrap index `+0x8A0`.
/// * `cursor` - address of the signed index word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `*cursor` once per step and one final time, and queues one sound.
///
/// # Safety
/// `this + 0x8B4` must hold seven readable words and `cursor` must be a live
/// `i32` cell when the index is in range.
///
/// # Confidence
/// high - both loops, the `addic.`-driven `i32`/`u32` split, the `rlwinm` `<<2`
/// stride and the final `lwz r0,0x8a0(r3)` are literal; the terminal
/// `b 0x80195380` is the sound queue already used by `step_point_result_start_cue_806376e0` and
/// `character_change_select_base_execute_state_connect_wait` (Ghidra's `halt_baddata` is only the unmodelled tail call).
pub unsafe fn step_column_cursor(this: usize, cursor: usize) {
    if DStockItem::at(this).scroll_direction() == 1 {
        loop {
            let index = ActUnk80643260Cursor::at(cursor).unk_0();
            if index < 0 {
                break;
            }
            let next = index - 1;
            ActUnk80643260Cursor::at(cursor).set_unk_0(next);
            if next >= 0 && platform::read_u32(this + DStockItem::OFFSET_ITEM_SLOT_WORD + next as usize * 4) != 0 {
                return;
            }
        }
    } else {
        loop {
            let index = ActUnk80643260Cursor::at(cursor).unk_0();
            if index >= 7 {
                break;
            }
            let next = index + 1;
            ActUnk80643260Cursor::at(cursor).set_unk_0(next);
            if next < 7 && platform::read_u32(this + DStockItem::OFFSET_ITEM_SLOT_WORD + next as usize * 4) != 0 {
                return;
            }
        }
    }
    ActUnk80643260Cursor::at(cursor).set_unk_0(DStockItem::at(this).selected_column());
    // observed: the export ends in `b 0x80195380` (sound queue), not a return.
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7B, 1);
}


/// Registers the eight `dStockItem_c` state descriptors.
///
/// The states are `WindowOpenInit`, `WindowOpenAnimeEndWait`,
/// `ButtonChangeAnimeEndWait`, `ItemSelectWait`,
/// `SuccessionItemSelectWait`, `WindowCloseAnimeEndWait`,
/// `HitAnimeEndWait` and `WindowCloseWait`. All use state vtable `0x807E2AF8`
/// and destructor [`destroy_state_descriptor`].
///
/// The body starts with the class registration and configuration block:
/// `0x80600160(0, 0x806448A0, 0x808278B0)` links a class-name node whose
/// callback `0x806448A0` has no exported body, then a one-time guard fills
/// `0x808278C0/C4` and the byte `0x808278D6 = 0x78`.
///
/// # Original
/// `FUN_806441e0`, `0x806441E0`, 1,716 bytes,
/// `work/ghidra/rel-d_basesNP/export/806441e0_FUN_806441e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes configuration words at `0x807E20EC..0x807E2100` and
/// `0x808278BC..0x808278D6`, links one class node, builds eight descriptors at
/// `0x808278E8..0x80827AD4` and pushes eight state nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS objects must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block, vtable and the class node are
/// explicit; only the class callback's body is unavailable.
pub unsafe fn register_item_states() {
    // observed: class-name/configuration prelude.
    platform::write_u32(crate::platform::rel(0x807E_20EC), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807E_20F8), platform::read_u32(crate::platform::rel(0x807C_83C4usize)));
    platform::write_u32(crate::platform::rel(0x807E_20FC), platform::read_u32(crate::platform::rel(0x807C_83C8usize)));
    platform::write_u32(crate::platform::rel(0x807E_2100), platform::read_u32(crate::platform::rel(0x807C_83CCusize)));
    // unknown: 0x806448A0 is the class-name callback; it has no exported body.
    push_registry_node_80600160(0, crate::platform::rel(0x8064_48A0), crate::platform::rel(0x8082_78B0));
    platform::write_u32(crate::platform::rel(0x8082_78BC), platform::read_u32(0x8042_CF84));
    // observed: one-time guard around the stock-item configuration words.
    if platform::read_u8(crate::platform::rel(0x8082_7AD8)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_78C0), platform::read_u32(crate::platform::rel(0x807C_8250usize)));
        platform::write_u32(crate::platform::rel(0x8082_78C4), platform::read_u32(crate::platform::rel(0x807C_8254usize)));
        platform::write_u16(crate::platform::rel(0x8082_78D6), 0x78);
        platform::write_u8(crate::platform::rel(0x8082_7AD8), 1);
    }

    register_state_desc(
        crate::platform::rel(0x8082_78E8),
        crate::platform::rel(0x807E_2998), // dStockItem_c::StateID_WindowOpenInit
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_2878),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_78DC),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7928),
        crate::platform::rel(0x807E_29C0), // dStockItem_c::StateID_WindowOpenAnimeEndWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_289C),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7918),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7968),
        crate::platform::rel(0x807E_29F0), // dStockItem_c::StateID_ButtonChangeAnimeEndWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_28C0),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7958),
    );
    register_state_desc(
        crate::platform::rel(0x8082_79A8),
        crate::platform::rel(0x807E_2A20), // dStockItem_c::StateID_ItemSelectWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_28E4),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7998),
    );
    register_state_desc(
        crate::platform::rel(0x8082_79E8),
        crate::platform::rel(0x807E_2A48), // dStockItem_c::StateID_SuccessionItemSelectWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_2908),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_79D8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7A28),
        crate::platform::rel(0x807E_2A78), // dStockItem_c::StateID_WindowCloseAnimeEndWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_292C),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7A18),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7A68),
        crate::platform::rel(0x807E_2AA8), // dStockItem_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_2950),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7A58),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7AA8),
        crate::platform::rel(0x807E_2AD0), // dStockItem_c::StateID_WindowCloseWait
        crate::platform::rel(0x807E_2AF8),
        crate::platform::rel(0x807E_2974),
        crate::platform::rel(0x8064_48C0),
        crate::platform::rel(0x8082_7A98),
    );
}

/// Destroys one registered `dStockItem_c` state object.
///
/// # Original
/// `FUN_806448c0`, `0x806448C0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806448c0_FUN_806448c0.c`.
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
pub unsafe fn destroy_state_descriptor(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80644180` at `0x80644180` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80644180_FUN_80644180.c`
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
pub unsafe fn dispatch_interface_18_80644180(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806441b0` at `0x806441B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806441b0_FUN_806441b0.c`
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
pub unsafe fn dispatch_interface_0c(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
