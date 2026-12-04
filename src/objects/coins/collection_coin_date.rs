//! `dCollectionCoinDate_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 16: remaining in-place screen constructors
// ---------------------------------------------------------------------------

/// Constructs a `dCollectionCoinDate_c` screen in place (`// inferred:`).
///
/// Runs the actor base constructor, installs class vtable `0x807D2A90`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The interface context `0x80823200` is the
/// first `dCollectionCoinDate_c` state descriptor. The class vtable is replaced
/// by the derived `0x807D2AE0` after the interface is built.
///
/// # Original
/// `FUN_80608F20`, `0x80608F20`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80608f20_FUN_80608f20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x70`, `+0x208..+0x220` and `+0x288`.
///
/// # Safety
/// `actor` must point to at least `0x289` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the descriptor context at `0x80823200`.
pub unsafe fn fn_80608f20(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807D_2A90));
    abi_call1!(0x800C_8950, actor + 0x70);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_1c(crate::platform::rel(0x807D_2B10));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_20(f32::from_bits(crate::platform::rel(0x807D_1018)));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_24(f32::from_bits(crate::platform::rel(0x807D_2B40)));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_28(f32::from_bits(crate::platform::rel(0x807D_2B58)));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_2c(f32::from_bits(actor as u32));
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_30(f32::from_bits(0));
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x220,
        actor + 0x20C,
        actor + 0x210,
        crate::platform::rel(0x8082_3200u32)
    );
    platform::write_u8(actor + 0x288, 0);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_1c(crate::platform::rel(0x807D_2AE0));
    actor
}

// ---------------------------------------------------------------------------
// Wave 145: the eight "ready" rows of `docs/SPEC_WAVE144_BASES.md` plus nine
// `0x8061` planner-bucket bodies (0x80609440..0x807886E0 and 0x80612C50..
// 0x8061EBD0)
//
// The spec bodies are the 1.0 KB band of `d_basesNP`; every field, pool word
// and call argument below was re-read from
// `work/rels/elf/d_basesNP.elf` at `(address - 0x80600000) + 0x1000` and
// cross-checked against the Ghidra export. The bucket bodies are the small
// `0x8061` wrappers that are not `0x802DCBFC` indirect-jump stubs.
// ---------------------------------------------------------------------------

