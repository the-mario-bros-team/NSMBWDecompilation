//! `dScStage_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs`, `src/game/worldmap.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::bases::*;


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
pub unsafe fn fn_807b7500(object: usize, count: i32) -> usize {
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
pub unsafe fn fn_807b77e0(this: usize) -> u32 {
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
            let pane = platform::read_u32(panes + 4 + 4 * i) as usize;
            let on = platform::read_u32(0x8035_4E50 + 4 * i) != 0;
            platform::write_u8(pane + 0x54, on as u8);
        }
    }

    // observed: `cntlzw(0x80315B98 - 4) >> 5` is true exactly when the word is 4.
    platform::write_u8(0x8042_A21E, (platform::read_u32(0x8031_5B98) == 4) as u8);

    let panes = platform::read_u32(0x8042_A028) as usize;
    for i in 0..4usize {
        abi_call1!(0x800D_C9A0, platform::read_u32(panes + 4 + 4 * i));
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

/// Selects the world-map "scene ready" path: either the tutorial exit handler or
/// the normal map spin-up, plus the coin/stage progress bookkeeping.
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
pub unsafe fn fn_807b7f30(this: usize) {
    let world = platform::read_u32(0x8042_A1C8) as usize;
    let x = platform::read_u8(world + 0x120C);
    let y = platform::read_u8(world + 0x120D);

    if platform::read_u32(0x8031_5B98) == 0 {
        let screen = platform::read_u32(0x8042_9F7C) as usize;
        platform::write_u32(screen + 0x60, 1);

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

/// Rebuilds the world-map screen object's transform template and its two slot
/// tables.
///
/// # Original
/// - Ghidra: `FUN_807b7d60` at `0x807B7D60` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b7d60_FUN_807b7d60.c`
///
/// This is the alternate arm of [`fn_807b7f30`] (called as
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
/// the same screen object [`fn_807b7f30`] writes), fills `0x80354E60`/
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
pub unsafe fn fn_807b7d60() {
    let src = 0x8035_8D54usize;
    let screen = platform::read_u32(0x8042_9F7C) as usize;

    // observed: field-by-field template copy; the five bytes at `+0x18..+0x1C`
    // are stored as bytes, so `+0x25..+0x27` of the screen object are left
    // untouched and this is not a plain 0x30-byte block move.
    platform::write_u32(screen + 0x0C, platform::read_u32(src + 0x04));
    platform::write_u32(screen + 0x10, platform::read_u32(src + 0x08));
    platform::write_u32(screen + 0x14, platform::read_u32(src + 0x0C));
    platform::write_u32(screen + 0x18, platform::read_u32(src + 0x10));
    platform::write_u32(screen + 0x1C, platform::read_u32(src + 0x14));
    for i in 0..5usize {
        platform::write_u8(screen + 0x20 + i, platform::read_u8(src + 0x18 + i));
    }
    platform::write_u32(screen + 0x28, platform::read_u32(src + 0x20));
    platform::write_u32(screen + 0x2C, platform::read_u32(src + 0x24));
    platform::write_u32(screen + 0x30, platform::read_u32(src + 0x28));
    platform::write_u32(screen + 0x34, platform::read_u32(src + 0x2C));
    platform::write_u32(screen + 0x38, platform::read_u32(src + 0x30));
    platform::write_u8(screen + 0x380, platform::read_u8(src + 0x34));

    // observed: slot permutation tables, both indexed by the four words at
    // template `+0x48` and carrying either the running index or the matching
    // `+0x68 + k` byte (`stwx` writes a zero-extended byte as a word).
    for k in 0..4usize {
        let slot = platform::read_u32(src + 0x48 + k * 4) as usize;
        platform::write_u32(0x8035_4E60 + slot * 4, k as u32);
        platform::write_u32(
            0x8035_4E50 + slot * 4,
            platform::read_u8(src + 0x68 + k) as u32,
        );
    }

    for i in 0..4usize {
        platform::write_u32(0x8035_4E70 + i * 4, platform::read_u32(src + 0x58 + i * 4));
        platform::write_u32(0x8035_4E90 + i * 4, platform::read_u32(src + 0x7C + i * 4));
        platform::write_u32(0x8035_4E80 + i * 4, platform::read_u32(src + 0x8C + i * 4));
        platform::write_u32(0x8035_4EA0 + i * 4, platform::read_u32(src + 0x6C + i * 4));
    }

    platform::write_u32(0x8042_9CC0, platform::read_u32(src + 0x44));
    platform::write_u8(0x8042_A178, platform::read_u8(0x8042_A179));
    platform::write_u8(0x8042_A180, platform::read_u8(0x8042_A181));
    platform::write_u8(screen + 0x6C, 0);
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
/// [`fn_807b84c0`]/[`fn_807b23b0`] usage of the same globals.
pub unsafe fn fn_807b7540(this: usize) {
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

    let bookmark = platform::read_u8(this + 0x120D);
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
        + platform::read_u8(this + 0x120E) as usize * 0x3B0;
    let stage = if platform::read_u32(record + 0x2C) != 0 {
        record
    } else {
        0
    };

    if special {
        let node = abi_call3!(
            0x8008_E410,
            stage,
            platform::read_u8(this + 0x120F) as u32,
            0
        ) as usize;
        if node != 0 {
            let kind = platform::read_u8(node + 0x16);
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
        platform::read_u8(this + 0x1211) as u32
    ) as usize;
    let kind = platform::read_u8(node + 0xB);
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
pub unsafe fn fn_807b73d0(this: usize) -> usize {
    abi_call1!(0x800E_19B0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8082_05C8));

    abi_call3!(0x8015_F600, this + 0x78, crate::platform::rel(0x8081_FEA8u32), 8);
    platform::write_u32(0x8042_A008, (this + 0x80) as u32);

    abi_call1!(0x800D_09A0, this + 0xC4);
    abi_call1!(0x8006_6380, this + 0xE4);
    platform::write_u32(this + 0x494, 0);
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
    platform::write_u32(this + 0xF6C, 0);
    platform::write_u32(0x8042_9EA0, (this + 0xF74) as u32);
    platform::write_u32(this + 0x70, (this + 0x78) as u32);
    platform::write_u32(0x8042_A1C8, this as u32);
    platform::write_u32(this + 0x11E4, 0);
    platform::write_u32(0x8042_A1F0, 0);

    this
}

/// Dispatches the world-map screen's per-frame mode and runs the course-entry
/// bookkeeping for mode `0`.
///
/// `*(0x8042900C)` selects the arm: `0` runs the entry bookkeeping below, `1`
/// tail-calls [`fn_807b7f30`] and anything else tail-calls [`fn_807b7d60`].
/// Mode `0` bails out when the world byte `+0x120C` is `>= 10` or `+0x120D` is
/// `>= 0x2A`. It copies the four template words `0x80358DE0..0x80358DEC` into
/// `0x80354E80..0x80354E8C` when `0x8042A220` is set, opens the coin/star
/// handle through `0x800E0380(*(0x8042A040), -1)`, and - only while
/// `0x80315B98 == 0` - refreshes the screen: `0x8008EDB0(*(0x80429F7C) + 8)`
/// for every row outside `0x19..0x1F` and not `0x28`, the `0x800CE260` +
/// three-entry `0x800CE180` update when `0x8005FFB0() == 1`, and the two byte
/// clears at `0x8042A178`/`0x8042A180`. It then publishes the entry gate and
/// coordinate pair through `0x800FB9E0` and, if `0x80315B98 != 0`, refreshes
/// the template screens via [`fn_807b7d60`].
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
pub unsafe fn fn_807b7b40(this: usize) {
    let mode = platform::read_u32(0x8042_900C);
    if mode != 0 {
        if mode == 1 {
            fn_807b7f30(this);
        } else {
            fn_807b7d60();
        }
        return;
    }

    // observed: `_savegpr` returns the incoming r3 unchanged, so `this` is only
    // needed for the tail calls above.
    let world = platform::read_u32(0x8042_A1C8) as usize;
    let x = platform::read_u8(world + 0x120C);
    let y = platform::read_u8(world + 0x120D);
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
                    platform::read_u8(crate::platform::rel(0x807D_0810) + index)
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
        fn_807b7d60();
    }
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;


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
/// The word at `r13 - 0x6674` (`0x8042900C`). [`fn_80144b20`] compares it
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
/// the three call sites in [`fn_80144b20`].
pub unsafe fn fn_80144d50() -> u32 {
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
pub unsafe fn fn_80101aa0(mut value: f64) -> f64 {
    let world = platform::read_u32(W103_SDA_58B0);
    let mode = platform::read_i32(W103_SDA_5478);
    let limit_object = platform::read_u32(W103_SDA_54B8) as usize;
    if mode != 0 {
        let margin = read_f32(W103_R2_5F50) as f64;
        let step = read_f32(world as usize + 0x8FEA0) as f64;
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
                    || (platform::read_u8(limit_object + 0x120C) == 0x01
                        && platform::read_u8(limit_object + 0x120D) == 0x17
                        && platform::read_u8(limit_object + 0x120E) == 0))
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
pub unsafe fn fn_8005ec90() -> u8 {
    platform::read_u8(W88_BYTE_8042A21C)
}
}

