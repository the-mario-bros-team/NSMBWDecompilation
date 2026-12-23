//! `daEnKild_c`: 24 functions.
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
    let gx = (((x - read_f32(crate::platform::rel(W146_F32_80B2F8B0))) as i32) & 0xFFF0) as u32;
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
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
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
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// Frame entry of the `killer_houdai` platform actor.
///
/// Resets the model-holder context at `+0x528` (`0x800690C0` with lifetime
/// `0xFFFFFFFF` and the shared slot table), dispatches on the variant word
/// `+0xE18` - `1` builds the multi-part `killer_houdai` model
/// ([`fn_80aabf70`]), `2` the single-part one ([`fn_80aac110`]) and anything
/// else the `killer_mag_houdai` model ([`fn_80aac270`]) - and finishes the
/// holder with `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_80aabef0` at `0x80AABEF0` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aabef0_FUN_80aabef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the `killer_houdai` instance.
///
/// # Side effects
/// Resets and re-arms the holder context and loads one of three model sets.
///
/// # Safety
/// The holder context and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the three-way switch, the guard constant and both holder calls are
/// literal.
pub unsafe fn fn_80aabef0(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x528) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    if platform::read_u32(this + 0xE18) == 1 {
        platform::in_frame(crate::platform::rel(0x80AA_BF70u32), || fn_80aabf70(this));
    } else if platform::read_u32(this + 0xE18) == 2 {
        platform::in_frame(crate::platform::rel(0x80AA_C110u32), || fn_80aac110(this));
    } else {
        platform::in_frame(crate::platform::rel(0x80AA_C270u32), || fn_80aac270(this));
    }
    call1(FN_800690E0, (this + 0x528) as u32);
}

/// Builds the multi-part `killer_houdai` model.
///
/// Loads `g3d/killer_houdai.brres` under the stem `killer_houdai` into the
/// model record `+0x544`, binds node `killer_houdai_a` to the holder `+0x58C`,
/// attaches the `shot` clip to the animation holder `+0xA0C` with a `1.0`
/// blend, binds node `killer_houdai_b` to `+0x5CC`, and then creates one
/// `killer_houdai_c` node per variant: the model handle is stored in the
/// `+0x54C` array and the node is bound to the `0x40`-stride record at
/// `+0x60C + i * 0x40`, for `i < +0xE20`.
///
/// # Original
/// - Ghidra: `FUN_80aabf70` at `0x80AABF70` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aabf70_FUN_80aabf70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); `this` is the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the platform actor, passed in `r3`.
///
/// # Side effects
/// Loads assets, fills `+0x544`/`+0x548`/`+0x54C..` and binds four holder
/// families.
///
/// # Safety
/// The resource manager and every holder must be valid; `+0xE20` must not
/// exceed the capacity of the `+0x54C` and `+0x60C` arrays.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the element stride is
/// read from the constructor of the class.
pub unsafe fn fn_80aabf70(this: usize) {
    let actor = this;

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W107_STR_HOUDAI) as u32,
        crate::platform::rel(W107_STR_HOUDAI_ARCHIVE) as u32,
    );
    platform::write_u32(actor + 0x544, model);

    let node_a = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(W107_STR_HOUDAI_A) as u32);
    let mut node_a_slot = crate::platform::GuestLocal::new( [node_a]);
    call6(
        FN_80169D90,
        (actor + 0x58C) as u32,
        node_a_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x58C) as u32);

    let mut clip = call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W107_STR_SHOT) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [node_a]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (actor + 0xA0C) as u32,
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0xA0C) as u32,
        (actor + 0x58C) as u32,
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W107_F32_BLEND)) as f64,
        (actor + 0x58C) as u32,
        (actor + 0xA0C) as u32,
    );

    platform::write_u32(actor + 0x548, model);
    let node_b = call2(FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W107_STR_HOUDAI_B) as u32);
    let mut node_b_slot = crate::platform::GuestLocal::new( [node_b]);
    call6(
        FN_80169D90,
        (actor + 0x5CC) as u32,
        node_b_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x5CC) as u32);

    let variants = platform::read_u32(actor + 0xE20);
    let mut index = 0u32;
    while index < variants {
        platform::write_u32(actor + 0x54C + index as usize * 4, model);
        let node_c = call2(
            FN_80239E30,
            (actor + 0x54C + index as usize * 4) as u32,
            crate::platform::rel(W107_STR_HOUDAI_C) as u32,
        );
        let mut node_c_slot = crate::platform::GuestLocal::new( [node_c]);
        let record = actor + 0x60C + index as usize * 0x40;
        call6(
            FN_80169D90,
            record as u32,
            node_c_slot.as_mut_ptr() as u32,
            (actor + 0x528) as u32,
            0x20,
            1,
            0,
        );
        call1(FN_80064BD0, record as u32);
        index += 1;
    }
}