/// Refreshes the eleven BRK panes of a message/help screen from two selectors.
///
/// The primary page pane at `+0x244` is hidden and the body returns when the
/// selector pair shows a gate that is not passed; otherwise the body publishes
/// the two formatted decimal strings, picks one of the message ids
/// `0x35..0x3B`, mirrors the flag word `+0x284` onto the six paired panes and
/// finally applies the second gate to the `+0x264`/`+0x278` pair.
///
/// # Original
/// - Ghidra: `FUN_80609440` at `0x80609440` (1,040 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609440_FUN_80609440.c`
///
/// # Arguments
/// * `this` - screen object: panes `+0x244..+0x278`, selectors `+0x27C`/`+0x280`,
///   flag word `+0x284`. Incoming `r4` is dead (overwritten at `0x80609458`).
///
/// # Returns
/// Nothing; the export's `void` is accurate.
///
/// # Side effects
/// Writes the `+0xBB` bit-0 visibility flag of up to eleven panes, formats two
/// decimal strings into a 16-byte stack buffer and stamps them through
/// `0x800C9A60`. Every early-out leaves the other panes untouched.
///
/// # Safety
/// `this` and every pane pointer it holds must be live; each pane needs a
/// writable `+0xBB` byte.
///
/// # Confidence
/// medium - every pane write, message id and branch is literal; `0x800FAE40` is
/// unclaimed and is described by its two keys only.
pub unsafe fn fn_80609440(this: usize) {
    // observed: early-out 1 - the (3|5, 0x25) selector pair hides the page pane.
    let first = crate::game::layouts::DActor::at(this as usize).bc().unk_90() as i32;
    if (first == 3 || first == 5)
        && (crate::game::layouts::DActor::at(this as usize).bc().unk_94() as i32) == 0x25
        && abi_call2!(0x800F_AE40, first as u32, 0x17u32) == 0
    {
        let pane = crate::game::layouts::DActor::at(this as usize).bc().unk_58() as usize;
        platform::write_u8(pane + 0xBB, platform::read_u8(pane + 0xBB) & 0xFE);
        return;
    }

    // observed: early-out 2 - the (7, 0x17) selector pair hides the page pane.
    if (crate::game::layouts::DActor::at(this as usize).bc().unk_90() as i32) == 7
        && (crate::game::layouts::DActor::at(this as usize).bc().unk_94() as i32) == 0x17
        && abi_call2!(0x800F_AE40, 7u32, 0x25u32) == 0
    {
        let pane = crate::game::layouts::DActor::at(this as usize).bc().unk_58() as usize;
        platform::write_u8(pane + 0xBB, platform::read_u8(pane + 0xBB) & 0xFE);
        return;
    }

    // observed: main arm - writer root, page pane visible, first number.
    let writer = call0_ret(0x800C_DC60);
    let page = crate::game::layouts::DActor::at(this as usize).bc().unk_58() as usize;
    platform::write_u8(page + 0xBB, (platform::read_u8(page + 0xBB) & 0xFE) | 1);
    let mut text = crate::platform::GuestLocal::new( [0u8; 0x10]);
    abi_call5!(
        0x800C_DDB0,
        ((crate::game::layouts::DActor::at(this as usize).bc().unk_90() as i32) + 1) as u32,
        text.as_mut_ptr(),
        0x10u32,
        1u32,
        0u32
    );
    abi_call6!(
        0x800C_9A60,
        crate::game::layouts::DActor::at(this as usize).bc().unk_7c(),
        writer,
        2u32,
        0x3Fu32,
        1u32,
        text.as_ptr()
    );

    let second = crate::game::layouts::DActor::at(this as usize).bc().unk_94() as i32;
    if second < 0x14 {
        // observed: the "no special page" arm - the numbered pane is the target.
        let numbered = crate::game::layouts::DActor::at(this as usize).bc().unk_88() as usize;
        platform::write_u8(
            numbered + 0xBB,
            (platform::read_u8(numbered + 0xBB) & 0xFE) | 1,
        );
        let other = crate::game::layouts::DActor::at(this as usize).bc().unk_84() as usize;
        platform::write_u8(other + 0xBB, platform::read_u8(other + 0xBB) & 0xFE);
        abi_call5!(
            0x800C_DDB0,
            (second + 1) as u32,
            text.as_mut_ptr(),
            0x10u32,
            1u32,
            0u32
        );
        abi_call6!(
            0x800C_9A60,
            crate::game::layouts::DActor::at(this as usize).bc().unk_88(),
            writer,
            2u32,
            0x35u32,
            1u32,
            text.as_ptr()
        );
    } else {
        // observed: the special-page arm - message id table, `0x2A` bails out.
        let numbered = crate::game::layouts::DActor::at(this as usize).bc().unk_88() as usize;
        platform::write_u8(numbered + 0xBB, platform::read_u8(numbered + 0xBB) & 0xFE);
        let other = crate::game::layouts::DActor::at(this as usize).bc().unk_84() as usize;
        platform::write_u8(other + 0xBB, (platform::read_u8(other + 0xBB) & 0xFE) | 1);
        let mut id = 0u32;
        let selector = second as u32;
        if selector.wrapping_sub(0x15) < 2 {
            id = 0x36;
        } else if selector.wrapping_sub(0x17) < 2 {
            id = if (crate::game::layouts::DActor::at(this as usize).bc().unk_90() as i32) == 7 {
                0x3B
            } else {
                0x37
            };
        } else if second == 0x25 {
            id = 0x39;
        } else if second == 0x14 {
            id = 0x38;
        } else if second == 0x2A {
            // observed: the `0x2A` arm hides the page pane and skips the rest.
            let page = crate::game::layouts::DActor::at(this as usize).bc().unk_58() as usize;
            platform::write_u8(page + 0xBB, platform::read_u8(page + 0xBB) & 0xFE);
            return;
        }
        // observed 0x8060951C `addi r8,r1,8` (the text buffer) is never rewritten
        // before 0x80609660 `bl 0x800C9A60`, which spills r8 as a 6th argument.
        abi_call6!(
            0x800C_9A60,
            crate::game::layouts::DActor::at(this as usize).bc().unk_84(),
            writer,
            2u32,
            id,
            0u32,
            text.as_ptr()
        );
    }

    // observed: flag block - a negative word hides all six paired panes.
    if platform::read_i32(this + 0x284) < 0 {
        for offset in [0x24Cu32, 0x258, 0x250, 0x25C, 0x254, 0x260] {
            let pane = platform::read_u32(this + offset as usize) as usize;
            platform::write_u8(pane + 0xBB, platform::read_u8(pane + 0xBB) & 0xFE);
        }
    } else {
        let flags = platform::read_u32(this + 0x284);
        for bit in 0..3usize {
            let low_offset = [0x24Cu32, 0x250, 0x254][bit];
            let high_offset = [0x258u32, 0x25C, 0x260][bit];
            let low = platform::read_u32(this + low_offset as usize) as usize;
            let high = platform::read_u32(this + high_offset as usize) as usize;
            if flags & (1 << bit) == 0 {
                platform::write_u8(low + 0xBB, (platform::read_u8(low + 0xBB) & 0xFE) | 1);
                platform::write_u8(high + 0xBB, platform::read_u8(high + 0xBB) & 0xFE);
            } else {
                platform::write_u8(low + 0xBB, platform::read_u8(low + 0xBB) & 0xFE);
                platform::write_u8(high + 0xBB, (platform::read_u8(high + 0xBB) & 0xFE) | 1);
            }
        }
    }

    // observed: second gate - both keys are re-read from memory here.
    let gate = abi_call2!(
        0x800F_AE40,
        crate::game::layouts::DActor::at(this as usize).bc().unk_90(),
        crate::game::layouts::DActor::at(this as usize).bc().unk_94()
    );
    for offset in [0x278u32, 0x264] {
        let pane = platform::read_u32(this + offset as usize) as usize;
        let flag = platform::read_u8(pane + 0xBB);
        platform::write_u8(
            pane + 0xBB,
            if gate == 0 { (flag & 0xFE) | 1 } else { flag & 0xFE },
        );
    }
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80608fd0` at `0x80608FD0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608fd0_FUN_80608fd0.c`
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
/// high - the same two-guard body as `0x80606A10`.
pub unsafe fn fn_80608fd0(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80609010` at `0x80609010` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609010_FUN_80609010.c`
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
/// high - byte-identical to `0x80608FD0`.
pub unsafe fn fn_80609010(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: destroys the `+0x18` member, optionally frees, returns.
///
/// # Original
/// - Ghidra: `FUN_80609050` at `0x80609050` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609050_FUN_80609050.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls the `+0x18` destructor and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the same body as `0x80606A90`.
pub unsafe fn fn_80609050(this: usize, count: i32) -> usize {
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
/// - Ghidra: `FUN_806090b0` at `0x806090B0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806090b0_FUN_806090b0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` frees the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Same as `0x80606AF0`.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical body to `0x80606AF0`.
pub unsafe fn fn_806090b0(this: usize, count: i32) -> usize {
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

/// Runs the active `dCollectionCoinDate_c` state and updates its layout.
///
/// Two latches gate the whole body: only when `+0x288` and `+0x289` are both
/// non-zero does it dispatch the current state object at `+0x208` (slot `+0x10`)
/// and then call the NW4R layout update on `+0x70`. The return value is always
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_80609370` at `0x80609370` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609370_FUN_80609370.c`
///
/// # Arguments
/// * `this` - `dCollectionCoinDate_c`; latches `+0x288`/`+0x289`, state object
///   `+0x208`, layout at `+0x70` with its vtable word at `+0x78`.
///
/// # Returns
/// Always `1`, matching the `undefined4` export.
///
/// # Side effects
/// The state object's execute slot (`+0x10`) runs with `this + 0x208` as
/// receiver; the layout update slot (`+0x10`) runs with `this + 0x70`.
///
/// # Safety
/// Both latches set means both the state object and the layout vtable must be
/// live.
///
/// # Confidence
/// high - both byte tests, both slots and the constant `1` are literal in the
/// raw words (`lwzu r12,0x208(r3)`, `lwz r12,0x78(r31)`, `addi r3,r31,112`).
pub unsafe fn fn_80609370(this: usize) -> u32 {
    if platform::read_u8(this + 0x288) != 0 && crate::game::layouts::DActor::at(this as usize).bc().unk_9d() != 0 {
        // observed: `lwzu r12,0x208(r3)` makes r3 = this+0x208 for the call.
        vmethod0(this + 0x208, 0x10);
        // observed: vtable word is at +0x78 while the receiver is +0x70.
        let vtable = crate::game::layouts::DBaseActor::at(this as usize).actor_link_owner() as usize;
        let update = platform::read_u32(vtable + 0x10) as usize;
        abi_call1!(update, this + 0x70);
    }
    1
}

/// Refreshes the coin-date panes, then moves the state machine to `NowDisp`.
///
/// # Original
/// - Ghidra: `FUN_80609860` at `0x80609860` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609860_FUN_80609860.c`
///
/// # Arguments
/// * `this` - `dCollectionCoinDate_c`; pane refresh is [`fn_80609440`], state
///   machine at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the eleven panes through [`fn_80609440`], then calls the state
/// machine's change slot `+0x18` with the `NowDisp` descriptor
/// (`dCollectionCoinDate_c::StateID_NowDisp` at `0x80823240`, a BSS object
/// registered by [`fn_80609b70`]).
///
/// # Safety
/// `this` and the interface object at `+0x208` must be live.
///
/// # Confidence
/// high - the refresh call, the `+0x18` slot, the receiver `this + 0x208` and
/// the descriptor address `0x8082_3240` are all literal.
pub unsafe fn fn_80609860(this: usize) {
    // observed: r3 still holds `this` at the `bl 0x80609440`.
    crate::platform::in_frame(crate::platform::rel(0x8060_9440u32), || fn_80609440(this));
    // observed: the descriptor name string at 0x807D2C88 is
    // "dCollectionCoinDate_c::StateID_NowDisp".
    vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_3240));
}

