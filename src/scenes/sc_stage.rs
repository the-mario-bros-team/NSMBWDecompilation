//! `dScStage_c`: 23 functions.
//!
//! Moved from `src/game/bases.rs`, `src/game/worldmap.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::layouts::{ScStageReadU32Array, ScStageRelArray, ScStageScreenArray};
    use crate::game::layouts::{ScStagePanesArray};
    use crate::game::layouts::ScStageAreaRecord;
    use crate::game::layouts::{ScStageRow4};
    use crate::game::bases::*;
    use crate::game::layouts::{DCdFile, DInfo, DScStage, DScene, FBase, GXRenderModeObj};
    use crate::game::layouts::{ScStageActor, ScStageRecord};
    use crate::game::layouts::{ScStageNode, UirScStageDisplayMode, UirScStageHandler, UirScStageNode, UirScStageNode2, UirScStageOwner, UirScStagePane, UirScStagePrimary, UirScStageRecord, UirScStageScene, UirScStageSrc};


/// Releases an element array when it is non-empty.
///
/// # Original
/// - Ghidra: `FUN_807b7500` at `0x807b7500` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7500_FUN_807b7500.c`
///
/// # Arguments
/// * `object` - base of the array; may be null.
/// * `count` - element count; only a positive count triggers the free.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls the allocator free `0x802B9280(object)` when `object != 0` and
/// `count > 0`.
///
/// # Safety
/// `object` must be an allocation owned by the caller, or null.
///
/// # Confidence
/// high - the two guards, the free call and the return are literal.
pub unsafe fn free_object_when_flagged_807b7500(object: usize, count: i32) -> usize {
    if object != 0 && count > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Tears down the stage/world-map scene after the archive mount gate opens.
///
/// Unmounts the stage archive, publishes the four world-map player-pane
/// visibility bytes from `0x80354E50..0x80354E5C`, clears the scene flags, and
/// releases eight global owner slots one by one with their own side-effects.
///
/// # Original
/// - Ghidra: `FUN_807b77e0` at `0x807B77E0` (852 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b77e0_FUN_807b77e0.c`
///
/// # Arguments
/// * `this` - scene/context object; only forwarded to `0x807B8EC0` and
///   `0x807B7B40` (no field offsets are touched).
///
/// # Returns
/// `0` when `0x807B1C20` reports the archive is not mounted, `1` after a real
/// teardown.
///
/// # Side effects
/// Writes the player-pane visibility bytes, `0x8042A21E`, `0x8042A204`,
/// `0x8042A220`, `0x8042A21F` and the eight owner slots; each live owner is
/// freed or shut down through its own release call.
///
/// # Safety
/// `this` must be acceptable to `0x807B8EC0`/`0x807B7B40`; every `main.dol` BSS
/// cell named above must be mapped.
///
/// # Confidence
/// high - all 213 words decode; the only indirection is the `+0x08` virtual slot
/// on `0x8042A1D4`, whose receiver is a BSS pointer and whose slot is an
/// immediate. The `0x8042A21E` byte is `v == 4` (the `cntlzw(v - 4) >> 5`
/// idiom), not the `< 0` comparison the wave-146 prose printed.
pub unsafe fn tear_down_stage_scene_807b77e0(this: usize) -> u32 {
    if call0_ret(crate::platform::rel(0x807B_1C20)) == 0 {
        return 0;
    }

    platform::call0(0x800E_38E0);
    platform::call0(0x800C_FC60);
    abi_call2!(crate::platform::rel(0x807B_8EC0), this, 0u32);
    platform::call0(0x8005_ECA0);
    abi_call1!(crate::platform::rel(0x807B_7B40), this);

    // observed: 0x8042A028 holds the four-entry player-pane table; each pane's
    // `+0x54` byte mirrors the corresponding 0x80354E50 slot.
    if platform::read_u8(0x8042_A21F) != 0 {
        let panes = platform::read_u32(0x8042_A028) as usize;
        for i in 0..4usize {
            let pane = ScStagePanesArray::at(panes).unk_4(i as usize) as usize;
            let pane_fields = UirScStagePane::at(pane);
            let on = platform::read_u32(0x8035_4E50 + 4 * i) != 0;
            pane_fields.set_unk_54(on as u8);
        }
    }

    // observed: `cntlzw(0x80315B98 - 4) >> 5` is true exactly when the word is 4.
    platform::write_u8(0x8042_A21E, (platform::read_u32(0x8031_5B98) == 4) as u8);

    let panes = platform::read_u32(0x8042_A028) as usize;
    for i in 0..4usize {
        abi_call1!(0x800D_C9A0, ScStagePanesArray::at(panes).unk_4(i as usize));
    }

    platform::call0(0x8006_9510);
    match platform::read_u32(0x8042_A204) {
        2 => platform::call0(0x8010_2580),
        3 => platform::call0(0x8010_25A0),
        _ => {}
    }
    platform::write_u32(0x8042_A204, 0);
    platform::write_u32(0x8042_A220, 0);
    platform::write_u8(0x8042_A21F, 0);

    // observed: eight owner slots, each guarded by its own non-zero test.
    let slot = platform::read_u32(0x8042_A1D0);
    if slot != 0 {
        platform::write_u32(0x8042_9F30, 0);
        abi_call1!(0x802B_9280, slot);
        platform::write_u32(0x8042_A1D0, 0);
    }
    let slot = platform::read_u32(0x8042_A1D4) as usize;
    if slot != 0 {
        vmethod1(slot, 0x08, 1);
        platform::write_u32(0x8042_A1D4, 0);
    }
    let slot = platform::read_u32(0x8042_A1D8);
    if slot != 0 {
        platform::write_u32(0x8042_A078, 0);
        abi_call1!(0x802B_9280, slot);
        platform::write_u32(0x8042_A1D8, 0);
    }

    abi_call1!(0x8006_60C0, platform::read_u32(0x8042_9D30));
    let slot = platform::read_u32(0x8042_A1DC);
    if slot != 0 {
        abi_call1!(0x8006_60C0, slot);
        platform::write_u32(0x8042_9D30, 0);
        abi_call1!(0x802B_9280, slot);
        platform::write_u32(0x8042_A1DC, 0);
    }
    let slot = platform::read_u32(0x8042_A1E0);
    if slot != 0 {
        platform::write_u32(0x8042_9D48, 0);
        abi_call1!(0x802B_9280, slot);
        platform::write_u32(0x8042_A1E0, 0);
    }

    abi_call1!(0x800D_0340, platform::read_u32(0x8042_9FC8));
    let slot = platform::read_u32(0x8042_A1E4);
    if slot != 0 {
        abi_call2!(0x800D_02E0, slot, 1u32);
        platform::write_u32(0x8042_A1E4, 0);
    }
    let slot = platform::read_u32(0x8042_A1E8);
    if slot != 0 {
        platform::write_u32(0x8042_9D88, 0);
        abi_call1!(0x802B_9280, slot);
        platform::write_u32(0x8042_A1E8, 0);
    }

    abi_call1!(0x8008_DCF0, platform::read_u32(0x8042_9E70));
    let slot = platform::read_u32(0x8042_A1EC);
    if slot != 0 {
        abi_call2!(0x8008_DC90, slot, 1u32);
        platform::write_u32(0x8042_A1EC, 0);
    }

    platform::call0(0x8006_A010);
    1
}

/// A course was lost: records the result and, when playing alone, the number of
/// deaths.
///
/// # Original
/// - Ghidra: `FUN_807b7f30` at `0x807B7F30` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7f30_FUN_807b7f30.c`
///
/// # Arguments
/// * `this` - world-map screen object, forwarded untouched to `0x807B7D60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// In the `0x80315B98 == 0` path it raises the `+0x60` flag of
/// `*(0x80429F7C)`, bumps one coin/star counter through `0x800E0380`/
/// `0x800CE2C0`/`0x800CE260`, and then either runs the `0x80428730 == 9` exit
/// sequence (`0x8008EDB0`, `0x800FBD30`, two byte clears) or the
/// `0x800FFE70`/`0x800FFF90` map refresh. The other path emits
/// `0x800FB9E0(0, 1, x, y)` and calls `0x807B7D60(this)`.
///
/// # Safety
/// The `main.dol` pointers `0x8042A1C8`, `0x80429F7C` and `0x8042A040` must be
/// initialised, and `0x807B7D60` must be a valid function.
///
/// # Confidence
/// high - the two branches, the `cntlzw`-based `n == 1` gate (the `rlwinm ...,
/// 27,5,31` is `srwi 5`, so `clz >> 5 != 0` means "argument was 1"), the
/// `x < 10` / `y < 0x2A` bounds and the `v < 8` counter bump were all re-read
/// from the raw words. The two argument-less tail calls leave `r3` undefined in
/// the image, so they are modelled as `call0`.
pub unsafe fn sc_stage_exit_down(this: usize) {
    let world = platform::read_u32(0x8042_A1C8) as usize;
    let x = DScStage::at(world).unk_120c();
    let y = DScStage::at(world).unk_120d();

    if platform::read_u32(0x8031_5B98) == 0 {
        let screen = platform::read_u32(0x8042_9F7C) as usize;
        DInfo::at(screen).set_unk_60(1);

        let count = call0_ret(0x8005_FFB0);
        let one_lane = count.wrapping_sub(1).leading_zeros() >> 5 != 0;
        if one_lane
            && platform::read_u32(0x8031_5B98) == 0
            && x < 10
            && y < 0x2A
        {
            let handle = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
            let current = abi_call4!(
                0x800C_E2C0,
                handle,
                x,
                y,
                platform::read_u8(
                    platform::read_u32(0x8042_9F7C) as usize + 0x380
                )
            ) & 0xFF;
            let next = if current < 8 { current + 1 } else { current };
            abi_call5!(
                0x800C_E260,
                handle,
                x,
                y,
                platform::read_u8(platform::read_u32(0x8042_9F7C) as usize + 0x380),
                next
            );
        }

        if platform::read_u16(0x8042_8730) == 9 {
            let screen = platform::read_u32(0x8042_9F7C) as usize;
            abi_call1!(0x8008_EDB0, screen + 8);
            abi_call1!(0x800F_BD30, 0);
            platform::write_u8(0x8042_A178, 0);
            platform::write_u8(0x8042_A180, 0);
        } else {
            // observed: the raw words leave `r3` undefined at these two sites.
            platform::call0(0x800F_FE70);
            platform::call0(0x800F_FF90);
        }
    } else {
        if platform::read_u32(0x8042_A204) == 1 && x < 10 && y < 0x2A {
            abi_call4!(0x800F_B9E0, 0, 1, x, y);
        }
        abi_call1!(crate::platform::rel(0x807B_7D60), this);
    }
}

/// Restores the player's data (lives, coins and so on) to what it was before the
/// course.
///
/// # Original
/// - Ghidra: `FUN_807b7d60` at `0x807B7D60` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7d60_FUN_807b7d60.c`
///
/// This is the alternate arm of [`sc_stage_exit_down`] (called as
/// `0x807B7D60(this)` when `0x80315B98 != 0`); the argument is in `r3` but the
/// body overwrites `r3` with `lis r3,0x8043` before any read, so the parameter
/// is unused and the body takes none.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the template fields from `0x80358D54` into `*(0x80429F7C)` (always
/// the same screen object [`sc_stage_exit_down`] writes), fills `0x80354E60`/
/// `0x80354E50` from the four slot indices at template `+0x48..+0x58` and the
/// four bytes at `+0x68..+0x6C`, block-copies four `0x10`-byte records into
/// `0x80354E70`/`0x80354E80`/`0x80354E90`/`0x80354EA0`, and mirrors
/// `0x8042A179`/`0x8042A181` into `0x8042A178`/`0x8042A180`.
///
/// # Safety
/// The main.dol template `0x80358D54`, the screen pointer `0x80429F7C` and the
/// writable data at `0x80354E50..0x80354EAF` must all be mapped.
///
/// # Confidence
/// high - the template fields were followed store by store (`+0x04..+0x34`
/// words, five `lbz`/`stb` pairs, then `+0x34` to `+0x380`), and the four
/// `0x80354E70`/`0x80354E90`/`0x80354E80`/`0x80354EA0` blocks are contiguous
/// word copies of `+0x58`, `+0x7C`, `+0x8C` and `+0x6C` (the `addi r4,r4,8`
/// bump makes the two loop passes adjacent). The `ctr = 2` loop writes the
/// running counter and the `+0x68 + k` bytes through `stwx`, i.e. four word
/// stores per table, so it is modelled as the equivalent `k = 0..4` pass.
/// `0x802DCD74`/`0x802DCDC0` are the `_savegpr`/`_restgpr` pair and are not
/// emitted.
pub unsafe fn sc_stage_exit_restore() {
    let src = 0x8035_8D54usize;
    let src_fields = UirScStageSrc::at(src);
    let screen = platform::read_u32(0x8042_9F7C) as usize;

    // observed: field-by-field template copy; the five bytes at `+0x18..+0x1C`
    // are stored as bytes, so `+0x25..+0x27` of the screen object are left
    // untouched and this is not a plain 0x30-byte block move.
    DInfo::at(screen).set_unk_c(src_fields.unk_4());
    DInfo::at(screen).set_unk_10(src_fields.unk_8());
    DInfo::at(screen).set_unk_14(src_fields.unk_c());
    DInfo::at(screen).set_unk_18(src_fields.unk_10());
    DInfo::at(screen).set_unk_1c(src_fields.unk_14());
    for i in 0..5usize {
        ScStageScreenArray::at(screen).set_unk_20(i as usize, UirScStageSrc::at(src).unk_18(i as usize));
    }
    DInfo::at(screen).set_unk_28(src_fields.unk_20());
    DInfo::at(screen).set_unk_2c(src_fields.unk_24());
    DInfo::at(screen).set_unk_30(src_fields.unk_28());
    DInfo::at(screen).set_unk_34(src_fields.unk_2c());
    DInfo::at(screen).set_unk_38(src_fields.unk_30());
    DInfo::at(screen).set_unk_380(src_fields.unk_34());

    // observed: slot permutation tables, both indexed by the four words at
    // template `+0x48` and carrying either the running index or the matching
    // `+0x68 + k` byte (`stwx` writes a zero-extended byte as a word).
    for k in 0..4usize {
        let slot = ScStageRow4::at(src + k * 4).unk_48() as usize;
        platform::write_u32(0x8035_4E60 + slot * 4, k as u32);
        platform::write_u32(
            0x8035_4E50 + slot * 4,
            UirScStageSrc::at(src).unk_68(k as usize) as u32,
        );
    }

    for i in 0..4usize {
        platform::write_u32(0x8035_4E70 + i * 4, ScStageRow4::at(src + i * 4).unk_58());
        platform::write_u32(0x8035_4E90 + i * 4, ScStageRow4::at(src + i * 4).unk_7c());
        platform::write_u32(0x8035_4E80 + i * 4, ScStageRow4::at(src + i * 4).unk_8c());
        platform::write_u32(0x8035_4EA0 + i * 4, ScStageRow4::at(src + i * 4).unk_6c());
    }

    platform::write_u32(0x8042_9CC0, src_fields.unk_44());
    platform::write_u8(0x8042_A178, platform::read_u8(0x8042_A179));
    platform::write_u8(0x8042_A180, platform::read_u8(0x8042_A181));
    DInfo::at(screen).set_unk_6c(0);
}

/// Selects the world-map screen state word from the player's bookmark and row.
///
/// The scene state at `0x80429010` is a one-shot latch: any value other than `6`
/// is forwarded to `0x800B0DB0` (the scene-screen state setter) and the word is
/// then forced to `6`. With the latch open the body picks a sub-state `1..5`:
/// `0x8042A21F` set or a `0x8042A204` mode of `2..4` selects `1`; when
/// `0x8042A21C` is set the bookmark `+0x120D` decides between `2` (`0x15..0x18`
/// or `0x25`), `1` (mode `4`) and `4`. With the latch clear it looks the
/// `+0x120E` stage record up in the `[0x80429E98] + index * 0x3B0` table, asks
/// `0x8008E410`/`0x8008E3D0` for a row node and tests the node kind byte at
/// `+0x16` / `+0xB` to choose `2`, `3`, `4` or `5`.
///
/// # Original
/// - Ghidra: `FUN_807b7540` at `0x807B7540` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d-basesNP/export/807b7540_FUN_807b7540.c`
///
/// # Arguments
/// * `this` - world-map player object; bookmark `+0x120D`, stage index `+0x120E`,
///   row `+0x120F`, secondary row `+0x1211` (all bytes).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two `0x800B0DB0` calls and the `0x80429010` store; optionally one
/// `0x8008E410` and one `0x8008E3D0` lookup.
///
/// # Safety
/// `this` must be live and `[0x80429E98]` must point at the stage table; the row
/// node returned by `0x8008E3D0` is dereferenced without a null test.
///
/// # Confidence
/// high - the latch, all five state ids, the bookmark window `0x15..0x18`/`0x25`,
/// the two node kind ranges `2..6`/`0xE..0x13`/`0x1B` and the `0x3B0` stride are
/// literal in the raw words and match the already-translated
/// [`setup_stage_scene_807b84c0`]/[`sc_crsin_execute_state_init_sound_proc`] usage of the same globals.
pub unsafe fn select_world_map_state_807b7540(this: usize) {
    let stage_view = DScStage::at(this);
    let state = platform::read_i32(0x8042_9010);
    if state != 6 {
        // unknown: 0x800B0DB0 settles/releases the previous scene-screen state.
        abi_call1!(0x800B_0DB0, state as u32);
        platform::write_u32(0x8042_9010, 6);
        return;
    }

    let mode = platform::read_u32(0x8042_A204);
    if mode.wrapping_sub(2) < 3 || platform::read_u8(0x8042_A21F) != 0 {
        abi_call1!(0x800B_0DB0, 1);
        return;
    }

    let bookmark = stage_view.unk_120d();
    let special = bookmark.wrapping_sub(0x15) < 4 || bookmark == 0x25;

    if platform::read_u8(0x8042_A21C) != 0 {
        let id = if special {
            2
        } else if mode == 4 {
            1
        } else {
            4
        };
        abi_call1!(0x800B_0DB0, id);
        return;
    }

    let record = platform::read_u32(0x8042_9E98) as usize
        + stage_view.unk_120e() as usize * 0x3B0;
        let record_fields = UirScStageRecord::at(record);
    let stage = if record_fields.unk_2c() != 0 {
        record
    } else {
        0
    };

    if special {
        let node = abi_call3!(
            0x8008_E410,
            stage,
            stage_view.unk_120f() as u32,
            0
        ) as usize;
        let node_fields = UirScStageNode::at(node);
        if node != 0 {
            let kind = node_fields.unk_16();
            if (0xC < kind && kind < 0x10) || kind == 0x11 {
                abi_call1!(0x800B_0DB0, 2);
                return;
            }
        }
    }

    if platform::read_u32(0x8042_A220) != 0 {
        abi_call1!(0x800B_0DB0, 4);
        return;
    }

    let node = abi_call2!(
        0x8008_E3D0,
        stage,
        stage_view.unk_1211() as u32
    ) as usize;
    let node_fields_2 = UirScStageNode2::at(node);
    let kind = node_fields_2.unk_b();
    // observed: the raw words are `kind < 2 || 6 < kind`, `kind < 0xE ||
    // 0x13 < kind` and `kind != 0x1B && [0x8042A227] == 0`.
    let simple = (kind < 2 || kind > 6)
        && (kind < 0xE || kind > 0x13)
        && (kind != 0x1B && platform::read_u8(0x8042_A227) == 0);
    abi_call1!(0x800B_0DB0, if simple { 3 } else { 5 });
}

/// Initialises the world-map screen object and publishes its sub-objects.
///
/// Runs the base constructor `0x800E19B0`, installs the class vtable
/// `0x808205C8`, builds the eight-entry layout table at `+0x78`, and then
/// registers every embedded sub-object at its fixed global: `+0x80`
/// (`0x8042A008`), `+0x32C` (`0x80429F10`), `+0x4A4` (`0x80429DC0`), the
/// `0x1C`-stride/`0x50`-size callback table at `+0x6A4` (`0x8042A100`),
/// `+0xF6C` (`0x80429E18`), `+0xF70` (`0x8042A050`) and `+0xF74`
/// (`0x80429EA0`), plus the `+0x70`/`+0x11E4`/`0x8042A1C8`/`0x8042A1F0` links.
///
/// # Original
/// - Ghidra: `FUN_807b73d0` at `0x807B73D0` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b73d0_FUN_807b73d0.c`
/// - Raw words: `bl 0x800E19B0`; `addi r3,r3,0x5C8` + `stw r3,0x60(r31)`;
///   `bl 0x8015F600(r31+0x78,0x8081FEA8,8)`; the nine `stw` global publishes;
///   `bl 0x802DC9A0(r31+0x6A4,0x807B74F0,0x807B7500,0x1C,0x50)`;
///   `bl 0x80092300(r31+0xF68)`; `bl 0x800E74C0(r31+0xF6A)`;
///   `stw r0,0x70(r31)`, `stw r31,0x11E4(r31)`, `stw r30,0xA1F0`.
///
/// # Arguments
/// * `this` - freshly allocated world-map screen object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs four constructors and writes ten main.dol globals.
///
/// # Safety
/// `this` must be at least `0x11E8` bytes and every registered sub-object must
/// be inside it.
///
/// # Confidence
/// high - every offset, the `0x808205C8` vtable, the `8`/`0x1C`/`0x50`
/// arguments and the ten global addresses are literal (`0x8042A008`,
/// `0x80429F10`, `0x80429DC0`, `0x8042A100`, `0x80429E18`, `0x8042A050`,
/// `0x80429EA0`, `0x8042A1C8`, `0x8042A1F0`). `0x807B74F0` is the shipped
/// `bclr` stub and `0x807B7500` the translated callback.
pub unsafe fn sc_stage_construct(this: usize) -> usize {
    let stage = DScStage::at(this);
    let scene_base = DScene::at(this);
    abi_call1!(0x800E_19B0, this);
    platform::write_u32(this + DScene::OFFSET_VPTR, crate::platform::rel(0x8082_05C8));

    abi_call3!(0x8015_F600, this + 0x78, crate::platform::rel(0x8081_FEA8u32), 8);
    platform::write_u32(0x8042_A008, (this + 0x80) as u32);

    abi_call1!(0x800D_09A0, this + 0xC4);
    abi_call1!(0x8006_6380, this + 0xE4);
    stage.set_unk_494(0);
    platform::write_u32(0x8042_9F10, (this + 0x32C) as u32);
    platform::write_u32(0x8042_9DC0, (this + 0x4A4) as u32);

    abi_call5!(
        0x802D_C9A0,
        this + 0x6A4,
        crate::platform::rel(0x807B_74F0u32),
        crate::platform::rel(0x807B_7500u32),
        0x1C,
        0x50
    );
    platform::write_u32(0x8042_A100, (this + 0x6A4) as u32);

    abi_call1!(0x8009_2300, this + 0xF68);
    abi_call1!(0x800E_74C0, this + 0xF6A);
    platform::write_u32(0x8042_9E18, (this + 0xF6C) as u32);
    platform::write_u32(0x8042_A050, (this + 0xF70) as u32);
    stage.set_unk_f6c(0);
    platform::write_u32(0x8042_9EA0, (this + 0xF74) as u32);
    scene_base.set_unk_70((this + 0x78) as u32);
    platform::write_u32(0x8042_A1C8, this as u32);
    stage.set_unk_11e4(0);
    platform::write_u32(0x8042_A1F0, 0);

    this
}

/// Way out of a course: decides what is kept (cleared, lost or restored) by the
/// exit mode, and for mode `0` records the result.
///
/// `*(0x8042900C)` selects the arm: `0` runs the entry bookkeeping below, `1`
/// tail-calls [`sc_stage_exit_down`] and anything else tail-calls [`sc_stage_exit_restore`].
/// Mode `0` bails out when the world byte `+0x120C` is `>= 10` or `+0x120D` is
/// `>= 0x2A`. It copies the four template words `0x80358DE0..0x80358DEC` into
/// `0x80354E80..0x80354E8C` when `0x8042A220` is set, opens the coin/star
/// handle through `0x800E0380(*(0x8042A040), -1)`, and - only while
/// `0x80315B98 == 0` - refreshes the screen: `0x8008EDB0(*(0x80429F7C) + 8)`
/// for every row outside `0x19..0x1F` and not `0x28`, the `0x800CE260` +
/// three-entry `0x800CE180` update when `0x8005FFB0() == 1`, and the two byte
/// clears at `0x8042A178`/`0x8042A180`. It then publishes the entry gate and
/// coordinate pair through `0x800FB9E0` and, if `0x80315B98 != 0`, refreshes
/// the template screens via [`sc_stage_exit_restore`].
///
/// # Original
/// - Ghidra: `FUN_807b7b40` at `0x807B7B40` (524 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7b40_FUN_807b7b40.c`
///
/// # Arguments
/// * `this` - world-map screen object; only forwarded to the two tail arms
///   (`0x807B7F30`/`0x807B7D60`), never dereferenced in the mode-`0` body.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x80354E80` template block, the two `0x8042A178`/`0x8042A180`
/// bytes, and drives `0x800E0380`, `0x8008EDB0`, `0x800CE260`,
/// `0x800CE180` (three passes), `0x800FB9E0` and `0x8005FFB0`.
///
/// # Safety
/// The `main.dol` pointers `0x8042A1C8`, `0x8042A040`, `0x80429F7C` and
/// `0x8042A480` must be initialised, and `0x80354E80`/`0x803741B0` must be
/// mapped.
///
/// # Confidence
/// high - every constant was re-read from the raw words: the `0x120C`/`0x120D`
/// bound is `cmpwi 10` / `cmpwi 0x2A`, the row window is `0x19..0x1F` plus
/// `0x28`, the `cntlzw(x-1) >> 5` idiom is the image's "argument was 1" test,
/// the skip table is `0x803741B0` compared against `4`, the three payload bytes
/// at `0x807D0810` are `01 02 04`, and the `0x800FB9E0` first argument is
/// cleared unless `(x, y) == (2, 3)`.
pub unsafe fn sc_stage_proc_exit_mode(this: usize) {
    let mode = platform::read_u32(0x8042_900C);
    if mode != 0 {
        if mode == 1 {
            sc_stage_exit_down(this);
        } else {
            sc_stage_exit_restore();
        }
        return;
    }

    // observed 0x807B7B5C: `b 0x807B7B70`, whose `stwu r1,-0x30(r1)` frame
    // holds mode 0's body; its callees run below that frame.
    platform::in_frame(crate::platform::rel(0x807B_7B70u32), || {
        // observed: `_savegpr` returns the incoming r3 unchanged, so `this` is only
        // needed for the tail calls above.
        let world = platform::read_u32(0x8042_A1C8) as usize;
        let x = DScStage::at(world).unk_120c();
        let y = DScStage::at(world).unk_120d();
        if x >= 10 || y >= 0x2A {
            return;
        }

        if platform::read_u32(0x8042_A220) != 0 {
            platform::write_u32(0x8035_4E80, platform::read_u32(0x8035_8DE0));
            platform::write_u32(0x8035_4E84, platform::read_u32(0x8035_8DE4));
            platform::write_u32(0x8035_4E88, platform::read_u32(0x8035_8DE8));
            platform::write_u32(0x8035_4E8C, platform::read_u32(0x8035_8DEC));
        }

        let handle = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);

        if platform::read_u32(0x8031_5B98) == 0 {
            if !(0x19..=0x1F).contains(&y) && y != 0x28 {
                abi_call1!(
                    0x8008_EDB0,
                    platform::read_u32(0x8042_9F7C) as usize + 8
                );
            }

            let count = call0_ret(0x8005_FFB0);
            let one_lane = count.wrapping_sub(1).leading_zeros() >> 5 != 0;
            if one_lane {
                abi_call5!(
                    0x800C_E260,
                    handle,
                    x,
                    y,
                    platform::read_u8(platform::read_u32(0x8042_9F7C) as usize + 0x380),
                    0
                );
            }

            let mut index = 0usize;
            while index < 3 {
                if platform::read_u32(0x8037_41B0 + index * 4) != 4 {
                    abi_call4!(
                        0x800C_E180,
                        handle,
                        x,
                        y,
                        ScStageRelArray::at(crate::platform::rel(0x807D_0810)).unk_0(index as usize)
                    );
                }
                index += 1;
            }

            platform::write_u8(0x8042_A178, 0);
            platform::write_u8(0x8042_A180, 0);
        }

        let mut gate = platform::read_u32(0x8042_A1FC).wrapping_sub(1).leading_zeros() >> 5;
        if platform::read_u32(0x8031_5B98) != 0 && !(x == 2 && y == 3) {
            gate = 0;
        }
        let first = platform::read_u32(0x8031_5B98).wrapping_sub(1).leading_zeros() >> 5;
        abi_call4!(0x800F_B9E0, gate, first, x, y);

        if platform::read_u32(0x8031_5B98) != 0 {
            platform::in_frame(crate::platform::rel(0x807B_7D60u32), || sc_stage_exit_restore());
        }
    });
}

