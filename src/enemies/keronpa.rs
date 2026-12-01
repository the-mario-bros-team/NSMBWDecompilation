//! `daEnKeronpa_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates the `daEnKeronpa_c` body: vtable, holders, trails and child slots.
///
/// The export is the constructor of the `0xA58`-byte class that
/// [`fn_80aa3310`] allocates. It installs class vtable `0x80B533C0` at `+0x60`,
/// resets the render-list holder `+0x524` (`0x80069020`), zeroes the model
/// pointer `+0x540`, initialises the transform holder `+0x544`
/// (`0x80169CD0`), the animation holder `+0x584` (`0x80168D10`, vtable
/// `0x80B330E0`) and two `0x8016A5E0` sub-objects at `+0x5C8` and `+0x5F4`
/// whose three-word vtables are rewritten to `0x80329548` and `0x80329518`.
/// Two arrays follow: 0x40 elements of 8 bytes at `+0x614` and 0x20 elements
/// at `+0x814`, both with element constructor `0x80A00240` and type
/// `0x80A2FC30`. A list header is built at `+0x924` (`0x802D7AA0`, then the
/// vtable word `0x80329958`). Finally the counters are cleared, the child index
/// is set to `-1` and the four child ids are zeroed.
///
/// # Original
/// - Ghidra: `FUN_80aa49a0` at `0x80AA49A0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa49a0_FUN_80aa49a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: freshly allocated `0xA58`-byte block.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Installs two vtables and three holder sub-objects; allocates the two trail
/// arrays and the child list header.
///
/// # Safety
/// `actor` must point at `0xA58` writable bytes and the holder constructors
/// must accept a fresh block.
///
/// # Confidence
/// high - the size, the vtable words and the two array descriptors are all
/// literal; the class name comes from `register_keronpa_states`.
pub unsafe fn fn_80aa49a0(actor: usize) -> usize {
    call1(FN_80094E80, actor as u32);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x80B5_33C0));
    call1(FN_80069020, (actor + 0x524) as u32);
    platform::write_u32(actor + 0x540, 0);
    call1(FN_80169CD0, (actor + 0x544) as u32);
    call1(FN_80168D10, (actor + 0x584) as u32);
    platform::write_u32(actor + 0x584, crate::platform::rel(0x80B3_30E0));
    platform::write_u32(actor + 0x5BC, 0x8032_95D8);
    platform::write_u32(actor + 0x5C0, 0);
    platform::write_u32(actor + 0x5C4, 0);
    call1(FN_8016A5E0, (actor + 0x5C8) as u32);
    platform::write_u32(actor + 0x5E4, 0);
    platform::write_u32(actor + 0x5BC, 0x8032_9548);
    platform::write_u32(actor + 0x5E8, 0x8032_95D8);
    platform::write_u32(actor + 0x5EC, 0);
    platform::write_u32(actor + 0x5F0, 0);
    call1(FN_8016A5E0, (actor + 0x5F4) as u32);
    platform::write_u32(actor + 0x5E8, 0x8032_9518);
    platform::write_u32(actor + 0x610, 0);
    call5(
        FN_802DC9A0,
        (actor + 0x614) as u32,
        crate::platform::rel(0x80A2_FC30),
        crate::platform::rel(0x80A0_0240),
        8,
        0x40,
    );
    call5(
        FN_802DC9A0,
        (actor + 0x814) as u32,
        crate::platform::rel(0x80A2_FC30),
        crate::platform::rel(0x80A0_0240),
        8,
        0x20,
    );
    call1(FN_802D7AA0, (actor + 0x924) as u32);
    platform::write_u32(actor + 0x924, 0x8032_9958);
    platform::write_u32(actor + 0xA38, 0);
    platform::write_u32(actor + 0xA3C, 0);
    platform::write_u8(actor + 0xA40, 0);
    platform::write_u8(actor + 0xA41, 0);
    platform::write_u32(actor + 0xA44, 0);
    platform::write_u32(actor + 0xA48, 0);
    platform::write_u8(actor + 0xA53, 0xFF);
    let mut slot = actor + 0x914;
    while slot < actor + 0x924 {
        platform::write_u32(slot, 0);
        slot += 4;
    }
    actor
}

