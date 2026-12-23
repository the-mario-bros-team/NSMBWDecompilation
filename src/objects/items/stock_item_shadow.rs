//! `dStockItemShadow_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DStockItemShadow};
use crate::game::layouts::{DStockItemShadowBase, LytPane};


/// Constructs a `dStockItem_c` object in place.
///
/// Runs base constructor `0x8006C420`, installs class vtable `0x807E2D58` at
/// `+0x60`, initialises the layout at `+0x70` and clears the byte at `+0x260`.
///
/// # Original
/// `FUN_806449e0`, `0x806449E0`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/806449e0_FUN_806449e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Writes the class vtable, calls `0x800C8950(actor + 0x70)` and clears
/// `+0x260`.
///
/// # Safety
/// `actor` must point to at least `0x261` writable bytes and the base
/// constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dStockItem_c` table and vtable family.
pub unsafe fn d_stock_item_shadow_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807E_2D58));
    abi_call1!(0x800C_8950, actor + 0x70);
    DStockItemShadow::at(actor).set_unk_260(0);
    actor
}


/// Loads and binds the `stockItemShadow` layout for a `dStockItem_c` screen.
///
/// Calls `0x800C8CB0` with `stockItemShadow/stockItemShadow.arc`; when that
/// succeeds it loads `stockItemShadow_00.brlyt` through virtual slot `+0x14` of
/// the vtable word at `+0x78`, stores the returned handle at `+0x208`, and
/// binds the item-rest and button-base panes.
///
/// # Original
/// `FUN_80644b30`, `0x80644B30`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/80644b30_FUN_80644b30.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - constructed `dStockItem_c` object.
///
/// # Returns
/// `true` when the archive loaded, `false` otherwise.
///
/// # Side effects
/// Loads the archive/layout, writes `+0x208`, binds seven `T_itemRest_07`
/// animations with data `0x807C83F8`, and binds the seven
/// `P_buttonBaseS_00` panes into `+0x244`.
///
/// # Safety
/// `actor`, its layout at `+0x70` and the NW4R archive API must be valid.
///
/// # Confidence
/// high - the archive, layout and pane strings are explicit; the NW4R helper
/// names are left as addresses.
pub unsafe fn load_stock_shadow_80644b30(actor: usize) -> bool {
    let loaded = abi_call3!(0x800C_8CB0, actor + 0x70, crate::platform::rel(0x807E_2D14u32), 0);
    if loaded != 0 {
        // observed: vtable word is at +0x78 for the layout object at +0x70.
        let vtable = DStockItemShadow::at(actor).unk_78() as usize;
        let load_layout = platform::read_u32(vtable + 0x14) as usize;
        abi_call3!(load_layout, actor + 0x70, crate::platform::rel(0x807E_2D38u32), 0);
        let handle = abi_call1!(0x8000_7220, actor + 0x70);
        DStockItemShadow::at(actor).set_unk_208(handle);
        // unknown: 0x800C8EB0/0x800C8F20/0x800C8E40 are NW4R layout binders.
        abi_call4!(
            0x800C_8EB0,
            actor + 0x70,
            crate::platform::rel(0x807E_2C18u32),
            actor + 0x20C,
            0xE
        );
        abi_call5!(
            0x800C_8F20,
            actor + 0x70,
            crate::platform::rel(0x807E_2C50u32),
            crate::platform::rel(0x807C_83F8u32),
            2,
            7
        );
        abi_call4!(
            0x800C_8E40,
            actor + 0x70,
            crate::platform::rel(0x807E_2CF8u32),
            actor + 0x244,
            7
        );
    }
    loaded != 0
}

// ---------------------------------------------------------------------------
// `dStockItem_c` member bodies (0x80644C40..0x80644CF0)
//
// The stock-item window registered at `0x806441E0` (eight states, class vtable
// `0x807E2AF8`) keeps its layout at `+0x70`, its interface at `+0x20C`, its
// art pane at `+0x244` and three latches at `+0x260..+0x262`.
// ---------------------------------------------------------------------------

/// Forwards the draw pass once both latches are set, and reports success.
///
/// # Original
/// - Ghidra: `FUN_80644c40` at `0x80644C40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80644c40_FUN_80644c40.c`
///
/// # Arguments
/// * `this` - stock-item window.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// When `+0x260` and `+0x261` are both set, calls [`recolour_stock_items_80644cf0`] and the
/// `+0x78` interface slot `+0x10`.
///
/// # Safety
/// `this` must be a live window and `+0x78` a valid interface vtable.
///
/// # Confidence
/// high - the two guards, the call and the virtual dispatch are literal.
pub unsafe fn draw_stock_shadow_80644c40(this: usize) -> u32 {
    if DStockItemShadow::at(this).unk_260() != 0 && DStockItemShadow::at(this).unk_261() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8064_4CF0u32), || recolour_stock_items_80644cf0(this));
        let vtable = DStockItemShadow::at(this).unk_78() as usize;
        let draw = platform::read_u32(vtable + 0x10) as usize;
        abi_call1!(draw, this + 0x70);
    }
    1
}