/// Builds the single-part `killer_houdai` model.
///
/// Same asset set as [`fn_80aabf70`] but exactly one `killer_houdai_c` node,
/// bound to the record at `+0x60C` with a length argument of `0x25` instead of
/// `0x20`.
///
/// # Original
/// - Ghidra: `FUN_80aac110` at `0x80AAC110` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac110_FUN_80aac110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); `this` is the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the platform actor, passed in `r3`.
///
/// # Side effects
/// Loads assets, fills `+0x544`/`+0x548`/`+0x54C` and binds three holders.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name and call is literal; the `0x25` length word is
/// reproduced as printed.
pub unsafe fn fn_80aac110(this: usize) {
    let actor = this;

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W107_STR_HOUDAI) as u32,
        crate::platform::rel(W107_STR_HOUDAI_ARCHIVE) as u32,
    );
    platform::write_u32(actor + 0x544, model);

    let node_a = call2(FN_80239E30, (actor + 0x544) as u32, crate::platform::rel(W107_STR_HOUDAI_A) as u32);
    let mut node_a_slot = crate::platform::GuestLocal::new( [node_a]);
    call6(
        FN_80169D90,
        (actor + 0x58C) as u32,
        node_a_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x58C) as u32);

    let mut clip = call2(FN_8023A0B0, (actor + 0x544) as u32, crate::platform::rel(W107_STR_SHOT) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [node_a]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (actor + 0xA0C) as u32,
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0,
    );
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0xA0C) as u32,
        (actor + 0x58C) as u32,
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W107_F32_BLEND)) as f64,
        (actor + 0x58C) as u32,
        (actor + 0xA0C) as u32,
    );

    platform::write_u32(actor + 0x548, model);
    let node_b = call2(FN_80239E30, (actor + 0x548) as u32, crate::platform::rel(W107_STR_HOUDAI_B) as u32);
    let mut node_b_slot = crate::platform::GuestLocal::new( [node_b]);
    call6(
        FN_80169D90,
        (actor + 0x5CC) as u32,
        node_b_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x5CC) as u32);

    platform::write_u32(actor + 0x54C, model);
    let node_c = call2(FN_80239E30, (actor + 0x54C) as u32, crate::platform::rel(W107_STR_HOUDAI_C) as u32);
    let mut node_c_slot = crate::platform::GuestLocal::new( [node_c]);
    call6(
        FN_80169D90,
        (actor + 0x60C) as u32,
        node_c_slot.as_mut_ptr() as u32,
        (actor + 0x528) as u32,
        0x25,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x60C) as u32);
}

/// Builds the `killer_mag_houdai` model.
///
/// Loads `g3d/killer_mag_houdai.brres` under the stem `killer_mag_houdai` into
/// `+0x544`, binds the node of the same name to `+0x58C`, attaches the `shot`
/// clip to `+0xA0C` with a `1.0` blend and leaves the holder un-finished (this
/// binder has no `0x80064BD0` call, unlike the two `killer_houdai` binders).
///
/// # Original
/// - Ghidra: `FUN_80aac270` at `0x80AAC270` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac270_FUN_80aac270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - the platform actor.
///
/// # Side effects
/// Loads assets and fills `+0x544` and the `+0x58C`/`+0xA0C` holders.
///
/// # Safety
/// The resource manager and every holder must be valid.
///
/// # Confidence
/// medium - every asset name, offset and call is literal; the missing
/// `0x80064BD0` finish call is reproduced as printed.
pub unsafe fn fn_80aac270(this: usize) {
    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(W107_STR_MAG_HOUDAI) as u32,
        crate::platform::rel(W107_STR_MAG_HOUDAI_ARCHIVE) as u32,
    );
    platform::write_u32(this + 0x544, model);

    let node = call2(
        FN_80239E30,
        (this + 0x544) as u32,
        crate::platform::rel(W107_STR_MAG_HOUDAI) as u32,
    );
    let mut node_slot = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x58C) as u32,
        node_slot.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0x20,
        1,
        0,
    );

    let mut clip = call2(FN_8023A0B0, (this + 0x544) as u32, crate::platform::rel(W107_STR_SHOT) as u32);
    let mut body_slot = crate::platform::GuestLocal::new( [node]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        FN_801650D0,
        (this + 0xA0C) as u32,
        body_slot.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        (this + 0x528) as u32,
        0,
    );
    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0xA0C) as u32,
        (this + 0x58C) as u32,
        clip_ref.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W107_F32_BLEND)) as f64,
        (this + 0x58C) as u32,
        (this + 0xA0C) as u32,
    );
}

/// Rebuilds the `+0x58C` holder matrix and caches node 2's translation.
///
/// The world position and the Euler triple at `+0x100..+0x104` are combined by
/// `0x80064AF0`, turned into a translation matrix, then given the yaw and
/// pitch (the roll is applied by the holder itself). The matrix is committed to
/// the holder, the `+0xDC` offset vector is attached, node 2 is sampled and its
/// translation copied to `+0xDE0..+0xDE8`, and the holder is finalised through
/// its `+0x14` slot.
///
/// # Original
/// - Ghidra: `FUN_80aacc00` at `0x80AACC00` (284 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacc00_FUN_80aacc00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor with a live `+0x58C` holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDE0..+0xDE8` and updates the holder matrix and its vtable slot.
///
/// # Safety
/// The holder, its node 2 and the matrix scratch must be valid; the caller
/// must be on a PowerPC target (or ABI-compatible host).
///
/// # Confidence
/// high - every field, constant and matrix call is literal in the export.
pub unsafe fn fn_80aacc00(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        read_f32(actor + 0xAC),
        read_f32(actor + 0xB0),
        read_f32(actor + 0xB4),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    // observed: 0x80064AF0 rotates the position triple in place.
    call3(
        W125_FN_80064AF0,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );

    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        W125_FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        matrix.as_mut_ptr() as u32,
    );
    // observed: `+0x102` is yaw, `+0x100` is pitch; each setter takes the
    // halfword followed by a zero word on the stack.
    let yaw = crate::platform::GuestLocal::new( [rotation[1] as u32, 0]);
    call2(
        W125_FN_8016EDD0,
        matrix.as_mut_ptr() as u32,
        yaw.as_ptr() as u32,
    );
    let pitch = crate::platform::GuestLocal::new( [rotation[0] as u32, 0]);
    call2(
        W125_FN_8016ECB0,
        matrix.as_mut_ptr() as u32,
        pitch.as_ptr() as u32,
    );

    call2(
        W125_FN_8016A170,
        (actor + 0x58C) as u32,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        W125_FN_8016A150,
        (actor + 0x58C) as u32,
        (actor + 0xDC) as u32,
    );
    call2(W125_FN_8016A1A0, (actor + 0x58C) as u32, 0);

    let mut node = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        W125_FN_80168180,
        (actor + 0x58C) as u32,
        2,
        node.as_mut_ptr() as u32,
    );
    // observed: a 3x4 matrix keeps its translation at +0x0C, +0x1C and +0x2C.
    platform::write_u32(actor + 0xDE0, node[3]);
    platform::write_u32(actor + 0xDE4, node[7]);
    platform::write_u32(actor + 0xDE8, node[11]);

    let vtable = platform::read_u32(actor + 0x58C) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x58C) as u32,
    );
}

