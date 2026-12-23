//! `daEnWaterStream_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Allocates and constructs the `0x678`-byte actor of the bucket.
///
/// `0x801628C0(0x678)`, the base constructor `0x80094E80`, the class vtable
/// `0x80B6CF40` at `+0x60`, a three-word block copied from `0x802FD328` to
/// `+0x528..+0x530`, two cleared words at `+0x534`/`+0x538`, the
/// `Wm_ob_stream` helper at `+0x53C` (`0x802D7AA0`, then vtable `0x80329958`),
/// two zeroed handles at `+0x650`/`+0x654`, two zeroed bytes at
/// `+0x658`/`+0x659` and two more cleared words at `+0x65C`/`+0x660`.
///
/// # Original
/// - Ghidra: `FUN_80b24b60` at `0x80B24B60` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24b60_FUN_80b24b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x678` bytes and initialises the fields listed above.
///
/// # Safety
/// The allocator, the base constructor and `0x802D7AA0` must be callable.
///
/// # Confidence
/// high - the size and every store are literal; only the three `0x802FD328`
/// words have unknown roles.
pub unsafe fn da_en_water_stream_c_class_init() -> usize {
    let actor = call1(FN_801628C0, 0x678) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + 0x60, crate::platform::rel(W79_VT_80B6CF40));
        platform::write_u32(actor + 0x528, platform::read_u32(W79_W_802FD328));
        platform::write_u32(actor + 0x52C, platform::read_u32(W79_W_802FD328 + 4));
        platform::write_u32(actor + 0x530, platform::read_u32(W79_W_802FD328 + 8));
        platform::write_u32(actor + 0x534, 0);
        platform::write_u32(actor + 0x538, 0);
        call1(FN_802D7AA0, (actor + 0x53C) as u32);
        platform::write_u32(actor + 0x53C, DAT_80329958);
        platform::write_u32(actor + 0x650, 0);
        platform::write_u32(actor + 0x654, 0);
        platform::write_u8(actor + 0x658, 0);
        platform::write_u8(actor + 0x659, 0);
        platform::write_u32(actor + 0x65C, 0);
        platform::write_u32(actor + 0x660, 0);
    }
    actor
}


/// Fills the actor's four-word orientation block from the variant tables.
///
/// The body first lazily copies three eight-float direction tables into BSS
/// (`0x80B797B0`, `0x80B797D8`, `0x80B79800`), each behind its own one-byte
/// init guard, from the source block at `0x80B32A1C` (observed `0.0`, `1.0`,
/// `-1.0`). It then indexes them with the actor's `+0x524` variant, scaled by
/// `48.0` for the x/y pair and `23.0` for the cross terms, and writes the four
/// floats at `+0x164`..`+0x170`.
///
/// Every table slot is read at an eight-byte stride, exactly as the export's
/// `[index * 2]` array index does.
///
/// # Original
/// - Ghidra: `FUN_80b24d90` at `0x80B24D90` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24d90_FUN_80b24d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor; `+0x524` selects the variant.
///
/// # Side effects
/// Fills three BSS tables on first call and writes `+0x164`..`+0x170`.
///
/// # Safety
/// `actor` must be live, and the three BSS tables writable.
///
/// # Confidence
/// medium - the copies, strides and scales are literal; the meaning of the
/// resulting four words is `// unknown:`.
pub unsafe fn fn_80b24d90(actor: usize) {
    // observed: the three tables live in BSS with one-byte init guards.
    if platform::read_u8(crate::platform::rel(W79_BSS_80B797A8)) == 0 {
        let zero = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C));
        let one = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C) + 4);
        let minus_one = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C) + 8);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x00, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x04, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x08, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x0C, minus_one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x10, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x14, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x18, minus_one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797B0) + 0x1C, zero);
        platform::write_u8(crate::platform::rel(W79_BSS_80B797A8), 1);
    }
    if platform::read_u8(crate::platform::rel(W79_BSS_80B797D0)) == 0 {
        let zero = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C));
        let one = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C) + 4);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x00, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x04, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x08, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x0C, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x10, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x14, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x18, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B797D8) + 0x1C, one);
        platform::write_u8(crate::platform::rel(W79_BSS_80B797D0), 1);
    }
    if platform::read_u8(crate::platform::rel(W79_BSS_80B797F8)) == 0 {
        let zero = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C));
        let one = platform::read_u32(crate::platform::rel(W79_DAT_80B32A1C) + 4);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x00, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x04, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x08, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x0C, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x10, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x14, zero);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x18, one);
        platform::write_u32(crate::platform::rel(W79_BSS_80B79800) + 0x1C, zero);
        platform::write_u8(crate::platform::rel(W79_BSS_80B797F8), 1);
    }

    let offset = platform::read_u32(actor + 0x524) as usize * 8;
    let outer = read_f32(crate::platform::rel(W79_F32_80B32A28));
    let inner = read_f32(crate::platform::rel(W79_F32_80B329D8));

    let first = read_f32(crate::platform::rel(W79_BSS_80B797B0) + offset);
    let first_peer = read_f32(crate::platform::rel(W79_BSS_80B797B4) + offset);
    let second = read_f32(crate::platform::rel(W79_BSS_80B797D8) + offset);
    let second_peer = read_f32(crate::platform::rel(W79_BSS_80B797DC) + offset);
    let third = read_f32(crate::platform::rel(W79_BSS_80B79800) + offset);
    let third_peer = read_f32(crate::platform::rel(W79_BSS_80B79804) + offset);

    write_f32(actor + 0x164, outer * first);
    write_f32(actor + 0x168, outer * first_peer);
    write_f32(actor + 0x16C, inner * second + outer * third);
    write_f32(actor + 0x170, inner * second_peer + outer * third_peer);
}