/// `Move` state setup callback: seats the children and switches to the damage
/// clip.
///
/// Two `f32` words at `+0x318..+0x324` are written from the active child index
/// `+0xA53`: when the index is non-negative both height words become
/// `(index + 1) * 16 * 1.25 + 32`, otherwise both keep the literal `16.0`.
/// When the index is negative the body also rebinds the body clip
/// [`fn_80aa3580`], looks up the `pinch` animation (`0x8023A190`), attaches it
/// to `+0x5E8` and `+0x544`, applies a `0.0` blend and sets the `+0xA52` pinch
/// flag. Otherwise it re-binds clip row `0` with [`fn_80aa34e0`]. The `+0xA50`
/// timer is always set to `180`.
///
/// # Original
/// - Ghidra: `FUN_80aa4db0` at `0x80AA4DB0` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4db0_FUN_80aa4db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Writes the two height words, rebinds clips and resets the timer.
///
/// # Safety
/// `actor` and both animation holders must be live.
///
/// # Confidence
/// medium - the arithmetic and the clip names are literal; the `+0x318` block
/// is described by its shape ("two heights plus two zero words") because its
/// consumer is not in this block, and the record layout of
/// `register_keronpa_states` only proves that this body is the third callback
/// word of the `Move` record (`+0x2C`), not whether it runs on entry or exit.
pub unsafe fn fn_80aa4db0(actor: usize) {
    let count = platform::read_u8(actor + 0xA53) as i8 as i32;
    let mut top = read_f32(crate::platform::rel(0x80B2_F54C));
    let mut bottom = top;
    if count >= 0 {
        let span = (count + 1) as f32 * read_f32(crate::platform::rel(0x80B2_F54C));
        top = span * read_f32(crate::platform::rel(0x80B2_F538)) + read_f32(crate::platform::rel(0x80B2_F558));
        bottom = span * read_f32(crate::platform::rel(0x80B2_F538)) + read_f32(crate::platform::rel(0x80B2_F558));
    }
    let zero = read_f32(crate::platform::rel(0x80B2_F52C));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(zero);
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(zero);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(top);
    crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(bottom);

    if count < 0 {
        fn_80aa3580(actor);
        let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A190, (actor + 0x540) as u32, crate::platform::rel(0x80B5_3380))]);
        call5(
            FN_80165FD0,
            (actor + 0x5E8) as u32,
            (actor + 0x544) as u32,
            clip.as_mut_ptr() as u32,
            0,
            0,
        );
        let vtable = platform::read_u32(actor + 0x544) as usize;
        call2(
            platform::read_u32(vtable + 0x18) as usize,
            (actor + 0x544) as u32,
            (actor + 0x5E8) as u32,
        );
        call2_f64(
            FN_801662F0,
            read_f32(crate::platform::rel(0x80B2_F52C)) as f64,
            (actor + 0x5E8) as u32,
        );
        platform::write_u8(actor + 0xA52, 1);
    } else {
        fn_80aa34e0(
            read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
            read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
            actor,
            0,
            0,
        );
    }
    platform::write_u16(actor + 0xA50, 0xB4);
}