/// Refreshes the small transform snapshot at `+0xDCC` and `+0xDD8`.
///
/// # Original
/// - Ghidra: `FUN_80aacd20` at `0x80AACD20` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacd20_FUN_80aacd20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0xDCC` word and the `+0xDD8` float.
///
/// # Safety
/// `actor` must be live through `+0xE04`.
///
/// # Confidence
/// high - the two stores and the `32.0`/`0.0625` factors are literal.
pub unsafe fn fn_80aacd20(actor: usize) {
    let base = read_f32(crate::platform::rel(W125_F32_80B2F89C));
    platform::write_u32(actor + 0xDCC, platform::read_u32(actor + 0xB0));
    let value = (read_f32(actor + 0xE04) - base) * read_f32(crate::platform::rel(W125_F32_80B2F8B8));
    write_f32(actor + 0xDD8, value);
}

/// Tests whether the actor is still inside the scene manager's x/y band.
///
/// Modes `+0xE18` of `1`/`2` and mode `+0xE10 == 1` use the plain x band
/// widened by `0.5 * +0x318`; every other mode also requires the y band plus
/// the `16.0` margin, and the `64.0`-deep lower floor check against `+0x31C`.
///
/// # Original
/// - Ghidra: `FUN_80aacd50` at `0x80AACD50` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacd50_FUN_80aacd50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// `1` when the actor is inside the band, `0` otherwise.
///
/// # Side effects
/// None; everything is read.
///
/// # Safety
/// The scene manager and the actor must be readable.
///
/// # Confidence
/// high - both branches and every comparison are literal.
pub unsafe fn fn_80aacd50(actor: usize) -> u32 {
    // `lwz r6,0x80429E00`: the fields are read through the scene pointer.
    let scene = platform::read_u32(W125_SCENE) as usize;
    let left = read_f32(scene + 0x38);
    let right = left + read_f32(scene + 0x40);
    let reach = read_f32(crate::platform::rel(W125_F32_80B2F8AC)) * read_f32(actor + 0x318);
    let x = read_f32(actor + 0xAC);
    let mode = platform::read_u32(actor + 0xE18).wrapping_sub(1);
    if mode < 2 || platform::read_u32(actor + 0xE10) == 1 {
        return (left <= x + reach && x - reach <= right) as u32;
    }
    let margin = read_f32(crate::platform::rel(W125_F32_80B2F8A4));
    let y = read_f32(actor + 0xB0);
    (left - margin <= x + reach
        && x - reach <= right + margin
        && y <= read_f32(scene + 0x3C) + read_f32(crate::platform::rel(W125_F32_80B2F89C))
        && (read_f32(scene + 0x3C) - read_f32(scene + 0x44))
            - read_f32(crate::platform::rel(W125_F32_80B2F8D8))
            <= y + read_f32(actor + 0x31C)) as u32
}

/// Finds the first free child slot in the twenty-word table at `+0xB44`.
///
/// The export unrolls ten probes in each of two passes with a `+0x28` stride,
/// which is exactly the contiguous twenty-word range translated here.
///
/// # Original
/// - Ghidra: `FUN_80aace90` at `0x80AACE90` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aace90_FUN_80aace90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// The zero-based slot index, or `-1` when all twenty are occupied.
///
/// # Side effects
/// None; the table is only read.
///
/// # Safety
/// `actor` must be live through `+0xB90`.
///
/// # Confidence
/// high - the two passes and the `+0x28` stride are literal, and the flattened
/// loop covers the same twenty words.
pub unsafe fn fn_80aace90(actor: usize) -> i32 {
    for slot in 0..20 {
        if platform::read_u32(actor + 0xB44 + slot * 4) == 0 {
            return slot as i32;
        }
    }
    -1
}

/// Releases every child slot whose effect handle no longer resolves.
///
/// # Original
/// - Ghidra: `FUN_80aacfa0` at `0x80AACFA0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aacfa0_FUN_80aacfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the twenty `+0xB44` slots whose handle fails `0x80162D00`.
///
/// # Safety
/// Every stored handle must be a resolvable effect handle.
///
/// # Confidence
/// high - the loop bound and the release test are literal.
pub unsafe fn fn_80aacfa0(actor: usize) {
    for slot in 0..0x14 {
        // `lwz r3,0xB44(r30)`: the table starts at `+0xB44`.
        let handle = platform::read_u32(actor + 0xB44 + slot * 4);
        if handle != 0 && call1(W125_FN_80162D00, handle) == 0 {
            platform::write_u32(actor + 0xB44 + slot * 4, 0);
        }
    }
}