/// Toggles the `+0x148` emitter from the two input-mask flag words.
///
/// When either `+0x35C` or `+0x358` is non-zero the function requires the
/// pair at `0x8042A078` to be set: if both masked tests fail it stops the
/// emitter (`0x8008C330`) and clears `+0x534`, otherwise it starts the emitter
/// (`0x8008C380`), sets `+0x534 = 1` and reports `0`.
///
/// # Original
/// - Ghidra: `FUN_80b24ee0` at `0x80B24EE0` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24ee0_FUN_80b24ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Returns
/// `1` when nothing had to change, `0` when the emitter was started.
///
/// # Side effects
/// Starts or stops the emitter at `+0x148` and writes `+0x534`.
///
/// # Safety
/// `actor` must be live and the global mask pair mapped.
///
/// # Confidence
/// medium - the mask test and both emitter calls are literal; the two flag
/// words are identified only by the shared `0x8042A078` mask pair.
pub unsafe fn fn_80b24ee0(actor: usize) -> u32 {
    let mut result = 1;
    let low_flags = platform::read_u32(actor + 0x358);
    let high_flags = platform::read_u32(actor + 0x35C);
    if high_flags != 0 || low_flags != 0 {
        let masks = platform::read_u32(DAT_8042A078) as usize;
        let low_mask = platform::read_u32(masks);
        let high_mask = platform::read_u32(masks + 4);
        if (high_flags & high_mask) == 0 && (low_flags & low_mask) == 0 {
            if platform::read_i32(actor + 0x534) != 0 {
                call1(FN_8008C330, (actor + 0x148) as u32);
            }
            platform::write_u32(actor + 0x534, 0);
        } else {
            if platform::read_i32(actor + 0x534) == 0 {
                call1(FN_8008C380, (actor + 0x148) as u32);
            }
            platform::write_u32(actor + 0x534, 1);
            result = 0;
        }
    }
    result
}

/// Resets the emitter and writes the `+0x164` orientation block from four
/// tables.
///
/// `0x8008C3E0(actor + 0x148, actor, &0x80B32948)` re-initialises the emitter
/// against the zeroed parameter block, `0x8008C330` clears its state, and the
/// `+0x524` variant then selects one word from each of the four-entry float
/// tables at `0x80B32A30`, `0x80B32A40`, `0x80B32A50` and `0x80B32A60` into
/// `+0x164`, `+0x168`, `+0x16C` and `+0x170` respectively.
///
/// # Original
/// - Ghidra: `FUN_80b24f90` at `0x80B24F90` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b24f90_FUN_80b24f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor; `+0x524` selects the table entry.
///
/// # Side effects
/// Re-initialises the `+0x148` emitter and writes four floats.
///
/// # Safety
/// `actor` must be live and `+0x524` must be in `0..3`.
///
/// # Confidence
/// medium - the calls and the four table reads are literal; the meaning of the
/// four words is `// unknown:`.
pub unsafe fn fn_80b24f90(actor: usize) {
    call3(FN_8008C3E0, (actor + 0x148) as u32, actor as u32, crate::platform::rel(W79_DAT_80B32948) as u32);
    call1(FN_8008C330, (actor + 0x148) as u32);

    let index = platform::read_u32(actor + 0x524) as usize * 4;
    write_f32(actor + 0x164, read_f32(crate::platform::rel(W79_DAT_80B32A30) + index));
    write_f32(actor + 0x168, read_f32(crate::platform::rel(W79_DAT_80B32A40) + index));
    write_f32(actor + 0x16C, read_f32(crate::platform::rel(W79_DAT_80B32A50) + index));
    write_f32(actor + 0x170, read_f32(crate::platform::rel(W79_DAT_80B32A60) + index));
}