/// Submits the second world-select material record and runs `0x807B8CB0`.
///
/// # Original
/// - Ghidra: `FUN_807b8c50` at `0x807b8c50` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b8c50_FUN_807b8c50.c`
///
/// # Arguments
/// * `screen` - world-select screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the material key `(0x24, 8, 2, 0, 0)` through `0x80007610` and
/// then tail-runs `0x807B8CB0(screen, 0)`.
///
/// # Safety
/// The render resource at `0x8042AE10` and `screen` must both be live.
///
/// # Confidence
/// medium - the call, the key words and the continuation are literal; the key
/// semantics are `// inferred:` from the material helper.
pub unsafe fn call_80007610_then_807b8cb0_807b8c50(screen: usize) {
    // inferred: the sibling key of `call_80007610_then_807b5c60_807b5bf0` with the last two words zero.
    // observed 0x807B8C68: the fifth selector is 1 (.blight), not 0.
    abi_call6!(0x8000_7610, platform::read_u32(0x8042_AE10), 0x24, 8, 2, 1, 0);
    abi_call2!(crate::platform::rel(0x807B_8CB0), screen, 0);
}

/// Returns `1` when `0x800E1BE0` reports a non-zero word.
///
/// The shipped result is `(-value | value) >> 31`, the exact boolean widening
/// of the call's return value.
///
/// # Original
/// - Ghidra: `FUN_807b83b0` at `0x807B83B0` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b83b0_FUN_807b83b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the call returns non-zero, otherwise `0`.
///
/// # Side effects
/// One `0x800E1BE0` call.
///
/// # Safety
/// The callee must be a live zero-argument query.
///
/// # Confidence
/// high - the negate/or/shift sequence is exactly a non-zero test.
pub unsafe fn forward_to_800e1be0_807b83b0(this: u32) -> u32 {
    (platform::call1(0x800E_1BE0, this) != 0) as u32
}

