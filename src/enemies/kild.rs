//! `daEnKild_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Runs the `+0xD4` spawner and then [`fn_80aad6d0`], arming `+0x500`.
///
/// # Original
/// - Ghidra: `FUN_80aad770` at `0x80AAD770` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad770_FUN_80aad770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x500 = 0x20` when a shot was spawned and runs the holder tick.
///
/// # Safety
/// Same requirements as [`fn_80aad010`].
///
/// # Confidence
/// high - the call order, return test and store are literal.
pub unsafe fn fn_80aad770(actor: usize) {
    if platform::in_frame(crate::platform::rel(0x80AA_D010u32), || fn_80aad010(actor)) != 0 {
        platform::write_u16(actor + 0x500, 0x20);
    }
    platform::in_frame(crate::platform::rel(0x80AA_D6D0u32), || fn_80aad6d0(actor));
}

/// Snapshots the position and the `+0xDC` vector into `+0xDC8..+0xDDC`.
///
/// The six copied words are the position (`+0xAC..+0xB4`) followed by the
/// angle/offset triple (`+0xDC..+0xE4`). [`fn_80aacd20`] then refreshes the
/// derived values and `+0xE2C` is set to `2`.
///
/// # Original
/// - Ghidra: `FUN_80aad7c0` at `0x80AAD7C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad7c0_FUN_80aad7c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six words at `+0xDC8`, `+0xE2C` and the fields touched by
/// [`fn_80aacd20`].
///
/// # Safety
/// `actor` must be live through `+0xE2C`.
///
/// # Confidence
/// high - the six copies and the constant are literal.
pub unsafe fn fn_80aad7c0(actor: usize) {
    platform::write_u32(actor + 0xDC8, crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits());
    platform::write_u32(actor + 0xDCC, crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits());
    platform::write_u32(actor + 0xDD0, crate::game::layouts::DBaseActor::at(actor as usize).pos().z().to_bits());
    platform::write_u32(actor + 0xDD4, crate::game::layouts::DBaseActor::at(actor as usize).scale().x().to_bits());
    platform::write_u32(actor + 0xDD8, crate::game::layouts::DBaseActor::at(actor as usize).scale().y().to_bits());
    platform::write_u32(actor + 0xDDC, crate::game::layouts::DBaseActor::at(actor as usize).scale().z().to_bits());
    fn_80aacd20(actor);
    platform::write_u32(actor + 0xE2C, 2);
}

/// Four-phase cable slide driven by `+0xE38`, `+0xE2C` and `+0x500`.
///
/// Phase 0 waits for the retry timer, then (when `+0xE3F` bit 1 is set) asks
/// [`fn_80aad490`] for a new slide, arms `+0x500 = 0x20` and enters phase 1.
/// Phase 1 lowers `+0xE04` by `+0xE08` until it reaches `+0xE00`, then waits 8
/// frames before phase 2. Phase 2 mirrors phase 0 with bit 0, and phase 3
/// raises `+0xE04` by `+0xE08` up to `+0xDFC`. The height is then applied to
/// the body at `+0xA60`, the snapshot is refreshed, `+0xE30` clears and the
/// holder tick runs.
///
/// # Original
/// - Ghidra: `FUN_80aad840` at `0x80AAD840` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad840_FUN_80aad840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE04`, `+0xE2C`, `+0xE38`, `+0x500`, `+0xE30` and the body
/// height; may spawn the slide effect through `0x80AAD490`.
///
/// # Safety
/// The body at `+0xA60` and the effect step must be valid.
///
/// # Confidence
/// high - all four phases, the two gate bits and the `8`-frame wait are
/// literal; only the role of `+0xE3F`'s bits is inferred.
pub unsafe fn fn_80aad840(actor: usize) {
    if platform::read_u32(actor + 0xE2C) != 0 {
        let left = platform::read_u32(actor + 0xE2C) - 1;
        platform::write_u32(actor + 0xE2C, left);
    }
    match platform::read_u8(actor + 0xE38) {
        0 => {
            if platform::read_u32(actor + 0xE2C) == 0 {
                if platform::read_u8(actor + 0xE3F) & 2 != 0 {
                    call1(crate::platform::rel(W125_FN_80AAD490), actor as u32);
                }
                platform::write_u8(actor + 0xE38, 1);
                platform::write_u16(actor + 0x500, 0x20);
            }
        }
        1 => {
            if platform::read_u16(actor + 0x500) == 0 {
                let next = read_f32(actor + 0xE04) - read_f32(actor + 0xE08);
                write_f32(actor + 0xE04, next);
                if next < read_f32(actor + 0xE00) {
                    write_f32(actor + 0xE04, read_f32(actor + 0xE00));
                    platform::write_u32(actor + 0xE2C, 8);
                    platform::write_u8(actor + 0xE38, 2);
                }
            }
        }
        2 => {
            if platform::read_u32(actor + 0xE2C) == 0 {
                if platform::read_u8(actor + 0xE3F) & 1 != 0 {
                    call1(crate::platform::rel(W125_FN_80AAD490), actor as u32);
                }
                platform::write_u8(actor + 0xE38, 3);
                platform::write_u16(actor + 0x500, 0x20);
            }
        }
        3 => {
            if platform::read_u16(actor + 0x500) == 0 {
                let next = read_f32(actor + 0xE04) + read_f32(actor + 0xE08);
                write_f32(actor + 0xE04, next);
                if read_f32(actor + 0xDFC) <= next {
                    write_f32(actor + 0xE04, read_f32(actor + 0xDFC));
                    platform::write_u32(actor + 0xE2C, 8);
                    platform::write_u8(actor + 0xE38, 0);
                }
            }
        }
        _ => {}
    }

    call2_f64(
        W125_FN_8007FD10,
        read_f32(actor + 0xE04) as f64,
        (actor + 0xA60) as u32,
    );
    fn_80aacd20(actor);
    platform::write_u32(actor + 0xE30, 0);
    platform::in_frame(crate::platform::rel(0x80AA_D6D0u32), || fn_80aad6d0(actor));
}