/// Recolours the seven item records and rebinds their text.
///
/// # Original
/// - Ghidra: `FUN_80644cf0` at `0x80644CF0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80644cf0_FUN_80644cf0.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; the body reads `+0x262` straight off the incoming `r3`, so `owner`
///   is that argument rather than a thunk result.
///
/// # Arguments
/// * `owner` - the stock window, incoming `r3`; seven records at `+0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the two `0x80827AE8`/`0x80827AF8` colour tables once, then for
/// each of the seven records at `+0x264` toggles the art pane's bit 0 at
/// `+0xBB`, pushes the empty/full colours into the interface at `+0x20C` and
/// `+0x228`, and rebinds the record text through `0x800B3B60` with
/// `0x807E2D54`.
///
/// # Safety
/// `owner` must be a live window; the seven record pointers at `+0x264` and
/// the panes at `+0x244` must be valid.
///
/// # Confidence
/// medium - every index, colour and call is literal; the two colour tables and
/// the record layout are `// inferred:` from their use as
/// selected/unselected variants.
pub unsafe fn recolour_stock_items_80644cf0(owner: usize) {
    if DStockItemShadow::at(owner).unk_262() != 0 {
        DStockItemShadow::at(owner).set_unk_262(0);
        if platform::read_u8(crate::platform::rel(0x8082_7AE0)) == 0 {
            platform::write_u32(crate::platform::rel(0x8082_7AE8), 0xFFFF_FFFF);
            platform::write_u32(crate::platform::rel(0x8082_7AEC), 0xFFFF_FFFF);
            platform::write_u8(crate::platform::rel(0x8082_7AE0), 1);
        }
        if platform::read_u8(crate::platform::rel(0x8082_7AF0)) == 0 {
            platform::write_u8(crate::platform::rel(0x8082_7AF8), 0x46);
            platform::write_u8(crate::platform::rel(0x8082_7AF9), 0x46);
            platform::write_u8(crate::platform::rel(0x8082_7AFA), 0x46);
            platform::write_u8(crate::platform::rel(0x8082_7AFB), 0xFF);
            platform::write_u8(crate::platform::rel(0x8082_7AFC), 0xFF);
            platform::write_u8(crate::platform::rel(0x8082_7AFD), 0xFF);
            platform::write_u8(crate::platform::rel(0x8082_7AFE), 0xFF);
            platform::write_u8(crate::platform::rel(0x8082_7AFF), 0xFF);
            platform::write_u8(crate::platform::rel(0x8082_7AF0), 1);
        }
        for slot in 0..7usize {
            let base = owner + slot * 4;
            let empty = DStockItemShadowBase::at(base as usize).unk_264() == 0;
            let art = DStockItemShadowBase::at(base as usize).unk_244() as usize;
            let flags = LytPane::at(art).flags_bb() & 0xFE;
            LytPane::at(art).set_flags_bb(flags | if empty { 1 } else { 0 });
            let variant = if empty { 0usize } else { 1 };
            let colour = crate::game::layouts::Rel80827AE8Record::at(crate::platform::rel(0x8082_7AE8)).entry(variant);
            let secondary = crate::game::layouts::Rel80827AF8Record::at(crate::platform::rel(0x8082_7AF8)).entry(variant);
            // observed: each interface field holds a pointer to an object whose
            // vtable slot `+0x28` takes (object, slot, value pointer).
            for (field, index, value) in [
                (0x20Cusize, 0u32, colour),
                (0x20C, 2, secondary),
                (0x228, 0, colour),
                (0x228, 2, secondary),
            ] {
                let object = platform::read_u32(base + field) as usize;
                let vtable = platform::read_u32(object) as usize;
                let setter = platform::read_u32(vtable + 0x28) as usize;
                let mut cell = crate::platform::GuestLocal::new( value);
                abi_call3!(setter, object, index, (cell.as_mut_ptr() as *mut u32));
            }
            abi_call4!(
                0x800B_3B60,
                base + DStockItemShadowBase::OFFSET_UNK_264,
                crate::platform::rel(0x807E_2D54u32),
                DStockItemShadowBase::at(base as usize).unk_20c(),
                1
            );
        }
    }
}