/// Clears the coin-date refresh latch and moves the state machine to `Exit`.
///
/// # Original
/// - Ghidra: `FUN_806098e0` at `0x806098e0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806098e0_FUN_806098e0.c`
///
/// # Arguments
/// * `this` - `dCollectionCoinDate_c`; latch `+0x28B`, exit latch `+0x28A`,
///   state machine at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x28B` is set it refreshes the panes ([`fn_80609440`]) and clears
/// `+0x28B`; when `+0x28A` is set it calls the state machine's change slot
/// `+0x18` with the `Exit` descriptor (`0x80823280`,
/// `dCollectionCoinDate_c::StateID_Exit`). `+0x28A` is not cleared here.
///
/// # Safety
/// A set `+0x28B` needs live pane pointers; a set `+0x28A` needs a live
/// interface object at `+0x208`.
///
/// # Confidence
/// high - both latch tests, the `+0x28B` store and the descriptor address are
/// literal; only the two latch roles are inferred from their call sites.
pub unsafe fn fn_806098e0(this: usize) {
    if crate::game::layouts::DActor::at(this as usize).bc().unk_9f() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8060_9440u32), || fn_80609440(this));
        crate::game::layouts::DActor::at(this as usize).bc().set_unk_9f(0);
    }
    if crate::game::layouts::DActor::at(this as usize).bc().unk_9e() != 0 {
        // observed: descriptor name at 0x807D2CB0 is
        // "dCollectionCoinDate_c::StateID_Exit".
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_3280));
    }
}

