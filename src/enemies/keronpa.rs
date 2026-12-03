//! `daEnKeronpa_c`: 42 functions.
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
        platform::in_frame(crate::platform::rel(0x80AA_3580u32), || fn_80aa3580(actor));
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
        call3_f64(
            FN_801662F0,
            read_f32(crate::platform::rel(0x80B2_F52C)) as f64,
            (actor + 0x5E8) as u32,
            0,
        );
        platform::write_u8(actor + 0xA52, 1);
    } else {
        platform::in_frame(crate::platform::rel(0x80AA_34E0u32), || fn_80aa34e0(
            read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
            read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
            actor,
            0,
            0,
        ));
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
    platform::in_frame(crate::platform::rel(0x80AA_34E0u32), || fn_80aa34e0(
        read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
        actor,
        1,
        1,
    ));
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
    platform::in_frame(crate::platform::rel(0x80AA_38D0u32), || fn_80aa38d0(actor));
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
    platform::in_frame(crate::platform::rel(0x80AA_34E0u32), || fn_80aa34e0(
        read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
        actor,
        2,
        0,
    ));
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
    platform::in_frame(crate::platform::rel(0x80AA_38D0u32), || fn_80aa38d0(actor));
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
    platform::in_frame(crate::platform::rel(0x80AA_38D0u32), || fn_80aa38d0(actor));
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
    platform::in_frame(crate::platform::rel(0x80AA_38D0u32), || fn_80aa38d0(actor));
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


/// Registers the nine `daEnKeronpa_c` states.
///
/// States in link order: `Move`, `AttackSt`, `AttackMd`, `AttackMdB`,
/// `Attack`, `Explode`, `DieFumi`, `DieFall`, `DieBigFal` (truncated
/// big-fall). The three deaths use vtable `0x80B538C4`, callback `0x80AA5F30`
/// and extra callbacks from the `0x80AA5F90..0x80AA5FB0` block.
///
/// Three words at `+0x80B749B8..+0x80B749C0` are seeded from `0x80B2F538`
/// before the first registration.
///
/// # Original
/// - Ghidra: `FUN_80aa5790` at `0x80AA5790` (1,848 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5790_FUN_80aa5790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes three class-default words and creates nine `fState` records.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high - nine distinct `daEnKeronpa_c::StateID_*` strings.
pub unsafe fn register_keronpa_states() {
    platform::write_u32(crate::platform::rel(0x80B7_49B8), platform::read_u32(crate::platform::rel(0x80B2_F538)));
    platform::write_u32(crate::platform::rel(0x80B7_49BC), platform::read_u32(crate::platform::rel(0x80B2_F538)));
    platform::write_u32(crate::platform::rel(0x80B7_49C0), platform::read_u32(crate::platform::rel(0x80B2_F538)));

    register_state(
        crate::platform::rel(0x80B7_49C4),
        crate::platform::rel(0x80B7_49D0),
        crate::platform::rel(0x80B5_379C), // s__daEnKeronpa_c__StateID_Move_ + 1
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_3658),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4A00),
        crate::platform::rel(0x80B7_4A10),
        crate::platform::rel(0x80B5_37B8), // StateID_AttackSt
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_367C),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4A40),
        crate::platform::rel(0x80B7_4A50),
        crate::platform::rel(0x80B5_37D8), // StateID_AttackMd
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_36A0),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4A80),
        crate::platform::rel(0x80B7_4A90),
        crate::platform::rel(0x80B5_37F8), // StateID_AttackMdB
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_36C4),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4AC0),
        crate::platform::rel(0x80B7_4AD0),
        crate::platform::rel(0x80B5_3820), // StateID_Attack
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_36E8),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4B00),
        crate::platform::rel(0x80B7_4B10),
        crate::platform::rel(0x80B5_3840), // StateID_Explode
        crate::platform::rel(0x80B5_38F8),
        crate::platform::rel(0x80B5_370C),
        crate::platform::rel(0x80AA_5ED0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4B40),
        crate::platform::rel(0x80B7_4B4C),
        crate::platform::rel(0x80B5_3860), // StateID_DieFumi
        crate::platform::rel(0x80B5_38C4),
        crate::platform::rel(0x80B5_3730),
        crate::platform::rel(0x80AA_5F30),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_5FB0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4B80),
        crate::platform::rel(0x80B7_4B8C),
        crate::platform::rel(0x80B5_3880), // StateID_DieFall
        crate::platform::rel(0x80B5_38C4),
        crate::platform::rel(0x80B5_3754),
        crate::platform::rel(0x80AA_5F30),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_5FA0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4BC0),
        crate::platform::rel(0x80B7_4BCC),
        crate::platform::rel(0x80B5_38A0), // StateID_DieBigFal (truncated)
        crate::platform::rel(0x80B5_38C4),
        crate::platform::rel(0x80B5_3778),
        crate::platform::rel(0x80AA_5F30),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_5F90))),
    );
}

/// Allocates and constructs one `0xA58`-byte `keronpa` plant actor.
///
/// The block is requested from `0x801628C0`; when the allocation succeeds the
/// constructor `0x80AA49A0` runs on it. The constructor's return value is not
/// used by the original.
///
/// # Original
/// - Ghidra: `FUN_80aa3310` at `0x80AA3310` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3310_FUN_80aa3310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size is a literal.
///
/// # Side effects
/// Allocates `0xA58` bytes and runs the constructor.
///
/// # Safety
/// The heap must be available and `0x80AA49A0` must accept a fresh block.
///
/// # Confidence
/// medium - the size and the two calls are literal, but the export prints the
/// constructor without a receiver; the new block is passed in `r3` by the
/// method convention (`// inferred:`).
pub unsafe fn fn_80aa3310() -> usize {
    let base = call1(FN_801628C0, 0xA58);
    if base != 0 {
        // inferred: the constructor's receiver is the block just allocated.
        call1(crate::platform::rel(0x80AA_49A0), base);
    }
    base as usize // r3: the new actor (the constructor returns it), or 0
}