/// Starts or stops the `0x304` effect according to the `+0x538` handle.
///
/// The stale handle at `+0x538` is first validated through `0x80162D00` and
/// `0x80070CB0(handle + 0x1EC)`; if either fails it is cleared. With no handle
/// the emitter at `+0x148` is stopped, the position at `+0xAC` is copied to a
/// stack vector, effect `0x304` is spawned through `0x80199390`, and the
/// `Wm_ob_stream` spawn and its companion run ([`fn_80b25130`] and
/// `0x80B250F0`). With a live handle the emitter is only started again.
///
/// # Original
/// - Ghidra: `FUN_80b25020` at `0x80B25020` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25020_FUN_80b25020.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// Spawns effect `0x304`, touches the `+0x148` emitter and may clear
/// `+0x538`.
///
/// # Safety
/// `actor` must be live; `0x80B250F0`'s export is truncated but the call is
/// kept by address.
///
/// # Confidence
/// medium - the guard, the spawn and the two emitter calls are literal;
/// `0x80B250F0` is called by address because its export stops on bad
/// instruction data.
pub unsafe fn fn_80b25020(actor: usize) {
    if platform::read_u32(actor + 0x538) != 0 {
        let handle = call1(FN_80162D00, platform::read_u32(actor + 0x538)) as usize;
        if handle == 0 || call1(FN_80070CB0, (handle + 0x1EC) as u32) == 0 {
            platform::write_u32(actor + 0x538, 0);
        }
    }

    if platform::read_u32(actor + 0x538) == 0 {
        call1(FN_8008C330, (actor + 0x148) as u32);
        let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
        call2(
            FN_8006A4B0,
            position.as_mut_ptr() as u32,
            (actor + 0xAC) as u32,
        );
        call5(
            FN_80199390,
            platform::read_u32(DAT_80429D60),
            0x304,
            platform::read_u32(actor),
            position.as_mut_ptr() as u32,
            0,
        );
        platform::in_frame(crate::platform::rel(0x80B2_5130u32), || fn_80b25130(actor));
        // unknown: 0x80B250F0 is a 56-byte function whose export is
        // truncated on bad instruction data; called by address.
        call1(crate::platform::rel(0x80B2_50F0), actor as u32);
    } else {
        call1(FN_8008C380, (actor + 0x148) as u32);
    }
}

/// Spawns the `Wm_ob_stream` effect at the actor's x/y and a fixed height.
///
/// The position vector is `(+0xAC, +0xB0, 5500.0)` and the second argument is
/// a three-`s16` block whose last word comes from the `s16` table at
/// `0x80B32A70` indexed by the actor's `+0x524` variant. Both are handed to
/// the `+0xA0` slot of the `0x80329958` helper at `+0x53C` together with the
/// effect name.
///
/// # Original
/// - Ghidra: `FUN_80b25130` at `0x80B25130` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25130_FUN_80b25130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0x678`-byte actor.
///
/// # Side effects
/// One six-argument virtual spawn call; no local writes.
///
/// # Safety
/// The helper at `+0x53C` and its vtable must be valid.
///
/// # Confidence
/// medium - the six arguments and the fixed height are literal; the last
/// `s16` block's role is `// inferred:` from its position in the argument
/// list.
pub unsafe fn fn_80b25130(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    platform::write_u32(position.as_mut_ptr() as usize, platform::read_u32(actor + 0xAC));
    platform::write_u32(position.as_mut_ptr() as usize + 4, platform::read_u32(actor + 0xB0));
    platform::write_u32(position.as_mut_ptr() as usize + 8, platform::read_u32(crate::platform::rel(W79_F32_80B32A78)));

    let mut angles = crate::platform::GuestLocal::new( [0u8; 6]);
    let angle = platform::read_u16(crate::platform::rel(W79_DAT_80B32A70) + platform::read_u32(actor + 0x524) as usize * 2);
    platform::write_u16(angles.as_mut_ptr() as usize + 4, angle);

    let helper = actor + 0x53C;
    call6(
        platform::read_u32(platform::read_u32(helper) as usize + 0xA0) as usize,
        helper as u32,
        crate::platform::rel(W79_STR_WM_OB_STREAM) as u32,
        0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        0,
    );
}