/// Sets up the stage/world-map scene after load (mirror half of
/// [`tear_down_stage_scene_807b77e0`]).
///
/// Seeds the scene words, refreshes or releases the four player panes depending
/// on `0x80315B98`, publishes the stage frame offset, and allocates/constructs
/// the eight global owner slots that the teardown releases one by one.
///
/// # Original
/// - Ghidra: `FUN_807b84c0` at `0x807B84C0` (812 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b84c0_FUN_807b84c0.c`
///
/// # Arguments
/// * `this` - scene/context object; only `+0xC4`, `+0x120D` and `+0x120E` are
///   read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x8042` scene words, the frame offset, the bookmark byte at
/// `0x8042A070+0x0A`, and the eight owner slots (allocating `0x100`, `0x98`,
/// `0x6D0`, `0x300`, `0xBDC`, `1`, `0x24` and `1` bytes).
///
/// # Safety
/// `this` must be live; `0x80429E98` must hold the stage-info table and the
/// stage record selected by `+0x120E` must be non-null when `+0x2C` is non-zero,
/// exactly as the shipped code assumes.
///
/// # Confidence
/// medium - every store, size and call shape is literal and the eight owner slots
/// match the teardown slot for slot; the three manager constructors are named by
/// address. The `base + 300` test is bit 30 of the `cntlzw`-free expression
/// (`rlwinm r0,r0,1,31,31`), not the sign bit the wave-147 prose printed.
pub unsafe fn setup_stage_scene_807b84c0(this: usize) {
    let stage_view = DScStage::at(this);
    let stage_index = stage_view.unk_120e() as usize;
    let record = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if DCdFile::at(record).areas() != 0 {
        record
    } else {
        0
    };

    // observed: 0x807B8500 - the four panes live at `[0x8042A028] + 4 + i*4`
    // and the pointer table is re-read on every iteration.
    if platform::read_u32(0x8031_5B98) == 0 {
        for i in 0..4usize {
            abi_call1!(
                0x800D_C990,
                ScStageReadU32Array::at(platform::read_u32(0x8042_A028) as usize).unk_4(i as usize)
            );
        }
    } else {
        for i in 0..4usize {
            abi_call1!(
                0x800D_C9A0,
                ScStageReadU32Array::at(platform::read_u32(0x8042_A028) as usize).unk_4(i as usize)
            );
        }
        platform::call0(0x8006_9500);
    }

    platform::write_u32(0x8042_9010, 6);
    platform::write_u32(0x8042_900C, 2);
    platform::write_u32(0x8042_A200, 0);
    platform::write_u32(0x8042_A204, platform::read_u32(0x8031_5B98));
    platform::write_u8(0x8042_A224, platform::read_u8(0x8031_5B97));
    platform::write_u32(0x8042_9008, platform::read_u32(0x8031_5B90));
    platform::write_u8(0x8042_A226, 0);
    platform::write_u8(0x8042_A21D, 0);

    platform::call0(0x8005_EB10);
    abi_call1!(0x800C_FC10, platform::read_u32(0x8037_7C48));

    // observed: `lha` of the stage record's `+0xC` block, `+10`.
    let base = platform::read_u16(ScStageAreaRecord::at(stage).unk_c() as usize + 10) as i16 as i32;
    let bookmark = stage_view.unk_120d();
    let mut frame = base;
    if platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0xAF4) < 0
        && (bookmark < 0x20 || bookmark > 0x23)
    {
        frame = base + 200;
        let players = call0_ret(0x8005_FFB0) as i32;
        let inverted = players ^ 1;
        let condition = (inverted >> 1).wrapping_sub(inverted & players);
        // observed 0x807B862C `rlwinm. r0,r0,1,31,31` is `condition >> 31` (the sign
        // bit), and `0x807B8630 bc 12,2` skips the arm when it is clear.
        if condition < 0
            && (platform::read_u32(0x8042_9F80) & 0x40) == 0
        {
            frame = base + 300;
        }
    }
    // observed: `extsh r4,r27` before the call.
    abi_call2!(
        0x800E_3870,
        platform::read_u32(0x8037_7C48),
        (frame as i16 as i32) as u32
    );

    // observed: bookmark bytes 0x20..0x22 set the pane's `+0x0A` byte.
    if 0x1F < bookmark && bookmark < 0x23 {
        platform::write_u8(platform::read_u32(0x8042_A070) as usize + 0x0A, 1);
    }

    // observed: 0x807B867C - eight owner slots, each with its own guard.
    let block = abi_call1!(0x802B_9210, 0x100u32);
    if block != 0 {
        platform::write_u32(0x8042_9F30, block);
    }
    platform::write_u32(0x8042_A1D0, block);
    platform::call1(0x800B_0EA0, block);

    let block = abi_call1!(0x802B_9210, 0x98u32);
    let constructed = if block != 0 {
        // observed: 0x80081D20 gets r4..r10/f1..f8 as 0x802B9210 left them,
        // but reads only r3 on its normal path: its first `new[]` (0x80081F40,
        // ExpHeap) rewrites r8-r10 before the `sprintf` in 0x800814D0 saves
        // them, and every varargs call clears CR bit 6, so f1-f8 are not saved.
        // Only the allocator's error reports (OSReport/OSPanic) would see them.
        platform::call1(0x8008_1D20, block)
    } else {
        0
    };
    platform::write_u32(0x8042_A1D4, constructed);

    let block = abi_call1!(0x802B_9210, 0x6D0u32);
    if block != 0 {
        platform::write_u32(0x8042_A078, block);
    }
    platform::write_u32(0x8042_A1D8, block);
    abi_call1!(0x800E_3AE0, platform::read_u32(0x8042_A078));

    let block = abi_call1!(0x802B_9210, 0x300u32);
    if block != 0 {
        platform::write_u32(0x8042_9D30, block);
    }
    platform::write_u32(0x8042_A1DC, block);

    let block = abi_call1!(0x802B_9210, 0xBDCu32);
    if block != 0 {
        platform::write_u32(0x8042_9D48, block);
    }
    platform::write_u32(0x8042_A1E0, block);
    abi_call1!(0x8006_8040, platform::read_u32(0x8042_9D48));

    let block = abi_call1!(0x802B_9210, 1u32);
    let constructed = if block != 0 {
        platform::call1(0x800D_02D0, block)
    } else {
        0
    };
    platform::write_u32(0x8042_A1E4, constructed);

    let block = abi_call1!(0x802B_9210, 0x24u32);
    if block != 0 {
        platform::write_u32(0x8042_9D88, block);
    }
    platform::write_u32(0x8042_A1E8, block);
    abi_call1!(0x8006_C0B0, platform::read_u32(0x8042_9D88));

    let block = abi_call1!(0x802B_9210, 1u32);
    let constructed = if block != 0 {
        platform::call1(0x8008_DC80, block)
    } else {
        0
    };
    platform::write_u32(0x8042_A1EC, constructed);

    abi_call1!(0x800D_0A20, this + 0xC4);
    platform::write_u8(
        platform::read_u32(0x8042_9F7C) as usize + 0xB5A,
        0,
    );
    platform::write_u8(0x8042_A227, 0);
    platform::call0(0x8006_9E50);
}

