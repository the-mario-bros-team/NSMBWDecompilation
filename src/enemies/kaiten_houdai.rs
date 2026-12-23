//! `daEnKaitenHoudai_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0xC90`-byte `killer_rot_houdai` platform.
///
/// The class vtable [`VT_80B51D10`] goes to `+0x60`. Five containers are then
/// built with `0x802DC9A0(this, ctor, dtor, element_size, count)`:
/// `+0x544` (`0x40` bytes, 8 elements), `+0x744` (`0x38`, 8), `+0xB64`
/// (`0x0C`, 8) and `+0xBC4` (`0x0C`, 8). The `+0x904` holder is initialised
/// by `0x8007F7A0`.
///
/// # Original
/// - Ghidra: `FUN_80a9a800` at `0x80A9A800` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9a800_FUN_80a9a800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0xC90` bytes and builds four slot containers plus the `+0x904`
/// holder.
///
/// # Safety
/// The allocator and every element constructor/destructor must be callable.
///
/// # Confidence
/// high - the allocation, all four container calls and the holder
/// initialisation are explicit.
pub unsafe fn da_en_kaiten_houdai_c_class_init() -> usize {
    let object = call1(FN_801628C0, 0xC90) as usize;
    if object != 0 {
        // inferred: the base constructor takes the receiver in r3; Ghidra
        // prints it without arguments.
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(VT_80B51D10) as u32);
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call5(
            FN_802DC9A0,
            (object + 0x544) as u32,
            FN_80169CD0 as u32,
            FN_80169D20 as u32,
            0x40,
            8,
        );
        call5(
            FN_802DC9A0,
            (object + 0x744) as u32,
            crate::platform::rel(FN_80A66C40) as u32,
            crate::platform::rel(FN_80A00360) as u32,
            0x38,
            8,
        );
        call1(FN_8007F7A0, (object + 0x904) as u32);
        call5(
            FN_802DC9A0,
            (object + 0xB64) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
        call5(
            FN_802DC9A0,
            (object + 0xBC4) as u32,
            crate::platform::rel(FN_80A2FC50) as u32,
            crate::platform::rel(FN_80A00200) as u32,
            0x0C,
            8,
        );
    }
    object
}

/// Releases every `killer_rot_houdai` slot and hands the actor to the retire
/// path.
///
/// For each of the `+0xC81` slots, both sides (`0` and `1`) are swept through
/// [`fn_80a9aff0`] and the holder is released through `0x80A9B280`. After the
/// loop `0x80A9B310` releases the active holders, `+0xC84` is cleared and the
/// `+0x904` container is released. When `+0xC24` is zero the actor is hidden
/// with `0x80064F50(actor, 0)`; otherwise, if the two bytes `+0xC85`/`+0xC86`
/// match, it is retired with `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80a9ab50` at `0x80A9AB50` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ab50_FUN_80a9ab50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`, the dispose-callback convention.
///
/// # Side effects
/// Releases every slot holder and may hide or retire the actor.
///
/// # Safety
/// The slot arrays, the `+0x904` holder and both callees must be valid.
///
/// # Confidence
/// high - the loop bounds, both releases and the three-way tail are explicit.
pub unsafe fn fn_80a9ab50(actor: usize) -> u32 {
    let count = platform::read_u8(actor + 0xC81) as i32;
    let mut index = 0i32;
    while index < count {
        platform::in_frame(crate::platform::rel(0x80A9_AFF0u32), || fn_80a9aff0(actor, index as usize, 0));
        platform::in_frame(crate::platform::rel(0x80A9_AFF0u32), || fn_80a9aff0(actor, index as usize, 1));
        call2(crate::platform::rel(FN_80A9B280), actor as u32, index as u32);
        index += 1;
    }
    call1(crate::platform::rel(FN_80A9B310), actor as u32);
    platform::write_u8(actor + 0xC84, 0);
    call1(FN_8007FDA0, (actor + 0x904) as u32);

    if platform::read_i32(actor + 0xC24) == 0 {
        call2(FN_80064F50, actor as u32, 0);
    } else if platform::read_u8(actor + 0xC85) == platform::read_u8(actor + 0xC86) {
        call2(FN_80064D10, actor as u32, 1);
    }
    1
}