/// `Move` state frame: refreshes the holders, the sound and the child lights.
///
/// The `+0x544` holder is released through vtable slot `+0x1C` and, when the
/// pinch flag `+0xA52` is set, the `+0x5E8` clip is released through its own
/// slot `+0x14`. Then `0x80AA35E0` (not translated, see the section note)
/// runs the angle/speed integration and `0x8006CD40` updates the engine
/// object.
///
/// While the child index `+0xA53` is negative the body also plays sound
/// `0x1CA` and asks the `+0x924` list vtable slot `+0xA0` for one
/// `Wm_en_keronpalight` light at the actor position. The `+0xA50` timer then
/// counts down; at zero the state becomes `Explode` (`0x80B74B10`) for a
/// negative index, or `AttackSt` (`0x80B74A10`) when `0x80AA4070` reports no
/// contact, or the timer is reloaded with `0x5A`.
///
/// # Original
/// - Ghidra: `FUN_80aa4f00` at `0x80AA4F00` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4f00_FUN_80aa4f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases two holders, may play one sound, spawn one light, and switch state.
///
/// # Safety
/// `actor`, both holders and the `+0x924` list must be live.
///
/// # Confidence
/// medium - everything but the two skipped callees is literal; the list vtable
/// slot and the spawn convention are inferred.
pub unsafe fn fn_80aa4f00(actor: usize) {
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    if platform::read_u8(actor + 0xA52) != 0 {
        let clip = actor + 0x5E8;
        let clip_vtable = platform::read_u32(clip) as usize;
        call1(platform::read_u32(clip_vtable + 0x14) as usize, clip as u32);
    }
    // partial: 0x80AA35E0 (408 bytes) is not translated; its export carries
    // `unaff_GQR3` conversions around the angle-to-speed step.
    call1(crate::platform::rel(0x80AA_35E0), actor as u32);
    call1(FN_8006CD40, actor as u32);

    if (platform::read_u8(actor + 0xA53) as i8) < 0 {
        let id = platform::read_u32(actor);
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
        call5(
            FN_80198660,
            platform::read_u32(0x8042_9D5C),
            0x1CA,
            id,
            position.as_mut_ptr() as u32,
            0,
        );
        let list = actor + 0x924;
        let list_vtable = platform::read_u32(list) as usize;
        call6(
            platform::read_u32(list_vtable + 0xA0) as usize,
            list as u32,
            crate::platform::rel(0x80B5_3398),
            0,
            (actor + 0xAC) as u32,
            0,
            0,
        );
    }

    let timer = platform::read_u16(actor + 0xA50) as i16 - 1;
    platform::write_u16(actor + 0xA50, timer as u16);
    if timer == 0 {
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if (platform::read_u8(actor + 0xA53) as i8) < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4B10),
            );
        } else if call1(crate::platform::rel(0x80AA_4070), actor as u32) == 0 {
            // partial: 0x80AA4070 (444 bytes) wraps 0x80AA3F50 and is not
            // translated for the same `unaff_GQR3` reason; it answers
            // "did the sweep hit anything".
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4A10),
            );
        } else {
            platform::write_u16(actor + 0xA50, 0x5A);
        }
    }
}

/// `AttackSt` state setup callback: re-seats the child and re-syncs the trail.
///
/// Clip row `1` is re-bound with the loop flag set, the child selected by
/// `+0xA53` is resolved (through the truncated `0x80AA39D0`, called by
/// address) and its `+0x504` halfword receives the actor's light yaw `+0xA4E`.
/// The 64-entry trail is then refilled with `0x80AA37E0` (also called by
/// address).
///
/// # Original
/// - Ghidra: `FUN_80aa5060` at `0x80AA5060` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5060_FUN_80aa5060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds clip row `1`, writes one child halfword and the whole trail.
///
/// # Safety
/// `actor` must own a live child at the selected index.
///
/// # Confidence
/// medium - the clip call and the halfword store are literal; the two callees
/// are invoked by address because their exports are not honest (see the
/// section note), and the record layout only proves this is the third callback
/// word of `AttackSt`, not whether it runs on entry or exit.
pub unsafe fn fn_80aa5060(actor: usize) {
    fn_80aa34e0(
        read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
        actor,
        1,
        1,
    );
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export; it returns the
    // child object for the given slot index.
    let child = call2(
        crate::platform::rel(0x80AA_39D0),
        actor as u32,
        platform::read_u8(actor + 0xA53) as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        platform::write_u16(child + 0x504, platform::read_u16(actor + 0xA4E));
    }
    // partial: 0x80AA37E0 (240 bytes) is not translated; it expands the
    // `+0xA4E` angle into the 32-entry sample buffer with GQR conversions.
    call1(crate::platform::rel(0x80AA_37E0), actor as u32);
}