// --- 128c.6 `0x80AAD9B0` `daEnKild_c` segment fan ----------------------------

/// Seeds the `daEnKild_c` twelve-byte segment fan and its tile commands.
///
/// Every segment `i < +0xE20` receives the actor's x, a running top height
/// (`+0xB0 + 16.0 * +0xE0 * (i + 1)`), one of the eight sway values and one of
/// the four lateral speeds. The lateral index starts at `+0xE3E` (0/1) plus
/// twice a `[0, 4)` draw, which is exactly the eight-entry table. Each segment
/// also issues a `0x80077860` tile command on the snapped `x - 8.0` column. The
/// last three commands extend the fan above the top segment, and the actor's own
/// sway pair, seed and `600`-frame timer are then armed.
///
/// # Original
/// - Ghidra: `FUN_80aad9b0` at `0x80AAD9B0` (656 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad9b0_FUN_80aad9b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKild_c` actor; `+0xE20` the segment count, `+0xE3E` the
///   side byte, `+0xE0` the segment scale, `+0xAC`/`+0xB0`/`+0xB4` position,
///   `+0xBA0`/`+0xBA4`/`+0xBAC`/`+0xBB0` the body chain endpoints, `+0xC78`
///   ..`+0xC8C` the body sway pair, `+0xDF8` the sway seed, `+0xE36` the retire
///   timer, `+0xE3A` the fan latch, `+0x390` the state word.
///
/// # Side effects
/// Writes twelve bytes per segment, three tile commands outside the loop, and
/// starts the `+0xA60` pair splice.
///
/// # Safety
/// `this` must cover `+0xE20` twelve-byte records; the stage manager behind
/// `0x80429DD0` must be live.
///
/// # Confidence
/// high - the three table bases, the `[0, 4)` draw contract, the `0xFFF0` grid
/// snap and the `600` timer are literal; the receiver comes from `0x802DCD68`
/// in the export and is the entry `r3` here.
pub unsafe fn fn_80aad9b0(this: usize) {
    let x_bits = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let scale = crate::game::layouts::DBaseActor::at(this as usize).scale().y();
    let spacing = read_f32(crate::platform::rel(W146_F32_80B2F8A4));
    let mut top = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + spacing * scale;
    let gx = (((x - read_f32(crate::platform::rel(W146_F32_80B2F8B0))) as i32) & !0xF) as u32;
    let side = platform::read_u8(this + 0xE3E) as usize;
    let manager = platform::read_u32(DAT_80429DD0);

    platform::write_u32(this + 0xBAC, x_bits);
    platform::write_u32(this + 0xBA0, x_bits);

    let count = platform::read_u32(this + 0xE20);
    let mut index = 0usize;
    while (index & 0xFF) < count as usize {
        let sway = side + 2 * (call1(FN_800B2EE0, 4) as usize & 0x7F);
        let record = this + 12 * index;
        platform::write_u32(record + 0xBB8, x_bits);
        write_f32(record + 0xBBC, top);
        write_f32(record + 0xC90, read_f32(crate::platform::rel(W146_F32_80B2F908) + sway * 4));
        let speed = call1(FN_800B2EE0, 4) as usize;
        write_f32(record + 0xC94, read_f32(crate::platform::rel(W146_F32_80B2F928) + speed * 4));

        let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
        call5(FN_80077860, manager, gx, tile, 0, 0);
        top += spacing * scale;
        index += 1;
    }

    write_f32(this + 0xBB0, top);
    let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
    call5(FN_80077860, manager, gx, tile, 0, 0);
    top += spacing * scale;
    let tile = (-(((16.0 + top) as i32) & !0xF) & 0xFFFF) as u32;
    call5(FN_80077860, manager, gx, tile, 0, 0);
    write_f32(this + 0xBA4, top);

    let sway = side + 2 * (call1(FN_800B2EE0, 4) as usize & 0x7F);
    write_f32(this + 0xC78, read_f32(crate::platform::rel(W146_F32_80B2F908) + sway * 4));
    let sway = side + 2 * (call1(FN_800B2EE0, 4) as usize & 0x7F);
    write_f32(this + 0xC84, read_f32(crate::platform::rel(W146_F32_80B2F908) + sway * 4));
    let speed = call1(FN_800B2EE0, 4) as usize;
    write_f32(this + 0xC7C, read_f32(crate::platform::rel(W146_F32_80B2F928) + speed * 4));
    let speed = call1(FN_800B2EE0, 4) as usize;
    write_f32(this + 0xC88, read_f32(crate::platform::rel(W146_F32_80B2F928) + speed * 4));

    write_f32(this + 0xDF8, read_f32(crate::platform::rel(W146_F32_80B2F938) + side * 4));
    platform::write_u8(this + 0xE3A, 1);
    platform::write_u16(this + 0xE36, 600);
    call1(FN_8007F950, (this + 0xA60) as u32);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(true);
}

