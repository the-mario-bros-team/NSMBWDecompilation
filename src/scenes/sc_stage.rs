//! `dScStage_c`: 22 functions.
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

    // observed 0x807B7B5C: `b 0x807B7B70`, whose `stwu r1,-0x30(r1)` frame
    // holds mode 0's body; its callees run below that frame.
    platform::in_frame(crate::platform::rel(0x807B_7B70u32), || {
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
            platform::in_frame(crate::platform::rel(0x807B_7D60u32), || fn_807b7d60());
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
pub unsafe fn fn_807b8c50(screen: usize) {
    // inferred: the sibling key of `fn_807b5bf0` with the last two words zero.
    abi_call6!(0x8000_7610, platform::read_u32(0x8042_AE10), 0x24, 8, 2, 0, 0);
    abi_call2!(crate::platform::rel(0x807B_8CB0), screen, 0);
}

/// Returns the boss name/model table for the current world.
///
/// Nine cases cover worlds `0`..`8`. Each case stores the number of entries in
/// `*count_out` and returns the address of that world's string-pointer table.
///
/// # Original
/// - Ghidra: `FUN_807b92c0` at `0x807b92c0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b92c0_FUN_807b92c0.c`
///
/// # Arguments
/// * `count_out` - receives the table length for the selected world.
///
/// # Returns
/// Address of the world's table (`0x80820818`, `0x80820848`, `0x80820878`,
/// `0x808208A8`, `0x808208E8`, `0x80820948`, `0x80820980`, `0x808209C8`,
/// `0x808340E4`), or `0x80430000` for a world outside `0`..`8`.
///
/// # Side effects
/// Writes `*count_out` for every in-range world. The out-of-range path writes
/// nothing.
///
/// # Safety
/// `count_out` must be a writable 4-byte word.
///
/// # Confidence
/// medium - the switch, all nine counts and all nine table addresses are
/// literal; that the tables hold boss names/models is `// inferred:` from the
/// `larry`/`lemmy`/`wendy`/`morton`/`ludwig`/`kameck` string symbols.
pub unsafe fn fn_807b92c0(count_out: usize) -> usize {
    // unknown: the C seeds the result with 0x80430000, which looks like
    // Ghidra's uninitialised-register value rather than a real table.
    const DEFAULT_TABLE: usize = 0x8043_0000;
    match platform::read_u8(0x8042_A24D) {
        0 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0818) // "larry"
        }
        1 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0848)
        }
        2 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0878) // "lemmy"
        }
        3 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_08A8) // "wendy"
        }
        4 => {
            platform::write_u32(count_out, 4);
            crate::platform::rel(0x8082_08E8)
        }
        5 => {
            platform::write_u32(count_out, 4);
            crate::platform::rel(0x8082_0948) // "morton"
        }
        6 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0980) // "ludwig"
        }
        7 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_09C8) // "kameck"
        }
        8 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8083_40E4)
        }
        _ => DEFAULT_TABLE,
    }
}

/// Returns the course-object table for the current world.
///
/// # Original
/// - Ghidra: `FUN_807b9390` at `0x807b9390` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b9390_FUN_807b9390.c`
///
/// # Arguments
/// * `count_out` - receives the table length for the selected world.
///
/// # Returns
/// Address of the world's table (`0x80820800`, `0x80820830`, `0x80820860`,
/// `0x8082088C`, `0x808340E0`, `0x80820920`, `0x80820968`, `0x808209A8`,
/// `0x808209E0`), or `0x80430000` for a world outside `0`..`8`.
///
/// # Side effects
/// Writes `*count_out` for every in-range world; the out-of-range path writes
/// nothing.
///
/// # Safety
/// `count_out` must be a writable 4-byte word.
///
/// # Confidence
/// medium - the switch, the nine counts and the nine table addresses are
/// literal; the object-table role is `// inferred:` from the
/// `cobPeachCastle`/`cobSandpillar`/`cobKiller`/`cobTsuta`/`cobKoopaCastle`/
/// `cobBoard` symbols stored in those tables.
pub unsafe fn fn_807b9390(count_out: usize) -> usize {
    // unknown: same sentinel as `fn_807b92c0`.
    const DEFAULT_TABLE: usize = 0x8043_0000;
    match platform::read_u8(0x8042_A24D) {
        0 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_0800) // "cobPeachCastle"
        }
        1 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0830) // "cobSandpillar"
        }
        2 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_0860) // "cobHatenaSwitch"
        }
        3 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_088C) // "CS_W4_Palm"
        }
        4 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8083_40E0)
        }
        5 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_0920) // "cobKiller"
        }
        6 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0968) // "cobTsuta"
        }
        7 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_09A8) // "cobKoopaCastle"
        }
        8 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_09E0) // "cobBoard"
        }
        _ => DEFAULT_TABLE,
    }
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
pub unsafe fn fn_807b83b0(this: u32) -> u32 {
    (platform::call1(0x800E_1BE0, this) != 0) as u32
}