/// Spawns one killer shot into a free child slot.
///
/// The actor comes from the `0x802DCD74` prologue. The `+0x500` timer and the
/// global `+0xBCB` byte both suppress the step; `+0xE1C` is a retry delay.
/// When the scene band test passes, a free `+0xB44` slot is claimed and the
/// shot position is built from the actor x/y, the `0x80B2F8E8` height row and
/// the slot index (scaled by `16.0` and negated), with mode `1` snapping z to
/// `+0xB4 - 16.0` and lifting y by `16.0 * +0xE20 * +0xE0`. The spawn word
/// packs the side (`0x12` for mode 1, `2` otherwise), the slot in bits 8..12
/// and the spawn flags in bits 20..21. On success the shot is linked into the
/// slot, sound `0x1C1`/`0x1BD`/`0x1C4` plays and the left/right
/// `Wm_en_mgkillershot_*` effect is raised.
///
/// # Original
/// - Ghidra: `FUN_80aad010` at `0x80AAD010` (1140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad010_FUN_80aad010.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   seven `_restgpr_27` epilogue calls (`0x802DCDC0`), one per exit. The
///   `li r3,0`/`li r3,1` before each epilogue is the return value.
///
/// # Arguments
/// - `actor`: the `daEnKild_c` actor, passed in `r3` (`lhz r0,0x500(r3)`).
///
/// # Returns
/// `1` when the step ran to the effect tail, `0` for every early exit.
///
/// # Side effects
/// Writes a `+0xB44` slot, `+0xE34`, `+0xE1C` and `+0xA0C`; allocates a shot
/// through the two truncated `0x80AAA3E0`/`0x80AAA480` spawners and requests
/// sounds and effects.
///
/// # Safety
/// The state manager, the scene manager, the actor and the spawn helpers must
/// all be valid; the caller must run with the original ABI.
///
/// # Confidence
/// medium - every branch, table index and packed bit is literal; the two
/// `0x80AAA3E0`/`0x80AAA480` callees are truncated in the export and are
/// called by address, and the `2^52` pairs are modelled as the same
/// integer-to-double bias the rest of the file uses.
pub unsafe fn fn_80aad010(actor: usize) -> u32 {
    if platform::read_u16(actor + 0x500) != 0 {
        return 0;
    }
    if platform::read_u8(platform::read_u32(W125_DAT_80429D48) as usize + 0xBCB) == 1 {
        return 0;
    }

    if platform::read_u32(actor + 0xE1C) != 0 {
        let left = platform::read_u32(actor + 0xE1C) - 1;
        platform::write_u32(actor + 0xE1C, left);
    }
    if platform::read_u32(actor + 0xE1C) != 0 {
        return 0;
    }
    if fn_80aacd50(actor) == 0 {
        return 0;
    }

    let slot = fn_80aace90(actor);
    if slot == -1 {
        return 0;
    }
    let slot = slot as u32;
    let mode = platform::read_u32(actor + 0xE18);

    let mut x = read_f32(actor + 0xAC);
    let mut y = read_f32(actor + 0xB0)
        + read_f32(crate::platform::rel(W125_F32_80B2F8E8) + mode as usize * 4);
    // observed 0x80AAD0F8: `lwz r5,0xe0c` / `stw r5,0xe1c` re-arms the delay
    // after the shot position has been computed.
    platform::write_u32(actor + 0xE1C, platform::read_u32(actor + 0xE0C));

    // observed: the `2^52` pair converts the unsigned slot index to a float.
    let slot_bias = f64::from_bits(0x4330_0000_0000_0000 | ((slot ^ 0x8000_0000) as u64));
    let mut z = -(read_f32(crate::platform::rel(W125_F32_80B2F8A4))
        * (slot_bias - read_f64(crate::platform::rel(W125_F64_80B2F900))) as f32);
    if mode == 1 {
        z = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(W125_F32_80B2F8A4));
    }
    if mode == 1 && platform::read_u32(actor + 0xE20) != 0 {
        let count = platform::read_u32(actor + 0xE20);
        let count_bias = f64::from_bits(0x4330_0000_0000_0000 | count as u64);
        y += read_f32(crate::platform::rel(W125_F32_80B2F8A4))
            * ((count_bias - read_f64(crate::platform::rel(W125_F64_80B2F8E0))) as f32)
            * read_f32(actor + 0xE0);
    }

    // inferred: `+0xE24` selects the shot side; mode 0 asks the player query,
    // modes 1 and 2 hard-code the right and left sides.
    let aim_mode = platform::read_u32(actor + 0xE24);
    let (side_word, side_right) = if aim_mode == 0 {
        let side = call2(W125_FN_80096240, actor as u32, (actor + 0xAC) as u32) as u8;
        (0u32, side != 0)
    } else if aim_mode == 1 {
        (0x12u32, true)
    } else {
        (2u32, false)
    };
    let mut spawn_word =
        side_word | (slot << 8) | (platform::read_u32(actor + 4) & 0x0030_0000);

    if mode == 0 {
        if read_f32(crate::platform::rel(W125_F32_80B2F894)) != read_f32(crate::platform::rel(W125_F32_80B2F8B4)) {
            let mut seed = read_f32(crate::platform::rel(W125_F32_80B2F894)) as u32;
            if seed == 0 {
                seed = 1;
            }
            spawn_word |= seed << 0x1C;
            let seed_bias =
                f64::from_bits(0x4330_0000_0000_0000 | ((seed ^ 0x8000_0000) as u64));
            y += read_f32(crate::platform::rel(W125_F32_80B2F8F4))
                * ((seed_bias - read_f64(crate::platform::rel(W125_F64_80B2F900))) as f32);
        }
        if side_right {
            x -= read_f32(crate::platform::rel(W125_F32_80B2F8F8));
        } else {
            x += read_f32(crate::platform::rel(W125_F32_80B2F8F8));
        }
    }

    // observed: `addi r3,r1,0x28`; the 0x80AAA3xx/0x80AAA4xx spawners pass it to
    // 0x80064610, which keeps its address in a global (`0x80429D98`).
    let mut vector = crate::platform::GuestLocal::at_frame(0x28, [x, y, z]);
    if mode == 0 {
        let spawned = if platform::read_u32(actor + 0xE10) == 0 {
            // observed: only this arm moves the spawn behind the actor (0x80AAD264..0x80AAD278,
            // past the `bc 4,2` at 0x80AAD260).
            vector[2] = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(W125_F32_80B2F8D8));
            call2(crate::platform::rel(W125_FN_80AAA3E0), vector.as_mut_ptr() as u32, spawn_word)
        } else {
            call2(
                crate::platform::rel(W125_FN_80AAA480),
                vector.as_mut_ptr() as u32,
                spawn_word | (platform::read_u32(actor + 0xE14) << 0xC),
            )
        };
        if spawned != 0 {
            let record = platform::read_u32(spawned as usize);
            platform::write_u32(actor + slot as usize * 4 + 0xB44, record);
            // observed: `addi r3,r1,0x20`, the 8 bytes 0x8006A4B0 fills.
            let mut echo = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0u8; 8]);
            call2(
                W125_FN_8006A4B0,
                echo.as_mut_ptr() as u32,
                vector.as_ptr() as u32,
            );
            call4(
                W125_FN_80198C30,
                platform::read_u32(W125_SOUND_80429D60),
                0x1C1,
                echo.as_mut_ptr() as u32,
                0,
            );
        }
    } else {
        // observed: `li r0,0` / `stb r0,0x8(r1)` before the spawn.
        let mut flag = crate::platform::GuestLocal::at_frame(8, [0u8; 1]);
        let limit = platform::read_u32(actor + 0xE28) & 0xFFFF;
        let spawned = if platform::read_u32(actor + 0xE10) == 0 {
            call4(
                crate::platform::rel(W125_FN_80AAA360),
                vector.as_mut_ptr() as u32,
                spawn_word,
                flag.as_mut_ptr() as u32,
                limit,
            )
        } else {
            call4(
                crate::platform::rel(W125_FN_80AAA400),
                vector.as_mut_ptr() as u32,
                spawn_word | (platform::read_u32(actor + 0xE14) << 0xC),
                flag.as_mut_ptr() as u32,
                limit,
            )
        };
        if spawned == 0 {
            return 0;
        }
        let record = platform::read_u32(spawned as usize);
        platform::write_u32(actor + slot as usize * 4 + 0xB44, record);
        // observed: `+0xE10` is read once; its two arms fill 8 bytes at
        // `r1 + 0x18` (sound 0x1BD) or `r1 + 0x10` (sound 0x1C4).
        let plain = platform::read_u32(actor + 0xE10) == 0;
        let mut echo = crate::platform::GuestLocal::at_frame_unwritten(if plain { 0x18 } else { 0x10 }, [0u8; 8]);
        call2(
            W125_FN_8006A4B0,
            echo.as_mut_ptr() as u32,
            vector.as_ptr() as u32,
        );
        let sound = if plain {
            0x1BD
        } else {
            0x1C4
        };
        call4(
            W125_FN_80198C30,
            platform::read_u32(W125_SOUND_80429D60),
            sound,
            echo.as_mut_ptr() as u32,
            0,
        );
    }

    vector[2] = read_f32(crate::platform::rel(W125_F32_80B2F8FC));
    if mode == 0 {
        let name = if side_right {
            crate::platform::rel(W125_NAME_80B540E8)
        } else {
            crate::platform::rel(W125_NAME_80B54100)
        };
        call5(
            W125_FN_8016C890,
            name as u32,
            0,
            (actor + 0xDE0) as u32,
            0,
            0,
        );
    } else {
        let nx = if side_right {
            read_f32(actor + 0xAC) - read_f32(crate::platform::rel(W125_F32_80B2F8B0))
        } else {
            read_f32(crate::platform::rel(W125_F32_80B2F8B0)) + read_f32(actor + 0xAC)
        };
        let mut point = crate::platform::GuestLocal::new( *vector);
        point[0] = nx;
        call1(W125_FN_80094490, point.as_mut_ptr() as u32);
    }
    platform::write_u16(actor + 0xE34, 1);
    // observed: `0.0` is the timer length handed to the `+0xA0C` slot.
    call2_f64(W125_FN_80168FE0, 0.0, (actor + 0xA0C) as u32);
    1
}