/// Releases the `+0x904` holder and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a9af00` at `0x80A9AF00` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af00_FUN_80a9af00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs `0x8007F950` on the holder.
///
/// # Safety
/// The holder must be a live object.
///
/// # Confidence
/// high - one call and one constant return are explicit.
pub unsafe fn fn_80a9af00(actor: usize) -> u32 {
    call1(FN_8007F950, (actor + 0x904) as u32);
    1
}


/// Clears one eight-word slot record.
///
/// The record starts at `+0xA04 + index * 0x20`; all eight words
/// `+0xA04..+0xA20` are zeroed.
///
/// # Original
/// - Ghidra: `FUN_80a9af50` at `0x80A9AF50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af50_FUN_80a9af50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index; multiplied by `0x20`.
///
/// # Side effects
/// Zeroes eight words.
///
/// # Safety
/// The slot must be writable.
///
/// # Confidence
/// high - the eight stores and the `0x20` stride are explicit.
pub unsafe fn fn_80a9af50(actor: usize, index: usize) {
    let base = actor + index * 0x20;
    platform::write_u32(base + 0xA04, 0);
    platform::write_u32(base + 0xA08, 0);
    platform::write_u32(base + 0xA0C, 0);
    platform::write_u32(base + 0xA10, 0);
    platform::write_u32(base + 0xA14, 0);
    platform::write_u32(base + 0xA18, 0);
    platform::write_u32(base + 0xA1C, 0);
    platform::write_u32(base + 0xA20, 0);
}

/// Returns the first free sub-slot of one slot record.
///
/// The record is addressed by `actor + index * 0x20 + side * 4`; the four
/// words `+0xA04`, `+0xA0C`, `+0xA14` and `+0xA1C` are tested in order.
///
/// # Original
/// - Ghidra: `FUN_80a9af80` at `0x80A9AF80` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9af80_FUN_80a9af80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index.
/// * `side` - low byte selects the sub-column.
///
/// # Returns
/// `0..3` for the first free sub-slot, `-1` when all four are occupied.
///
/// # Side effects
/// None; only reads.
///
/// # Safety
/// The slot must be readable.
///
/// # Confidence
/// high - the four guards and the `-1` sentinel are explicit.
pub unsafe fn fn_80a9af80(actor: usize, index: usize, side: u32) -> i32 {
    let base = actor + index * 0x20 + (side & 0xFF) as usize * 4;
    if platform::read_u32(base + 0xA04) == 0 {
        return 0;
    }
    if platform::read_u32(base + 0xA0C) == 0 {
        return 1;
    }
    if platform::read_u32(base + 0xA14) == 0 {
        return 2;
    }
    if platform::read_u32(base + 0xA1C) == 0 {
        return 3;
    }
    -1
}

/// Drops slot handles whose object no longer resolves.
///
/// Four sub-slots are visited with an `8`-byte stride starting at
/// `actor + index * 0x20 + side * 4`. For each non-zero `+0xA04` handle,
/// `0x80162D00` is queried; a zero answer clears the handle.
///
/// # Original
/// - Ghidra: `FUN_80a9aff0` at `0x80A9AFF0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9aff0_FUN_80a9aff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - slot-array owner.
/// * `index` - slot index.
/// * `side` - low byte selects the sub-column.
///
/// # Side effects
/// May clear up to four handles.
///
/// # Safety
/// Every non-zero handle must be safe to pass to `0x80162D00`.
///
/// # Confidence
/// medium - the sweep is explicit, but Ghidra prints `0x80162D00` without an
/// argument; the handle at `+0xA04` is inferred as the receiver.
pub unsafe fn fn_80a9aff0(actor: usize, index: usize, side: u32) {
    let mut slot = actor + index * 0x20 + (side & 0xFF) as usize * 4;
    let mut count = 0;
    loop {
        let handle = platform::read_u32(slot + 0xA04);
        if handle != 0 && call1(FN_80162D00, handle) == 0 {
            platform::write_u32(slot + 0xA04, 0);
        }
        count += 1;
        slot += 8;
        if count >= 4 {
            break;
        }
    }
}