/// Sets up the stage/world-map scene after load (mirror half of
/// [`fn_807b77e0`]).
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
pub unsafe fn fn_807b84c0(this: usize) {
    let stage_index = platform::read_u8(this + 0x120E) as usize;
    let record = platform::read_u32(0x8042_9E98) as usize + stage_index * 0x3B0;
    let stage = if platform::read_u32(record + 0x2C) != 0 {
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
                platform::read_u32(platform::read_u32(0x8042_A028) as usize + 4 + i * 4)
            );
        }
    } else {
        for i in 0..4usize {
            abi_call1!(
                0x800D_C9A0,
                platform::read_u32(platform::read_u32(0x8042_A028) as usize + 4 + i * 4)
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
    let base = platform::read_u16(platform::read_u32(stage + 0xC) as usize + 10) as i16 as i32;
    let bookmark = platform::read_u8(this + 0x120D);
    let mut frame = base;
    if platform::read_i32(platform::read_u32(0x8042_9F7C) as usize + 0xAF4) < 0
        && (bookmark < 0x20 || bookmark > 0x23)
    {
        frame = base + 200;
        let players = call0_ret(0x8005_FFB0) as i32;
        let inverted = players ^ 1;
        let condition = (inverted >> 1).wrapping_sub(inverted & players);
        // observed: `rlwinm. r0,r0,1,31,31` tests bit 30, not the sign bit.
        if ((condition as u32) & 0x4000_0000) != 0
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
pub unsafe fn fn_807b87f0(this: usize) {
    let display_mode = platform::read_u32(0x8042_9FC0) as usize;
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
    platform::write_u32(this + 0x11E0, handle_706);
    platform::call0(0x8005_ECB0);
    platform::call0(0x800C_D1A0);
    abi_call4!(0x8016_2B00, 18, this, 0, 0);
    let created = abi_call5!(0x8006_4610, 747, 0, 0, 0, 0);
    platform::write_u32(0x8042_A1CC, created);

    abi_call4!(0x8016_2B00, 748, this, 0, 0);
    abi_call4!(0x8016_2B00, 710, this, 0, 0);
    abi_call4!(0x8016_2B00, 719, this, 0, 0);
    let handle_708 = abi_call4!(0x8016_2B00, 708, this, 0, 0);
    platform::write_u32(this + 0x11D4, handle_708);
    let handle_707 = abi_call4!(0x8016_2B00, 707, this, 0, 0);
    platform::write_u32(this + 0x11DC, handle_707);
    let handle_715 = abi_call4!(0x8016_2B00, 715, this, 0, 0);
    platform::write_u32(this + 0x11D8, handle_715);
    let handler = platform::read_u32(this + 0x11D8) as usize;
    let member = abi_call4!(0x8016_2B00, 716, this, 0, 0);
    platform::write_u32(handler + 0xB0, member);
    let handle_709 = abi_call4!(0x8016_2B00, 709, this, 0, 0);
    platform::write_u32(0x8042_9FDC, handle_709);
    let handle_703 = abi_call4!(0x8016_2B00, 703, this, 0, 0);
    platform::write_u32(this + 0x11E4, handle_703);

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
    } else if platform::read_u32(display_mode + 0x14) == 2 {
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
pub unsafe fn fn_807b8ec0(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Shuts the course scene down and restores the default render state.
///
/// # Original
/// - Ghidra: `FUN_807b90f0` at `0x807B90F0` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807b90f0_FUN_807b90f0.c`
///
/// # Arguments
/// None; the routine works on the two globals `0x8042A284` (scene) and
/// `0x8042A234` (sound/effect manager).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `0x80169220` slot to `0x8042A284 + 0x20C`, releases the ten
/// `0x8016xxxx` layers, flushes the effect manager, clears font slots `3` and
/// `2`, and - when the byte at `0x80429F7C + 0x394` is set - runs the full
/// second display-list pass (including the `+0xAFC` font reset loops) and
/// flushes the effect manager again.
///
/// # Safety
/// The NW4R display list, the scene at `0x8042A284` and the screen object at
/// `0x80429F7C` must be initialised.
///
/// # Confidence
/// high - every call, argument and guard is literal; the only inferred part is
/// the role of the two global objects, taken from the sibling bodies that use
/// the same `0x8016xxxx` sequence.
pub unsafe fn fn_807b90f0() {
    let layer = call0_ret(0x8016_4B40);
    abi_call2!(
        0x8016_9220,
        layer,
        platform::read_u32(0x8042_A284) + 0x20C
    );
    abi_call1!(0x8016_4C10, 0);
    abi_call1!(0x8016_4CD0, 0);
    abi_call1!(0x8016_4D60, 0);
    abi_call1!(0x802D_2F80, 0);
    platform::call0(0x8016_4E30);
    platform::call0(0x8016_4E40);
    abi_call1!(0x8016_4B90, 0);
    abi_call1!(crate::platform::rel(0x807B_A750), platform::read_u32(0x8042_A234));
    platform::call0(0x8016_3220);
    platform::call0(0x8000_67B0);
    abi_call2!(0x8009_3F10, 0, 3);
    abi_call2!(0x8009_3F10, 0, 2);

    let screen = platform::read_u32(0x8042_9F7C) as usize;
    if platform::read_u8(screen + 0x394) != 0 {
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call1!(0x8016_4B50, 1);
        platform::call0(0x8006_CAE0);
        abi_call1!(0x8016_4C10, 1);
        abi_call1!(0x8016_4CD0, 1);
        abi_call1!(0x8016_4D60, 1);
        platform::call0(0x8016_4D50);
        platform::call0(0x8016_4E30);
        platform::call0(0x8016_4E40);
        abi_call1!(0x8016_4B90, 1);
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call3!(0x801C_8E70, 0, 7, 0);
        abi_call2!(0x8000_67D0, 0x80, 0x92);
        abi_call1!(0x8016_4B50, 1);
        platform::call0(0x8006_CB40);
        abi_call1!(0x8016_4C10, 1);
        abi_call1!(0x8016_4CD0, 1);
        abi_call1!(0x8016_4D60, 1);
        platform::call0(0x8016_4D50);
        platform::call0(0x8016_4E30);
        platform::call0(0x8016_4E40);
        abi_call1!(0x8016_4B90, 1);
        if platform::read_u8(screen + 0xAFC) != 0 {
            for i in 0..4u32 {
                abi_call2!(0x8009_3F10, 0, i + 0xB);
            }
            for i in 0..4u32 {
                abi_call2!(0x8009_3F10, 0, i + 7);
            }
        }
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call2!(0x8000_67D0, 0x92, 0xFF);
        platform::call0(0x8016_3170);
        abi_call1!(0x8016_4B50, 0);
        abi_call1!(crate::platform::rel(0x807B_A750), platform::read_u32(0x8042_A234));
    }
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
pub unsafe fn fn_807b8b90() {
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
    let dim_a = platform::read_u16(screen + 4) as f32;
    let dim_b = platform::read_u16(screen + 6) as f32;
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
///   [`fn_807b7540`] calls the same helper as `(stage, row)`.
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
pub unsafe fn fn_807b8a90(this: usize) {
    let bookmark = platform::read_u8(0x8031_5B9D);
    platform::write_u8(this + 0x120C, platform::read_u8(0x8031_5B9C));
    platform::write_u8(this + 0x120D, bookmark);

    let packed = platform::read_u32(this + 4);
    let mut stage = (packed >> 8) & 0xF;
    let mut row = packed & 0xFF;
    let mut selection = row;

    if platform::read_u8(0x8042_A21C) != 0 {
        let save = platform::read_u32(0x8042_9F7C) as usize;
        if platform::read_i32(save + 0xAF4) >= 0 {
            stage = platform::read_u8(save + 0x22) as u32;
            row = platform::read_u8(save + 0x23) as u32;
        }
        selection = row;
        if row == 0xFF {
            let record = platform::read_u32(0x8042_9E98) as usize + stage as usize * 0x3B0;
            let stage_obj = if platform::read_u32(record + 0x2C) != 0 {
                record
            } else {
                0
            };
            selection =
                platform::read_u8(platform::read_u32(stage_obj + 0xC) as usize + 0x10) as u32;
        }
    }

    platform::write_u8(this + 0x120E, stage as u8);
    platform::write_u8(this + 0x1211, selection as u8);

    let record = platform::read_u32(0x8042_9E98) as usize + stage as usize * 0x3B0;
    let stage_obj = if platform::read_u32(record + 0x2C) != 0 {
        record
    } else {
        0
    };
    let node = abi_call2!(0x8008_E3D0, stage_obj as u32, selection) as usize;
    platform::write_u8(this + 0x120F, platform::read_u8(node + 0xD));
    platform::write_u8(this + 0x1210, platform::read_u8(node + 0xE));
}

/// Loads the three scene BRRES name tables for the current course, mounts the
/// `scene/scene.brres` scene, and hands the three per-scene resource names to the
/// light/fog sub-objects.
///
/// The body is the tail of a three-table setup: the three 23-entry pointer
/// tables at `0x807D_0828` (`.blight`), `0x807D_0884` (`.blmap`) and
/// `0x807D_08E0` (`.bfog`) are copied on to the stack and then indexed by the
/// 16-bit scene id that `0x8008E6B0` returns for
/// `([0x8043_A1C8] + 0x120E)` (table index) and `+0x120F` (variant byte). Each
/// name is resolved through the archive at `[0x8043_A038] + 4` with the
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
/// `0x8043_A225`, and installs three resource objects through the
/// `0x807AC26x`/`0x807AC280` setters.
///
/// # Safety
/// `parent` must be the live scene owner; `[0x8043_A038]` must be a live archive
/// handle and `[0x8043_A1C8]`/`[0x8043_9E98]` the loaded course/table pointers.
///
/// # Confidence
/// medium - every address and displacement is read out of the raw words, and the
/// three copy loops were reconstructed from their `lwzu`/`stwu` pairs (11 pairs
/// plus one trailing word = 23 words from `base+4`). The three tables are read
/// back from their REL addresses instead of being copied to the stack, which is
/// only different if `0x8008E6B0` returns an index >= 23; `0x802C8840` takes
/// `r3`/`f1`/`r4..r6`, so a mixed integer/float signature is needed. The
/// `0x802DCD6C`/`0x802DCDB8` prologue helpers are not emitted.
pub unsafe fn fn_807b8cb0(parent: usize) {
    let archive = platform::read_u32(0x8043_A038) as usize;
    let course = platform::read_u32(0x8043_A1C8) as usize;
    let stage_table = platform::read_u32(0x8043_9E98) as usize;

    // observed: `lbz 0x120E` selects the 0x3B0-byte stage record, `lbz 0x120F` is
    // the per-stage variant byte.
    let stage_index = platform::read_u8(course + 0x120E) as usize;
    let variant = platform::read_u8(course + 0x120F) as u32;

    let mut scene = stage_table + stage_index * 0x3B0;
    if platform::read_i32(scene + 0x2C) == 0 {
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
    let setup = crate::platform::guest_fn!(0x802C_8840usize, fn(u32, f32, u32, u32, u32));
    setup(owner, 0.0, (resolved.as_mut_ptr() as *mut u32) as usize as u32, 0xFFFF_FFFF, 3);

    // observed: 0x8008E6B0 returns the 16-bit scene id, 0x8008E6E0 the byte
    // latched at 0x8043_A225.
    let scene_id = (abi_call2!(0x8008_E6B0, scene, variant) & 0xFFFF) as u32;
    platform::write_u8(
        0x8043_A225,
        abi_call2!(0x8008_E6E0, scene, variant) as u8,
    );

    // observed: fog table 0x807D_08E0, map table 0x807D_0884, light table
    // 0x807D_0828; each entry is a `char*` name in the "Env_course" group.
    let index = scene_id as usize;
    let fog = platform::read_u32(crate::platform::rel(0x807D_08E0) + index * 4);
    let fog_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), fog);
    abi_call2!(crate::platform::rel(0x807A_C270), owner, fog_name);

    let holder = platform::read_u32(owner as usize + 0x14);
    let map = platform::read_u32(crate::platform::rel(0x807D_0884) + index * 4);
    let map_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), map);
    abi_call2!(crate::platform::rel(0x807A_C260), holder, map_name);

    let lights = abi_call1!(0x8016_4B80, parent);
    let light = platform::read_u32(crate::platform::rel(0x807D_0828) + index * 4);
    let light_name = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8082_05ACu32), light);
    abi_call2!(crate::platform::rel(0x807A_C280), lights, light_name);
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