/// Compares a value against `0.0`, with the sense selected by `+0xE3E`.
///
/// With the direction byte clear the predicate reports "value at or above
/// zero"; with it set it reports "value at or below zero".
///
/// # Original
/// - Ghidra: `FUN_80aad680` at `0x80AAD680` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad680_FUN_80aad680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `value` - the value to test; the export receives it as a `double`.
/// - `actor` - the `daEnKild_c` actor whose `+0xE3E` byte selects the sense.
///
/// # Returns
/// `1` when the selected comparison holds, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live through `+0xE3E`.
///
/// # Confidence
/// high - both comparisons and the threshold word are literal.
pub unsafe fn fn_80aad680(value: f64, actor: usize) -> u32 {
    let threshold = read_f32(crate::platform::rel(W125_F32_80B2F8B4)) as f64;
    if platform::read_u8(actor + 0xE3E) == 0 {
        (threshold <= value) as u32
    } else {
        (value <= threshold) as u32
    }
}

/// Ticks the shot latch and its `+0x58C` holder.
///
/// When `+0xE34` is set, `0x80169020` is asked whether the `+0xA0C` timer has
/// elapsed; if so the latch clears. The holder's `+0x1C` slot then runs
/// unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80aad6d0` at `0x80AAD6D0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad6d0_FUN_80aad6d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor` - the `daEnKild_c` actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0xE34` and invokes the holder's `+0x1C` slot.
///
/// # Safety
/// The `+0x58C` holder and its vtable must be live.
///
/// # Confidence
/// high - the guard, the timer test and the virtual slot are literal.
pub unsafe fn fn_80aad6d0(actor: usize) {
    if platform::read_u16(actor + 0xE34) != 0 {
        if call1(W125_FN_80169020, (actor + 0xA0C) as u32) != 0 {
            platform::write_u16(actor + 0xE34, 0);
        }
        let vtable = platform::read_u32(actor + 0x58C) as usize;
        call1(
            platform::read_u32(vtable + 0x1C) as usize,
            (actor + 0x58C) as u32,
        );
    }
}