/// Loads the `worldCollectionCoinDate_12.brlyt` layout of the coin-date screen.
///
/// # Original
/// - Ghidra: `FUN_80609260` at `0x80609260` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609260_FUN_80609260.c`
///
/// # Arguments
/// * `this` - `dCollectionCoinDate_c`; archive-loaded gate word at `+0xF4`,
///   layout at `+0x70` with its vtable pointer at `+0x78`.
///
/// # Returns
/// `true` when the gate word was non-zero, else `false`.
///
/// # Side effects
/// Only when `+0xF4 != 0`: loads the layout through vtable slot `+0x14`,
/// stores the `0x80007220` animation handle at `+0x244`, and binds the
/// `P_coinBase1_00` (7), `T_worldNum_00` (4), `W_fileter_00` (1) and
/// `N_coinBarDate_00` (1) pane arrays at `+0x24C`, `+0x268`, `+0x278` and
/// `+0x248`.
///
/// # Safety
/// `this` and the layout object at `+0x70` must be live; the pane handles are
/// written unconditionally after the load succeeds.
///
/// # Confidence
/// high - the `+0xF4` test, the `+0x78` vtable slot `0x14` receiver/profile
/// pair (`this+0x70`, `0x807D2A6C`) and every bound address are literal.
pub unsafe fn fn_80609260(this: usize) -> bool {
    if crate::game::layouts::DBaseActor::at(this as usize).speed_target().x().to_bits() == 0 {
        return false;
    }
    // observed: vtable word at +0x78, receiver at +0x70.
    let vtable = crate::game::layouts::DBaseActor::at(this as usize).actor_link_owner() as usize;
    let load_layout = platform::read_u32(vtable + 0x14) as usize;
    abi_call3!(load_layout, this + 0x70, crate::platform::rel(0x807D_2A6Cu32), 0);

    let animation = abi_call1!(0x8000_7220, this + 0x70);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_58(animation);
    abi_call4!(0x800C_8D60, this + 0x70, crate::platform::rel(0x807D_2984u32), this + 0x248, 1);
    abi_call4!(0x800C_8E40, this + 0x70, crate::platform::rel(0x807D_29ECu32), this + 0x24C, 7);
    abi_call4!(0x800C_8EB0, this + 0x70, crate::platform::rel(0x807D_2A48u32), this + 0x268, 4);
    abi_call4!(0x800C_8DD0, this + 0x70, crate::platform::rel(0x807D_2A68u32), this + 0x278, 1);
    true
}


