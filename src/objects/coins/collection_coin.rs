//! `dCollectionCoin_c`: 31 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DCollectionCoinCSource};
use crate::game::bases::*;
use crate::game::layouts::{DCollectionCoin};
use crate::game::layouts::{DCollectionCoinRecord, DCollectionCoinSlot, DCollectionCoinSource, LytPane, Unk80429F7C};


/// Constructs a `dCharacterChangeSelectContents_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D23F0` at `+0x60`, builds the NW4R layout at `+0xE0`, and builds
/// two helper objects at `+0x278` and `+0x34C` with `0x80006AA0`. The
/// interface group at `+0x420..+0x434` is assembled around context
/// `0x80823030`, then `+0x420` is replaced by the derived interface vtable
/// `0x807D2440`. The bytes `+0xB4C`, `+0xB4F` and `+0xB50` are cleared, as
/// are the words `+0x74..+0xD8`.
///
/// # Original
/// `FUN_806068e0`, `0x806068E0`, 304 bytes,
/// `work/ghidra/rel-d_basesNP/export/806068e0_FUN_806068e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950`, `0x80006AA0` and `0x8015FC90`; writes `+0x60`, `+0x74..+0xD8`, `+0x420..+0x438` and `+0xB4C..+0xB50`.
///
/// # Safety
/// `actor` must point to at least 0xB58 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dCharacterChangeSelectContents_c` table and vtable family.
pub unsafe fn d_collection_coin_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807D_23F0));
    abi_call1!(0x800C_8950, actor + 0xE0);
    // unknown: 0x80006AA0 initialises a small helper/array object.
    abi_call1!(0x8000_6AA0, actor + 0x278);
    abi_call1!(0x8000_6AA0, actor + 0x34C);
    DCollectionCoin::at(actor).set_unk_420(crate::platform::rel(0x807D_2470));
    DCollectionCoin::at(actor).set_unk_424(crate::platform::rel(0x807D_1018));
    DCollectionCoin::at(actor).set_unk_428(crate::platform::rel(0x807D_24A0));
    DCollectionCoin::at(actor).set_unk_42c(crate::platform::rel(0x807D_24B8));
    DCollectionCoin::at(actor).set_unk_430(actor as u32);
    DCollectionCoin::at(actor).set_unk_434(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x438,
        actor + DCollectionCoin::OFFSET_UNK_424,
        actor + DCollectionCoin::OFFSET_UNK_428,
        crate::platform::rel(0x8082_3030u32)
    );
    DCollectionCoin::at(actor).set_unk_b4c(0);
    DCollectionCoin::at(actor).set_unk_420(crate::platform::rel(0x807D_2440));
    DCollectionCoin::at(actor).set_unk_b4f(0);
    DCollectionCoin::at(actor).set_unk_b50(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_actor_link_next(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_actor_link_owner(0);
    DCollectionCoin::at(actor).set_unk_7c(0);
    DCollectionCoin::at(actor).set_unk_80(0);
    DCollectionCoin::at(actor).set_unk_84(0);
    DCollectionCoin::at(actor).set_unk_88(0);
    DCollectionCoin::at(actor).set_unk_8c(0);
    DCollectionCoin::at(actor).set_unk_90(0);
    DCollectionCoin::at(actor).set_unk_94(0);
    DCollectionCoin::at(actor).set_unk_98(0);
    DCollectionCoin::at(actor).set_unk_9c(0);
    DCollectionCoin::at(actor).set_unk_a0(0);
    DCollectionCoin::at(actor).set_unk_a4(0);
    DCollectionCoin::at(actor).set_unk_a8(0);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_x(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_y(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().set_z(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos_change().set_x(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos_change().set_y(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).pos_change().set_z(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(f32::from_bits(0));
    actor
}

// ---------------------------------------------------------------------------
// Wave 86, group 1: the world-collection-coin screen (0x80606EC0..0x80607680)
//
// The screen owns three NW4R layout objects: the main one at `+0xE0` (the
// `worldCollectionCoin_21.brlyt` layout) and two panes at `+0x74`/`+0x78`
// (with the coin bar's own layout at `+0xDC`). The layout loader binds:
//   `+0x45C` animation id, `+0x460` five `N_coinbar_01` pane handles,
//   `+0x474` the two `T_world_00` pane handles,
//   `+0x7C` 24 per-column pane records (four bytes each, indices 0..0x17),
//   `+0xB44` the selected column, `+0xB48` the number of available columns and
//   `+0xB51` nine per-column availability bytes.
// Start with [`load_collection_layout_80606ec0`] (the layout) and [`initialize_state_initial`] (the refresh).
// ---------------------------------------------------------------------------

/// Loads the `worldCollectionCoin_21` layout and binds its panes.
///
/// # Original
/// - Ghidra: `FUN_80606ec0` at `0x80606EC0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606ec0_FUN_80606ec0.c`
///
/// # Arguments
/// * `screen` - the coin-date screen; layout object at `+0xE0`.
///
/// # Returns
/// `true` when the archive/layout load succeeded.
///
/// # Side effects
/// Binds the layout, the in-window animation, the `A00_Window` pane animation,
/// the `N_coinbar_01` handle array (`+0x460`, five entries), the
/// `T_titleCoin_00` text and the `T_world_00` handles (`+0x474`, two entries),
/// and caches the current animation id at `+0x45C`.
///
/// # Safety
/// `screen` must be a live screen whose layout object at `+0xE0` is writable.
///
/// # Confidence
/// high - every call, pane name and offset is literal in the export.
pub unsafe fn load_collection_layout_80606ec0(screen: usize) -> bool {
    // observed: 0x800C8CB0 mounts an archive; the name is the
    // "worldCollectionCoin_worldCollect" string at 0x807D23A0.
    let loaded = abi_call3!(0x800C_8CB0, screen + 0xE0, crate::platform::rel(0x807D_23A0u32), 0);
    if loaded != 0 {
        // observed: the layout vtable lives at +0xE8 while `this` is +0xE0.
        let function = ptr_at(ptr_at(screen + 0xE8) + 0x14);
        abi_call3!(function, screen + 0xE0, crate::platform::rel(0x807D_23CCu32), 0); // "worldCollectionCoin_21.brlyt"

        // unknown: 0x800C8FB0 binds an animation; 4 is its pane count.
        abi_call3!(0x800C_8FB0, screen + 0xE0, crate::platform::rel(0x807D_22B0u32), 4);
        // unknown: 0x800C90F0 binds an animation to a pane; 6 is its pane count.
        abi_call4!(0x800C_90F0, screen + 0xE0, crate::platform::rel(0x807D_22E8u32), crate::platform::rel(0x807C_66F8u32), 6);

        // unknown: 0x80007220 reads the current animation id.
        let animation = abi_call1!(0x8000_7220, screen + 0xE0);
        DCollectionCoin::at(screen).set_unk_45c(animation);

        // observed: five "N_coinbar_01" pane handles are written to +0x460.
        abi_call4!(0x800C_8D60, screen + 0xE0, crate::platform::rel(0x807D_2348u32), screen + 0x460, 5);
        // observed: "T_titleCoin_00" text pane, 2 columns by 2 rows.
        abi_call5!(0x800C_8F20, screen + 0xE0, crate::platform::rel(0x807D_2378u32), crate::platform::rel(0x807C_6710u32), 2, 2);
        // observed: two "T_world_00" pane handles are written to +0x474.
        abi_call4!(0x800C_8EB0, screen + 0xE0, crate::platform::rel(0x807D_2398u32), screen + DCollectionCoin::OFFSET_UNK_474, 2);
    }
    loaded != 0
}

/// Reports whether the follow-up query returned an empty result.
///
/// # Original
/// - Ghidra: `FUN_80606fb0` at `0x80606FB0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606fb0_FUN_80606fb0.c`
///
/// # Arguments
/// * none.
///
/// # Returns
/// `1` when `0x800B3B50(-1)` yields zero (the compiler spells this as
/// `countLeadingZeros(value) >> 5`), otherwise `0`; also `0` when the first
/// query `0x8006C5C0` returns zero.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The two callees must be callable with these arguments.
///
/// # Confidence
/// medium - the leading-zero test is literal; the meaning of the two callees is
/// `// unknown:`, so the business rule behind the query stays unproven.
pub unsafe fn pre_execute_unless_game_stopped_80606fb0(this: u32) -> u32 {
    if crate::platform::call1(0x8006_C5C0, this) == 0 {
        return 0;
    }
    let value = abi_call1!(0x800B_3B50, 0xFFFF_FFFF);
    value.leading_zeros() >> 5
}

/// Releases and rebuilds the screen's panes when both visibility gates are set.
///
/// # Original
/// - Ghidra: `FUN_80606ff0` at `0x80606FF0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606ff0_FUN_80606ff0.c`
///
/// # Arguments
/// * `screen` - the coin-date screen; gates at `+0xB4C` and `+0xB4D`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls the `+0x420` sub-object's slot `0x10`, resets the `+0xE0` layout
/// (`0x800C9560`), calls the layout's own slot `0x10` with `this = +0xE0`, and
/// re-runs the pane placement [`copy_coin_bar_panes_80607120`].
///
/// # Safety
/// `screen` and both sub-objects must be live.
///
/// # Confidence
/// medium - the gates and calls are literal; the `this` argument of the
/// `+0x420` virtual call is dropped by the decompiler and `// inferred:` as the
/// sub-object itself, matching the `+0x208` pattern used by the menu screens.
pub unsafe fn execute_collection_coin_screen_80606ff0(screen: usize) -> u32 {
    if DCollectionCoin::at(screen).unk_b4c() != 0 && DCollectionCoin::at(screen).unk_b4d() != 0 {
        vmethod0(screen + DCollectionCoin::OFFSET_UNK_420, 0x10);
        abi_call1!(0x800C_9560, screen + 0xE0);
        abi_call1!(ptr_at(ptr_at(screen + 0xE8) + 0x10), (screen + 0xE0) as u32);
        crate::platform::in_frame(crate::platform::rel(0x8060_7120u32), || copy_coin_bar_panes_80607120(screen));
    }
    1
}

/// Reports whether the screen's two secondary layouts are ready.
///
/// # Original
/// - Ghidra: `FUN_806070c0` at `0x806070C0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806070c0_FUN_806070c0.c`
///
/// # Arguments
/// * `screen` - the coin-date screen.
///
/// # Returns
/// `0` while `+0x278` or `+0x34C` reports "not ready", otherwise the result of
/// the layout query `0x800C9930` on `+0xE0`.
///
/// # Side effects
/// Reads only; `0x800C9930` may query the target runtime.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the two zero tests and the final call are literal.
pub unsafe fn delete_collection_layouts_806070c0(screen: usize) -> u32 {
    if abi_call1!(0x8000_6BF0, screen + 0x278) == 0 {
        return 0;
    }
    if abi_call1!(0x8000_6BF0, screen + 0x34C) == 0 {
        return 0;
    }
    abi_call1!(0x800C_9930, screen + 0xE0)
}

/// Copies the coin-bar matrices and visibility of three pane records.
///
/// # Original
/// - Ghidra: `FUN_80607120` at `0x80607120` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607120_FUN_80607120.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r30,r3` right after it is the screen object, so the address is
///   the incoming `r3`.
///
/// # Arguments
/// * `screen` - the coin-date screen, incoming `r3`; the three source records
///   sit at `+0x460`/`+0x464` and `+0x470`, the panes through `+0x74`/`+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For the two records at `+0x460`/`+0x464` it writes the model matrix
/// (`+0x2C`, `+0x30`, `+0x34`, `+0x44`, `+0x48`) of the pane found through
/// `+0x74`/`+0x78` at `+0x238`, then does the same once more for `+0x470`
/// through `+0xDC` at `+0x244`, and finally copies the `+0xB8` visibility byte
/// of the `+0x46C` record into each destination pane.
///
/// # Safety
/// The screen, its six pane records and all three layouts must be live.
///
/// # Confidence
/// medium - every load and store is literal; the matrix field roles are
/// `// inferred:` from the identical writer in `80608df0_FUN_80608df0.c`.
pub unsafe fn copy_coin_bar_panes_80607120(screen: usize) {
    let height = platform::read_u32(crate::platform::rel(0x807C_6718));
    let visible = platform::read_u8(ptr_at(screen + 0x46C) + 0xB8);

    for index in 0..2 {
        let row = screen + index * 4;
        let source = ptr_at(row + 0x460);
        let target = ptr_at(ptr_at(row + 0x74) + 0x238);
        LytPane::at(target).translate().set_x(f32::from_bits(LytPane::at(source as usize).unk_90()));
        LytPane::at(target).translate().set_y(f32::from_bits(LytPane::at(source as usize).unk_a0()));
        LytPane::at(target).translate().set_z(f32::from_bits(height));
        LytPane::at(target).scale().set_x(f32::from_bits(LytPane::at(source as usize).unk_84()));
        LytPane::at(target).scale().set_y(f32::from_bits(LytPane::at(source as usize).unk_98()));
        platform::write_u8(ptr_at(ptr_at(row + 0x74) + 0x23C) + 0xB8, visible);
    }

    let source = ptr_at(screen + 0x470);
    let target = ptr_at(ptr_at(screen + 0xDC) + 0x244);
    LytPane::at(target).translate().set_x(f32::from_bits(LytPane::at(source as usize).unk_90()));
    LytPane::at(target).translate().set_y(f32::from_bits(LytPane::at(source as usize).unk_a0()));
    LytPane::at(target).translate().set_z(f32::from_bits(height));
    LytPane::at(target).scale().set_x(f32::from_bits(LytPane::at(source as usize).unk_84()));
    LytPane::at(target).scale().set_y(f32::from_bits(LytPane::at(source as usize).unk_98()));
    platform::write_u8(ptr_at(ptr_at(screen + 0xDC) + 0x250) + 0xB8, visible);
}

/// Marks the nine coin columns that the save file has unlocked.
///
/// # Original
/// - Ghidra: `FUN_806072e0` at `0x806072E0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806072e0_FUN_806072e0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` right after it is the screen object, so the address is
///   the incoming `r3`.
///
/// # Arguments
/// * `screen` - the coin-date screen, incoming `r3`; the counter is `+0xB48`
///   and the nine unlock bytes start at `+0xB51`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0xB48`, then for each of the nine columns writes `+0xB51 + i` from
/// the save query `0x800CE350(save, i, 1)` and counts the hits in `+0xB48`.
///
/// # Safety
/// The screen must be live and the save handle at `0x8042A040` valid.
///
/// # Confidence
/// high - the loop bound, the byte offsets and the counter are literal.
pub unsafe fn mark_flagged_worlds_806072e0(screen: usize) {
    let save = abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFF
    );
    DCollectionCoin::at(screen).set_unk_b48(0);
    for index in 0..9 {
        if abi_call3!(0x800C_E350, save, index, 1) as u8 != 0 {
            platform::write_u8(screen + index + 0xB51, 1);
            let count = DCollectionCoin::at(screen).unk_b48();
            DCollectionCoin::at(screen).set_unk_b48(count + 1);
        } else {
            platform::write_u8(screen + index + 0xB51, 0);
        }
    }
}

/// Selects the previous unlocked coin column.
///
/// # Original
/// - Ghidra: `FUN_80607380` at `0x80607380` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607380_FUN_80607380.c`
///
/// # Arguments
/// * `screen` - the coin-date screen; cursor at `+0xB44`.
///
/// # Returns
/// Nothing; the cursor is left alone when there is no earlier unlocked column.
///
/// # Side effects
/// Decrements `+0xB44` past locked columns, restarts animations `1` and `2`,
/// clears `+0xB4E`, sets `+0xB3C` and `+0xB40` to `1` and dispatches the
/// `0x80823130` descriptor through the `+0x420` sub-object.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the scan, the animation slots and the descriptor are literal.
pub unsafe fn select_prev_coin_column_80607380(screen: usize) {
    let mut index = DCollectionCoin::at(screen).unk_b44();
    loop {
        index -= 1;
        if index < 0 {
            break;
        }
        if platform::read_u8(screen + index as usize + 0xB51) != 0 {
            break;
        }
    }
    if index < 0 {
        return;
    }
    DCollectionCoin::at(screen).set_unk_b44(index);
    abi_call3!(0x800C_92F0, screen + 0xE0, 1, 0);
    abi_call3!(0x800C_92F0, screen + 0xE0, 2, 0);
    DCollectionCoin::at(screen).set_unk_b4e(0);
    DCollectionCoin::at(screen).set_unk_b3c(1);
    DCollectionCoin::at(screen).set_unk_b40(1);
    vmethod1(screen + DCollectionCoin::OFFSET_UNK_420, 0x18, crate::platform::rel(0x8082_3130));
}

/// Selects the next unlocked coin column.
///
/// # Original
/// - Ghidra: `FUN_80607430` at `0x80607430` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607430_FUN_80607430.c`
///
/// # Arguments
/// * `screen` - the coin-date screen; cursor at `+0xB44`.
///
/// # Returns
/// Nothing; the cursor is left alone when there is no later unlocked column.
///
/// # Side effects
/// Increments `+0xB44` past locked columns (up to nine), restarts animations
/// `3` and `4`, sets `+0xB4E`, `+0xB3C` and `+0xB40` and dispatches the
/// `0x80823130` descriptor.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the scan and the four stores are literal.
pub unsafe fn select_next_flagged_world_80607430(screen: usize) {
    let mut index = DCollectionCoin::at(screen).unk_b44();
    loop {
        index += 1;
        if index > 8 {
            break;
        }
        if platform::read_u8(screen + index as usize + 0xB51) != 0 {
            break;
        }
    }
    if index >= 9 {
        return;
    }
    DCollectionCoin::at(screen).set_unk_b44(index);
    abi_call3!(0x800C_92F0, screen + 0xE0, 3, 0);
    abi_call3!(0x800C_92F0, screen + 0xE0, 4, 0);
    DCollectionCoin::at(screen).set_unk_b4e(1);
    DCollectionCoin::at(screen).set_unk_b3c(2);
    DCollectionCoin::at(screen).set_unk_b40(2);
    vmethod1(screen + DCollectionCoin::OFFSET_UNK_420, 0x18, crate::platform::rel(0x8082_3130));
}

/// Starts the coin-bar open animation on both `T_world_00` panes.
///
/// # Original
/// - Ghidra: `FUN_806074e0` at `0x806074E0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806074e0_FUN_806074e0.c`
///
/// # Arguments
/// * `screen` - the coin-date screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Publishes the cursor (`+0xB44 + 1`), the `+0x468` word and the `+0x110`
/// frame pointer into the open-animation manager at `0x80429F7C` and starts
/// both `+0x474` pane animations with `0x800C9A60`.
///
/// # Safety
/// `screen` and the manager pointer at `0x80429F7C` must be live.
///
/// # Confidence
/// medium - the stores are literal; the manager field roles are `// inferred:`
/// from [`set_world_pane_message_80607590`], and `0x800C9A60`'s meaning is `// unknown:`.
pub unsafe fn start_coin_bar_open_806074e0(screen: usize) {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let animation = call0_ret(0x800C_DC60);
    let index = DCollectionCoin::at(screen).unk_b44();
    Unk80429F7C::at(manager).set_unk_3c8(0);
    Unk80429F7C::at(manager).set_unk_3b4((index + 1) as u32);
    Unk80429F7C::at(manager).set_unk_3dc(DCollectionCoin::at(screen).unk_468());
    Unk80429F7C::at(manager).set_unk_3e0((screen + 0x110) as u32);
    abi_call5!(
        0x800C_9A60,
        DCollectionCoin::at(screen).unk_474(),
        animation,
        2,
        0x3C,
        0
    );
    abi_call5!(
        0x800C_9A60,
        DCollectionCoin::at(screen).unk_478(),
        animation,
        2,
        0x3C,
        0
    );
}

/// Starts the open animation of one `T_world_00` pane.
///
/// # Original
/// - Ghidra: `FUN_80607590` at `0x80607590` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607590_FUN_80607590.c`
///
/// # Arguments
/// * `screen` - the coin-date screen.
/// * `slot` - which of the two `+0x474` pane handles to animate.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Republishes the cursor, the `+0x468` word and the `+0x110` frame pointer,
/// then starts the selected pane animation.
///
/// # Safety
/// `screen` and the manager at `0x80429F7C` must be live; `slot` must be 0 or 1.
///
/// # Confidence
/// medium - identical to [`start_coin_bar_open_806074e0`] apart from the indexed handle.
pub unsafe fn set_world_pane_message_80607590(screen: usize, slot: usize) {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let animation = call0_ret(0x800C_DC60);
    Unk80429F7C::at(manager).set_unk_3b4((DCollectionCoin::at(screen).unk_b44() + 1) as u32);
    Unk80429F7C::at(manager).set_unk_3dc(DCollectionCoin::at(screen).unk_468());
    Unk80429F7C::at(manager).set_unk_3e0((screen + 0x110) as u32);
    abi_call5!(
        0x800C_9A60,
        crate::game::layouts::DCollectionCoin::at(screen).arr_474(slot),
        animation,
        2,
        0x3C,
        0
    );
}

/// Positions one column's pane record and makes it visible.
///
/// # Original
/// - Ghidra: `FUN_80607620` at `0x80607620` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607620_FUN_80607620.c`
///
/// # Arguments
/// * `screen` - the coin-date screen.
/// * `slot` - pane-record index at `+0x7C` (0..0x17).
/// * `row` - selected column, addressing the `0xC0`-stride block.
/// * `column` - column inside that block, `0x10` bytes apart.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the record's `+0x289`/`+0x28B` flags, clears `+0x28A` and copies three
/// words from `+0x47C` into `+0x27C..+0x284`.
///
/// # Safety
/// `screen` must be live and `slot`/`row`/`column` in range.
///
/// # Confidence
/// medium - the stores are literal; the `row`/`column` addressing is
/// `// inferred:` from the `0xC0`/`0x10` strides of the caller's tables.
pub unsafe fn position_coin_column_80607620(screen: usize, slot: usize, row: usize, column: usize) {
    let record = ptr_at(screen + slot * 4 + 0x7C);
    DCollectionCoinRecord::at(record as usize).set_unk_289(1);
    DCollectionCoinRecord::at(record as usize).set_unk_28b(1);
    DCollectionCoinRecord::at(record as usize).set_unk_28a(0);
    let source = screen + row * 0xC0 + column * 0x10;
    DCollectionCoinRecord::at(record as usize).set_unk_27c(DCollectionCoinSource::at(source as usize).unk_47c());
    DCollectionCoinRecord::at(record as usize).set_unk_280(DCollectionCoinSource::at(source as usize).unk_480());
    DCollectionCoinRecord::at(record as usize).set_unk_284(DCollectionCoinSource::at(source as usize).unk_484());
}

/// Refreshes all 24 coin-column pane records from the selected column.
///
/// # Original
/// - Ghidra: `FUN_80607680` at `0x80607680` (192 bytes)
/// - Symbol: `dCollectionCoin_c::initializeState_Initial()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607680_FUN_80607680.c`
///
/// # Arguments
/// * `screen` - the coin-date screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Restarts animations `1`, `2` and `0`, sets the `+0x45C` pane's `+0xBB` bit
/// 0, sets `+0x271` on both inner layouts, and fills the 24 records through
/// [`position_coin_column_80607620`] with the current column from `+0xB44`.
///
/// # Safety
/// `screen` and its layouts must be live.
///
/// # Confidence
/// high - the 12-iteration loop and both index forms are literal.
pub unsafe fn initialize_state_initial(screen: usize) {
    abi_call3!(0x800C_93D0, screen + 0xE0, 1, 0);
    abi_call3!(0x800C_93D0, screen + 0xE0, 2, 0);
    abi_call3!(0x800C_93D0, screen + 0xE0, 0, 0);

    let handle = ptr_at(screen + DCollectionCoin::OFFSET_UNK_45C);
    let flags = LytPane::at(handle as usize).flags_bb();
    LytPane::at(handle as usize).set_flags_bb((flags & 0xFE) | 1);
    platform::write_u8(ptr_at(screen + 0x74) + 0x271, 1);
    platform::write_u8(ptr_at(screen + 0x78) + 0x271, 1);

    let row = DCollectionCoin::at(screen).unk_b44() as u32 as usize;
    for column in 0..0xC {
        position_coin_column_80607620(screen, column, row, column);
        position_coin_column_80607620(screen, column + 0xC, row, column);
    }
}

// ---------------------------------------------------------------------------
// Wave 116, group 3: `dDateFile_c` coin-date bodies (0x80607740..0x80608090)
//
// These ten bodies continue the coin-date screen whose per-column cursor and
// pane-refresh helpers were translated in wave 63. The screen owns two inner
// layouts at `+0x74`/`+0x78`, the twelve-byte pane-handle array at `+0x7C`, the
// second pane array at `+0xDC`, the primary layout at `+0xE0`, the interface at
// `+0x420`, the nine-word unlock table at `+0x47C` (stride `0x10`, nine
// players by twelve characters), the selected column at `+0xB44`, the
// unlocked-column bytes at `+0xB51..+0xB59`, the saved row order at `+0x7C`
// (copied into both layouts) and the transition words at `+0xB3C`/`+0xB40`.
// Start with [`execute_state_initial`] (the table build) and [`execute_state_on_stage_setup_80607a50`] (the pane
// refresh).
// ---------------------------------------------------------------------------

/// Builds the 9x12 unlock table and copies the saved row order into both
/// layouts.
///
/// # Original
/// - Ghidra: `FUN_80607740` at `0x80607740` (504 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_Initial()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607740_FUN_80607740.c`
/// - Removed: the modelled `_savegpr_21` prologue call (`0x802DCD5C`) and the
///   `_restgpr_21` epilogue call (`0x802DCDA8`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the screen, so `r3` is the incoming
///   argument rather than a getter result.
///
/// # Arguments
/// - `screen`: the coin-date screen, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of nine players and twelve characters it writes the player index
/// (`+0x47C`), the character id (`+0x480`) and either `-1` or a three-bit
/// unlock mask (`+0x484`) from `0x800CE210`. It then copies the twenty-four
/// saved words at `+0x7C` into the two layouts at `+0x74`/`+0x78` as twelve
/// words each, and queues `0x80823070`.
///
/// # Safety
/// The screen, the save handle at `0x8042A040`, the character query and the two
/// layouts must be live.
///
/// # Confidence
/// medium - the loops, strides and calls are literal; the table/field roles are
/// `// inferred:` from the colocated refresh helpers.
pub unsafe fn execute_state_initial(screen: usize) {
    let save = abi_call2!(
        0x800E_0380,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFF
    );

    for player in 0..9usize {
        for column in 0..12usize {
            let record = screen + player * 0xC0 + column * 0x10;
            // unknown: 0x800B4F40 returns the character id for a player/column.
            let character = abi_call2!(0x800B_4F40, player, column);
            DCollectionCoinRecord::at(record as usize).set_unk_47c(player as u32);
            DCollectionCoinRecord::at(record as usize).set_unk_480(character);

            // observed: character 0x2A has no archive and is always locked.
            if character == 0x2A
                || abi_call3!(
                    0x8010_2750,
                    DCollectionCoinRecord::at(record as usize).unk_47c(),
                    character,
                    2
                ) == 0
            {
                DCollectionCoinRecord::at(record as usize).set_unk_484(0xFFFF_FFFF);
            } else {
                let entry = DCollectionCoinRecord::at(record);
                entry.set_unk_484(0);
                for slot in 0..3u32 {
                    // unknown: 0x800CE210 queries one save flag per slot.
                    if abi_call4!(0x800C_E210, save, player as u32, character, slot) as u8 != 0 {
                        entry.set_unk_484(entry.unk_484() | (1 << slot));
                    }
                }
            }
        }
    }

    // observed: the C unrolls the two inner layouts; both receive twelve words
    // from the twenty-four-word saved order starting at `+0x7C`.
    for layout_index in 0..2usize {
        for word in 0..12usize {
            let layout = ptr_at(screen + layout_index * 4 + 0x74);
            let source = screen + (layout_index * 12 + word) * 4 + 0x7C;
            platform::write_u32(layout + word * 4 + 0x70, DCollectionCoinCSource::at(source as usize).unk_0());
        }
    }

    vmethod1(screen + 0x420, 0x18, crate::platform::rel(0x8082_3070));
}

/// Starts the open sequence for the selected column and refreshes all panes.
///
/// # Original
/// - Ghidra: `FUN_80607A50` at `0x80607A50` (164 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_OnStageSetup()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607a50_FUN_80607a50.c`
///
/// # Arguments
/// - `screen`: coin-date screen; cursor `+0xB44`, pane `+0x45C`, layouts
///   `+0x74`, `+0xE0`, interface `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`mark_flagged_worlds_806072e0`] and [`start_coin_bar_open_806074e0`], shows pane `+0x45C`, sets the
/// inner layout's `+0x271`, refreshes the twelve `T_world_00` panes through
/// [`position_coin_column_80607620`], starts layout animation `0` and queues `0x808230B0`.
///
/// # Safety
/// `screen` and its panes must be live; the cursor must be a valid column.
///
/// # Confidence
/// high - the loop, the two helper calls and every store are literal.
pub unsafe fn execute_state_on_stage_setup_80607a50(screen: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8060_72E0u32), || mark_flagged_worlds_806072e0(screen));
    crate::platform::in_frame(crate::platform::rel(0x8060_74E0u32), || start_coin_bar_open_806074e0(screen));

    let pane = ptr_at(screen + DCollectionCoin::OFFSET_UNK_45C);
    LytPane::at(pane).set_flags_bb((LytPane::at(pane as usize).flags_bb() & 0xFE) | 1);
    platform::write_u8(ptr_at(screen + 0x74) + 0x271, 1);

    let row = DCollectionCoin::at(screen).unk_b44() as u32 as usize;
    for column in 0..12usize {
        position_coin_column_80607620(screen, column, row, column);
    }

    abi_call1!(0x800C_9500, screen + 0xE0);
    vmethod1(screen + DCollectionCoin::OFFSET_UNK_420, 0x18, crate::platform::rel(0x8082_30B0));
}

/// Publishes the selected column and the two row-availability flags.
///
/// # Original
/// - Ghidra: `FUN_80607B10` at `0x80607B10` (176 bytes)
/// - Symbol: `dCollectionCoin_c::initializeState_OpenAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607b10_FUN_80607b10.c`
///
/// # Arguments
/// - `screen`: coin-date screen; cursor `+0xB44`, unlocked bytes
///   `+0xB51..+0xB59`, pane record `+0xDC`, layout `+0xE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the record's `+0x255` and `+0x25C`, stores "any column before the
/// cursor" in `+0x258` and "any unlocked column after it" in `+0x25A`, then
/// restarts animations `1`, `2` and `0`.
///
/// # Safety
/// `screen`, the pane record and the layout must be live; the cursor must be
/// in `0..8`.
///
/// # Confidence
/// high - the scan, both flags and the three animation starts are literal.
pub unsafe fn initialize_state_open_anime_end_wait(screen: usize) {
    let cursor = DCollectionCoin::at(screen).unk_b44();
    let has_previous = cursor > 0;

    // observed: the C's do/while reads one byte past the cursor even when the
    // cursor is the last column; the bound is checked after the read.
    let mut index = cursor;
    let mut has_next = false;
    loop {
        index += 1;
        if platform::read_u8(screen + index as usize + 0xB51) != 0 {
            has_next = true;
            break;
        }
        if index >= 9 {
            break;
        }
    }

    let record = ptr_at(screen + 0xDC);
    DCollectionCoinRecord::at(record as usize).set_unk_255(1);
    DCollectionCoinRecord::at(record as usize).set_unk_25c(1);
    DCollectionCoinRecord::at(record as usize).set_unk_258(has_previous as u8);
    DCollectionCoinRecord::at(record as usize).set_unk_25a(has_next as u8);

    abi_call3!(0x800C_93D0, screen + 0xE0, 1, 0);
    abi_call3!(0x800C_93D0, screen + 0xE0, 2, 0);
    abi_call3!(0x800C_92F0, screen + 0xE0, 0, 0);
}

/// Dispatches the idle state once animation `-1` and the row flag are clear.
///
/// # Original
/// - Ghidra: `FUN_80607BC0` at `0x80607BC0` (104 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_OpenAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607bc0_FUN_80607bc0.c`
///
/// # Arguments
/// - `screen`: coin-date screen; layout `+0xE0`, pane record `+0xDC`,
///   interface `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x808230F0` when both guards pass.
///
/// # Safety
/// `screen` and the pane record must be live.
///
/// # Confidence
/// high - the two guards and the dispatch are literal.
pub unsafe fn execute_state_open_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + 0xE0, 0xFFFF_FFFF) == 0
        && platform::read_u8(ptr_at(screen + 0xDC) + 0x256) == 0
    {
        vmethod1(screen + 0x420, 0x18, crate::platform::rel(0x8082_30F0));
    }
}

/// Routes the current player's buttons to the previous/next column or the
/// open prompt.
///
/// # Original
/// - Ghidra: `FUN_80607C50` at `0x80607C50` (148 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_KeyWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607c50_FUN_80607c50.c`
///
/// # Arguments
/// - `screen`: coin-date screen; interface `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current frame record's `+0x1C` flags from
/// `0x80429F50[0x8042A464] + 4`; bit `3` selects [`select_prev_coin_column_80607380`] (previous
/// column), bit `2` selects [`select_next_flagged_world_80607430`] (next column), and otherwise a
/// live player from `0x800B53A0(0)` queues `0x808231B0`.
///
/// # Safety
/// The frame array, the current record and `screen` must be live.
///
/// # Confidence
/// medium - the flag bits and the record path are literal; the two destinations
/// are named from the wave-63 cursor helpers.
pub unsafe fn execute_state_key_wait(screen: usize) {
    let frames = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let record = ptr_at(frames + index * 4 + 4);
    let flags = DCollectionCoinRecord::at(record as usize).unk_1c();

    if flags & 8 != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8060_7380u32), || select_prev_coin_column_80607380(screen));
    } else if flags & 4 != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8060_7430u32), || select_next_flagged_world_80607430(screen));
    } else if abi_call1!(0x800B_53A0, 0) != 0 {
        vmethod1(screen + 0x420, 0x18, crate::platform::rel(0x8082_31B0));
    }
}