/// N-slot matrix emitter over the `+0xE20` count.
///
/// # Original
/// - Ghidra: `FUN_80aac870` at `0x80AAC870` (900 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac870_FUN_80aac870.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xE20` is the slot count, `+0xBB8..+0xBC4` the
///   per-slot positions (stride `0xC`), `+0xD5C..+0xD60` the per-slot angles
///   (stride `6`).
///
/// # Side effects
/// Rebuilds the model matrix of every `+0x60C` slot (stride `0x40`), then the
/// one-shot `+0x5CC` and `+0x58C` objects, using the orientation triple at
/// `+0xDC/+0xE0/+0xE4`.
///
/// # Safety
/// The actor and all model nodes must be live; `0x80064AF0` writes into the
/// caller-provided position array, which is a local here.
///
/// # Confidence
/// high - the loop, the three blocks and every constant offset are literal in
/// the export.
pub unsafe fn fn_80aac870(this: usize) {
    let orientation = [
        read_f32(this + 0xDC),
        read_f32(this + 0xE0),
        read_f32(this + 0xE4),
    ];
    let count = platform::read_u32(this + 0xE20);
    let mut i: u32 = 0;
    while (i & 0xFF) < count {
        let index = (i & 0xFF) as usize;
        let p = this + index * 0x0C;
        let mut pos = crate::platform::GuestLocal::new( [read_f32(p + 0xBB8), read_f32(p + 0xBBC), 0.0f32]);
        let q = this + index * 0x06;
        let mut rot = crate::platform::GuestLocal::new( [
            platform::read_u16(q + 0xD5C),
            platform::read_u16(q + 0xD5E),
            platform::read_u16(q + 0xD60),
        ]);
        call3(
            W129_FN_80064AF0,
            pos.as_mut_ptr() as u32,
            rot.as_mut_ptr() as u32,
            1,
        );
        let obj = this + (index << 6) + 0x60C;
        w129_slot_grounded(this, obj, *pos, rot[1], &orientation);
        i = i.wrapping_add(1);
    }

    // 0x80AAC9EC: the single `+0x5CC` object, same recipe.
    let mut pos = crate::platform::GuestLocal::new( [read_f32(this + 0xBAC), read_f32(this + 0xBB0), 0.0f32]);
    let mut rot = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0xD56),
        platform::read_u16(this + 0xD58),
        platform::read_u16(this + 0xD5A),
    ]);
    call3(
        W129_FN_80064AF0,
        pos.as_mut_ptr() as u32,
        rot.as_mut_ptr() as u32,
        1,
    );
    w129_slot_grounded(this, this + 0x5CC, *pos, rot[1], &orientation);

    // 0x80AACAE0: the `+0x58C` object, positions `0xBA0/0xBA4`, angles
    // `0xD50/0xD52/0xD54`.
    let mut pos = crate::platform::GuestLocal::new( [read_f32(this + 0xBA0), read_f32(this + 0xBA4), 0.0f32]);
    let mut rot = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0xD50),
        platform::read_u16(this + 0xD52),
        platform::read_u16(this + 0xD54),
    ]);
    call3(
        W129_FN_80064AF0,
        pos.as_mut_ptr() as u32,
        rot.as_mut_ptr() as u32,
        1,
    );
    w129_slot_grounded(this, this + 0x58C, *pos, rot[1], &orientation);
}