/// Toggles one `killer_rot_houdai` slot between its two facing targets.
///
/// While `+0xC88` is `0`, the side bit `1 << slot` at `+0x348` is flipped and
/// the slot state becomes `1`; `0xFF` is left untouched. Otherwise the stored
/// angle `+0xC38 + slot * 2` is compared with the target
/// `0x80B2EFDC[side_bit]`. On equality, when `+0xC84` is clear, the three-word
/// descriptor at `0x80B51D04` is written into the slot array through
/// `0x80A9B1B0`. On inequality the angle is advanced by the per-side delta at
/// `0x8042C1A8`.
///
/// # Original
/// - Ghidra: `FUN_80a9b870` at `0x80A9B870` (268 bytes)
/// - Extent: `0x80A9B870..0x80A9B97C` (268 bytes), closing `blr` at `0x80A9B978`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b870_FUN_80a9b870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `killer_rot_houdai` platform.
/// * `slot` - slot index (the export uses it as both a bit and a byte index).
///
/// # Returns
/// `1`, the per-slot callback convention.
///
/// # Side effects
/// Flips the side bit, writes the slot state/angle and may call
/// `0x80A9B1B0`.
///
/// # Safety
/// The slot arrays and the descriptor addresses must be valid.
///
/// # Confidence
/// high - both state arms, the angle compare and the delta table are explicit.
pub unsafe fn fn_80a9b870(actor: usize, slot: u32) -> u32 {
    let slot_byte = actor + slot as usize;
    let state = platform::read_u8(slot_byte + 0xC88);
    if state == 0 {
        let mask = 1u8 << (slot & 7);
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ mask);
        platform::write_u8(slot_byte + 0xC88, 1);
    } else if state != 0xFF {
        let side = platform::read_u8(actor + 0x348);
        let bit = if (side & (1u8 << (slot & 7))) != 0 {
            1usize
        } else {
            0usize
        };
        let angle_address = actor + slot as usize * 2 + 0xC38;
        let angle = read_i16(angle_address);
        if angle == read_i16(crate::platform::rel(DAT_80B2EFDC) + bit * 2) {
            if platform::read_u8(actor + 0xC84) == 0 {
                let mut descriptor = crate::platform::GuestLocal::new( [
                    platform::read_u32(crate::platform::rel(DAT_80B51D04)),
                    platform::read_u32(crate::platform::rel(DAT_80B51D04) + 4),
                    platform::read_u32(crate::platform::rel(DAT_80B51D04) + 8),
                ]);
                call3(
                    crate::platform::rel(FN_80A9B1B0),
                    actor as u32,
                    descriptor.as_mut_ptr() as u32,
                    slot,
                );
            }
        } else {
            // `lbz r0,0xC82(r3)`: the step direction is the slot's bit of
            // `+0xC82`, not of `+0x348`.
            let step_bit = if (platform::read_u8(actor + 0xC82) & (1u8 << (slot & 7))) != 0 {
                1usize
            } else {
                0usize
            };
            let delta = read_i16(DAT_8042C1A8 + step_bit * 2);
            platform::write_u16(angle_address, angle.wrapping_add(delta) as u16);
        }
    }
    1
}