/// Binds the `g3d/keronpa.brres` model and its three clips.
///
/// The model object at `+0x524` is created first, then `g3d/keronpa.brres` is
/// loaded as `keronpa` into `+0x540`. The `keronpa` mesh goes to the holder at
/// `+0x544` with animation id `299` (`0x12B`), the first clip name of the
/// `0x80B2F4A8` table is bound to `+0x584`, a second `keronpa` clip is bound to
/// `+0x5BC` and attached to `+0x544` through the holder's virtual `+0x18`, its
/// rate is set from `0x80B2F52C`, and the `pinch` clip is bound to `+0x5E8`.
///
/// # Original
/// - Ghidra: `FUN_80aa3340` at `0x80AA3340` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3340_FUN_80aa3340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor whose `+0x524` sub-object is initialised.
///
/// # Side effects
/// Allocates the model resource, writes `+0x540`, and binds four holders.
///
/// # Safety
/// The resource manager at `0x8042A038`, the string table at `0x80B2F4A8` and
/// every holder must be valid.
///
/// # Confidence
/// high - every asset name, holder and animation id is explicit.
pub unsafe fn fn_80aa3340(actor: usize) {
    call5(
        0x8006_90C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        // "keronpa"
        crate::platform::rel(0x80B5_3378),
        // "g3d/keronpa.brres"
        crate::platform::rel(0x80B5_3360),
    );
    platform::write_u32(actor + 0x540, model);

    // "keronpa"
    let body = call2(0x8023_9E30, (actor + 0x540) as u32, crate::platform::rel(0x80B5_3378));
    let mut body_slot = crate::platform::GuestLocal::new( [body]);
    call6(
        0x8016_9D90,
        (actor + 0x544) as u32,
        body_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x12B,
        1,
        0,
    );
    call1(0x8006_4BD0, (actor + 0x544) as u32);

    // first entry of the 0x80B2F4A8 clip-name table
    let walk = call2(
        0x8023_A0B0,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(0x80B2_F4A8)),
    );
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut walk_slot = crate::platform::GuestLocal::new( [walk]);
    call5(
        0x8016_50D0,
        (actor + 0x584) as u32,
        body_ref.as_mut_ptr() as u32,
        walk_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
    );

    // "keronpa"
    let second = call2(0x8023_A200, (actor + 0x540) as u32, crate::platform::rel(0x80B5_3378));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut second_slot = crate::platform::GuestLocal::new( [second]);
    call6(
        0x8016_6830,
        (actor + 0x5BC) as u32,
        body_ref.as_mut_ptr() as u32,
        second_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    let mut second_ref = crate::platform::GuestLocal::new( [second]);
    call5(
        0x8016_6BD0,
        (actor + 0x5BC) as u32,
        (actor + 0x544) as u32,
        second_ref.as_mut_ptr() as u32,
        0,
        1,
    );
    call2(
        platform::read_u32(platform::read_u32(actor + 0x544) as usize + 0x18) as usize,
        (actor + 0x544) as u32,
        (actor + 0x5BC) as u32,
    );
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(0x80B2_F52C)) as f64,
        (actor + 0x5BC) as u32,
        0,
    );

    // "pinch"
    let pinch = call2(0x8023_A190, (actor + 0x540) as u32, crate::platform::rel(0x80B5_3380));
    let mut body_ref = crate::platform::GuestLocal::new( [body]);
    let mut pinch_slot = crate::platform::GuestLocal::new( [pinch]);
    call6(
        0x8016_5C30,
        (actor + 0x5E8) as u32,
        body_ref.as_mut_ptr() as u32,
        pinch_slot.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0,
        1,
    );

    call1(0x8006_90E0, (actor + 0x524) as u32);
}

/// Re-binds one per-side clip of the plant family and applies both blends.
///
/// The clip is looked up by `index` in the `0x80B2F4A8` table, attached to the
/// `+0x584` holder together with the `+0x544` body, then the two blend rates
/// supplied as `f64` arguments are applied to `+0x584`.
///
/// # Original
/// - Ghidra: `FUN_80aa34e0` at `0x80AA34E0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa34e0_FUN_80aa34e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - blend rate passed to `0x80169F80`.
/// * `second` - rate passed to `0x801680E0`.
/// * `actor` - plant actor.
/// * `index` - index into the `0x80B2F4A8` clip-name table.
/// * `flag` - loop flag for `0x801651F0`.
///
/// # Side effects
/// Rebinds the `+0x584` clip holder and writes both rates.
///
/// # Safety
/// The holders and the string table must be valid.
///
/// # Confidence
/// medium - the argument roles follow the neighbouring binder; the export
/// prints the two leading `undefined8` parameters without names.
pub unsafe fn fn_80aa34e0(first: f64, second: f64, actor: usize, index: i32, flag: u32) {
    let mut clip = crate::platform::GuestLocal::new( [call2(
        0x8023_A0B0,
        (actor + 0x540) as u32,
        platform::read_u32(crate::platform::rel(0x80B2_F4A8) + index as usize * 4),
    )]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        flag,
    );
    call3_f64(
        FN_80169F80,
        first,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(FN_801680E0, second, (actor + 0x584) as u32);
}

/// Fills the whole 64-entry position trail with the actor's current X/Y.
///
/// The trail occupies `+0x614..+0x814` as 64 pairs of two words.
///
/// # Original
/// - Ghidra: `FUN_80aa3780` at `0x80AA3780` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3780_FUN_80aa3780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor.
///
/// # Side effects
/// Writes `0x200` bytes of trail data.
///
/// # Safety
/// The trail block must be writable.
///
/// # Confidence
/// high - the loop bound and the two stored words are literal.
pub unsafe fn fn_80aa3780(actor: usize) {
    let mut cursor = actor + 0x614;
    while cursor < actor + 0x814 {
        platform::write_u32(cursor, platform::read_u32(actor + 0xAC));
        platform::write_u32(cursor + 4, platform::read_u32(actor + 0xB0));
        cursor += 8;
    }
}

/// Appends the actor's current X/Y to the 64-entry position trail.
///
/// The byte counter at `+0xA56` is incremented and the slot is masked to the
/// 64-entry ring (`(count * 8) & 0x1F8`), so the trail wraps.
///
/// # Original
/// - Ghidra: `FUN_80aa37b0` at `0x80AA37B0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa37b0_FUN_80aa37b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - plant actor.
///
/// # Side effects
/// Writes `+0xA56` and one trail pair.
///
/// # Safety
/// The trail block must be writable.
///
/// # Confidence
/// high - the counter increment and the mask are literal.
pub unsafe fn fn_80aa37b0(actor: usize) {
    let count = platform::read_u8(actor + 0xA56).wrapping_add(1);
    platform::write_u8(actor + 0xA56, count);

    let slot = actor + ((count as usize * 8) & 0x1F8);
    platform::write_u32(slot + 0x614, platform::read_u32(actor + 0xAC));
    platform::write_u32(slot + 0x618, platform::read_u32(actor + 0xB0));
}

/// Re-binds the `daEnKeronpa_c` body clip row `4` and resets its blend.
///
/// The export calls the shared per-side clip binder [`fn_80aa34e0`] with the
/// rate pair `16.0`/`1.0` and row `4`, then applies a `1.0` blend to the
/// `+0x5BC` animation holder through `0x80166EF0`.
///
/// # Original
/// - Ghidra: `FUN_80aa3580` at `0x80AA3580` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3580_FUN_80aa3580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Rebinds one clip row of `+0x584` and writes the `+0x5BC` blend.
///
/// # Safety
/// `actor` and its animation holders must be live.
///
/// # Confidence
/// high - both callees and all five arguments are literal in the export.
pub unsafe fn fn_80aa3580(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80AA_34E0u32), || fn_80aa34e0(
        read_f32(crate::platform::rel(0x80B2_F4D0)) as f64,
        read_f32(crate::platform::rel(0x80B2_F4CC)) as f64,
        actor,
        4,
        0,
    ));
    call3_f64(
        FN_80166EF0,
        read_f32(crate::platform::rel(0x80B2_F530)) as f64,
        (actor + 0x5BC) as u32,
        0,
    );
}

