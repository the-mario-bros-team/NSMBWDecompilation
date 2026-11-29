//! `dCharacterChangeSelectContents_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dCharacterChangeSelectBase_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807D1EB0` at `+0x60`, and builds the NW4R layout at `+0x70`. The
/// interface group at `+0x20C..+0x220` is assembled around context
/// `0x80822F60` (the first `dCharacterChangeSelectContents_c` descriptor),
/// then the final interface vtable `0x807D1F00` replaces `+0x20C`. `+0x29C`
/// is cleared and `+0x288` receives the low four bits of the object word at
/// `+0x04`.
///
/// # Original
/// `FUN_80605400`, `0x80605400`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/80605400_FUN_80605400.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`, `+0x20C..+0x220`, `+0x288` and `+0x29C`.
///
/// # Safety
/// `actor` must point to at least 0x2A0 writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dCharacterChangeSelectBase_c` table and vtable family.
pub unsafe fn fn_80605400(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x807D_1EB0));
    abi_call1!(0x800C_8950, actor + 0x70);
    platform::write_u32(actor + 0x20C, crate::platform::rel(0x807D_1F30));
    platform::write_u32(actor + 0x210, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x214, crate::platform::rel(0x807D_1F60));
    platform::write_u32(actor + 0x218, crate::platform::rel(0x807D_1F78));
    platform::write_u32(actor + 0x21C, actor as u32);
    platform::write_u32(actor + 0x220, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x224,
        actor + 0x210,
        actor + 0x214,
        crate::platform::rel(0x8082_2F60u32)
    );
    platform::write_u32(actor + 0x20C, crate::platform::rel(0x807D_1F00));
    platform::write_u8(actor + 0x29C, 0);
    platform::write_u32(actor + 0x288, platform::read_u32(actor + 0x04) & 0xF);
    actor
}

// ---------------------------------------------------------------------------
// Wave 116, group 2: `dCharacterChangeSelectContents_c` tail (0x806057B0..0x80606300)
//
// The contents screen owns a layout at `+0x70`, an interface object at `+0x20C`
// and a sibling/base pointer at `+0x208`. Its text objects live at `+0x2A8`,
// `+0x2B0` and `+0x2AC`; the pane handles are bound at `+0x248`, `+0x254` and
// `+0x274`; the cached and live row values are at `+0x284..+0x298`; and the
// dirty/transition flags at `+0x29D..+0x2A0`. The archive name
// `characterChangeSelectContents_05` identifies the screen; the pane names
// `N_cSelectCon_00`, `PbuttonShadow_00` and `T_zanki_01` are passed through
// pointers at `0x807D1DA0`, `0x807D1E18` and `0x807D1E68`.
// Start with [`fn_806057b0`] (the layout) and [`fn_80606030`] (the row refresh).
// ---------------------------------------------------------------------------

/// Loads the `characterChangeSelectContents_05` layout and binds its panes.
///
/// # Original
/// - Ghidra: `FUN_806057B0` at `0x806057B0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806057b0_FUN_806057b0.c`
///
/// # Arguments
/// - `screen`: contents screen; layout `+0x70`, owner pointer `+0x78`, loaded
///   flag `+0xF4`.
///
/// # Returns
/// `true` when `+0xF4` was non-zero and the layout was built, `false` otherwise.
///
/// # Side effects
/// Dispatches the layout-construction virtual at slot `+0x14`, binds the two
/// named sections, the `0x2`-entry `N_cSelectCon_00` array at `+0x24C`, the
/// `0x8`-entry `PbuttonShadow_00` array at `+0x254` and the `0x4`-entry
/// `T_zanki_01` array at `+0x274`, and stores the layout's owner in `+0x248`.
///
/// # Safety
/// `screen` and the object behind `+0x78` must be live; the layout system must
/// be initialised.
///
/// # Confidence
/// medium - the calls, the binding counts and the two name pointers are
/// literal; the class name is inferred from the neighbouring strings.
pub unsafe fn fn_806057b0(screen: usize) -> bool {
    let loaded = platform::read_i32(screen + 0xF4) != 0;
    if loaded {
        // observed: virtual +0x14 receives the layout, the direct class string
        // at 0x807D1E78 and a zero.
        let method = ptr_at(ptr_at(screen + 0x78) + 0x14);
        abi_call3!(method, screen + 0x70, crate::platform::rel(0x807D_1E78u32), 0);

        // unknown: 0x800C8FB0 starts the layout with the class-name pointer.
        abi_call3!(0x800C_8FB0, screen + 0x70, crate::platform::rel(0x807D_1D6Cu32), 1);
        // unknown: 0x800C90F0 binds the A00_Shine pane to the 0x807C66E0 table.
        abi_call4!(0x800C_90F0, screen + 0x70, crate::platform::rel(0x807D_1D7Cu32), crate::platform::rel(0x807C_66E0u32), 1);

        let owner = abi_call1!(0x8000_7220, screen + 0x70);
        platform::write_u32(screen + 0x248, owner);

        // unknown: 0x800C8D60/8E40/8EB0 collect named pane arrays.
        abi_call4!(0x800C_8D60, screen + 0x70, crate::platform::rel(0x807D_1DA0u32), screen + 0x24C, 2);
        abi_call4!(0x800C_8E40, screen + 0x70, crate::platform::rel(0x807D_1E18u32), screen + 0x254, 8);
        abi_call4!(0x800C_8EB0, screen + 0x70, crate::platform::rel(0x807D_1E68u32), screen + 0x274, 4);
    }
    loaded
}