/// Binds both `killer_rot_houdai` variants to every slot of the platform.
///
/// The loop runs over the `+0xC81` slot count. Bit `n` of the `+0xC80` side
/// mask selects the `_a` or `_b` model; the model is bound to the `+0x544`
/// array entry (`0x40` bytes each) with id `0x20`, and for the `_a` variant the
/// `+0x744` clip entry (`0x38` bytes each) is bound with the `0x80B51CC0` name
/// and the `0x80B2EFE0` blend.
///
/// # Original
/// - Ghidra: `FUN_80a9b070` at `0x80A9B070` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b070_FUN_80a9b070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the actor is the incoming `r3`
///   (`mr r26,r3`).
///
/// # Arguments
/// - `actor`: the platform actor, passed in `r3`.
///
/// # Side effects
/// Binds a model and (for `_a`) a clip per slot.
///
/// # Safety
/// The actor must hold a live model at `+0x540` and the slot arrays must be
/// initialised.
///
/// # Confidence
/// medium - the loop, the side mask, the two model names and the two strides
/// are literal.
pub unsafe fn fn_80a9b070(actor: usize) {
    let slots = platform::read_u8(actor + 0xC81) as u32;
    let mask = platform::read_u8(actor + 0xC80) as u32;

    let mut model = actor + 0x544;
    let mut clip = actor + 0x744;
    let mut index = 0u32;
    while index < slots {
        let side = (mask >> (index & 0x3F)) & 1;
        let handle = if side == 0 {
            call2(
                W118_FN_80239E30,
                (actor + 0x540) as u32,
                crate::platform::rel(W118_STR_80B51C98) as u32,
            )
        } else {
            call2(
                W118_FN_80239E30,
                (actor + 0x540) as u32,
                crate::platform::rel(W118_STR_80B51CAC) as u32,
            )
        };

        let mut word = crate::platform::GuestLocal::new( [handle]);
        call6(
            W118_FN_80169D90,
            model as u32,
            word.as_mut_ptr() as u32,
            (actor + 0x524) as u32,
            0x20,
            1,
            0,
        );
        call1(W118_FN_80064BD0, model as u32);

        if side == 0 {
            let name = call2(
                W118_FN_8023A0B0,
                (actor + 0x540) as u32,
                crate::platform::rel(W118_DAT_80B51CC0) as u32,
            );
            // unknown: adjacent stack slots; the callee may read more than one
            // word from each pointer.
            let mut body_word = crate::platform::GuestLocal::new( [handle]);
            let mut clip_word = crate::platform::GuestLocal::new( [name]);
            call5(
                W118_FN_801650D0,
                clip as u32,
                body_word.as_mut_ptr() as u32,
                clip_word.as_mut_ptr() as u32,
                (actor + 0x524) as u32,
                0,
            );
            call4(
                W118_FN_801651F0,
                clip as u32,
                model as u32,
                clip_word.as_mut_ptr() as u32,
                1,
            );
            call3_f64(
                W118_FN_80169F80,
                read_f32(crate::platform::rel(W118_DAT_80B2EFE0)) as f64,
                model as u32,
                clip as u32,
            );
        }

        model += 0x40;
        clip += 0x38;
        index += 1;
    }
}

/// Writes one three-word position into a `killer_rot_houdai` slot record.
///
/// The record is at `+0xB04 + slot * 0xC`. When `0x802DCBC0`/`0x802DCB90`
/// report that the record is in use, the per-slot byte `+0xC88` is set to `-1`
/// first and the hidden-`r12` stub is invoked. The three words are then copied
/// and the byte is cleared.
///
/// # Original
/// - Ghidra: `FUN_80a9b1b0` at `0x80A9B1B0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b1b0_FUN_80a9b1b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `killer_rot_houdai` platform.
/// - `vector`: three-word source position.
/// - `slot`: slot index.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the slot record and toggles the `+0xC88` byte.
///
/// # Safety
/// `vector` must hold three readable words and the slot record must be
/// writable.
///
/// # Confidence
/// high - the copy, the guards and the byte toggles are literal; both
/// `0x802DCBFC` calls resolve `actor + 0xB04 + 12 * slot` and forward the slot
/// index in `r4`, matching `0x80A9B218..0x80A9B254`.
pub unsafe fn fn_80a9b1b0(actor: usize, vector: usize, slot: usize) -> u32 {
    let base = actor + slot * 0xC;
    let record = base + 0xB04;

    if call1(W118_FN_802DCBC0, record as u32) != 0 {
        if call1(W118_FN_802DCB90, record as u32) != 0 {
            platform::write_u8(actor + slot + 0xC88, 0xFF);
            // observed: r12 = actor + 0xB04 + 12 * slot, r3 = actor, r4 = slot.
            let _ = interface_call2::<u32>(actor + 0xB04, actor as u32, (slot * 12) as u32, slot as u32);
        }
        let second = platform::read_u32(vector + 4);
        platform::write_u32(record, platform::read_u32(vector));
        platform::write_u32(base + 0xB08, second);
        platform::write_u32(base + 0xB0C, platform::read_u32(vector + 8));
        platform::write_u8(actor + slot + 0xC88, 0);
        // observed: same record dispatch as the branch above.
        let _ = interface_call2::<u32>(actor + 0xB04, actor as u32, (slot * 12) as u32, slot as u32);
    }
    1
}