/// Copies the 32-entry sample buffer into the 64-entry trail ring.
///
/// The current actor is fetched from `0x802DCD6C` (paired with the
/// `0x802DCDB8` release at the end). For each of the 32 X/Y pairs in
/// `+0x814..+0x914` the cursor at `+0xA56` is decremented and the pair is
/// written through `0x8015F140` into `+0x614 + ((cursor * 8) & 0x1F8)`, so the
/// ring is filled backwards and wraps every 64 entries.
///
/// # Original
/// - Ghidra: `FUN_80aa38d0` at `0x80AA38D0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa38d0_FUN_80aa38d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the actor is the incoming `r3`
///   (`lbz r29,0x2A56(r3)`, `mr r25,r3`).
///
/// # Arguments
/// - `actor`: the trail owner, passed in `r3`.
///
/// # Side effects
/// Writes 32 ring slots and the `+0xA56` cursor.
///
/// # Safety
/// `actor` must be the live owner of the `+0x614` ring and the `+0x814` buffer.
///
/// # Confidence
/// medium - the loop bounds, the mask and the two `0x8015F140` calls are
/// literal; the callee's four float arguments have no proven meaning.
pub unsafe fn fn_80aa38d0(actor: usize) {
    let mut cursor = platform::read_u8(actor + 0xA56) as u32;
    let mut src = actor + 0x814;
    while src < actor + 0x914 {
        cursor = cursor.wrapping_sub(1);
        let dst = actor + ((cursor as usize * 8) & 0x1F8) + 0x614;
        call5_f64x4(
            FN_8015F140,
            read_f32(src) as f64,
            0.125,
            1.0,
            0.125,
            dst as u32,
        );
        call5_f64x4(
            FN_8015F140,
            read_f32(src + 4) as f64,
            0.125,
            1.0,
            0.125,
            (dst + 4) as u32,
        );
        src += 8;
    }
}

/// Spawns one child light node at the actor's feet and returns its id word.
///
/// The source point is `(+0xAC, +0xB0, +0xB4 - 16.0)`; `0x80064610` (the
/// position-driven spawn helper used elsewhere in this module) is called with
/// id `0xE1` and that point. Its returned record's first word is stored in the
/// four-slot table at `+0x914` and later handed to `0x80162D00` by
/// [`fn_80aa3a10`], so it is an object id, not a pointer.
///
/// # Original
/// - Ghidra: `FUN_80aa3960` at `0x80AA3960` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3960_FUN_80aa3960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// The first word of the spawn record, or `0` when the spawn failed.
///
/// # Side effects
/// Registers one new child object with the engine.
///
/// # Safety
/// The actor's position and the engine's spawn tables must be valid.
///
/// # Confidence
/// medium - the id, the 16.0 drop and the returned-word read are literal, but
/// the id's object class is inferred from how the callers resolve it.
pub unsafe fn fn_80aa3960(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        (read_f32(actor + 0xB4) - read_f32(crate::platform::rel(0x80B2_F54C))).to_bits(),
    ]);
    let record = call5(FN_80064610, 0xE1, 0, position.as_mut_ptr() as u32, 0, 0) as usize;
    if record == 0 {
        0
    } else {
        platform::read_u32(record)
    }
}

/// Kills and clears every child listed in the four-slot table.
///
/// For each non-zero id in `+0x914..+0x924` the object is resolved with
/// `0x80162D00`; when it exists and its `+0x50B` byte is still clear, the
/// engine release `0x80162510` runs. The slot is cleared either way.
///
/// # Original
/// - Ghidra: `FUN_80aa3a10` at `0x80AA3A10` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3a10_FUN_80aa3a10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Releases up to four child objects and zeroes the slot table.
///
/// # Safety
/// Every non-zero slot must be a live object id while it is resolved.
///
/// # Confidence
/// high - the loop, the guard and the three calls are literal; `+0x50B` is
/// described as a "already released" flag because the sibling
/// [`fn_80aa3b70`] tests the same byte before a different virtual call.
pub unsafe fn fn_80aa3a10(actor: usize) {
    let mut slot = actor + 0x914;
    while slot < actor + 0x924 {
        let id = platform::read_u32(slot);
        if id != 0 {
            let child = call1(FN_80162D00, id) as usize;
            if child != 0 && platform::read_u8(child + 0x50B) == 0 {
                // inferred: the resolved child is still in r3.
                call1(FN_80162510, child as u32);
            }
            platform::write_u32(slot, 0);
        }
        slot += 4;
    }
}