// ---------------------------------------------------------------------------
// State-table example: dCollectionCoinDate_c (0x80609B70)
// ---------------------------------------------------------------------------

/// Registers the three `dCollectionCoinDate_c` state objects.
///
/// The strings in the C name the class and three states abbreviated `O`, `N`,
/// and `E`. Each state object is 0x30 bytes: a name vtable plus nine data
/// words. All three link to callback `0x80609E70`. The function also initialises the
/// shared data words at `0x807D294C`/`0x807D2958..0x807D2960` and the node at
/// `0x808231E0`.
///
/// # Original
/// `FUN_80609B70`, `0x80609B70`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80609b70_FUN_80609b70.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes REL data (`0x807D294C`, `0x807D2958..0x807D2960`) and three BSS state
/// objects (`0x80823200`, `0x80823240`, `0x80823280`), then calls
/// [`fn_80600160`] for each. Calls `0x8015F7C0` to build each name object.
///
/// # Safety
/// Run once after the registry head is initialised and the REL data is
/// readable.
///
/// # Confidence
/// high - the three state strings, data addresses, and store sequence are
/// explicit.
pub unsafe fn fn_80609b70() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; omitted.
    // unknown: 0x8042CF6C/0x8042CF84 are main.dol globals copied into the REL
    // state table; 0x807C680C..0x807C6814 are REL data words.
    platform::write_u32(crate::platform::rel(0x807D_294C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807D_2958), platform::read_u32(crate::platform::rel(0x807C_680C)));
    platform::write_u32(crate::platform::rel(0x807D_295C), platform::read_u32(crate::platform::rel(0x807C_6810)));
    platform::write_u32(crate::platform::rel(0x807D_2960), platform::read_u32(crate::platform::rel(0x807C_6814)));

    // The class-name node uses callback 0x80609E50 and context 0.
    fn_80600160(0, crate::platform::rel(0x8060_9E50), crate::platform::rel(0x8082_31E0));

    // State "O" at 0x80823200.
    let o1 = platform::read_u32(crate::platform::rel(0x807D_2BF0));
    let o2 = platform::read_u32(crate::platform::rel(0x807D_2BF4));
    let o3 = platform::read_u32(crate::platform::rel(0x807D_2BF8));
    let o4 = platform::read_u32(crate::platform::rel(0x807D_2BFC));
    let o5 = platform::read_u32(crate::platform::rel(0x807D_2C00));
    let o6 = platform::read_u32(crate::platform::rel(0x807D_2C04));
    let o7 = platform::read_u32(crate::platform::rel(0x807D_2C08));
    let o8 = platform::read_u32(crate::platform::rel(0x807D_2C0C));
    let o9 = platform::read_u32(crate::platform::rel(0x807D_2C10));

    platform::write_u32(crate::platform::rel(0x8082_31EC), platform::read_u32(0x8042_CF84));
    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_3200u32), crate::platform::rel(0x807D_2C5Cu32));
    platform::write_u32(crate::platform::rel(0x8082_3200), crate::platform::rel(0x807D_2CD4));
    platform::write_u32(crate::platform::rel(0x8082_320C), o7);
    platform::write_u32(crate::platform::rel(0x8082_3210), o8);
    platform::write_u32(crate::platform::rel(0x8082_3214), o9);
    platform::write_u32(crate::platform::rel(0x8082_3218), o4);
    platform::write_u32(crate::platform::rel(0x8082_321C), o5);
    platform::write_u32(crate::platform::rel(0x8082_3220), o6);
    platform::write_u32(crate::platform::rel(0x8082_3224), o1);
    platform::write_u32(crate::platform::rel(0x8082_3228), o2);
    platform::write_u32(crate::platform::rel(0x8082_322C), o3);
    fn_80600160(crate::platform::rel(0x8082_3200), crate::platform::rel(0x8060_9E70), crate::platform::rel(0x8082_31F0));

    // State "N" at 0x80823240.
    let n1 = platform::read_u32(crate::platform::rel(0x807D_2C14));
    let n2 = platform::read_u32(crate::platform::rel(0x807D_2C18));
    let n3 = platform::read_u32(crate::platform::rel(0x807D_2C1C));
    let n4 = platform::read_u32(crate::platform::rel(0x807D_2C20));
    let n5 = platform::read_u32(crate::platform::rel(0x807D_2C24));
    let n6 = platform::read_u32(crate::platform::rel(0x807D_2C28));
    let n7 = platform::read_u32(crate::platform::rel(0x807D_2C2C));
    let n8 = platform::read_u32(crate::platform::rel(0x807D_2C30));
    let n9 = platform::read_u32(crate::platform::rel(0x807D_2C34));

    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_3240u32), crate::platform::rel(0x807D_2C88u32));
    platform::write_u32(crate::platform::rel(0x8082_3240), crate::platform::rel(0x807D_2CD4));
    platform::write_u32(crate::platform::rel(0x8082_324C), n7);
    platform::write_u32(crate::platform::rel(0x8082_3250), n8);
    platform::write_u32(crate::platform::rel(0x8082_3254), n9);
    platform::write_u32(crate::platform::rel(0x8082_3258), n4);
    platform::write_u32(crate::platform::rel(0x8082_325C), n5);
    platform::write_u32(crate::platform::rel(0x8082_3260), n6);
    platform::write_u32(crate::platform::rel(0x8082_3264), n1);
    platform::write_u32(crate::platform::rel(0x8082_3268), n2);
    platform::write_u32(crate::platform::rel(0x8082_326C), n3);
    fn_80600160(crate::platform::rel(0x8082_3240), crate::platform::rel(0x8060_9E70), crate::platform::rel(0x8082_3230));

    // State "E" at 0x80823280.
    let e1 = platform::read_u32(crate::platform::rel(0x807D_2C38));
    let e2 = platform::read_u32(crate::platform::rel(0x807D_2C3C));
    let e3 = platform::read_u32(crate::platform::rel(0x807D_2C40));
    let e4 = platform::read_u32(crate::platform::rel(0x807D_2C44));
    let e5 = platform::read_u32(crate::platform::rel(0x807D_2C48));
    let e6 = platform::read_u32(crate::platform::rel(0x807D_2C4C));
    let e7 = platform::read_u32(crate::platform::rel(0x807D_2C50));
    let e8 = platform::read_u32(crate::platform::rel(0x807D_2C54));
    let e9 = platform::read_u32(crate::platform::rel(0x807D_2C58));

    abi_call2!(0x8015_F7C0, crate::platform::rel(0x8082_3280u32), crate::platform::rel(0x807D_2CB0u32));
    platform::write_u32(crate::platform::rel(0x8082_3280), crate::platform::rel(0x807D_2CD4));
    platform::write_u32(crate::platform::rel(0x8082_328C), e7);
    platform::write_u32(crate::platform::rel(0x8082_3290), e8);
    platform::write_u32(crate::platform::rel(0x8082_3294), e9);
    platform::write_u32(crate::platform::rel(0x8082_3298), e4);
    platform::write_u32(crate::platform::rel(0x8082_329C), e5);
    platform::write_u32(crate::platform::rel(0x8082_32A0), e6);
    platform::write_u32(crate::platform::rel(0x8082_32A4), e1);
    platform::write_u32(crate::platform::rel(0x8082_32A8), e2);
    platform::write_u32(crate::platform::rel(0x8082_32AC), e3);
    fn_80600160(crate::platform::rel(0x8082_3280), crate::platform::rel(0x8060_9E70), crate::platform::rel(0x8082_3270));
}