/// Forwards one slot release through the hidden-`r12` stub `0x802DCBFC`.
///
/// The third argument is the slot record at `actor + slot * 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80a9b280` at `0x80A9B280` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b280_FUN_80a9b280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `killer_rot_houdai` platform.
/// - `slot`: slot index.
///
/// # Side effects
/// Calls `0x802DCBFC` with `r12 = actor + slot * 0xC + 0xB04`.
///
/// # Safety
/// The descriptor at `actor + slot * 0xC + 0xB04` must be live.
///
/// # Confidence
/// high - `mulli r0,r4,0xC` / `add r5,r3,r0` / `addi r12,r5,0xB04` are
/// literal, and `interface_call` models the descriptor.
pub unsafe fn fn_80a9b280(actor: u32, slot: u32) {
    // observed: `mulli r0,r4,12` / `add r5,r3,r0` / `addi r12,r5,0xB04`;
    // `r3` stays the actor and `r4` stays the slot, so the method receives
    // `(r3, r4, r5) = (actor, slot, interface)`.
    let interface = actor.wrapping_add(slot.wrapping_mul(0xC)) as usize;
    crate::game::bases::interface_call3::<u32>(interface, actor, 0xB04, slot, interface as u32);
}

/// Releases every armed `killer_rot_houdai` slot animation.
///
/// The loop runs over the `+0xC81` slot count. For each slot whose `+0xC58`
/// byte is set, the `+0x544` container's vtable slot `+0x1C` is invoked; if
/// `0x80169020` then reports a running animation, the byte is cleared and the
/// `+0x744` slot animation is restarted through `0x80168FE0` with the
/// `0x80B2EFE4` blend.
///
/// # Original
/// - Ghidra: `FUN_80a9b310` at `0x80A9B310` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b310_FUN_80a9b310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`); the actor is the incoming `r3`
///   (`mr r25,r3`).
///
/// # Arguments
/// - `actor`: the platform actor, passed in `r3`.
///
/// # Side effects
/// Releases/steps up to eight slot animations.
///
/// # Safety
/// The container at `+0x544` and the animations at `+0x744` must be live.
///
/// # Confidence
/// medium - the loop bounds, the strides, the slot call and the blend are
/// literal.
pub unsafe fn fn_80a9b310(actor: usize) {
    let count = platform::read_u8(actor + 0xC81) as usize;

    let mut holder = actor + 0x544;
    let mut animation = actor + 0x744;
    let mut index = 0;
    while index < count {
        if platform::read_u8(actor + index + 0xC58) != 0 {
            let vtable = platform::read_u32(holder) as usize;
            call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
            if call1(W118_FN_80169020, animation as u32) != 0 {
                platform::write_u8(actor + index + 0xC58, 0);
                call2_f64(
                    W118_FN_80168FE0,
                    read_f32(crate::platform::rel(W118_DAT_80B2EFE4)) as f64,
                    animation as u32,
                );
            }
        }
        holder += 0x40;
        animation += 0x38;
        index += 1;
    }
}