/// Writes the first counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605A20` at `0x80605A20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605a20_FUN_80605a20.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2A8`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2A8` from `0x807D1EA0` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 2]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - the call arguments and offsets are literal; the string at
/// `0x807D1EA0` is passed by address and its content is not in the export.
pub unsafe fn fn_80605a20(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2A8,
        crate::platform::rel(0x807D_1EA0u32),
        platform::read_u32(screen + index * 4 + 0x274),
        0
    );
    let pane = ptr_at(screen + (index + 2) * 4 + 0x254);
    platform::write_u8(pane + 0xBB, (platform::read_u8(pane + 0xBB) & 0xFE) | 1);
}

/// Writes the second counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605AA0` at `0x80605AA0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605aa0_FUN_80605aa0.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2B0`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2B0` from `0x807D1EA4` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 4]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - identical shape to [`fn_80605a20`] with literal offsets.
pub unsafe fn fn_80605aa0(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2B0,
        crate::platform::rel(0x807D_1EA4u32),
        platform::read_u32(screen + index * 4 + 0x274),
        0
    );
    let pane = ptr_at(screen + (index + 4) * 4 + 0x254);
    platform::write_u8(pane + 0xBB, (platform::read_u8(pane + 0xBB) & 0xFE) | 1);
}

/// Writes the third counter row and shows its pane.
///
/// # Original
/// - Ghidra: `FUN_80605B20` at `0x80605B20` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605b20_FUN_80605b20.c`
///
/// # Arguments
/// - `screen`: contents screen; values `+0x274`, text object `+0x2AC`, panes
///   `+0x254`.
/// - `index`: row inside the four-entry value array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats `+0x2AC` from `0x807D1EA8` and `+0x274[index]`, then sets the
/// visibility bit of pane `+0x254[index + 6]`.
///
/// # Safety
/// `screen`, its layout and `index` in range must be valid.
///
/// # Confidence
/// medium - identical shape to [`fn_80605a20`] with literal offsets.
pub unsafe fn fn_80605b20(screen: usize, index: usize) {
    abi_call4!(
        0x800B_3B60,
        screen + 0x2AC,
        crate::platform::rel(0x807D_1EA8u32),
        platform::read_u32(screen + index * 4 + 0x274),
        0
    );
    let pane = ptr_at(screen + (index + 6) * 4 + 0x254);
    platform::write_u8(pane + 0xBB, (platform::read_u8(pane + 0xBB) & 0xFE) | 1);
}