/// One-shot scene bring-up: twelve resource handles, subsystem resets and start.
///
/// Resets the display lock on `+0xC4`, clears two globals, creates the twelve
/// resource handles by id (five land in `+0x11D4`/`+0x11D8`/`+0x11DC`/`+0x11E0`/
/// `+0x11E4`, one inside the `+0x11D8` handler at its `+0xB0`, one in the global
/// `0x80429FDC`), then starts the engine subsystems in a fixed order and ends
/// with the "menu" or the "in-game" display pair.
///
/// # Original
/// - Ghidra: `FUN_807b87f0` at `0x807B87F0` (660 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b87f0_FUN_807b87f0.c`
///
/// # Arguments
/// * `this` - scene/screen object; display lock `+0xC4`, handle slots
///   `+0x11D4..+0x11E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates twelve handles, writes seven of them plus two globals, and calls the
/// subsystem start-up routines in order.
///
/// # Safety
/// `this` must be a live scene object; every global read here is a `main.dol`
/// pointer installed during boot.
///
/// # Confidence
/// high - all twelve ids, the seven retained handles, the twelve globals and the
/// three-way display fork are literal. `observed:` the twelve
/// `0x80162B00(id, this, 0, 0)` calls issue in the order listed, and id `716` is
/// stored into the `+0xB0` word of the handler created by id `715`.
pub unsafe fn bring_up_stage_resources_807b87f0(this: usize) {
    let stage = DScStage::at(this);
    let display_mode = platform::read_u32(0x8042_9FC0) as usize;
    let display_mode_fields = UirScStageDisplayMode::at(display_mode);
    abi_call1!(crate::platform::rel(0x807B_8C50), this);

    abi_call1!(0x800D_0A40, this + 0xC4);
    abi_call2!(0x800D_0B20, this + 0xC4, 0);

    platform::call0(0x8010_1990);
    let subsystem = platform::read_u32(0x8042_A208) as usize;
    abi_call1!(0x8006_4B10, subsystem);
    abi_call1!(0x800D_9B30, subsystem);
    abi_call1!(0x8007_2D00, subsystem);
    platform::call0(0x8008_C480);
    platform::call0(0x8007_F880);

    platform::write_u32(0x8042_A01C, 0);
    platform::write_u32(0x8042_A020, 0);

    abi_call4!(0x8016_2B00, 17, this, 0, 0);
    let handle_706 = abi_call4!(0x8016_2B00, 706, this, 0, 0);
    stage.set_unk_11e0(handle_706);
    platform::call0(0x8005_ECB0);
    platform::call0(0x800C_D1A0);
    abi_call4!(0x8016_2B00, 18, this, 0, 0);
    let created = abi_call5!(0x8006_4610, 747, 0, 0, 0, 0);
    platform::write_u32(0x8042_A1CC, created);

    abi_call4!(0x8016_2B00, 748, this, 0, 0);
    abi_call4!(0x8016_2B00, 710, this, 0, 0);
    abi_call4!(0x8016_2B00, 719, this, 0, 0);
    let handle_708 = abi_call4!(0x8016_2B00, 708, this, 0, 0);
    stage.set_unk_11d4(handle_708);
    let handle_707 = abi_call4!(0x8016_2B00, 707, this, 0, 0);
    stage.set_unk_11dc(handle_707);
    let handle_715 = abi_call4!(0x8016_2B00, 715, this, 0, 0);
    stage.set_unk_11d8(handle_715);
    let handler = stage.unk_11d8() as usize;
    let handler_fields = UirScStageHandler::at(handler);
    let member = abi_call4!(0x8016_2B00, 716, this, 0, 0);
    handler_fields.set_unk_b0(member);
    let handle_709 = abi_call4!(0x8016_2B00, 709, this, 0, 0);
    platform::write_u32(0x8042_9FDC, handle_709);
    let handle_703 = abi_call4!(0x8016_2B00, 703, this, 0, 0);
    stage.set_unk_11e4(handle_703);

    abi_call1!(0x8006_9150, platform::read_u32(0x8042_9D50));
    abi_call1!(0x800E_4830, 1);
    let mut zero = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call1!(0x800E_4850, (zero.as_mut_ptr() as *mut u32) as usize);
    abi_call2!(
        0x800E_3BA0,
        platform::read_u32(0x8042_A078),
        platform::read_u8(0x8042_A21C)
    );
    abi_call1!(0x8007_6BF0, platform::read_u32(0x8042_9DC0));
    abi_call1!(0x800E_B4C0, platform::read_u32(0x8042_A100));
    abi_call1!(0x8006_6490, platform::read_u32(0x8042_9D40));
    abi_call1!(0x800A_7450, platform::read_u32(0x8042_9F10));
    abi_call1!(0x8008_ECC0, platform::read_u32(0x8042_9EA0));

    if platform::read_u8(0x8042_A21C) != 0 {
        abi_call1!(0x8006_80B0, platform::read_u32(0x8042_9D48));
    } else if display_mode_fields.unk_14() == 2 {
        abi_call1!(0x8006_8140, platform::read_u32(0x8042_9D48));
    } else {
        abi_call1!(0x8006_80B0, platform::read_u32(0x8042_9D48));
        abi_call1!(0x800D_0590, platform::read_u32(0x8042_9FC8));
    }
    platform::call0(0x800F_FFE0);
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807b8ec0` at `0x807B8EC0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b8ec0_FUN_807b8ec0.c`
///
/// # Arguments
/// * `_this` - ignored first argument.
/// * `value` - copied into `r3` by `mr r3,r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `value` must be valid for `0x801648B0`.
///
/// # Confidence
/// high - `mr r3,r4` and the tail `b` are literal; this is one of seven
/// identical forwarders.
pub unsafe fn forward_to_release_table_entry_807b8ec0(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Pushes the screen dimensions into the GX viewport and scissor.
///
/// # Original
/// - Ghidra: `FUN_807b8b90` at `0x807B8B90` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b8b90_FUN_807b8b90.c`
/// - Raw words: `bl 0x80164B30` -> `r1+0x10`; `bl 0x80253E60(&r1+0x10,0,0,0,0,
///   &r1+0xC,&r1+0x8)`; `lfs f1,0x808(0x807D)` + `fmr f2,f1`;
///   `lhz 4(r6)`/`lhz 6(r6)` with `lfd 0x820(0x807D)` and `fsubs` (u16 -> f32
///   magic); `bl 0x801C9C10(f1..f6)`; `bl 0x801C9C60(0,0,w,h)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a seven-word frame from `0x80164B30`, converts the two screen
/// halfwords, and rewrites the GX viewport (six floats) and scissor (four
/// words).
///
/// # Safety
/// `[0x8042A480]` must point at the live screen object and the GX pipeline must
/// be initialised.
///
/// # Confidence
/// medium - all register traffic, the frame layout and the two dimensions are
/// literal; the identification of `0x801C9C10`/`0x801C9C60` as the viewport and
/// scissor setters follows the identical pair used in `stage.rs`
/// (`fn_8008a280`), which calls the same two addresses with six floats and four
/// words. `0x80253E60` has no Rust body, so it is reached through
/// `platform::call7`; `0x801C9C10` needs six floats only, and the unused `u32`
/// of [`call_f32x6_u32`] is the ignored `r3`.
pub unsafe fn set_stage_viewport_scissor_807b8b90() {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 1]);
    frame[0] = call0_ret(0x8016_4B30);
    let mut out_a = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut out_b = crate::platform::GuestLocal::new( [0u32; 1]);
    // unknown: 0x80253E60 fills two float outputs from the frame; the four
    // middle arguments are literal nulls at the call site.
    platform::call7(
        0x8025_3E60,
        frame.as_mut_ptr() as u32,
        0,
        0,
        0,
        0,
        out_a.as_mut_ptr() as u32,
        out_b.as_mut_ptr() as u32,
    );

    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let dim_a = GXRenderModeObj::at(screen).fb_width() as f32;
    let dim_b = GXRenderModeObj::at(screen).efb_height() as f32;
    let zero = platform::read_f32(crate::platform::rel(0x807D_0808));

    call_f32x6_u32(
        0x801C_9C10,
        zero,
        zero,
        dim_a,
        dim_b,
        f32::from_bits(out_a[0]),
        f32::from_bits(out_b[0]),
        0,
    );
    platform::call4(0x801C_9C60, 0, 0, dim_a as u32, dim_b as u32);
}