/// Sends vtable slot `+0x98` to every live child that is not flagged.
///
/// Same walk as [`fn_80aa3a10`], but instead of releasing the child it calls
/// the child's own virtual slot `+0x98`. The slot table is left untouched.
///
/// # Original
/// - Ghidra: `FUN_80aa3b70` at `0x80AA3B70` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3b70_FUN_80aa3b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Up to four virtual child calls.
///
/// # Safety
/// Every non-zero slot must resolve to a live object with a valid vtable.
///
/// # Confidence
/// medium - the slot index and the flag test are literal; the virtual slot's
/// meaning and the receiver convention are inferred (Ghidra prints no
/// arguments because the child is still in `r3`).
pub unsafe fn fn_80aa3b70(actor: usize) {
    let mut slot = actor + 0x914;
    while slot < actor + 0x924 {
        let id = platform::read_u32(slot);
        if id != 0 {
            let child = call1(FN_80162D00, id) as usize;
            if child != 0 && platform::read_u8(child + 0x50B) == 0 {
                let vtable = platform::read_u32(child + 0x60) as usize;
                // inferred: the child is still in r3, so it is the receiver.
                call1(platform::read_u32(vtable + 0x98) as usize, child as u32);
            }
        }
        slot += 4;
    }
}

/// Spawns a child for all four slots, parks the actor and enters `Move`.
///
/// Every slot is filled with [`fn_80aa3960`], the three speed words `+0xE8`,
/// `+0xEC`, `+0xF0` are zeroed, the active-child index `+0xA53` becomes `3`
/// and the class vtable slot `+0xD4` switches to the `Move` record
/// `0x80B749D0`.
///
/// # Original
/// - Ghidra: `FUN_80aa3e30` at `0x80AA3E30` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3e30_FUN_80aa3e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Spawns four children and switches state.
///
/// # Safety
/// `actor` must be constructed and its spawn tables live.
///
/// # Confidence
/// high - the four-slot loop, the three zero stores and the state switch are
/// literal; `Move` is the name `register_keronpa_states` gives `0x80B749D0`.
pub unsafe fn fn_80aa3e30(actor: usize) {
    let mut slot = actor + 0x914;
    while slot < actor + 0x924 {
        platform::write_u32(slot, platform::in_frame(crate::platform::rel(0x80AA_3960u32), || fn_80aa3960(actor)));
        slot += 4;
    }
    let zero = platform::read_u32(crate::platform::rel(0x80B2_F52C));
    platform::write_u32(actor + 0xE8, zero);
    platform::write_u32(actor + 0xEC, zero);
    platform::write_u32(actor + 0xF0, zero);
    platform::write_u8(actor + 0xA53, 3);
    let vtable = platform::read_u32(actor + 0x60) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        actor as u32,
        crate::platform::rel(0x80B7_49D0),
    );
}

/// Re-summons the children that are still active and re-enters `Move`.
///
/// The number of slots to refresh is `+0xA53 + 1` (a signed byte, so a negative
/// index skips the loop). The state switch is unconditional, exactly as in the
/// export.
///
/// # Original
/// - Ghidra: `FUN_80aa3ec0` at `0x80AA3EC0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3ec0_FUN_80aa3ec0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Side effects
/// Spawns up to four children and switches to `Move`.
///
/// # Safety
/// `actor` must be constructed and its spawn tables live.
///
/// # Confidence
/// high - the signed byte, the loop bound and the switch are literal.
pub unsafe fn fn_80aa3ec0(actor: usize) {
    let count = platform::read_u8(actor + 0xA53) as i8 as i32 + 1;
    if count > 0 {
        let mut slot = actor + 0x914;
        let end = actor + count as usize * 4 + 0x914;
        while slot < end {
            platform::write_u32(slot, platform::in_frame(crate::platform::rel(0x80AA_3960u32), || fn_80aa3960(actor)));
            slot += 4;
        }
    }
    let vtable = platform::read_u32(actor + 0x60) as usize;
    call2(
        platform::read_u32(vtable + 0xD4) as usize,
        actor as u32,
        crate::platform::rel(0x80B7_49D0),
    );
}

/// Ground/collision test for one point on the actor's surface.
///
/// `0x80070BA0` is asked about `(x, y)` with the actor's `+0x38F` byte and
/// returns a surface/attribute code. `0`, `2` and `0x2000` count as "no hit";
/// every other code returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80aa4020` at `0x80AA4020` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4020_FUN_80aa4020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
/// - `point`: two floats to test.
///
/// # Returns
/// `1` for a hit, `0` for the three accepted miss codes.
///
/// # Side effects
/// None beyond the query.
///
/// # Safety
/// `point` must be readable for two floats.
///
/// # Confidence
/// high - the three accepted codes and the two doubles are literal.
pub unsafe fn fn_80aa4020(actor: usize, point: usize) -> u32 {
    let result = call3_f64_f64(
        FN_80070BA0,
        read_f32(point) as f64,
        read_f32(point + 4) as f64,
        platform::read_u8(actor + 0x38F) as u32,
    );
    if result != 0 && result != 2 && result != 0x2000 {
        1
    } else {
        0
    }
}