/// Starts the twelve "row two" panes after a column change.
///
/// # Original
/// - Ghidra: `FUN_80607D00` at `0x80607D00` (172 bytes)
/// - Symbol: `dCollectionCoin_c::initializeState_WorldChangeWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607d00_FUN_80607d00.c`
///
/// # Arguments
/// - `screen`: coin-date screen; cursor `+0xB44`, transition word `+0xB40`,
///   pane record `+0xDC`, layout `+0x78`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pane record's `+0x25C` (`2` or `3`), sets the layout's `+0x271`,
/// refreshes pane slots `12..23` through [`position_coin_column_80607620`] and plays sound
/// `0x7D`.
///
/// # Safety
/// `screen`, the pane record and the layout must be live; the cursor must be a
/// valid column.
///
/// # Confidence
/// high - the branch, the twelve-iteration loop and the sound id are literal.
pub unsafe fn initialize_state_world_change_wait(screen: usize) {
    let record = ptr_at(screen + 0xDC);
    if DCollectionCoin::at(screen).unk_b40() == 1 {
        DCollectionCoinRecord::at(record as usize).set_unk_25c(2);
    } else {
        DCollectionCoinRecord::at(record as usize).set_unk_25c(3);
    }

    platform::write_u8(ptr_at(screen + 0x78) + 0x271, 1);

    for column in 0..12usize {
        // observed 0x80607D58: the row is loaded again in every round.
        let row = DCollectionCoin::at(screen).unk_b44() as u32 as usize;
        position_coin_column_80607620(screen, 0xC + column, row, column);
    }

    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7D, 1);
}