/// Seeds the world-map player's bookmark bytes from the save record.
///
/// Copies the two global bookmark bytes `0x80315B9C`/`0x80315B9D` into
/// `+0x120C`/`+0x120D`, then derives the stage index from bits 8-11 of the
/// work word at `+4` and the row from its low byte. When the world-map override
/// byte `0x8042A21C` is set, the save record at `[0x80429F7C]` supplies the pair
/// (`+0x22`, `+0x23`) instead and, when the row byte is `0xFF`, the row is
/// replaced by byte `+0x10` of the node behind `[record + 0x0C]`. The stage and
/// row are published to `+0x120E`/`+0x1211`; the node lookup `0x8008E3D0`
/// (stage, row) then yields the two row bytes `+0x0D`/`+0x0E`, stored at
/// `+0x120F`/`+0x1210`.
///
/// # Original
/// - Ghidra: `FUN_807b8a90` at `0x807B_8A90` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b8a90_FUN_807b8a90.c`
/// - Raw words: `lwz r4,0x4(r3)` then `rlwinm r8,r6,24,28,31` (stage, bits
///   8-11) and `rlwinm r4,r6,0,24,31` (row, low byte); the override guard is
///   `lbz r0,-0x5DE4(0x8043)`; the save record is `[0x80429F7C]` with
///   `lwz 0xAF4` (signed) and `lbz 0x22/0x23`; the stage table is
///   `[0x80429E98] + stage*0x3B0` with the usual null-on-`+0x2C == 0` fold.
///   Ghidra drops the second argument of `bl 0x8008E3D0`, but `r4` still holds
///   the row byte from `stb r4,0x1211(r3)`, and the already-translated
///   [`select_world_map_state_807b7540`] calls the same helper as `(stage, row)`.
///
/// # Arguments
/// * `this` - world-map player object; work word `+4`, bookmark bytes
///   `+0x120C..+0x120E`, row bytes `+0x120F..+0x1211`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five bytes of `this` and calls `0x8008E3D0` once.
///
/// # Safety
/// `this` must be live, `[0x80429F7C]` must point at a save record when
/// `0x8042A21C` is set, and `[0x80429E98]` must point at the stage table.
///
/// # Confidence
/// high - every offset, the bit windows, both guards, the `0x3B0` stride and
/// the two node bytes are literal; only the dropped `r4` of `0x8008E3D0` had to
/// be recovered from the register still live at the `bl`.
pub unsafe fn seed_world_map_bookmark_807b8a90(this: usize) {
    let stage_view = DScStage::at(this);
    let fbase = FBase::at(this);
    let bookmark = platform::read_u8(0x8031_5B9D);
    stage_view.set_unk_120c(platform::read_u8(0x8031_5B9C));
    stage_view.set_unk_120d(bookmark);

    let packed = fbase.params();
    let mut stage = (packed >> 8) & 0xF;
    let mut row = packed & 0xFF;
    let mut selection = row;

    if platform::read_u8(0x8042_A21C) != 0 {
        let save = platform::read_u32(0x8042_9F7C) as usize;
        if (DInfo::at(save).unk_af4() as i32) >= 0 {
            stage = DInfo::at(save).unk_22() as u32;
            row = DInfo::at(save).unk_23() as u32;
        }
        selection = row;
        if row == 0xFF {
            let record = platform::read_u32(0x8042_9E98) as usize + stage as usize * 0x3B0;
            let stage_obj = if DCdFile::at(record).areas() != 0 {
                record
            } else {
                0
            };
            selection =
                platform::read_u8(ScStageAreaRecord::at(stage_obj).unk_c() as usize + 0x10) as u32;
        }
    }

    stage_view.set_unk_120e(stage as u8);
    stage_view.set_unk_1211(selection as u8);

    let record = platform::read_u32(0x8042_9E98) as usize + stage as usize * 0x3B0;
    let stage_obj = if DCdFile::at(record).areas() != 0 {
        record
    } else {
        0
    };
    let node = abi_call2!(0x8008_E3D0, stage_obj as u32, selection) as usize;
    let node_view = ScStageNode::at(node);
    stage_view.set_unk_120f(node_view.unk_d());
    stage_view.set_unk_1210(node_view.unk_e());
}