/// Per-frame `Move` step: keeps the trail and the children coherent.
///
/// `0x80064F50(actor, 0)` is a "is outside the active window" test. When it
/// returns `0` the `+0x394` sub-object is updated through vtable slot `+0x10`
/// and, if the child index is non-negative, the child name is compared with
/// five constants. Only when the first comparison (against `0x80358084`) is
/// true does the export run the rest: the four state names `AttackSt`,
/// `AttackMd`, `AttackMdB` and `Attack` are tested in turn and, if none match,
/// [`fn_80aa37b0`] appends a trail sample; `0x80AA3A90` then seats every
/// child on the trail. The function always returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80aa4300` at `0x80AA4300` (416 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4300_FUN_80aa4300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs one sub-object update, may append a trail sample and may re-seat the
/// children.
///
/// # Safety
/// The sub-object, its vtable and every child must be valid.
///
/// # Confidence
/// medium - every call and comparison is literal; the two vtable slots and the
/// role of `0x80358084` (a `main.dol` name pointer) are inferred.
pub unsafe fn fn_80aa4300(actor: usize) -> u32 {
    if call2(FN_80064F50, actor as u32, 0) == 0 {
        let sub = actor + 0x394;
        let vtable = platform::read_u32(sub) as usize;
        call1(platform::read_u32(vtable + 0x10) as usize, sub as u32);
        if (platform::read_u8(actor + 0xA53) as i8) >= 0 && keronpa_child_is(actor, 0x8035_8084) {
            if !keronpa_child_is(actor, crate::platform::rel(0x80B7_4A10))
                && !keronpa_child_is(actor, crate::platform::rel(0x80B7_4A50))
                && !keronpa_child_is(actor, crate::platform::rel(0x80B7_4A90))
                && !keronpa_child_is(actor, crate::platform::rel(0x80B7_4AD0))
            {
                fn_80aa37b0(actor);
            }
            // partial: 0x80AA3A90 (216 bytes) is not translated; its export
            // carries `unaff_GQR0` conversions. It copies the trail sample onto
            // every active child, so it is called by address.
            call1(crate::platform::rel(0x80AA_3A90), actor as u32);
        }
    }
    1
}

/// Rebuilds and commits the actor matrix while the light is exploding.
///
/// The body runs when the child's name is `Explode` (`0x80B74B10`) or when the
/// `+0xA55` countdown byte is non-zero. It copies the position `+0xAC..+0xB4`
/// and the Euler triple `+0x100..+0x104`, rotates the position with
/// `0x80064AF0`, builds the matrix at `+0x7C` with `0x801C0BD0`, then applies
/// the three angles separately (`0x8016EDD0` gets the middle one,
/// `0x8016ECB0` the first and `0x8016EEF0` the third). The matrix is pushed to
/// the `+0x544` transform holder together with the `+0xDC` vector and committed
/// through holder vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80aa44a0` at `0x80AA44A0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa44a0_FUN_80aa44a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKeronpa_c` instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and commits the `+0x544` holder.
///
/// # Safety
/// `actor` and its transform holder must be live.
///
/// # Confidence
/// high - the angle order matches the existing [`fn_80a00940`] reconstruction
/// of the same five-call sequence; every constant here is literal.
pub unsafe fn fn_80aa44a0(actor: usize) -> u32 {
    if keronpa_child_is(actor, crate::platform::rel(0x80B7_4B10)) || platform::read_u8(actor + 0xA55) != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            platform::read_u32(actor + 0xAC),
            platform::read_u32(actor + 0xB0),
            platform::read_u32(actor + 0xB4),
        ]);
        let mut angles = crate::platform::GuestLocal::new( [
            platform::read_u16(actor + 0x100),
            platform::read_u16(actor + 0x102),
            platform::read_u16(actor + 0x104),
        ]);

        call3(
            FN_80064AF0,
            position.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            1,
        );
        let x = f32::from_bits(position[0]);
        let y = f32::from_bits(position[1]);
        let z = f32::from_bits(position[2]);
        call4_f64x3(FN_801C0BD0, x as f64, y as f64, z as f64, (actor + 0x7C) as u32);

        let mut middle = crate::platform::GuestLocal::new( [angles[1]]);
        call2(
            FN_8016EDD0,
            (actor + 0x7C) as u32,
            middle.as_mut_ptr() as u32,
        );
        let mut first = crate::platform::GuestLocal::new( [angles[0]]);
        call2(FN_8016ECB0, (actor + 0x7C) as u32, first.as_mut_ptr() as u32);
        let mut third = crate::platform::GuestLocal::new( [angles[2]]);
        call2(FN_8016EEF0, (actor + 0x7C) as u32, third.as_mut_ptr() as u32);

        call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
        call2(FN_8016A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
        let vtable = platform::read_u32(actor + 0x544) as usize;
        call1(
            platform::read_u32(vtable + 0x14) as usize,
            (actor + 0x544) as u32,
        );
    }
    1
}

/// Death-state arm callback of `daEnKeronpa_c`.
///
/// Identical to the other arm callbacks of the family
/// ([`fn_80aa1bf0`], [`fn_80aa3190`]): a null node is returned untouched,
/// otherwise `0x8015F800(node, 0)` detaches it and a positive `count` also calls
/// `0x802B9280(node)`.
///
/// `register_keronpa_states` (`0x80AA5790`) installs this exact address on the
/// nine state records of the class, so the identity is not inferred.
///
/// # Original
/// - Ghidra: `FUN_80aa5ed0` at `0x80AA5ED0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5ed0_FUN_80aa5ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: state link node; may be null.
/// - `count`: arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the same three-part body as [`fn_80aa1bf0`], and the address is
/// written into every `daEnKeronpa_c` state record by `0x80AA5790`.
pub unsafe fn fn_80aa5ed0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(0x8015_F800, node as u32, 0);
        if count > 0 {
            call1(0x802B_9280, node as u32);
        }
    }
    node
}

/// Death-state arm callback of `daEnKeronpa_c` (second copy).
///
/// Byte-identical to [`fn_80aa5ed0`]. `0x80AA5790` installs this address on the
/// three death records `DieFumi` (`0x80B74B4C`), `DieFall` (`0x80B74B8C`) and
/// `DieBigFal` (`0x80B74BCC`).
///
/// # Original
/// - Ghidra: `FUN_80aa5f30` at `0x80AA5F30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5f30_FUN_80aa5f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: state link node; may be null.
/// - `count`: arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the two exports are byte-identical and the address is written into
/// the three death records by `0x80AA5790`.
pub unsafe fn fn_80aa5f30(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(0x8015_F800, node as u32, 0);
        if count > 0 {
            call1(0x802B_9280, node as u32);
        }
    }
    node
}