/// `AttackSt` state frame: releases the holder, syncs the trail and advances.
///
/// The `+0x544` holder is released, [`fn_80aa38d0`] commits the trail, and when
/// the `+0x584` animation holder reports a finished clip (`0x80169020`) the
/// state switches to `AttackMd` (`0x80B74A50`).
///
/// # Original
/// - Ghidra: `FUN_80aa50e0` at `0x80AA50E0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa50e0_FUN_80aa50e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail and may switch state.
///
/// # Safety
/// `actor` and both holders must be live.
///
/// # Confidence
/// high - the three calls and the state word are literal.
pub unsafe fn fn_80aa50e0(actor: usize) {
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    fn_80aa38d0(actor);
    if call1(FN_80169020, (actor + 0x584) as u32) != 0 {
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_4A50),
        );
    }
}

/// `AttackMd` state setup callback: arms the next attack step on the selected
/// child.
///
/// Clip row `2` is bound, the `+0x500` state timer becomes `0x10` and the child
/// at `+0xA53` receives `1` in its `+0x508` byte (the next-step flag).
///
/// # Original
/// - Ghidra: `FUN_80aa5150` at `0x80AA5150` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5150_FUN_80aa5150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds clip row `2`, writes the timer and one child byte.
///
/// # Safety
/// `actor` must own a live child at the selected index.
///
/// # Confidence
/// high - the constant, the clip row and the child write are literal.
pub unsafe fn fn_80aa5150(actor: usize) {
    platform::write_u16(actor + 0x500, 0x10);
    fn_80aa34e0(
        read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
        actor,
        2,
        0,
    );
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
    let child = call2(
        crate::platform::rel(0x80AA_39D0),
        actor as u32,
        platform::read_u8(actor + 0xA53) as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        platform::write_u8(child + 0x508, 1);
    }
}

/// `AttackMd` state frame: steps the child index down after the timer.
///
/// After the holder release and the trail commit, a zero `+0x500` timer moves
/// the attack to the next child: the index is decremented and, when it goes
/// negative, the state becomes `Attack` (`0x80B74AD0`); otherwise the new index
/// is saved in `+0xA54` and the state becomes `AttackMdB` (`0x80B74A90`).
///
/// # Original
/// - Ghidra: `FUN_80aa51d0` at `0x80AA51D0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa51d0_FUN_80aa51d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail, saves the index and switches state.
///
/// # Safety
/// `actor` and its holder must be live.
///
/// # Confidence
/// high - the index arithmetic and both state words are literal.
pub unsafe fn fn_80aa51d0(actor: usize) {
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    fn_80aa38d0(actor);
    if platform::read_u16(actor + 0x500) == 0 {
        let next = platform::read_u8(actor + 0xA53) as i8 as i32 - 1;
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if next < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4AD0),
            );
        } else {
            platform::write_u8(actor + 0xA54, next as u8);
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4A90),
            );
        }
    }
}

/// `AttackMdB` state setup callback: arms the saved child for the back attack.
///
/// The `+0x500` timer is set to `0x10` and the child saved in `+0xA54`
/// receives `1` in its `+0x509` byte.
///
/// # Original
/// - Ghidra: `FUN_80aa5270` at `0x80AA5270` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5270_FUN_80aa5270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Writes the timer and one child byte.
///
/// # Safety
/// `actor` must own a live child at the saved index.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn fn_80aa5270(actor: usize) {
    platform::write_u16(actor + 0x500, 0x10);
    // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
    let child = call2(
        crate::platform::rel(0x80AA_39D0),
        actor as u32,
        platform::read_u8(actor + 0xA54) as i8 as i32 as u32,
    ) as usize;
    if child != 0 {
        platform::write_u8(child + 0x509, 1);
    }
}