/// Loads the three scene BRRES name tables for the current course, mounts the
/// `scene/scene.brres` scene, and hands the three per-scene resource names to the
/// light/fog sub-objects.
///
/// The body is the tail of a three-table setup: the three 23-entry pointer
/// tables at `0x807D_0828` (`.blight`), `0x807D_0884` (`.blmap`) and
/// `0x807D_08E0` (`.bfog`) are copied on to the stack and then indexed by the
/// 16-bit scene id that `0x8008E6B0` returns for
/// `([0x8042_A1C8] + 0x120E)` (table index) and `+0x120F` (variant byte). Each
/// name is resolved through the archive at `[0x8042_A038] + 4` with the
/// `"Env_course"` group and then installed with `0x807AC270` / `0x807AC260` /
/// `0x807AC280`.
///
/// # Original
/// - Ghidra: `FUN_807b8cb0` at `0x807B8CB0` (516 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b8cb0_FUN_807b8cb0.c`
///
/// # Arguments
/// * `parent` - the object passed in `r4` (the caller's `r3` is dead here); it is
///   forwarded to `0x80164B70` / `0x80164B80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts `scene/scene.brres`, stores `"MainScene"`, writes the byte
/// `0x8042_A225`, and installs three resource objects through the
/// `0x807AC26x`/`0x807AC280` setters.
///
/// # Safety
/// `parent` must be the live scene owner; `[0x8042_A038]` must be a live archive
/// handle and `[0x8042_A1C8]`/`[0x8042_9E98]` the loaded course/table pointers.
///
/// # Confidence
/// medium - every address and displacement is read out of the raw words, and the
/// three copy loops were reconstructed from their `lwzu`/`stwu` pairs (11 pairs
/// plus one trailing word = 23 words from `base+4`). The three tables are read
/// back from their REL addresses instead of being copied to the stack, which is
/// only different if `0x8008E6B0` returns an index >= 23; `0x802C8840` takes
/// `r3`/`f1`/`r4..r6`, so a mixed integer/float signature is needed. The
/// `0x802DCD6C`/`0x802DCDB8` prologue helpers are not emitted.
pub unsafe fn bind_stage_env_resources_807b8cb0(_screen: usize, parent: usize) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let course = platform::read_u32(0x8042_A1C8) as usize;
    let stage_table = platform::read_u32(0x8042_9E98) as usize;

    // observed: `lbz 0x120E` selects the 0x3B0-byte stage record, `lbz 0x120F` is
    // the per-stage variant byte.
    let stage_index = DScStage::at(course).unk_120e() as usize;
    let variant = DScStage::at(course).unk_120f() as u32;

    let mut scene = stage_table + stage_index * 0x3B0;
    let scene_fields = UirScStageScene::at(scene);
    if scene_fields.unk_2c() == 0 {
        scene = 0;
    }

    // observed: 0x800DF180(archive + 4, "Env/course", "scene/scene.brres")
    let mut file = crate::platform::GuestLocal::new( abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), crate::platform::rel(0x8082_0598u32)));
    // observed: 0x8023A2E0(&file, "MainScene") resolves the scene by name.
    let mut resolved = crate::platform::GuestLocal::new( abi_call2!(0x8023_A2E0, (file.as_mut_ptr() as *mut u32) as usize, crate::platform::rel(0x8082_05B8u32)));
    let mut shared = crate::platform::GuestLocal::new( *resolved);
    // observed: 0x802426D0(&resolved, &shared) pairs the two handles.
    abi_call2!(
        0x8024_26D0,
        (resolved.as_mut_ptr() as *mut u32) as usize,
        (shared.as_mut_ptr() as *mut u32) as usize
    );

    // observed: 0x80164B70(parent) yields the scene/light owner; 0.0 at
    // 0x807D_0808, then 0x802C8840(owner, 0.0, &resolved, -1, 3).
    let owner = abi_call1!(0x8016_4B70, parent);
    let owner_fields = UirScStageOwner::at(owner as usize);
    let setup = crate::platform::guest_fn!(0x802C_8840usize, fn(u32, f32, u32, u32, u32));
    setup(owner, 0.0, (resolved.as_mut_ptr() as *mut u32) as usize as u32, 0xFFFF_FFFF, 3);

    // observed: 0x8008E6B0 returns the 16-bit scene id, 0x8008E6E0 the byte
    // latched at 0x8042_A225.
    let scene_id = (abi_call2!(0x8008_E6B0, scene, variant) & 0xFFFF) as u32;
    platform::write_u8(
        0x8042_A225,
        abi_call2!(0x8008_E6E0, scene, variant) as u8,
    );

    // observed 0x807B8E2C/0x807B8E4C/0x807B8E78: the first group indexes
    // `.blight` (table 0x807D_0828), the second `.blmap` (0x807D_0884), the
    // third `.bfog` (0x807D_08E0); each entry is a `char*` name in the
    // "Env_course" group.
    let index = scene_id as usize;
    let light = platform::read_u32(crate::platform::rel(0x807D_0828) + index * 4);
    let light_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), light);
    abi_call2!(crate::platform::rel(0x807A_C270), owner, light_name);

    let holder = owner_fields.unk_14();
    let map = platform::read_u32(crate::platform::rel(0x807D_0884) + index * 4);
    let map_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), map);
    abi_call2!(crate::platform::rel(0x807A_C260), holder, map_name);

    let lights = abi_call1!(0x8016_4B80, parent);
    let fog = platform::read_u32(crate::platform::rel(0x807D_08E0) + index * 4);
    let fog_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), fog);
    abi_call2!(crate::platform::rel(0x807A_C280), lights, fog_name);
}