/// Re-opens the previous pane pair and dispatches the idle state.
///
/// # Original
/// - Ghidra: `FUN_80607DB0` at `0x80607DB0` (160 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_WorldChangeWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607db0_FUN_80607db0.c`
///
/// # Arguments
/// - `screen`: coin-date screen; transition word `+0xB3C`, layout `+0xE0`,
///   pane record `+0xDC`, interface `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0xB3C` is `1` or `2`, re-opens pane `0`/`1` through
/// [`set_world_pane_message_80607590`] and clears the word; then, when animation `-1` and the row
/// flag are clear, queues `0x80823170`.
///
/// # Safety
/// `screen` and its panes must be live.
///
/// # Confidence
/// high - both transition branches and the second gate are literal.
pub unsafe fn execute_state_world_change_wait(screen: usize) {
    if DCollectionCoin::at(screen).unk_b3c() as u32 != 0 {
        let transition = DCollectionCoin::at(screen).unk_b3c();
        if transition == 1 {
            crate::platform::in_frame(crate::platform::rel(0x8060_7590u32), || set_world_pane_message_80607590(screen, 1));
        }
        if transition == 2 {
            crate::platform::in_frame(crate::platform::rel(0x8060_7590u32), || set_world_pane_message_80607590(screen, 0));
        }
        DCollectionCoin::at(screen).set_unk_b3c(0);
    }

    if abi_call1!(0x800C_9640, screen + 0xE0) == 0
        && platform::read_u8(ptr_at(screen + 0xDC) + 0x256) == 0
    {
        vmethod1(screen + DCollectionCoin::OFFSET_UNK_420, 0x18, crate::platform::rel(0x8082_3170));
    }
}