/// `AttackMdB` state frame: steps the saved child index down.
///
/// Byte-for-byte the same body as [`fn_80aa51d0`] except that the index comes
/// from the saved byte `+0xA54` instead of `+0xA53`.
///
/// # Original
/// - Ghidra: `FUN_80aa52c0` at `0x80AA52C0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa52c0_FUN_80aa52c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases one holder, writes the trail, saves the index and switches state.
///
/// # Safety
/// `actor` and its holder must be live.
///
/// # Confidence
/// high - the export is identical to [`fn_80aa51d0`] apart from the two index
/// bytes.
pub unsafe fn fn_80aa52c0(actor: usize) {
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    fn_80aa38d0(actor);
    if platform::read_u16(actor + 0x500) == 0 {
        let next = platform::read_u8(actor + 0xA54) as i8 as i32 - 1;
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        if next < 0 {
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4AD0),
            );
        } else {
            platform::write_u8(actor + 0xA54, next as u8);
            call2(
                platform::read_u32(class + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(0x80B7_4A90),
            );
        }
    }
}

/// `Attack` state frame: releases one child when its clip finishes.
///
/// A finished `+0x584` clip (`0x80169020` non-zero) sends the state to `Move`.
/// Otherwise the body waits for a `12.0` result from `0x80168080`; on a match
/// the active index `+0xA53` is decremented, the child at the *old* index is
/// resolved, sound `0x1C9` plays, the child is placed on the aim point
/// `0x80AA3F50` computes and its `+0x50B` byte is set.
///
/// # Original
/// - Ghidra: `FUN_80aa5390` at `0x80AA5390` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5390_FUN_80aa5390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases a holder, plays a sound, moves one child and may switch state.
///
/// # Safety
/// `actor`, its clip holder and the selected child must be live.
///
/// # Confidence
/// medium - the comparisons and the store order are literal; `0x80AA3F50` and
/// `0x80AA39D0` are called by address, and the `12.0` test is a clip-time
/// predicate inferred from the surrounding release logic.
pub unsafe fn fn_80aa5390(actor: usize) {
    let holder = actor + 0x544;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    fn_80aa38d0(actor);
    if call1(FN_80169020, (actor + 0x584) as u32) == 0 {
        let clip_time = call1_ret_f64(FN_80168080, (actor + 0x584) as u32);
        if clip_time == read_f32(crate::platform::rel(0x80B2_F55C)) as f64 {
            let old = platform::read_u8(actor + 0xA53) as i8;
            platform::write_u8(actor + 0xA53, old.wrapping_sub(1) as u8);
            // partial: 0x80AA39D0 (48 bytes) is a `halt_baddata` export.
            let child = call2(crate::platform::rel(0x80AA_39D0), actor as u32, old as i32 as u32) as usize;
            if child != 0 {
                let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
                call2(
                    FN_8006A4B0,
                    position.as_mut_ptr() as u32,
                    (actor + 0xAC) as u32,
                );
                call4(
                    FN_80197F00,
                    platform::read_u32(0x8042_9D5C),
                    0x1C9,
                    position.as_mut_ptr() as u32,
                    0,
                );
                let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
                // partial: 0x80AA3F50 (200 bytes) is not translated; its export
                // converts `+0xA4E` through `unaff_GQR3`.
                call2(crate::platform::rel(0x80AA_3F50), actor as u32, point.as_mut_ptr() as u32);
                platform::write_u32(child + 0xAC, point[0]);
                platform::write_u32(child + 0xB0, point[1]);
                platform::write_u32(child + 0xB4, point[2]);
                platform::write_u8(child + 0x50B, 1);
            }
        }
    } else {
        let class = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(class + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(0x80B7_49D0),
        );
    }
}