/// Enables the two objects that belong to the active screen mode.
///
/// # Original
/// - Ghidra: `FUN_807b65c0` at `0x807b65c0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b65c0_FUN_807b65c0.c`
///
/// # Arguments
/// * `actor` - the screen object; its vtable is at `+0`.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// When the byte at `+0xD0` is `0x13` or `0x15`, or the byte at `+0xD1` is
/// `0`, `1`, `3` or `4`, calls vtable slot `+0x20` twice with `(actor, 6, 1)`
/// and `(actor, 7, 1)`.
///
/// # Safety
/// `actor` must be a live object with a valid vtable and at least `0xD2` bytes.
///
/// # Confidence
/// medium - the two byte tests, the mask and both virtual calls are literal; the
/// parameter roles (`6`/`7` = object ids, `1` = visible) are `// inferred:`.
pub unsafe fn enable_mode_screen_objects_807b65c0(actor: usize) -> u32 {
    let actor_view = ScStageActor::at(actor);
    let mode = actor_view.unk_d1();
    let state = actor_view.unk_d0();
    if state == 0x13 || state == 0x15 || mode == 0 || mode == 1 || mode == 3 || mode == 4 {
        let vtable = ptr_at(actor);
        abi_call3!(ptr_at(vtable + 0x20), actor, 6, 1);
        abi_call3!(ptr_at(vtable + 0x20), actor, 7, 1);
    }
    0
}

/// Disables the two objects that belong to the active screen mode.
///
/// # Original
/// - Ghidra: `FUN_807b6660` at `0x807b6660` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6660_FUN_807b6660.c`
///
/// # Arguments
/// * `actor` - the screen object; its vtable is at `+0`.
///
/// # Returns
/// The constant `0`.
///
/// # Side effects
/// With the same guards as [`enable_mode_screen_objects_807b65c0`], calls vtable slot `+0x20` twice
/// with `(actor, 6, 0)` and `(actor, 7, 0)`.
///
/// # Safety
/// `actor` must be a live object with a valid vtable and at least `0xD2` bytes.
///
/// # Confidence
/// medium - identical guards to [`enable_mode_screen_objects_807b65c0`]; only the second virtual
/// argument differs, and the `0`/`1` role is `// inferred:`.
pub unsafe fn disable_mode_screen_objects_807b6660(actor: usize) -> u32 {
    let actor_view = ScStageActor::at(actor);
    let mode = actor_view.unk_d1();
    let state = actor_view.unk_d0();
    if state == 0x13 || state == 0x15 || mode == 0 || mode == 1 || mode == 3 || mode == 4 {
        let vtable = ptr_at(actor);
        abi_call3!(ptr_at(vtable + 0x20), actor, 6, 0);
        abi_call3!(ptr_at(vtable + 0x20), actor, 7, 0);
    }
    0
}

/// Opens a named object archive when it exists.
///
/// # Original
/// - Ghidra: `FUN_807b6d60` at `0x807b6d60` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b6d60_FUN_807b6d60.c`
///
/// # Arguments
/// * `name` - object name, formatted into the archive path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats a 0x24-byte path with `0x802E17DC(buffer, 0x8081FE60, name)`; when
/// `0x8016B410(path)` reports the archive exists, calls `0x80101E20(name)`.
///
/// # Safety
/// `name` must be a NUL-terminated string valid for the formatter.
///
/// # Confidence
/// medium - the format pointer is literal but offset by one from the export's
/// symbol `s_hObject__s_arc_8081fe5f`, so the text is read at `0x8081FE60`
/// (`// observed:` the export's `+ 1`); the archive-exists role of `0x8016B410`
/// is `// inferred:` from [`sc_crsin_execute_state_create_replay_heap_proc`], which uses it the same way.
pub unsafe fn open_named_object_archive_807b6d60(name: usize) {
    let mut path = crate::platform::GuestLocal::new( [0u32; 9]); // observed: the export reserves 0x24 bytes.
    abi_call3!(0x802E_17DC, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_FE60u32), name);
    if abi_call1!(0x8016_B410, path.as_ptr() as u32) != 0 {
        abi_call1!(0x8010_1E20, name);
    }
}