/// N-slot matrix emitter, Z-spread variant.
///
/// # Original
/// - Ghidra: `FUN_80aac360` at `0x80AAC360` (680 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac360_FUN_80aac360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the spread starts at `+0xB0 + 16 * +0xE0` and grows by
///   the same amount per `+0x60C` slot.
///
/// # Side effects
/// Emits every `+0x60C` slot, the `+0x5CC` object, and the scaled `+0x58C`
/// object (which uses the `0xDBC/0xDC0/0xDC4` scale instead of the orientation
/// concat).
///
/// # Safety
/// The actor and every model node must be live.
///
/// # Confidence
/// high - the emitter is a straight-line sequence; only the `+0xE0` spread
/// increment is repeated, and that repetition is literal in the export.
pub unsafe fn fn_80aac360(this: usize) {
    let orientation = [
        read_f32(this + 0xDC),
        read_f32(this + 0xE0),
        read_f32(this + 0xE4),
    ];
    let step = read_f32(crate::platform::rel(W129_DAT_80B2F8A4)) * read_f32(this + 0xE0);
    let mut spread = read_f32(this + 0xB0) + step;

    let count = platform::read_u32(this + 0xE20);
    let mut i: u32 = 0;
    while (i & 0xFF) < count {
        let index = (i & 0xFF) as usize;
        let pos = [
            read_f32(this + 0xAC),
            spread,
            read_f32(this + 0xB4),
        ];
        let obj = this + (index << 6) + 0x60C;
        w129_slot_trans_yaw(obj, pos, platform::read_u16(this + 0x102), &orientation);
        spread += step;
        i = i.wrapping_add(1);
    }

    // 0x80AAC674: the `+0x5CC` object.
    let pos = [read_f32(this + 0xAC), spread, read_f32(this + 0xB4)];
    w129_slot_trans_yaw(this + 0x5CC, pos, platform::read_u16(this + 0x102), &orientation);

    // 0x80AAC4D4: the `+0x58C` object with its scale matrix and Z offset.
    let scale = [
        read_f32(this + 0xDBC),
        read_f32(this + 0xDC0),
        read_f32(this + 0xDC4),
    ];
    let z = read_f32(this + 0xB4) - read_f32(crate::platform::rel(W129_DAT_80B2F8BC));
    spread += step;
    let mut mtx = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut tmp = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(this + 0xAC) as f64,
        spread as f64,
        z as f64,
        mtx.as_mut_ptr() as u32,
    );
    call4_f64_f64_f64(
        W129_FN_801C0C60,
        scale[0] as f64,
        scale[1] as f64,
        scale[2] as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x102)]);
    call2(W129_FN_8016EDD0, mtx.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B0)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x100)]);
    call2(W129_FN_8016ECB0, mtx.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8D0)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    call2(W129_FN_8016A170, (this + 0x58C) as u32, mtx.as_ptr() as u32);
    call2(W129_FN_8016A1A0, (this + 0x58C) as u32, 0);
    let vtable = platform::read_u32(this + 0x58C) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x58C) as u32);
}

/// Single-slot matrix emitter (`+0x5CC`, `+0x58C`, `+0x60C`).
///
/// # Original
/// - Ghidra: `FUN_80aac610` at `0x80AAC610` (596 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aac610_FUN_80aac610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the spread is `+0xB0 + (+0xE04 - 32)`.
///
/// # Side effects
/// Emits the `+0x5CC`, `+0x58C` and `+0x60C` nodes. The `+0x58C` node skips the
/// orientation concat and uses the `0xDBC/0xDC0/0xDC4` scale instead; the
/// `+0x60C` node is positioned from `0xDC8/0xDCC/0xDD0`.
///
/// # Safety
/// The actor and its three model nodes must be live.
///
/// # Confidence
/// high - the asymmetric absence of `0x8016A150` in the `+0x58C` block is
/// literal (only the identity call follows the copy).
pub unsafe fn fn_80aac610(this: usize) {
    let orientation = [
        read_f32(this + 0xDC),
        read_f32(this + 0xE0),
        read_f32(this + 0xE4),
    ];
    let mut spread = read_f32(this + 0xB0)
        + (read_f32(this + 0xE04) - read_f32(crate::platform::rel(W129_DAT_80B2F89C)));

    // 0x80AAC674: the `+0x5CC` object.
    let pos = [read_f32(this + 0xAC), spread, read_f32(this + 0xB4)];
    w129_slot_trans_yaw(this + 0x5CC, pos, platform::read_u16(this + 0x102), &orientation);

    // 0x80AAC6C4: the scaled `+0x58C` object.
    let scale = [
        read_f32(this + 0xDBC),
        read_f32(this + 0xDC0),
        read_f32(this + 0xDC4),
    ];
    let z = read_f32(this + 0xB4) - read_f32(crate::platform::rel(W129_DAT_80B2F8BC));
    spread += read_f32(crate::platform::rel(W129_DAT_80B2F8A4));
    let mut mtx = crate::platform::GuestLocal::new( [0u32; 12]);
    let mut tmp = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(this + 0xAC) as f64,
        spread as f64,
        z as f64,
        mtx.as_mut_ptr() as u32,
    );
    call4_f64_f64_f64(
        W129_FN_801C0C60,
        scale[0] as f64,
        scale[1] as f64,
        scale[2] as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x102)]);
    call2(W129_FN_8016EDD0, mtx.as_mut_ptr() as u32, yaw.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B0)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [platform::read_u16(this + 0x100)]);
    call2(W129_FN_8016ECB0, mtx.as_mut_ptr() as u32, pitch.as_mut_ptr() as u32);
    call4_f64_f64_f64(
        W129_FN_801C0BD0,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8D0)) as f64,
        read_f32(crate::platform::rel(W129_DAT_80B2F8B4)) as f64,
        tmp.as_mut_ptr() as u32,
    );
    call3(W129_FN_801C0540, mtx.as_mut_ptr() as u32, tmp.as_ptr() as u32, mtx.as_mut_ptr() as u32);
    call2(W129_FN_8016A170, (this + 0x58C) as u32, mtx.as_ptr() as u32);
    call2(W129_FN_8016A1A0, (this + 0x58C) as u32, 0);
    let vtable = platform::read_u32(this + 0x58C) as usize;
    let _ = call1(platform::read_u32(vtable + 0x14) as usize, (this + 0x58C) as u32);

    // 0x80AAC7C8: the `+0x60C` object, positioned from `0xDC8/0xDCC/0xDD0`.
    let orientation = [
        read_f32(this + 0xDD4),
        read_f32(this + 0xDD8),
        read_f32(this + 0xDDC),
    ];
    let pos = [
        read_f32(this + 0xDC8),
        read_f32(this + 0xDCC),
        read_f32(this + 0xDD0),
    ];
    w129_slot_trans_yaw(this + 0x60C, pos, platform::read_u16(this + 0x102), &orientation);
}

