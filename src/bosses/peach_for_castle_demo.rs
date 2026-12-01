//! `daPeachForCastleDemo_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the Peach ship in place.
///
/// # Original
/// - Ghidra: `FUN_80722970` at `0x80722970` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722970_FUN_80722970.c`
///
/// # Arguments
/// * `actor` - writable `0x5D0`-byte actor block.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the actor base constructor, installs class vtable `0x8080A720`, opens
/// the resource accessor at `+0x524`, clears `+0x540`, builds the model at
/// `+0x544`, and gives the clip holder at `+0x584` the model vtable
/// `0x807E3E98`.
///
/// # Safety
/// `actor` must be a live, writable block; the base constructor
/// `0x80094E80` must be ready.
///
/// # Confidence
/// high - every store and both callees are literal; `// observed:` the export
/// drops the `this` argument of `0x80094E80`.
pub unsafe fn fn_80722970(actor: usize) -> usize {
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8080_A720));
    abi_call1!(0x8006_9020, actor + 0x524);
    platform::write_u32(actor + 0x540, 0);
    abi_call1!(0x8016_9CD0, actor + 0x544);
    abi_call1!(0x8016_8D10, actor + 0x584);
    platform::write_u32(actor + 0x584, crate::platform::rel(0x807E_3E98));
    actor
}

/// Loads `g3d/peach.brres`, binds the `peach` pane and starts `ship_wait`.
///
/// # Original
/// - Ghidra: `FUN_80722B00` at `0x80722B00` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722b00_FUN_80722b00.c`
///
/// # Arguments
/// * `actor` - Peach ship from [`fn_80722970`]; accessor `+0x524`, resource
///   `+0x540`, model `+0x544`, clip holder `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor, loads the BRRES, binds the `peach` pane at priority
/// `299`, creates the `ship_wait` clip against the model, and closes the
/// accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the two names, the priority and all five calls are explicit.
pub unsafe fn fn_80722b00(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_A6D8u32),
        crate::platform::rel(0x8080_A6C8u32)
    );
    platform::write_u32(actor + 0x540, resource);

    let pane = abi_call2!(0x8023_9E30, actor + 0x540, crate::platform::rel(0x8080_A6D8u32));
    let mut pane_slot = crate::platform::GuestLocal::new( [pane]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        pane_slot.as_mut_ptr() as u32,
        actor + 0x524,
        299,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + 0x544);

    let clip = abi_call2!(0x8023_A0B0, actor + 0x540, crate::platform::rel(0x8080_A6E0u32));
    let mut clip_model = crate::platform::GuestLocal::new( [pane]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x584,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x524,
        0
    );
    abi_call1!(0x8006_90E0, actor + 0x524);
}

/// Copies the transform of the object returned by `0x80162D50(0x1B, 0)` into
/// the ship's `+0x7C`..`+0xA8`.
///
/// # Original
/// - Ghidra: `FUN_80722DE0` at `0x80722DE0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722de0_FUN_80722de0.c`
///
/// # Arguments
/// * `actor` - Peach ship; the twelve copied words land in `+0x7C..+0xA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up `0x80162D50(0x1B, 0)`; when it returns an object, calls
/// `0x806BFDF0` and copies twelve words from that object's `+0x8E0` block.
/// Sets the attached flag at `+0x5C8` to 1 on success and 0 when the lookup is
/// empty.
///
/// # Safety
/// `actor` must be live; the `0x80162D50` manager and `0x806BFDF0` must be
/// ready.
///
/// # Confidence
/// medium - the copy and the flag are literal, but `0x80162D50` and
/// `0x806BFDF0` are unprototyped and their roles are `// unknown:`.
pub unsafe fn fn_80722de0(actor: usize) {
    let player = abi_call2!(0x8016_2D50, 0x1B, 0) as usize;
    if player == 0 {
        platform::write_u8(actor + 0x5C8, 0);
        return;
    }

    // observed: the export prints `0x806BFDF0()` with no arguments, but r3
    // still holds the player at 0x80722E10.
    platform::call1(crate::platform::rel(0x806B_FDF0), player as u32);
    let mut offset = 0;
    while offset < 12 {
        platform::write_u32(
            actor + 0x7C + offset * 4,
            platform::read_u32(player + 0x8E0 + offset * 4),
        );
        offset += 1;
    }
    platform::write_u8(actor + 0x5C8, 1);
}

/// Scales the ship's facing speed by the per-slot signed byte.
///
/// # Original
/// - Ghidra: `FUN_80722EA0` at `0x80722EA0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80722ea0_FUN_80722ea0.c`
///
/// # Arguments
/// * `actor` - Peach ship; `+0x60` class vtable and `+0x348` slot byte.
///
/// # Returns
/// Virtual slot `+0x2BC`'s `s16` result multiplied by the signed byte at
/// `0x8042C1A0[slot]`, truncated back to `s16`.
///
/// # Side effects
/// One virtual call; no memory writes.
///
/// # Safety
/// `actor` must be live and slot `+0x2BC` must return an `s16`.
///
/// # Confidence
/// high - the slot, the table and the truncation are literal.
pub unsafe fn fn_80722ea0(actor: usize) -> i32 {
    let vtable = platform::read_u32(actor + 0x60) as usize;
    let method = platform::read_u32(vtable + 0x2BC) as usize;
    let function = crate::platform::guest_fn!(method, fn(u32) -> i16);
    let speed = function(actor as u32) as i32;
    let scale = platform::read_u8(0x8042_C1A0 + platform::read_u8(actor + 0x348) as usize) as i8
        as i32;
    (scale * speed) as i16 as i32
}

/// Stores the facing byte and starts the `ship_helpme2` clip.
///
/// # Original
/// - Ghidra: `FUN_80723360` at `0x80723360` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80723360_FUN_80723360.c`
///
/// # Arguments
/// * `actor` - Peach ship; model `+0x544`, resource `+0x540`, clip holder
///   `+0x584`, facing byte `+0x348`, state word `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80096240(actor, actor + 0xAC)`'s byte to `+0x348`, binds the
/// `ship_helpme2` clip, starts it, and sets `+0x360 = 1`.
///
/// # Safety
/// `actor` must be live and the model/clip objects valid.
///
/// # Confidence
/// high - the clip name and the four calls are explicit.
pub unsafe fn fn_80723360(actor: usize) {
    let facing = abi_call2!(0x8009_6240, actor, actor + 0xAC) as u8;
    platform::write_u8(actor + 0x348, facing);

    let clip = abi_call2!(0x8023_A0B0, actor + 0x540, crate::platform::rel(0x8080_A70Cu32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        actor + 0x584,
        actor + 0x544,
        clip_slot.as_mut_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D178)),
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_D16C)),
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x360, 1);
}