/// Extra callback word of `daEnKeronpa_c::StateID_DieBigFal`.
///
/// The body is a bare constant return; `0x80AA5790` stores the result in the
/// `+0x30` word of the `DieBigFal` record (`0x80B74BCC`), next to the death arm
/// callback. The pointer `0x80357C34` is a `main.dol` address, so the word is a
/// function pointer rather than data in this REL.
///
/// # Original
/// - Ghidra: `FUN_80aa5f90` at `0x80AA5F90` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5f90_FUN_80aa5f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357C34`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return, and `0x80AA5790` shows where the word goes.
pub unsafe fn fn_80aa5f90() -> u32 {
    0x8035_7C34
}

/// Extra callback word of `daEnKeronpa_c::StateID_DieFall`.
///
/// Same shape as [`fn_80aa5f90`]; `0x80AA5790` stores this result in the
/// `DieFall` record (`0x80B74B8C`).
///
/// # Original
/// - Ghidra: `FUN_80aa5fa0` at `0x80AA5FA0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5fa0_FUN_80aa5fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return with a known destination field.
pub unsafe fn fn_80aa5fa0() -> u32 {
    0x8035_7BF4
}

/// Extra callback word of `daEnKeronpa_c::StateID_DieFumi`.
///
/// Same shape as [`fn_80aa5f90`]; `0x80AA5790` stores this result in the
/// `DieFumi` record (`0x80B74B4C`).
///
/// # Original
/// - Ghidra: `FUN_80aa5fb0` at `0x80AA5FB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa5fb0_FUN_80aa5fb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80357BB4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the call is a constant producer.
///
/// # Confidence
/// high - a single literal return with a known destination field.
pub unsafe fn fn_80aa5fb0() -> u32 {
    0x8035_7BB4
}

/// Five-link `+0x30` chain walker (`daEnKeronpa_c` copy).
///
/// Each link tests its child through vtable slot `+0xC`; the first link whose
/// child tests non-zero is returned, and after five links the walk recurses
/// from the current node's child.
///
/// # Original
/// - Ghidra: `FUN_80aa60a0` at `0x80AA60A0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa60a0_FUN_80aa60a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: first link of the chain.
///
/// # Returns
/// The last link whose child predicate failed, or the recursion's result.
///
/// # Side effects
/// Up to six virtual predicate calls per level.
///
/// # Safety
/// Every `+0x30` link must be a live object with a valid vtable.
///
/// # Confidence
/// high - byte-identical in shape to [`fn_80aa1db0`], which is already
/// reconstructed from the same five-unrolled-probe pattern.
pub unsafe fn fn_80aa60a0(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = platform::read_u32(current + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0xC) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x80AA_60A0u32), || fn_80aa60a0(platform::read_u32(current + 0x30) as usize))
}

/// Compares the object's virtual `+0x20` name with a supplied name, suffix only.
///
/// Both strings are split at their first `:` (`0x802E1C40`) and the tails are
/// compared with `0x802E1AB4`. The original still adds one to the object's
/// search result even when it is null, and that oddity is preserved.
///
/// # Original
/// - Ghidra: `FUN_80aa6180` at `0x80AA6180` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6180_FUN_80aa6180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: object with a `+0x20` name accessor in its vtable.
/// - `name`: full name, for example `daEnKeronpa_c::StateID_Move`.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// None beyond the three string/helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable must be valid.
///
/// # Confidence
/// high - the body is the same three-call sequence as [`fn_80aa1e90`], whose
/// helper identities were established there.
pub unsafe fn fn_80aa6180(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, object as u32) as usize;

    let own_colon = call2(0x802E_1C40, own as u32, 0x3A) as usize;
    call2(0x802E_1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// `0x802DCBFC` state-destructor forwarder (`daEnKeronpa_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa6240` at `0x80AA6240` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6240_FUN_80aa6240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80aa1f50`].
///
/// # Confidence
/// medium - the three-argument call is literal; the `r12` receiver shuffle is
/// outside the printed body.
pub unsafe fn fn_80aa6240(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder (`daEnKeronpa_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa6270` at `0x80AA6270` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa6270_FUN_80aa6270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80aa1f50`].
///
/// # Confidence
/// medium - identical to [`fn_80aa6240`]; the call is literal.
pub unsafe fn fn_80aa6270(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Maps a four-entry slot table to the class object behind the selected slot.
///
/// # Original
/// - Ghidra: `FUN_80aa39d0` at `0x80AA39D0` (48 bytes; the tail branch at
///   `0x80AA39FC` sits 4 bytes past the TSV extent, so the reachable span is 52)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa39d0_FUN_80aa39d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x914..+0x920` is the four-word slot table.
/// - `index`: slot selector; anything `>= 4` returns `0`.
///
/// # Returns
/// `0x80162D00(slot)` for a non-null slot, otherwise `0`.
///
/// # Side effects
/// The tail call into `0x80162D00` (the class-word lookup used by
/// [`fn_80b19fa0`]); no store in this body.
///
/// # Safety
/// The slot table must be readable and the selected slot must be a class word.
///
/// # Confidence
/// high - `cmplwi r4,4` + `blt`, the scaled `lwz 0x914(r3)`, the null test and
/// the `b 0x80162D00` tail branch are literal; the export truncates only at the
/// tail branch.
pub unsafe fn fn_80aa39d0(this: usize, index: u32) -> u32 {
    if index >= 4 {
        return 0;
    }
    let slot = platform::read_u32(this + index as usize * 4 + 0x914);
    if slot == 0 {
        return 0;
    }
    call1(W138_FN_80162D00, slot) as u32
}

/// Four-corner contact probe around a swept, expanded box.
///
/// `0x80AA3F50` fills the `[f32;4]` box record; the facing angle `+0xA4E`
/// sweeps it by `12.0 * (cos, sin)`. The axis-aligned hull of the two corners is
/// expanded by `1.0` on every side and each of its four corners is tested with
/// [`fn_80aa4020`].
///
/// # Original
/// - Ghidra: `FUN_80aa4070` at `0x80AA4070` (444 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa4070_FUN_80aa4070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA4E` is the facing angle (written by
///   [`fn_80aa93f0`]'s family) and the rest is the box record the callee fills.
///
/// # Returns
/// `1` when any of the four probes hits, `0` when all four miss.
///
/// # Side effects
/// Calls `0x80AA3F50` and up to four times [`fn_80aa4020`]; no direct writes.
///
/// # Safety
/// The actor and its swept-box source data must be live.
///
/// # Confidence
/// medium - the sweep, the `Ã‚±1.0` expansion, the four probe order and the
/// `neg`/`or`/`rlwinm` boolean are literal; `0x80AA3F50` is not translated in
/// this file, so its record layout is taken from the specification.
pub unsafe fn fn_80aa4070(this: usize) -> u32 {
    let mut bx = crate::platform::GuestLocal::new( [0.0f32; 4]);
    let _ = call2(crate::platform::rel(W141_FN_80AA3F50), this as u32, bx.as_mut_ptr() as u32);

    // observed: `0x80B2F534` = 1/256 and `0x80B2F55C` = 12.0.
    let angle = read_i16(this + 0xA4E);
    let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));
    let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));
    let ax = bx[0] + 12.0 * cos;
    let ay = bx[1] + 12.0 * sin;

    let (mut min_x, mut max_x) = if ax < bx[0] { (ax, bx[0]) } else { (bx[0], ax) };
    let (mut min_y, mut max_y) = if ay < bx[1] { (ay, bx[1]) } else { (bx[1], ay) };
    min_x -= 1.0;
    min_y -= 1.0;
    max_x += 1.0;
    max_y += 1.0;

    // observed: the probes are the frame's `r1+0x28` (min), `r1+0x20` (max),
    // then `r1+0x18` and `r1+0x10`, each stored just before its call.
    let low = crate::platform::GuestLocal::at_frame(0x28, [min_x, min_y]);
    let high = crate::platform::GuestLocal::at_frame(0x20, [max_x, max_y]);
    let low_ptr = low.as_ptr() as usize;
    let high_ptr = high.as_ptr() as usize;
    if platform::in_frame(crate::platform::rel(0x80AA_4020u32), || fn_80aa4020(this, low_ptr)) != 0 {
        return 1;
    }
    if platform::in_frame(crate::platform::rel(0x80AA_4020u32), || fn_80aa4020(this, high_ptr)) != 0 {
        return 1;
    }
    let cross = crate::platform::GuestLocal::at_frame(0x18, [max_x, min_y]);
    let cross_ptr = cross.as_ptr() as usize;
    if platform::in_frame(crate::platform::rel(0x80AA_4020u32), || fn_80aa4020(this, cross_ptr)) != 0 {
        return 1;
    }
    let other = crate::platform::GuestLocal::at_frame(0x10, [min_x, max_y]);
    let other_ptr = other.as_ptr() as usize;
    let hit = platform::in_frame(crate::platform::rel(0x80AA_4020u32), || fn_80aa4020(this, other_ptr));
    ((-(hit as i32) | hit as i32) as u32) >> 31
}