// --- 134b.2 `0x80AAD490` shot/slide launch -----------------------------------

/// Launches one killer shot when the scene band test and the free-slot test
/// both pass, then arms the `+0xE34` latch.
///
/// The shot position is `x`, `y + height[+0xE18] + (+0xE04 - 32.0)`,
/// `z - 16.0`. The variant word is `0` (with the `0x80096240` side byte as the
/// "left" flag), `0x12` (left) or `2` (right); it is packed as
/// `variant | slot << 8` and handed to [`fn_80aaa360`] with `0x14`. The
/// returned handle is stored at `+0xB44 + slot*4`, sound `0x1BD` is queued and
/// a follow-up probe is fired at `x +/- 8.0`, `z = 3000.0`.
///
/// # Original
/// - Ghidra: `FUN_80aad490` at `0x80AAD490` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aad490_FUN_80aad490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `daEnKild_c` actor; `+0xE18` height index, `+0xE04` launch
///   height, `+0xE24` variant mode, `+0xE30` latch and `+0xB44` the twenty
///   shot slots.
///
/// # Returns
/// `1` when a shot was spawned, `0` on every early exit.
///
/// # Side effects
/// Spawns the shot object, writes its handle into `+0xB44`, queues sound
/// `0x1BD`, fires the follow-up probe, sets `+0xE34 = 1` and starts the
/// `+0xA0C` timer.
///
/// # Safety
/// `actor` must be live through `+0xE34`; the scene and sound managers must be
/// initialised.
///
/// # Confidence
/// high - the three sibling calls, the packed variant word, the height table
/// and every store are literal in the export.
pub unsafe fn fn_80aad490(actor: usize) -> u32 {
    if fn_80aacd50(actor) == 0 {
        return 0;
    }
    if platform::read_u32(actor + 0xE30) != 0 {
        return 0;
    }
    let slot = fn_80aace90(actor);
    if slot == -1 {
        return 0;
    }
    let slot_word = slot as u32;

    // observed: `addi r3,r1,0x18`; 0x80AAA360 passes it to 0x80064610, which
    // keeps its address in a global (`0x80429D98`).
    let mut point = crate::platform::GuestLocal::at_frame(0x18, [0f32; 3]);
    point[0] = read_f32(actor + 0xAC);
    point[1] = read_f32(actor + 0xB0)
        + read_f32(
            crate::platform::rel(W152_F32_80B2F8E8) + platform::read_u32(actor + 0xE18) as usize * 4,
        )
        + (read_f32(actor + 0xE04) - read_f32(crate::platform::rel(W152_F32_80B2F89C)));
    point[2] = read_f32(actor + 0xB4) - read_f32(crate::platform::rel(W152_F32_80B2F8A4));

    let mode = platform::read_u32(actor + 0xE24);
    let (variant, left) = if mode == 0 {
        (
            0u32,
            call2(FN_80096240, actor as u32, (actor + 0xAC) as u32) & 0xFF,
        )
    } else if mode == 1 {
        (0x12u32, 1u32)
    } else {
        (2u32, 0u32)
    };

    let zero = crate::platform::GuestLocal::<u8>::at_frame(8, 0u8);
    let point_ptr = point.as_mut_ptr() as u32;
    let zero_ptr = (zero.as_ptr() as *const u8) as usize;
    let handle = platform::in_frame(crate::platform::rel(0x80AA_A360u32), || fn_80aaa360(
        point_ptr,
        variant | (slot_word << 8),
        zero_ptr,
        0x14,
    ));
    if handle == 0 {
        return 0;
    }
    // observed: `lwz r4,0x0(r3)` at 0x80AAD5D8: the slot keeps the word the spawner's result
    // points at, not the pointer.
    platform::write_u32(actor + 0xB44 + slot as usize * 4, platform::read_u32(handle as usize));

    // observed: `addi r3,r1,0x10`, the 8 bytes 0x8006A4B0 fills.
    let mut sound = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 8]);
    call2(
        FN_8006A4B0,
        sound.as_mut_ptr() as u32,
        (actor + 0xAC) as u32,
    );
    call4(
        FN_80198C30,
        platform::read_u32(W125_SOUND_80429D60),
        0x1BD,
        sound.as_mut_ptr() as u32,
        0,
    );

    point[0] = if left != 0 {
        read_f32(actor + 0xAC) - read_f32(crate::platform::rel(W152_F32_80B2F8B0))
    } else {
        read_f32(crate::platform::rel(W152_F32_80B2F8B0)) + read_f32(actor + 0xAC)
    };
    point[2] = read_f32(crate::platform::rel(W152_F32_80B2F8FC));
    call1(W125_FN_80094490, point.as_mut_ptr() as u32);

    platform::write_u16(actor + 0xE34, 1);
    call2_f64(
        FN_80168FE0,
        read_f32(crate::platform::rel(W152_F32_80B2F8B4)) as f64,
        (actor + 0xA0C) as u32,
    );
    1
}