/// Global-gated effect emitter.
///
/// Returns while bit 0 of the global word `0x8042A200` is set; otherwise it
/// requests the actor's `+0xAC`/`+0xB0` effect with the low byte of
/// `*(u32*)(this + 0x524) + 10` as the layer and count `2`.
///
/// # Original
/// - Ghidra: `FUN_80b250f0` at `0x80B250F0` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b250f0_FUN_80b250f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter actor; `+0x524` is the layer base, `+0xAC`/`+0xB0` the
///   effect position.
///
/// # Side effects
/// Tail-branches to `0x80078470` with `r3 = *(u32*)0x80429DD0`, `r5 = 2` and
/// `r4 = (u8)(*(u32*)(this+0x524) + 10)`.
///
/// # Safety
/// The actor, the global frame word and the effect manager must be mapped.
///
/// # Confidence
/// high - the `rlwinm.` + `bnelr` gate, the `mr r6,r3` and the `+10`/byte-mask
/// sequence are literal in the ELF; the export truncates after the gate.
pub unsafe fn fn_80b250f0(this: usize) {
    // observed: `rlwinm. r0,r0,0,31,31` isolates bit 0 and `bnelr` returns when
    // that bit is *set*, so the effect runs only while the bit is clear.
    if platform::read_u32(W139_DAT_8042A200) & 1 != 0 {
        return;
    }

    let layer = platform::read_u32(this + 0x524).wrapping_add(10) & 0xFF;
    let x = read_f32(this + 0xAC);
    let y = read_f32(this + 0xB0);
    let manager = platform::read_u32(W139_PTR_80429DD0);
    let _ = w139_call5_f32x2(W139_FN_80078470, x, y, manager, layer, 2);
}

// --- 132b.5 `0x80B25280` x-distance effect row and lateral tilt -------------

/// Arms one per-player effect row and a lateral tilt from the x separation.
///
/// `0x8006CED0` predicts the tracked object's position, the absolute **x**
/// difference to `+0xAC` is scaled by `1/16` and truncates into the eight-entry
/// distance bucket, and the amount is `1.3 * table[bucket]`. The tracked
/// object's vtable `+0x6C` accessor supplies the player byte, whose `+0x664`
/// counter is decremented; on reaching zero the row (13/14, or 15/16 when the
/// object's `+0x1090` word reads `5`) is spawned through
/// `0x800D8BB0(0x8042A008, player, row, 0, 0)` and the counter re-arms to `8`.
/// The `+0x524` word `3` flips the tilt sign.
///
/// # Original
/// - Ghidra: `FUN_80b25280` at `0x80B25280` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b25280_FUN_80b25280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_ob_stream` emitter; `+0xAC` x origin, `+0x664` per-player
///   counters, `+0x524` variant word.
/// - `other`: the tracked object; `+0x60` vtable, `+0x1090` mode word.
///
/// # Side effects
/// Decrements (and re-arms) one `+0x664` counter, may spawn effect rows 13..16
/// and applies the lateral rotation setter `0x8012F8E0`.
///
/// # Safety
/// Both actors and their vtables must be live. The bucket index is **not**
/// clamped by the original, so a separation above `8 * 16` reads past the
/// tables; the translation keeps that behaviour.
///
/// # Confidence
/// high - the tables, both row sets, the `8` re-arm and the sign constant are
/// literal; the counter lives on `this` while the player byte and the mode word
/// live on `other`.
pub unsafe fn fn_80b25280(this: usize, other: usize) {
    let mut predicted = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(W150_FN_8006CED0, predicted.as_mut_ptr() as u32, other as u32);

    let separation = (predicted[0] - read_f32(this + 0xAC)) as f64;
    let index = (separation.abs() * read_f32(crate::platform::rel(0x80B3_2A80)) as f64) as i32;
    let bucket = (index as isize * 4) as usize;
    let amount = read_f32(crate::platform::rel(0x80B3_29DC)) * read_f32(crate::platform::rel(0x80B3_2970usize).wrapping_add(bucket));

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let player_ptr = call1(
        platform::read_u32(other_vtable + 0x6C) as usize,
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr) as i8 as i32;

    let slot = this
        .wrapping_add(0x664)
        .wrapping_add((player as isize * 4) as usize);
    let count = platform::read_i32(slot) - 1;
    platform::write_i32(slot, count);
    if count < 1 {
        let rows = if platform::read_i32(other + 0x1090) == 5 {
            crate::platform::rel(0x80B3_29B0usize)
        } else {
            crate::platform::rel(0x80B3_2990usize)
        };
        let row = platform::read_i32(rows.wrapping_add(bucket));
        call5(
            W150_FN_800D8BB0,
            platform::read_u32(0x8042_A008),
            player as u32,
            row as u32,
            0,
            0,
        );
        platform::write_i32(slot, 8);
    }

    let mut tilt = amount as f64;
    if platform::read_i32(this + 0x524) == 3 {
        tilt = -tilt;
    }
    call2_f64(W150_FN_8012F8E0, tilt, other as u32);
}