// --- 128c.7 `0x80AADC50` `daEnKild_c` follower integration -------------------

/// Integrates the `daEnKild_c` follower chain and retires it after 600 frames.
///
/// The two body angles advance by `0x1000` (a quarter turn) and both body sway
/// values advance by the seed. `0x80AAD680` restarts a sway that crossed zero.
/// The lateral speeds decay by `0.21875` down to `-4.0`, then the body chain and
/// every twelve-byte segment integrate their sway, and the `+0xE36` frame timer
/// retires the actor through `0x80064D10`.
///
/// # Original
/// - Ghidra: `FUN_80aadc50` at `0x80AADC50` (628 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aadc50_FUN_80aadc50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnKild_c` follower; `+0xD54`/`+0xD5A` the body angles,
///   `+0xBA0..+0xBB4` the body chain, `+0xC78..+0xC8C` its sway pair,
///   `+0xDF8` the sway seed, `+0xE20` the segment count, `+0xE36` the retire
///   timer, `+0x390` the retire flag, `+0xD60` the six-byte segment angles.
///
/// # Side effects
/// Integrates the position of the body and of every segment and may retire the
/// actor.
///
/// # Safety
/// `this` must cover `+0xE20` twelve-byte records.
///
/// # Confidence
/// high - the four constants and the two clamps are literal; `0x80AAD680` is
/// already translated with the same `(value, actor)` contract.
pub unsafe fn fn_80aadc50(this: usize) {
    let zero = read_f32(crate::platform::rel(W146_F32_80B2F8B4));
    let decay = read_f32(crate::platform::rel(W146_F32_80B2F940));
    let floor = read_f32(crate::platform::rel(W146_F32_80B2F944));
    let seed = read_f32(this + 0xDF8);

    platform::write_u16(
        this + 0xD54,
        platform::read_u16(this + 0xD54).wrapping_add(0x1000),
    );
    platform::write_u16(
        this + 0xD5A,
        platform::read_u16(this + 0xD5A).wrapping_add(0x1000),
    );

    write_f32(this + 0xC78, read_f32(this + 0xC78) + seed);
    write_f32(this + 0xC84, read_f32(this + 0xC84) + seed);
    if fn_80aad680(read_f32(this + 0xC78) as f64, this) != 0 {
        write_f32(this + 0xC78, zero);
    }
    if fn_80aad680(read_f32(this + 0xC84) as f64, this) != 0 {
        write_f32(this + 0xC84, zero);
    }

    let speed = read_f32(this + 0xC7C) - decay;
    write_f32(this + 0xC7C, if speed <= floor { floor } else { speed });
    let speed = read_f32(this + 0xC88) - decay;
    write_f32(this + 0xC88, if speed <= floor { floor } else { speed });

    write_f32(this + 0xBA0, read_f32(this + 0xBA0) + read_f32(this + 0xC78));
    write_f32(this + 0xBA4, read_f32(this + 0xBA4) + read_f32(this + 0xC7C));
    write_f32(this + 0xBA8, read_f32(this + 0xBA8) + read_f32(this + 0xC80));
    write_f32(this + 0xBAC, read_f32(this + 0xBAC) + read_f32(this + 0xC84));
    write_f32(this + 0xBB0, read_f32(this + 0xBB0) + read_f32(this + 0xC88));
    write_f32(this + 0xBB4, read_f32(this + 0xBB4) + read_f32(this + 0xC8C));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(read_f32(this + 0xBA0));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(read_f32(this + 0xBA4));

    let count = platform::read_u32(this + 0xE20);
    let mut index = 0usize;
    while (index & 0xFF) < count as usize {
        let angle = this + index * 6;
        platform::write_u16(
            angle + 0xD60,
            platform::read_u16(angle + 0xD60).wrapping_add(0x1000),
        );

        let record = this + 12 * index;
        let sway = read_f32(record + 0xC90) + seed;
        write_f32(record + 0xC90, sway);
        if fn_80aad680(sway as f64, this) != 0 {
            write_f32(record + 0xC90, zero);
        }
        let speed = read_f32(record + 0xC94) - decay;
        write_f32(record + 0xC94, if speed <= floor { floor } else { speed });

        write_f32(record + 0xBB8, read_f32(record + 0xBB8) + read_f32(record + 0xC90));
        write_f32(record + 0xBBC, read_f32(record + 0xBBC) + read_f32(record + 0xC94));
        write_f32(record + 0xBC0, read_f32(record + 0xBC0) + read_f32(record + 0xC98));
        index += 1;
    }

    if platform::read_u16(this + 0xE36) != 0 {
        platform::write_u16(this + 0xE36, platform::read_u16(this + 0xE36) - 1);
    }
    if platform::read_u16(this + 0xE36) == 0 {
        call2(FN_80064D10, this as u32, platform::read_u8(this + 0x390) as u32);
    }
}


/// Frees one `daEnKild_c` record and returns it.
///
/// A null record is returned untouched; otherwise `0x8015F800(record, 0)`
/// detaches it, and a positive count also calls `0x802B9280(record)`.
///
/// # Original
/// - Ghidra: `FUN_80aae240` at `0x80AAE240` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae240_FUN_80aae240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `record` - the record to release; may be null.
/// - `count` - only positive values request the heap release.
///
/// # Returns
/// `record`, unchanged.
///
/// # Side effects
/// Detaches and, for a positive count, frees the record.
///
/// # Safety
/// `record` must be a live object or null.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn fn_80aae240(record: usize, count: i32) -> usize {
    if record != 0 {
        call2(W125_FN_8015F800, record as u32, 0);
        if count > 0 {
            call1(W125_FN_802B9280, record as u32);
        }
    }
    record
}

// --- 134c.3 `0x80AAE360` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80aae360` at `0x80AAE360` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae360_FUN_80aae360.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80aae360(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x18);
}

// --- 134c.4 `0x80AAE390` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80aae390` at `0x80AAE390` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aae390_FUN_80aae390.c`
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
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn fn_80aae390(param_1: u32, param_2: u32) {
    interface_call(param_1 as usize, param_2, 0x24);
}