/// Links `item` into the four-byte slot container at `+0xC`.
///
/// The item must accept the link protocol: its vtable slot `+0xC` is called
/// with the item as receiver and must return `0`. On success the item pointer
/// is stored at `owner + 0xC` and `owner + 4` is returned; otherwise `0`.
///
/// # Original
/// - Ghidra: `FUN_806099a0` at `0x806099a0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806099a0_FUN_806099a0.c`
///
/// # Arguments
/// * `owner` - the container header; the slot cell is at `owner + 0xC`.
/// * `item` - candidate object with a vtable at offset 0.
///
/// # Returns
/// `owner + 4` on success, `0` when the item's link test fails.
///
/// # Side effects
/// Writes the item pointer to `owner + 0xC` (success path only) and invokes the
/// item's virtual slot `+0xC`.
///
/// # Safety
/// `item` must point at a live vtable whose `+0xC` entry accepts a single
/// receiver argument; `owner` must be writable at `+0xC`.
///
/// # Confidence
/// high - the vtable slot, the `+0xC` store and the two return values are
/// literal in the raw words.
pub unsafe fn fn_806099a0(owner: usize, item: usize) -> usize {
    // observed: r3 = item for the virtual call; the result is compared to 0.
    if vmethod0(item, 0xC) == 0 {
        platform::write_u32(owner + 0xC, item as u32);
        owner + 4
    } else {
        0
    }
}