/// Applies the column-change animations and selects the next pane state.
///
/// # Original
/// - Ghidra: `FUN_80607E50` at `0x80607E50` (280 bytes)
/// - Symbol: `dCollectionCoin_c::finalizeState_WorldChangeWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80607e50_FUN_80607e50.c`
///
/// # Arguments
/// - `screen`: coin-date screen; cursor `+0xB44`, direction byte `+0xB4E`,
///   layout `+0xE0`, pane record `+0xDC`, twelve pane slots `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts animation `1` or `3`, refreshes the twelve panes, marks each slot's
/// `+0x28A`, runs [`start_coin_bar_open_806074e0`], clears `+0xB40`, writes the record's
/// `+0x25C`/`+0x258`/`+0x25A`, and selects state `4` (no column) or `5` (no
/// later unlocked column).
///
/// # Safety
/// `screen`, its layout and all twelve pane slots must be live; the cursor must
/// be in range.
///
/// # Confidence
/// high - the scans, the loop and every store are literal.
pub unsafe fn finalize_state_world_change_wait(screen: usize) {
    if DCollectionCoin::at(screen).unk_b4e() == 0 {
        abi_call3!(0x800C_93D0, screen + 0xE0, 1, 0);
    } else {
        abi_call3!(0x800C_93D0, screen + 0xE0, 3, 0);
    }

    let row = DCollectionCoin::at(screen).unk_b44() as u32 as usize;
    for column in 0..12usize {
        position_coin_column_80607620(screen, column, row, column);
        let slot = ptr_at(screen + column * 4 + 0xAC);
        DCollectionCoinSlot::at(slot as usize).set_unk_28a(1);
    }

    crate::platform::in_frame(crate::platform::rel(0x8060_74E0u32), || start_coin_bar_open_806074e0(screen));

    let cursor = DCollectionCoin::at(screen).unk_b44();
    DCollectionCoin::at(screen).set_unk_b40(0);
    let record = ptr_at(screen + 0xDC);
    DCollectionCoinRecord::at(record as usize).set_unk_25c(1);
    DCollectionCoinRecord::at(record as usize).set_unk_258(1);
    DCollectionCoinRecord::at(record as usize).set_unk_25a(1);

    if cursor < 1 {
        platform::write_u32(ptr_at(screen + 0xDC) + 0x25C, 4);
        return;
    }

    // observed: the C scans forward from the cursor for a still-locked column.
    let mut index = cursor;
    loop {
        index += 1;
        if platform::read_u8(screen + index as usize + 0xB51) != 0 {
            break;
        }
        if index >= 9 {
            break;
        }
    }
    if index > 8 {
        platform::write_u32(ptr_at(screen + 0xDC) + 0x25C, 5);
    }
}