/// Steps one of the four per-player shot slots of a turret actor.
///
/// The slot block is `this + slot` for the byte fields and `this + slot * size`
/// for the wider ones. A slot has three phases driven by the `s8` state byte
/// `+0xC88`:
///
/// * `0` - arm: select the launch angle from `0x80B2EFDC`, load the `+0xC48`
///   countdown (`0x20`, or `(s8)0x800B2EE0(6) * 0x20 + 0x10` when bit 28 of
///   `this+4` is set) unless the slot's `+0xC80` mask bit is already set, set
///   the `+0xC50` pre-timer to `0x40` and bump the state to `1`;
/// * `-1` - idle, nothing to do;
/// * other - advance: a free slot (`+0xC80` bit clear) either counts `+0xC48`
///   down and, on zero, builds the shot point (`x`, `y + 8 + 16 * slot`,
///   `z - 16`), tests the actor's `+0xC83`/`+0x318` reach against the stage
///   region, asks `0x80A9AF80` for a hit and, on a hit, spawns the record
///   through `0x80AAA360`, stores its word at `+0xA04 + slot*0x20 + hit*8 +
///   side*4`, plays sound `0x1BD` and resets the `+0x744 + slot*0x38` collider;
///   an occupied slot instead scans upward through `+0xC81` slots and then
///   downward from `slot`, comparing each `+0xB04 + index*0xC` record with
///   `0x802DCBC0` and dispatching `0x80A9B1B0` for the first free one.
///
/// The two record patterns are the three-word `{0, -1, 0x80A9B870}` blocks at
/// `0x80B51CC8`/`0x80B51CD4` (up) and `0x80B51CE0`/`0x80B51CEC` (down); the
/// `+0xC50` expiry uses the identical block at `0x80B51CF8`.
///
/// # Original
/// - Ghidra: `FUN_80a9b3c0` at `0x80A9B3C0` (1196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9b3c0_FUN_80a9b3c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the turret actor; `+4` parameter word (bit 28), `+0xAC/B0/B4`
///   position, `+0x318` reach, `+0x348` facing byte, `+0xC80` active mask,
///   `+0xC81` slot count, `+0xC83` forced-hit flag, `+0xC38`/`+0xC48`/
///   `+0xC50`/`+0xC58`/`+0xC88` per-slot tables, `+0xB04` keyframe records and
///   `+0xA04` shot-record words.
/// - `slot`: 0-based player slot. The four productions stage `0..3`; the body
///   uses it both as an index and as a byte offset.
///
/// # Side effects
/// Writes the per-slot tables, may allocate one shot record, plays a 3D sound
/// (`0x1BD`), resets one collider block and calls the keyframe dispatcher.
///
/// # Safety
/// `slot` must be `< 8` (the shift/mask idiom) and inside the `+0xC38`/`+0xC50`
/// tables and the four `+0xB04`/`+0x744` blocks; the stage manager pointers
/// must be live.
///
/// # Confidence
/// medium - every one of the 299 instructions decodes and the record patterns,
/// constants and offsets are literal; the `0x800B2EE0`/`0x802DCBC0`/
/// `0x80A9B1B0`/`0x80A9AF80`/`0x80AAA360` contracts are inferred from this
/// body's staging only, and the slot argument comes from an indirect caller.
pub unsafe fn fn_80a9b3c0(this: usize, slot: usize) {
    /// The five keyframe patterns are all `{0, -1, 0x80A9B870}`.
    const KEYFRAME: [u32; 3] = [0, 0xFFFF_FFFF, 0x80A9_B870];

    let per_slot = this + slot;
    // observed: `lbz r0,0xC88(r31)` / `extsb r0,r0` / `bne`.
    let state = platform::read_u8(per_slot + 0xC88) as i8;
    if state == 0 {
        // observed: `lbz r5,0x348` / `slw r8,1,slot` / `and` / `sraw` /
        // `rlwinm 1,23,30` / `lwzx` on 0x80B2EFDC / `sth 0xC38(this+slot*2)`.
        let facing = (platform::read_u8(this + 0x348).wrapping_shr(slot as u32)) & 1;
        let angle = platform::read_u16(crate::platform::rel(W156_TABLE_80B2EFDC) + facing as usize * 2);
        platform::write_u16(this + slot * 2 + 0xC38, angle);
        // observed: `lbz r0,0xC80` / `and` / `sraw` / `bne` past the timer arm.
        if (platform::read_u8(this + 0xC80).wrapping_shr(slot as u32)) & 1 == 0 {
            // observed: `lwz r0,4(r3)` / `rlwinm 0,4,31,31` / `beq`.
            if platform::read_u32(this + 4) & 0x1000_0000 == 0 {
                platform::write_u8(per_slot + 0xC48, 0x20);
            } else {
                // observed: `li r3,6` / `bl 0x800B2EE0` / `rlwinm r4,r3,5,0,26`
                // / `addi r0,r4,0x10` / `stb`.
                let frames = call1(W156_FN_800B2EE0, 6) as u8 as i8 as i32;
                platform::write_u8(per_slot + 0xC48, (frames * 0x20 + 0x10) as u8);
            }
        }
        platform::write_u8(this + slot + 0xC50, 0x40);
        platform::write_u8(per_slot + 0xC88, state.wrapping_add(1) as u8);
        return;
    }
    // observed: `cmpwi r0,-1` / `beq` to the epilogue.
    if state == -1 {
        return;
    }

    // observed: `lbz r7,0xC80` loaded once for the slot test and both scans.
    let mask = platform::read_u8(this + 0xC80);
    if (mask.wrapping_shr(slot as u32)) & 1 == 0 {
        let timer = platform::read_u8(per_slot + 0xC48) as i8;
        if timer == 0 {
            // observed: `lbz r4,0xC50` / `cmpwi 0` / `beq`, then the
            // decrement/store/`bne` and the 0x80B51CF8 dispatch.
            let pre = platform::read_u8(per_slot + 0xC50) as i8;
            if pre != 0 {
                let next = pre.wrapping_sub(1);
                platform::write_u8(per_slot + 0xC50, next as u8);
                if next == 0 {
                    let mut record = crate::platform::GuestLocal::new([KEYFRAME[0], KEYFRAME[1], crate::platform::rel(KEYFRAME[2])]);
                    let _ = call3(
                        crate::platform::rel(W156_FN_80A9B1B0),
                        this as u32,
                        ((record.as_mut_ptr() as *mut u32)) as u32,
                        slot as u32,
                    );
                }
            }
        } else {
            let next = timer.wrapping_sub(1);
            platform::write_u8(per_slot + 0xC48, next as u8);
            if next == 0 {
                // observed: `lfs r4,0xAC` / `stfs` (x), `lfs r1,0xB0` /
                // `fadds 8.0` / `fadds 16.0*slot` (y), `lfs r0,0x0C(r30)` = 0.0
                // (z), `lfs r0,0x20(r30)` = 16.0.
                let mut x = read_f32(this + 0xAC);
                let mut y = read_f32(this + 0xB0)
                    + (read_f32(crate::platform::rel(W156_F32_80B2EFFC))
                        + read_f32(crate::platform::rel(W156_F32_80B2EFF8)) * (slot as f32));
                // observed: the shot arm first stores `0.0f` at the point's z
                // (0x80A9B660) and then overwrites it with `z - 16.0`
                // (0x80A9B74C) before the factory call; only the second store
                // is observable, so the port starts from it.
                // observed: `lwz r5,-0x62C0(r5)` (0x80429D40) / `lwz r0,0x24(r5)`
                // / `cmpwi` / `bne` to the epilogue.
                let manager = platform::read_u32(W156_PTR_80429D40) as usize;
                if platform::read_u32(manager + 0x24) == 0 {
                    // observed: `lbz r0,0xC83` / `cmpli 1` / `bne`, then the
                    // four region comparisons with `0.5 * +0x318`.
                    let mut inside = platform::read_u8(this + 0xC83) as i8 == 1;
                    if !inside {
                        let reach = read_f32(crate::platform::rel(W156_F32_80B2F010)) * read_f32(this + 0x318);
                        let region = platform::read_u32(W155_PTR_80429E00) as usize;
                        let bound_x = read_f32(region + 0x38);
                        let bound_w = read_f32(region + 0x40);
                        let bound_y = read_f32(region + 0x3C);
                        let bound_h = read_f32(region + 0x44);
                        inside = bound_x <= x + reach
                            && x - reach <= bound_x + bound_w
                            && y < read_f32(crate::platform::rel(W156_F32_80B2EFFC)) + bound_y
                            && (bound_y - bound_h) - read_f32(crate::platform::rel(W156_F32_80B2EFFC)) < y;
                    }
                    if inside {
                        // observed: `lbz r0,0x348` / `and` / `sraw` / `rlwinm`
                        // then `bl 0x80A9AF80(this,slot,side)`.
                        let side = (platform::read_u8(this + 0x348).wrapping_shr(slot as u32)) & 0xFF;
                        let hit = call3(crate::platform::rel(W156_FN_80A9AF80), this as u32, slot as u32, side as u32);
                        if hit != 0xFFFF_FFFF {
                            // observed: `lfs r1,0xB4` / `lfs r0,16.0` / `fsubs`.
                            let mut z = read_f32(this + 0xB4) - read_f32(crate::platform::rel(W156_F32_80B2EFF8));
                            // observed: `addi r5,r1,8` and `addi r3,r1,0x54`; the
                            // point reaches 0x80064610, which keeps its address
                            // in a global (`0x80429D98`).
                            let mut scratch = crate::platform::GuestLocal::at_frame_unwritten(8, [0u8; 8]);
                            let mut point = crate::platform::GuestLocal::at_frame(0x54, [0u32; 3]);
                            write_f32(point.as_mut_ptr() as usize, x);
                            write_f32(point.as_mut_ptr() as usize + 4, y);
                            write_f32(point.as_mut_ptr() as usize + 8, z);
                            // observed: `rlwinm r0,side,4,20,27` / `ori r4,r0,2`
                            // / `rlwinm r3,hit,8,0,23`.
                            let packed = ((side as u32) << 4) | 2 | (hit << 8);
                            let object = call4(
                                crate::platform::rel(W156_FN_80AAA360),
                                point.as_mut_ptr() as u32,
                                packed,
                                scratch.as_mut_ptr() as u32,
                                0x20,
                            );
                            // observed: `cmpwi r26,0` / `beq` -> x = 8.0 + 0xAC,
                            // else x = 0xAC - 8.0.
                            if side == 0 {
                                x = read_f32(crate::platform::rel(W156_F32_80B2EFFC)) + read_f32(this + 0xAC);
                            } else {
                                x = read_f32(this + 0xAC) - read_f32(crate::platform::rel(W156_F32_80B2EFFC));
                            }
                            z = read_f32(crate::platform::rel(W156_F32_80B2F014));
                            write_f32(point.as_mut_ptr() as usize, x);
                            write_f32(point.as_mut_ptr() as usize + 8, z);
                            let _ = call1(W156_FN_80094490, point.as_mut_ptr() as u32);
                            if object != 0 {
                                // observed: `rlwinm r0,r28,5,0,26` /
                                // `rlwinm r3,r31,3,0,28` / `rlwinm r0,r26,2,22,29`
                                // / `stw r4,0xA04(r3)`.
                                let word = this
                                    + slot * 0x20
                                    + (hit as usize) * 8
                                    + (side as usize) * 4
                                    + 0xA04;
                                platform::write_u32(word, platform::read_u32(object as usize));
                                let sound = platform::read_u32(W156_PTR_80429D60);
                                let mut vector = crate::platform::GuestLocal::new( [0u32; 3]);
                                let _ = call2(
                                    FN_8006A4B0,
                                    vector.as_mut_ptr() as u32,
                                    (this + 0xAC) as u32,
                                );
                                let _ = call4(
                                    FN_80198C30,
                                    sound,
                                    0x1BD,
                                    vector.as_mut_ptr() as u32,
                                    0,
                                );
                                platform::write_u8(this + slot + 0xC58, 1);
                                let _ = w155_call_fu(
                                    FN_80168FE0,
                                    read_f32(crate::platform::rel(W156_F32_80B2EFE4)),
                                    (this + slot * 0x38 + 0x744) as u32,
                                );
                            }
                        }
                    }
                }
            }
        }
    } else {
        // observed: `addi r8,r4,1` / `lbz r4,0xC81` / `subf` then the upward
        // scan with `cntlzw` + `rlwinm 27,5,31` (i.e. `result == 0`).
        let count = platform::read_u8(this + 0xC81) as usize;
        let mut index = slot + 1;
        while index < count {
            if (mask.wrapping_shr(index as u32)) & 1 == 0 {
                // observed: the 0x80B51CC8 copy, the 0x802DCBC0 compare and the
                // 0x80B51CD4 fallback record.
                let mut record = crate::platform::GuestLocal::new([KEYFRAME[0], KEYFRAME[1], crate::platform::rel(KEYFRAME[2])]);
                let result = call2(
                    W156_FN_802DCBC0,
                    (this + index * 0xC + 0xB04) as u32,
                    ((record.as_mut_ptr() as *mut u32)) as u32,
                );
                if result == 0 {
                    let mut alternate = crate::platform::GuestLocal::new([KEYFRAME[0], KEYFRAME[1], crate::platform::rel(KEYFRAME[2])]);
                    let _ = call3(
                        crate::platform::rel(W156_FN_80A9B1B0),
                        this as u32,
                        ((alternate.as_mut_ptr() as *mut u32)) as u32,
                        slot as u32,
                    );
                }
                return;
            }
            index += 1;
        }
        // observed: `addic. r5,r4,-1` / `blt` then the downward scan with the
        // 0x80B51CE0 record and the 0x80B51CEC fallback.
        let mut down = slot as i32 - 1;
        while down >= 0 {
            let index = down as usize;
            if (mask.wrapping_shr(index as u32)) & 1 == 0 {
                let mut record = crate::platform::GuestLocal::new([KEYFRAME[0], KEYFRAME[1], crate::platform::rel(KEYFRAME[2])]);
                let result = call2(
                    W156_FN_802DCBC0,
                    (this + index * 0xC + 0xB04) as u32,
                    ((record.as_mut_ptr() as *mut u32)) as u32,
                );
                if result == 0 {
                    let mut alternate = crate::platform::GuestLocal::new([KEYFRAME[0], KEYFRAME[1], crate::platform::rel(KEYFRAME[2])]);
                    let _ = call3(
                        crate::platform::rel(W156_FN_80A9B1B0),
                        this as u32,
                        ((alternate.as_mut_ptr() as *mut u32)) as u32,
                        slot as u32,
                    );
                }
                break;
            }
            down -= 1;
        }
    }
}