/// Turns toward the probed target and clamps the velocity to `Ã‚±1.25`.
///
/// The facing `+0xA4E` is `atan2` of the record differences; the velocity pair
/// `+0xE8`/`+0xEC` is integrated by `0.03125 * (cos, sin)` and clamped, and the
/// `+0x100`/`+0x102` pair receives the Q12 fixed-point direction
/// `(-4096*sin, +4096*cos)`.
///
/// # Original
/// - Ghidra: `FUN_80aa35e0` at `0x80AA35E0` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa35e0_FUN_80aa35e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE8`/`+0xEC` are the velocities, `+0xA4E` the facing,
///   `+0x100`/`+0x102` the Q12 pair.
///
/// # Side effects
/// Writes `+0xA4E`, `+0xE8`, `+0xEC`, `+0x100` and `+0x102`. A zero probe
/// result leaves the actor untouched.
///
/// # Safety
/// The actor must be live and the two in-module callees of the probe
/// (`0x80064740`/`0x8006CED0`) must be mapped.
///
/// # Confidence
/// high - the words and the export agree; the Q12 pair's `2^31` bias cancels
/// modulo `2^16` after the `fctiwz`/`sth` truncation, so the port writes
/// `4096.0 * sin` / `4096.0 * cos` directly.
pub unsafe fn fn_80aa35e0(this: usize) {
    let mut probe = crate::platform::GuestLocal::new( [0.0f32; 8]);
    let target = call2(
        W141_FN_80064740,
        this as u32,
        probe.as_mut_ptr() as u32,
    );
    if target == 0 {
        return;
    }
    let target = target as usize;

    let mut a = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut b = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let _ = call2(W141_FN_8006CED0, a.as_mut_ptr() as u32, target as u32);
    let _ = call2(W141_FN_8006CED0, b.as_mut_ptr() as u32, this as u32);

    let angle = w141_angle16((a[1] - b[1]) as f64, (a[0] - b[0]) as f64);
    platform::write_u16(this + 0xA4E, angle as u16);

    // observed: the first `0x80237BD0` result is kept in `f31` (sin), the second
    // `0x80237C40` result in `f1` (cos).
    let sin = w141_sin16(angle as u16 as f32 * (1.0 / 256.0));
    let cos = w141_cos16(angle as u16 as f32 * (1.0 / 256.0));

    // observed: `0x80B2F500` = 0.03125, clamped to `0x80B2F538`/`0x80B2F53C`.
    let vx = read_f32(this + 0xE8) + 0.03125 * cos;
    let vx = if vx > 1.25 {
        1.25
    } else if vx < -1.25 {
        -1.25
    } else {
        vx
    };
    write_f32(this + 0xE8, vx);

    let vz = read_f32(this + 0xEC) + 0.03125 * sin;
    let vz = if vz > 1.25 {
        1.25
    } else if vz < -1.25 {
        -1.25
    } else {
        vz
    };
    write_f32(this + 0xEC, vz);

    // observed: `+0x100` is negated, `+0x102` is not.
    platform::write_u16(this + 0x100, (-(4096.0 * sin) as i32) as i16 as u16);
    platform::write_u16(this + 0x102, (4096.0 * cos) as i32 as i16 as u16);
}