/// Seventh release-only wrapper of the same family.
///
/// # Original
/// - Ghidra: `FUN_80605500` at `0x80605500` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605500_FUN_80605500.c`
///
/// # Arguments
/// * `this` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the calling allocator.
///
/// # Confidence
/// high - identical to [`fn_80600a90`] except the `bl` displacement
/// (`0x4BCB3D5D`).
pub unsafe fn fn_80605500(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Fourth copy of [`fn_80600b10`], without the redundant outer null test.
///
/// 96-byte body for the registration site next to [`fn_80605500`].
///
/// # Original
/// - Ghidra: `FUN_80605540` at `0x80605540` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605540_FUN_80605540.c`
///
/// # Arguments
/// * `this` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// high - instruction-for-instruction the same as [`fn_80600b10`] (displaced
/// `bl 0x8015F9F0` and `bl 0x802B9280` words only).
pub unsafe fn fn_80605540(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Fifth copy of [`fn_80600b10`], with the redundant outer null test.
///
/// Closes the same registration block as [`fn_80605540`]; 100-byte body,
/// identical to [`fn_80600b70`] apart from the `bl` displacements.
///
/// # Original
/// - Ghidra: `FUN_806055a0` at `0x806055A0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806055a0_FUN_806055a0.c`
///
/// # Arguments
/// * `this` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// high - the duplicate `cmpi cr0,3,r3,0` at `0x806055C0` matches
/// [`fn_80600b70`] and the rest of the body is the same sequence.
pub unsafe fn fn_806055a0(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Clears the visibility bit of the pane rows one bank at a time, then shows
/// the row selected by `mode`.
///
/// The compiler emitted two "hide" sweeps with an 8-byte (two-slot) stride:
/// the first visits the pane pointers at `+0x254 + index*4` for
/// `index, index+2, ... < 8`; the second visits `+0x274 + index*4` for
/// `index, index+2, ... < 4`. Both clear bit 0 of the pane's `+0xBB` byte.
/// After that `mode` picks a row builder (or shows one row directly and then
/// runs the builder), and finally the two pane slots `+0x274[index]` and
/// `+0x274[index+2]` are shown again.
///
/// # Original
/// - Ghidra: `FUN_80605ba0` at `0x8060_5BA0` (1164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80605ba0_FUN_80605ba0.c`
/// - Raw words: the two sweeps are the `lwz ...,0x254(r8)` /
///   `lwz ...,0x274(r8)` sequences with `addi r8,r8,0x40` (16 slots) plus a
///   `bdnz` tail that steps `r7` by 8 bytes; `rlwinm r0,r0,31,1,31` on
///   `9-index` / `5-index` is the iteration count.
///
/// # Arguments
/// * `screen` - contents screen; pane pointer banks `+0x254` (8 slots) and
///   `+0x274` (4 slots), text objects `+0x2A8`/`+0x2AC`/`+0x2B0`.
/// * `mode` - selects the row builder: `0` -> `fn_80605aa0`, `1` ->
///   `fn_80605b20`, `2` -> `fn_80605a20`, `3`/`4`/`5` show
///   `+0x254[index]` and then call those three; other values do nothing.
/// * `index` - signed row index in the 4-byte slot space.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xBB` visibility bit of up to eight `+0x254` panes and four
/// `+0x274` panes, and calls one of the three row builders.
///
/// # Safety
/// `screen` and every referenced pane must be valid; `index` outside the
/// banks' range is the caller's responsibility (the original indexes blindly).
///
/// # Confidence
/// high - both sweep bounds, the two-slot stride, the `& 0xFE` clear, the
/// `mode` ladder (`cmpi` against 2/0/1/5/3/4 in that order) and the two final
/// `| 1` stores are literal. The `mode` ladder's compiler-generated
/// signed-overflow guards were proved dead and elided.
pub unsafe fn fn_80605ba0(screen: usize, mode: u32, index: i32) {
    // Hide bank 0 (pane pointers at +0x254), two slots per step.
    if index < 8 {
        let mut slot = index;
        while slot < 8 {
            let offset = (slot as u32).wrapping_mul(4) as usize;
            let pane = platform::read_u32(screen.wrapping_add(offset) + 0x254) as usize;
            platform::write_u8(pane + 0xBB, platform::read_u8(pane + 0xBB) & 0xFE);
            slot += 2;
        }
    }

    // Hide bank 1 (pane pointers at +0x274), two slots per step, four rows.
    if index < 4 {
        let mut slot = index;
        while slot < 4 {
            let offset = (slot as u32).wrapping_mul(4) as usize;
            let pane = platform::read_u32(screen.wrapping_add(offset) + 0x274) as usize;
            platform::write_u8(pane + 0xBB, platform::read_u8(pane + 0xBB) & 0xFE);
            slot += 2;
        }
    }

    let row = (index as u32).wrapping_mul(4) as usize;
    match mode {
        2 => fn_80605a20(screen, index as usize),
        0 => fn_80605aa0(screen, index as usize),
        1 => fn_80605b20(screen, index as usize),
        5 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            platform::write_u8(
                pane + 0xBB,
                platform::read_u8(pane + 0xBB) & 0xFE | 1,
            );
            fn_80605a20(screen, index as usize);
        }
        3 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            platform::write_u8(
                pane + 0xBB,
                platform::read_u8(pane + 0xBB) & 0xFE | 1,
            );
            fn_80605aa0(screen, index as usize);
        }
        4 => {
            let pane = platform::read_u32(screen.wrapping_add(row) + 0x254) as usize;
            platform::write_u8(
                pane + 0xBB,
                platform::read_u8(pane + 0xBB) & 0xFE | 1,
            );
            fn_80605b20(screen, index as usize);
        }
        _ => {}
    }

    // Reveal the two rows that the selected builder needs.
    let pair = (index as u32).wrapping_add(2).wrapping_mul(4) as usize;
    let next = platform::read_u32(screen.wrapping_add(pair) + 0x274) as usize;
    platform::write_u8(next + 0xBB, platform::read_u8(next + 0xBB) & 0xFE | 1);
    let current = platform::read_u32(screen.wrapping_add(row) + 0x274) as usize;
    platform::write_u8(current + 0xBB, platform::read_u8(current + 0xBB) & 0xFE | 1);
}