/// Plays the open sound and starts the column-open animation.
///
/// # Original
/// - Ghidra: `FUN_80608040` at `0x80608040` (76 bytes)
/// - Symbol: `dCollectionCoin_c::initializeState_ExitAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608040_FUN_80608040.c`
///
/// # Arguments
/// - `screen`: coin-date screen; layout `+0xE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues sound `0x7A` and starts layout animation `5`.
///
/// # Safety
/// The sound manager `0x8042A488` and `screen` must be valid.
///
/// # Confidence
/// high - two literal operations.
pub unsafe fn initialize_state_exit_anime_end_wait(screen: usize) {
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7A, 1);
    abi_call3!(0x800C_92F0, screen + 0xE0, 5, 0);
}

/// Dispatches the column-open state once animation `-1` has finished.
///
/// # Original
/// - Ghidra: `FUN_80608090` at `0x80608090` (88 bytes)
/// - Symbol: `dCollectionCoin_c::executeState_ExitAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608090_FUN_80608090.c`
///
/// # Arguments
/// - `screen`: coin-date screen; layout `+0xE0`, interface `+0x420`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues state object `0x80823070` through the interface's virtual `+0x18`.
///
/// # Safety
/// `screen` must be live.
///
/// # Confidence
/// high - the query, guard and dispatch are literal.
pub unsafe fn execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + 0xE0, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + 0x420, 0x18, crate::platform::rel(0x8082_3070));
    }
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80606a10` at `0x80606A10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606a10_FUN_80606a10.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage through `0x802B9280`.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the two guards, the deallocator call and the return are literal.
pub unsafe fn free_object_if_flagged_80606a10(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80606a50` at `0x80606A50` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606a50_FUN_80606a50.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical to `0x80606A10`.
pub unsafe fn free_object_if_flagged_80606a50(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: destroys the `+0x18` member, optionally frees, returns.
///
/// # Original
/// - Ghidra: `FUN_80606a90` at `0x80606A90` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606a90_FUN_80606a90.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls the `+0x18` destructor `0x8015F9F0(this + 0x18, 0)` and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the `addic.` test is `this+0x18 != 0`, which follows from non-null
/// `this`; the two calls and the return are literal.
pub unsafe fn destroy_state_mgr_80606a90(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Destructor: destroys `+0x18` when present, optionally frees, returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80606af0` at `0x80606AF0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80606af0_FUN_80606af0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` when that member is non-zero, then may
/// free through `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the extra leading `beq` pair is the compiler's redundant re-test of
/// `this`; the `addic.` guard on `+0x18`, the call and the free are literal.
pub unsafe fn destroy_state_mgr_80606af0(this: usize, count: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}


/// Registers the seven `dCollectionCoin_c` states.
///
/// The body copies four configuration words, registers the class-name node,
/// and builds seven state descriptors. The state strings are truncated to
/// `Initi`, `OnSta`, `OpenA`, `KeyWa`, `World`, `World` and `ExitA`; only the
/// visible prefixes are claimed. All descriptors use the state vtable
/// `0x807D2770` and the destructor `0x806089E0`.
///
/// # Original
/// `FUN_806083b0`, `0x806083B0`, 1,480 bytes,
/// `work/ghidra/rel-d_basesNP/export/806083b0_FUN_806083b0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies configuration words, builds seven descriptors at
/// `0x80823030..0x808231B0`, and pushes seven registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - the class string, state names, parameter blocks, vtable and
/// destructor are explicit.
pub unsafe fn register_collection_states_806083b0() {
    platform::write_u32(crate::platform::rel(0x807D_2174), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807D_2180), platform::read_u32(crate::platform::rel(0x807C_671C)));
    platform::write_u32(crate::platform::rel(0x807D_2184), platform::read_u32(crate::platform::rel(0x807C_6720)));
    platform::write_u32(crate::platform::rel(0x807D_2188), platform::read_u32(crate::platform::rel(0x807C_6724)));

    // unknown: 0x80608980 has no exported body; it is stored as the callback
    // of the class-name node and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8060_8980), crate::platform::rel(0x8082_3010));
    platform::write_u32(crate::platform::rel(0x8082_301C), platform::read_u32(0x8042_CF84));

    register_state_desc(
        crate::platform::rel(0x8082_3030),
        crate::platform::rel(0x807D_264C),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_2550),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_3020),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3070),
        crate::platform::rel(0x807D_2670),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_2574),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_3060),
    );
    register_state_desc(
        crate::platform::rel(0x8082_30B0),
        crate::platform::rel(0x807D_2698),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_2598),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_30A0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_30F0),
        crate::platform::rel(0x807D_26C4),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_25BC),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_30E0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3130),
        crate::platform::rel(0x807D_26E8),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_25E0),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_3120),
    );
    register_state_desc(
        crate::platform::rel(0x8082_3170),
        crate::platform::rel(0x807D_2714),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_2604),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_3160),
    );
    register_state_desc(
        crate::platform::rel(0x8082_31B0),
        crate::platform::rel(0x807D_2744),
        crate::platform::rel(0x807D_2770),
        crate::platform::rel(0x807D_2628),
        crate::platform::rel(0x8060_89E0),
        crate::platform::rel(0x8082_31A0),
    );
}

/// Destroys one registered `dCollectionCoin_c` state object.
///
/// # Original
/// `FUN_806089e0`, `0x806089E0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806089e0_FUN_806089e0.c`.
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
pub unsafe fn delete_collection_state_806089e0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80608350` at `0x80608350` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608350_FUN_80608350.c`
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
pub unsafe fn call_interface_slot_18_80608350(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80608380` at `0x80608380` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608380_FUN_80608380.c`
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
pub unsafe fn call_interface_slot_c_80608380(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
