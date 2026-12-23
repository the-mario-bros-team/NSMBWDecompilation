//! `daEnLargeKuribo_c`: 5 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs one `0x770`-byte actor of the `0x80AB0000`
/// bucket: model holder, clip holder, two sub-objects and the vtable.
///
/// The allocator is called with size `0x770`; the class vtable is written as
/// `0x80304E10` first and replaced with `0x80B55E98` at the end, after the
/// embedded holders have been constructed. The class name is not printed in
/// the export.
///
/// # Original
/// - Ghidra: `FUN_80ab7930` at `0x80AB7930` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7930_FUN_80ab7930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates heap memory, runs the base actor constructor and four holder
/// constructors, and writes the vtables and zeroed flag words listed above.
///
/// # Safety
/// The allocator and every constructor must be callable; the returned object
/// must not be used before this function completes.
///
/// # Confidence
/// high - allocation size, both vtable stores and every field offset are
/// literal in the export.
pub unsafe fn da_en_large_kuribo_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0x770) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, 0x8030_4E10);
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(0x80B3_30E0));
        platform::write_u32(object + 0x5BC, 0);
        platform::write_u32(object + 0x5C0, 0x8032_95D8);
        platform::write_u32(object + 0x5C4, 0);
        platform::write_u32(object + 0x5C8, 0);
        call1(FN_8016A5E0, (object + 0x5CC) as u32);
        platform::write_u32(object + 0x5C0, 0x8032_9548);
        platform::write_u32(object + 0x5E8, 0);
        call1(FN_802D7AA0, (object + 0x5F0) as u32);
        platform::write_u32(object + 0x5F0, 0x8032_9958);
        platform::write_u32(object + 0x704, 0);
        platform::write_u32(object + 0x708, 0);
        platform::write_u8(object + 0x70C, 0);
        platform::write_u8(object + 0x70D, 0);
        platform::write_u32(object + 0x710, 0);
        platform::write_u32(object + 0x714, 0);
        platform::write_u32(object + 0x60, crate::platform::rel(0x80B5_5E98));
    }
    object
}

/// Spawns the `0x33` break effect at the four corners of a rectangle around
/// the actor's position.
///
/// The half extents are the two constants at `0x80B2FE48` (`16.0`) and
/// `0x80B2FE4C` (`8.0`); the effect group byte at `+0x391` is shifted into
/// bits 16..23 of the flags word, and the low bit pair `5` plus the corner
/// index in bits 20..23 selects the four sub-effects.
///
/// # Original
/// - Ghidra: `FUN_80ab7e50` at `0x80AB7E50` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7e50_FUN_80ab7e50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with position at `+0xAC..+0xB4` and group byte at `+0x391`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four `0x80064610` effect spawns, each from a stack vector.
///
/// # Safety
/// `actor` must be readable through `+0x391`; the effect spawner must be
/// callable.
///
/// # Confidence
/// high - the four vectors, the four flag words and both constants are literal
/// (the constants were read from the REL data section).
pub unsafe fn fn_80ab7e50(actor: usize) {
    let dx = read_f32(crate::platform::rel(0x80B2_FE4C)); // 8.0
    let dy = read_f32(crate::platform::rel(0x80B2_FE48)); // 16.0
    let x = read_f32(actor + 0xAC);
    let y = read_f32(actor + 0xB0);
    let z = read_f32(actor + 0xB4);
    let group = (platform::read_u8(actor + 0x391) as u32) << 0x10;

    let corners = [
        [x + dx, y + dy, z],
        [x - dx, y + dy, z],
        [x + dx, y, z],
        [x - dx, y, z],
    ];
    for (index, corner) in corners.iter().enumerate() {
        // observed: the corners are the original's `r1 + 0x2C/0x20/0x14/0x8`;
        // 0x80064610 keeps the address in a global (`0x80429D98`).
        let corner = crate::platform::GuestLocal::at_frame([0x2C, 0x20, 0x14, 0x8][index], *corner);
        call5(
            FN_80064610,
            0x33,
            // observed 0x80AB7ED8: `oris r4,r31,0x100` - the corner index lives
            // in bits 24..31, not 20..23.
            group | 5 | ((index as u32) << 0x18),
            corner.as_ptr() as u32,
            0,
            0,
        );
    }
}

/// Spawns the `Wm_en_kuribobigsplit` effect at the actor's world position.
///
/// # Original
/// - Ghidra: `FUN_80ab7f40` at `0x80AB7F40` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab7f40_FUN_80ab7f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor passed to the world-position query.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One named-effect spawn (`0x8016C890`) with the resolved position.
///
/// # Safety
/// `actor` must be a valid actor and the effect spawner must be callable.
///
/// # Confidence
/// high - the effect name at `0x80B55E80` and the five-argument call are
/// literal (the string was read from the REL data section).
pub unsafe fn fn_80ab7f40(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(FN_8006CED0, position.as_mut_ptr() as u32, actor as u32);
    call5(
        FN_8016C890,
        crate::platform::rel(0x80B5_5E80), // "Wm_en_kuribobigsplit"
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Plays sound id `0x200` at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80ab8240` at `0x80AB8240` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8240_FUN_80ab8240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80197F00` sound request on the manager read from `0x80429D5C`.
///
/// # Safety
/// The sound manager must be initialised and `actor` readable at `+0xAC`.
///
/// # Confidence
/// high - the manager load, the id and the four-argument call are literal.
pub unsafe fn fn_80ab8240(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (actor + 0xAC) as u32);
    call4(
        FN_80197F00,
        platform::read_u32(DAT_80429D5C),
        0x200,
        position.as_mut_ptr() as u32,
        0,
    );
}

/// Starts the `walk` clip on both clip holders of the actor.
///
/// The rate passed to the first binder is the `f32` at `0x80B2FE10`, which is
/// `0.0`; both name arguments point at copies of the string `walk`
/// (`0x80B56190` and `0x80B56188`).
///
/// # Original
/// - Ghidra: `FUN_80ab8290` at `0x80AB8290` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ab8290_FUN_80ab8290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the `+0x584` and `+0x5C0` holders.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts one clip on `+0x584` and one on `+0x5C0`.
///
/// # Safety
/// Both holders and the animation bank must be initialised.
///
/// # Confidence
/// high - both name addresses and the rate constant are literal.
pub unsafe fn fn_80ab8290(actor: usize) {
    call4_f64(
        W72_FN_80034260,
        read_f32(crate::platform::rel(0x80B2_FE10)) as f64,
        actor as u32,
        crate::platform::rel(0x80B5_6190), // "walk"
        0,
    );
    call3(
        W72_FN_800342F0,
        actor as u32,
        crate::platform::rel(0x80B5_6188), // "walk"
        0,
    );
}