/// Spawns the child records of a player/course row and fills the handle block.
///
/// Calls `0x807B87F0`, plays cue `699` for modes 2/3, stores the `0x2CD` handle
/// in `0x8042A1F0`, and then assigns the `+0x11E8..+0x1204` handles from the
/// `0x80162B00` records `0x2C0`, `0x2D7`, `0x2D8`, `0x2D9`, `0x2DA`, ten
/// `0x2DB`, `0x2DC`, `0x2DD`, `0x2DE`, `0x2E7` and `0x2E8`.
///
/// # Original
/// - Ghidra: `FUN_807b7080` at `0x807B7080` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7080_FUN_807b7080.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`), which the translate had already
///   dropped. The prologue `bl` returns no value; `mr r31,r3` is the incoming
///   owner.
/// - Corrected: the epilogue is `li r3,1` before the restore, so the routine
///   returns `1`.
///
/// # Arguments
/// * `this` - the board owner, incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the global handle `0x8042A1F0`, the `+0x11E8..+0x1204` handle block
/// and the ten `+0xB4..+0xD8` slots of the `0x2D9` record; plays cue `699`.
///
/// # Safety
/// `this` must be live and the `0x80162B00` record
/// ids must exist. The `0x80315B9D`/`0x8042A21F` mode bytes decide which optional
/// records are spawned.
///
/// # Confidence
/// medium - every record id, store offset and global is literal; `0x807B87F0`
/// is unclaimed and is called by address.
pub unsafe fn spawn_stage_child_records_807b7080(this: usize) -> u32 {
    let stage = DScStage::at(this);
    platform::call1(crate::platform::rel(0x807B_87F0), this as u32);

    let mode = platform::read_u32(0x8042_A204);
    if mode.wrapping_sub(2) < 2 {
        abi_call4!(0x8006_C6B0, 699, this, 0, 0);
    }

    let primary = abi_call4!(0x8016_2B00, 0x2CD, this, 0, 0);
    platform::write_u32(0x8042_A1F0, primary);
    let handle = abi_call4!(0x8016_2B00, 0x2C0, this, 0, 0);
    stage.set_unk_1204(handle);
    // observed: the global is loaded again after the call.
    UirScStagePrimary::at(platform::read_u32(0x8042_A1F0) as usize).set_unk_ac(handle);
    stage.set_unk_11f4(0);

    if platform::read_u32(0x8042_A220) == 0 {
        stage.set_unk_11e8(0);
        stage.set_unk_11ec(0);
    } else {
        let value = abi_call4!(0x8016_2B00, 0x2D7, this, 0, 0);
        stage.set_unk_11e8(value);
        let value = abi_call4!(0x8016_2B00, 0x2D8, this, 0, 0);
        stage.set_unk_11ec(value);
        let value = abi_call4!(0x8016_2B00, 0x2DE, this, 0, 0);
        stage.set_unk_11f4(value);
    }

    if platform::read_u8(0x8031_5B9D) == 0x28 {
        let record = abi_call4!(0x8016_2B00, 0x2D9, this, 0, 0) as usize;
        let record_view = ScStageRecord::at(record);
        stage.set_unk_11f0(record as u32);
        let value = abi_call4!(0x8016_2B00, 0x2DA, this, 0, 0);
        record_view.set_unk_b0(value);
        for index in 0..10usize {
            let value = abi_call4!(0x8016_2B00, 0x2DB, this, 0, 0);
            ScStageRow4::at(record + index * 4).set_unk_b4(value);
        }
        let value = abi_call4!(0x8016_2B00, 0x2DC, this, 0, 0);
        record_view.set_unk_dc(value);
        record_view.set_unk_e0(handle);
        let value = abi_call4!(0x8016_2B00, 0x2DE, this, 0, 0);
        stage.set_unk_11f4(value);
    } else {
        stage.set_unk_11f0(0);
    }

    // observed: the mode word is loaded again here.
    if platform::read_u32(0x8042_A204) == 4 {
        let value = abi_call4!(0x8016_2B00, 0x2DD, this, 0, 0);
        stage.set_unk_11f8(value);
    } else {
        stage.set_unk_11f8(0);
    }

    if platform::read_u8(0x8042_A21F) == 0 {
        stage.set_unk_11fc(0);
        stage.set_unk_1200(0);
    } else {
        let value = abi_call4!(0x8016_2B00, 0x2E7, this, 0, 0);
        stage.set_unk_11fc(value);
        let value = abi_call4!(0x8016_2B00, 0x2E8, this, 0, 0);
        stage.set_unk_1200(value);
    }
    1
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;
    use crate::game::layouts::{ScStageLoopLimit};
    use crate::game::layouts::{UirScStageWorld};


/// Clears the 15-word effect bit table at `0x803741BC`.
///
/// `0x800B54C0(table, count)` is the shared bit-table reset helper.
///
/// # Original
/// - Ghidra: `FUN_801025C0` at `0x801025C0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801025c0_FUN_801025c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears 15 words of BSS.
///
/// # Safety
/// `0x803741BC` must be writable for `15 * 4` bytes.
///
/// # Confidence
/// high - both constants are literal.
pub unsafe fn wm_effect_bit_table_init() {
    platform::call2(FUN_800B54C0, EFFECT_BIT_TABLE as u32, 0x0F);
}

/// Returns the current attachment/contact mode.
///
/// # Original
/// - Ghidra: `FUN_80144D50` at `0x80144D50` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80144d50_FUN_80144d50.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at `r13 - 0x6674` (`0x8042900C`). [`d_ac_py_set_scene_change_info`] compares it
/// against `1`, `2` and `3`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The small-data slot must be readable.
///
/// # Confidence
/// high - the body is a single `r13`-relative load. The role is inferred from
/// the three call sites in [`d_ac_py_set_scene_change_info`].
pub unsafe fn sc_stage_get_exit_mode() -> u32 {
    platform::read_u32(W101_SDA_6674)
}

/// Wraps a height value back into the current camera window.
///
/// The value is shifted by `r2-0x5F50` while it lies outside the lower/upper
/// bounds returned by `0x800789A0`/`0x80078B40`, for at most two iterations,
/// and the loop stops early in the special single-screen mode.
///
/// # Original
/// - Ghidra: `FUN_80101AA0` at `0x80101AA0` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80101aa0_FUN_80101aa0.c`
///
/// # Arguments
/// * `value` - height to wrap (incoming `f1`).
///
/// # Returns
/// The wrapped height.
///
/// # Side effects
/// Calls `0x800789A0`/`0x80078B40` up to four times.
///
/// # Safety
/// The SDA world object must be live and both bound functions must return
/// doubles.
///
/// # Confidence
/// medium - the wrap loop, the iteration cap and the early-out are literal; the
/// camera roles of the two bound calls are inferred from their use.
pub unsafe fn sc_stage_get_loop_pos_x(mut value: f64) -> f64 {
    let world = platform::read_u32(W103_SDA_58B0);
    let world_fields = UirScStageWorld::at(world as usize);
    let mode = platform::read_i32(W103_SDA_5478);
    let limit_object = platform::read_u32(W103_SDA_54B8) as usize;
    let limit_view = ScStageLoopLimit::at(limit_object);
    if mode != 0 {
        let margin = read_f32(W103_R2_5F50) as f64;
        let step = world_fields.unk_8fea0() as f64;
        let mut iterations = 0;
        loop {
            let lower = (call_u32_f64(W103_FUN_800789A0, world) - margin) as f32 as f64;
            let upper = (margin + call_u32_f64(W103_FUN_80078B40, world)) as f32 as f64;
            if !(value < lower || upper < value) {
                break;
            }
            let lower = call_u32_f64(W103_FUN_800789A0, world);
            if lower <= value {
                let upper = call_u32_f64(W103_FUN_80078B40, world);
                if upper < value {
                    value = (value - step) as f32 as f64;
                }
            } else {
                value = (value + step) as f32 as f64;
            }
            iterations += 1;
            if iterations > 1
                && (mode == 1
                    || (limit_view.unk_120c() == 0x01
                        && limit_view.unk_120d() == 0x17
                        && limit_view.unk_120e() == 0))
            {
                break;
            }
        }
    }
    value
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005EC90 - SDA byte at 0x8042A21C
// ---------------------------------------------------------------------------

/// Returns the SDA byte at `0x8042A21C` (`r13 - 0x5464`).
///
/// # Original
/// - Ghidra: `FUN_8005EC90` at `0x8005EC90` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8005ec90_FUN_8005ec90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte; the export gives no further role.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x8042A21C` must be readable.
///
/// # Confidence
/// high - the body is one load from a fixed address.
pub unsafe fn sc_stage_get_course_in() -> u8 {
    platform::read_u8(W88_BYTE_8042A21C)
}
}