// --- 132b.6 `0x80B253D0` y-distance twin with the pitch tilt ----------------

/// Vertical twin of [`fn_80b25280`]: same tables, pitch setter, word `1`.
///
/// Only three values differ from the x twin: the separation is measured on
/// **y** (`predicted.y` against `+0xB0`), the `+0x524` word that flips the sign
/// is `1`, and the amount is applied through the pitch setter `0x8012F810`.
///
/// # Original
/// - Ghidra: `FUN_80b253d0` at `0x80B253D0` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b253d0_FUN_80b253d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `Wm_ob_stream` emitter; `+0xB0` y origin, `+0x664` counters,
///   `+0x524` variant word.
/// - `other`: the tracked object; `+0x60` vtable, `+0x1090` mode word.
///
/// # Side effects
/// Decrements (and re-arms) one `+0x664` counter, may spawn effect rows 13..16
/// and applies the pitch rotation setter `0x8012F810`.
///
/// # Safety
/// Both actors and their vtables must be live; like the x twin the bucket index
/// is unclamped in the original and stays unclamped here.
///
/// # Confidence
/// high - instruction-for-word identical to the x twin apart from the three
/// documented differences.
pub unsafe fn fn_80b253d0(this: usize, other: usize) {
    let mut predicted = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(W150_FN_8006CED0, predicted.as_mut_ptr() as u32, other as u32);

    let separation = (predicted[1] - read_f32(this + 0xB0)) as f64;
    let index = (separation.abs() * read_f32(crate::platform::rel(0x80B3_2A80)) as f64) as i32;
    let bucket = (index as isize * 4) as usize;
    let amount = read_f32(crate::platform::rel(0x80B3_29DC)) * read_f32(crate::platform::rel(0x80B3_2970usize).wrapping_add(bucket));

    let other_vtable = platform::read_u32(other + 0x60) as usize;
    let player_ptr = call1(
        platform::read_u32(other_vtable + 0x6C) as usize,
        other as u32,
    ) as usize;
    let player = platform::read_u8(player_ptr) as i8 as i32;

    let slot = this
        .wrapping_add(0x664)
        .wrapping_add((player as isize * 4) as usize);
    let count = platform::read_i32(slot) - 1;
    platform::write_i32(slot, count);
    if count < 1 {
        let rows = if platform::read_i32(other + 0x1090) == 5 {
            crate::platform::rel(0x80B3_29B0usize)
        } else {
            crate::platform::rel(0x80B3_2990usize)
        };
        let row = platform::read_i32(rows.wrapping_add(bucket));
        call5(
            W150_FN_800D8BB0,
            platform::read_u32(0x8042_A008),
            player as u32,
            row as u32,
            0,
            0,
        );
        platform::write_i32(slot, 8);
    }

    let mut tilt = amount as f64;
    if platform::read_i32(this + 0x524) == 1 {
        tilt = -tilt;
    }
    call2_f64(W150_FN_8012F810, tilt, other as u32);
}