/// Destroys one `dCollectionCoinDate_c` state descriptor.
///
/// Registered by [`fn_80609b70`] as the delete callback of the `OnStageSetup`,
/// `NowDisp` and `Exit` state objects. Releases the object through
/// `0x8015F800(this, 0)` and, when the count is positive, returns the storage
/// to the heap through `0x802B9280`. Always yields `this`.
///
/// # Original
/// - Ghidra: `FUN_80609e70` at `0x80609e70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609e70_FUN_80609e70.c`
///
/// # Arguments
/// * `this` - the state descriptor, or `0`.
/// * `amount` - delete count; the heap release runs only when it is above zero
///   (signed compare `cmpi cr7,...,0` + `bgt`).
///
/// # Returns
/// `this`, so callers can chain the null test.
///
/// # Side effects
/// The two-argument destructor call `0x8015F800(this, 0)` and, for a positive
/// count, the heap release `0x802B9280(this)`.
///
/// # Safety
/// A non-null `this` must be a live descriptor accepted by both callees.
///
/// # Confidence
/// high - same shape as the already translated [`fn_8060a040`] plus the extra
/// `0x8015F800` destructor call; every branch is literal.
pub unsafe fn fn_80609e70(this: usize, amount: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F800 is the two-argument destructor entry of this family.
        abi_call2!(0x8015_F800, this, 0);
        if amount > 0 {
            // unknown: 0x802B9280 is the heap release entry used by this family.
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80609b10` at `0x80609B10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609b10_FUN_80609b10.c`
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
/// - Ghidra: `FUN_80609b10` at `0x80609B10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609b10_FUN_80609b10.c`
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
pub unsafe fn fn_80609b10(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80609b40` at `0x80609B40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609b40_FUN_80609b40.c`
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
/// - Ghidra: `FUN_80609b40` at `0x80609B40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80609b40_FUN_80609b40.c`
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
pub unsafe fn fn_80609b40(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