/// `Explode` state frame: the two-phase self-destruct.
///
/// In mode `1` (`+0x360`) the body releases the two holders, runs the skipped
/// `0x80AA35E0`, updates the engine object, re-spawns the `Wm_en_keronpalight`
/// light and decrements the `+0xA55` countdown. At zero it plays sound `0x1CB`,
/// spawns `Wm_en_explosion`, writes the two height words `36.0`, the two `18.0`
/// words, clears `+0x17C`, sets the `0x10` timer and switches to mode `2`.
/// Before zero it plays sound `0x1CA` each frame. In mode `2` the body calls
/// `0x80064D10(actor, 1)` (despawn) once the `+0x500` timer reaches zero.
///
/// # Original
/// - Ghidra: `FUN_80aa54e0` at `0x80AA54E0` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa54e0_FUN_80aa54e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Plays sounds, spawns an explosion, writes seven words and despawns the actor.
///
/// # Safety
/// `actor`, both holders and the `+0x924` list must be live.
///
/// # Confidence
/// medium - every store and both sound ids are literal; `+0x360` is described
/// as a mode word because only the `1`/`2` comparison is visible here, and the
/// `0x80AA35E0` call is by address.
pub unsafe fn fn_80aa54e0(actor: usize) {
    let mode = crate::game::layouts::DActor::at(actor as usize).action_state();
    if mode == 1 {
        let holder = actor + 0x544;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
        if platform::read_u8(actor + 0xA52) != 0 {
            let clip = actor + 0x5E8;
            let clip_vtable = platform::read_u32(clip) as usize;
            call1(platform::read_u32(clip_vtable + 0x14) as usize, clip as u32);
        }
        // partial: 0x80AA35E0 (408 bytes) is not translated; its export
        // carries `unaff_GQR3` conversions.
        call1(crate::platform::rel(0x80AA_35E0), actor as u32);
        call1(FN_8006CD40, actor as u32);

        let list = actor + 0x924;
        let list_vtable = platform::read_u32(list) as usize;
        call6(
            platform::read_u32(list_vtable + 0xA0) as usize,
            list as u32,
            crate::platform::rel(0x80B5_3398),
            0,
            (actor + 0xAC) as u32,
            0,
            0,
        );

        let left = platform::read_u8(actor + 0xA55).wrapping_sub(1);
        platform::write_u8(actor + 0xA55, left);
        if left == 0 {
            let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (actor + 0xAC) as u32,
            );
            call4(
                FN_80197F00,
                platform::read_u32(0x8042_9D5C),
                0x1CB,
                position.as_mut_ptr() as u32,
                0,
            );
            call5(
                FN_8016C890,
                crate::platform::rel(0x80B5_33B0),
                0,
                (actor + 0xAC) as u32,
                0,
                0,
            );
            let zero = read_f32(crate::platform::rel(0x80B2_F52C));
            crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(zero);
            crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(zero);
            crate::game::layouts::DActor::at(actor as usize).visible_size().set_x(read_f32(crate::platform::rel(0x80B2_F578)));
            crate::game::layouts::DActor::at(actor as usize).visible_size().set_y(read_f32(crate::platform::rel(0x80B2_F578)));
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(0);
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(read_f32(crate::platform::rel(0x80B2_F57C)));
            crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(read_f32(crate::platform::rel(0x80B2_F57C)));
            platform::write_u16(actor + 0x500, 0x10);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        } else {
            let id = platform::read_u32(actor);
            let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
            call2(
                FN_8006A4B0,
                position.as_mut_ptr() as u32,
                (actor + 0xAC) as u32,
            );
            call5(
                FN_80198660,
                platform::read_u32(0x8042_9D5C),
                0x1CA,
                id,
                position.as_mut_ptr() as u32,
                0,
            );
        }
    } else if mode == 2 && platform::read_u16(actor + 0x500) == 0 {
        call2(FN_80064D10, actor as u32, 1);
    }
}