// --- 125e. `0x80AA37E0` 32-point trail generator -----------------------------

/// Refills the 32-point trail from a mirrored source heading.
///
/// The source heading `+0xA4E` is folded to `|angle| - 0x8000`, one angle feeds
/// a `(cos, sin)` pair, and the loop adds that pair to a stack accumulator
/// seeded from `+0xAC`/`+0xB0`. Point *n* is therefore
/// `(this.x + (n+1)*cos, this.y + (n+1)*sin)` for `n = 0..31`.
///
/// # Original
/// - Ghidra: `FUN_80aa37e0` at `0x80AA37E0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa37e0_FUN_80aa37e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0xA4E` the `s16` source heading,
///   `+0x0AC`/`+0x0B0` the seed point.
///
/// # Side effects
/// Writes the 32 eight-byte `(x, y)` records at `+0x814..+0x913`.
///
/// # Safety
/// None beyond `this`: the record range is wholly inside the `0x914`-byte
/// object, and both trig calls are global helpers.
///
/// # Confidence
/// high - the mirror formula and the `+0x814`/`+0x914` loop bounds are literal;
/// the two `qr3` loads widen the same staged halfword.
pub unsafe fn fn_80aa37e0(this: usize) {
    let mut angle16 = read_i16(this + 0xA4E);
    if angle16 < 0 {
        angle16 = angle16.wrapping_neg();
    }
    // observed: `|a| - 0x8000` is evaluated modulo 2^16, so the i32 form
    // truncates back into the `s16` angle lane.
    let mirror = (angle16 as i32 - 0x8000) as i16;
    let angle = (mirror as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2F534));
    let cos = w141_cos16(angle);
    let sin = w141_sin16(angle);

    let mut x = read_f32(this + 0xAC);
    let mut y = read_f32(this + 0xB0);
    let mut cursor = this + 0x814;
    while cursor < this + 0x914 {
        x += cos;
        y += sin;
        write_f32(cursor, x);
        write_f32(cursor + 4, y);
        cursor += 8;
    }
}

// --- 126b.4 `0x80AA3F50` offset point ---------------------------------------

/// Publishes a point `4` units along the heading and `32` units above the
/// actor.
///
/// The two horizontal components come from `cos`/`sin` of the `s16` heading
/// `+0xA4E` scaled by `4.0`; the third is the actor's z plus a constant `32.0`,
/// so the result is a horizontal disc offset with a fixed height.
///
/// # Original
/// - Ghidra: `FUN_80aa3f50` at `0x80AA3F50` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3f50_FUN_80aa3f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xA4E` the `s16` heading, `+0x0AC/0x0B0/0x0B4` the
///   position (read only).
/// - `out`: `r4`, three consecutive `f32` written `x`, `y`, `z`.
///
/// # Side effects
/// Writes `out[0..3]`; calls `0x80237C40` and `0x80237BD0`.
///
/// # Safety
/// `out` must be valid for three `f32` writes.
///
/// # Confidence
/// high - both trig calls, the `4.0` radius, the `32.0` height and the store
/// order are literal; both `qr3` loads widen the same re-staged halfword.
pub unsafe fn fn_80aa3f50(this: usize, out: *mut f32) {
    let heading = (read_i16(this + 0xA4E) as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2F534));
    let radius = read_f32(crate::platform::rel(W144_F32_80B2F554));
    let cos = w141_cos16(heading);
    let sin = w141_sin16(heading);

    platform::write_f32(out as usize, read_f32(this + 0xAC) + radius * cos);
    platform::write_f32(out as usize + (1) * 4, read_f32(this + 0xB0) + radius * sin);
    platform::write_f32(out as usize + (2) * 4, read_f32(crate::platform::rel(W144_F32_80B2F558)) + read_f32(this + 0xB4));
}

// --- 134c.2 `0x80AA3A90` slot position writer --------------------------------

/// Places every live `+0x914` slot handle on its `+0x614` table position.
///
/// The `+0xA53` byte bounds the slot array and `+0xA56` seeds the table index,
/// which decrements by one (`& 0x3F`) per slot. Each resolved handle is moved
/// to `(x, y)` from the eight-byte records at `+0x614`, with `z` walking down
/// from the actor's `+0xB4` by `16.0` per resolved slot.
///
/// # Original
/// - Ghidra: `FUN_80aa3a90` at `0x80AA3A90` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3a90_FUN_80aa3a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the owner; `+0xA53` slot count, `+0xA56` index seed, `+0x914`
///   handle array, `+0x614` position table and `+0xB4` the start z.
///
/// # Side effects
/// Writes the resolved objects' `+0xAC`/`+0xB0`/`+0xB4`.
///
/// # Safety
/// The slot count must bound the handle array, and every handle must resolve or
/// be zero.
///
/// # Confidence
/// medium - the stride, the `16.0` step and the `& 0x1F8` index mask are
/// literal; the table role is inferred from the eight-byte record stride.
pub unsafe fn fn_80aa3a90(actor: usize) {
    let count = platform::read_u8(actor + 0xA53) as i8 as i32;
    let mut index = platform::read_u8(actor + 0xA56) as u32;
    let end = actor
        .wrapping_add((count.wrapping_add(1) as u32).wrapping_mul(4) as usize)
        .wrapping_add(0x914);
    let mut z = read_f32(actor + 0xB4);
    let mut cursor = actor + 0x914;

    while cursor < end {
        index = index.wrapping_sub(8);
        let handle = platform::read_u32(cursor);
        if handle != 0 {
            let target = call1(FN_80162D00, handle) as usize;
            if target != 0 {
                z -= read_f32(crate::platform::rel(W152_F32_80B2F54C));
                let table = (index.wrapping_shl(3) & 0x1F8) as usize;
                write_f32(target + 0xAC, read_f32(actor + 0x614 + table));
                write_f32(target + 0xB0, read_f32(actor + 0x618 + table));
                write_f32(target + 0xB4, z);
            }
        }
        cursor += 4;
    }
}
