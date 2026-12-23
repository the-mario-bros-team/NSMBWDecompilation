//! `daEnRemoconCannon_c`: 42 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


// ===========================================================================
// 36. Wave 48: the `obj_tobira` door, the `daEnRotBlock_c` lift helpers and
//     the `daEnRotarionGhost_c` construction/placement helpers in
//     `0x80AF4BF0..0x80AF7BA0`.
//
// These three blocks sit in the previously untranslated `0x80AF0000` bucket.
// The door block is identified by the `Sample_tobira.bti` texture load, the
// lift block by `test_lift`/`g3d/test_lift.brres` and by the
// `daEnRotBlock_c::StateID_Move` descriptor it switches into, and the ghost
// block by the `block_roulette` model bound in the following function at
// `0x80AF7CA0`.
//
// inferred: the export prints no class name for the door or ghost helpers.
// `obj_tobira` rests on the texture name alone, and the ghost grouping rests
// on the shared `+0x6B8`/`+0x6F8` holders with that binder and on its position
// inside the `daEnRotarionGhost_c` registration block.
// ===========================================================================

/// Shifts the four-word history ring at `+0x778..+0x784` by one slot.
///
/// The tail word is reset to `-1`, which makes the ring a three-entry history
/// plus a sentinel. Used by the `obj_tobira` door to remember the last three
/// interaction ids.
///
/// # Original
/// - Ghidra: `FUN_80af3540` at `0x80AF3540` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3540_FUN_80af3540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; the ring starts at `+0x778`.
///
/// # Side effects
/// Writes the four words at `+0x778..+0x784`.
///
/// # Safety
/// `this` must be readable and writable for those sixteen bytes.
///
/// # Confidence
/// high - the three copies and the `-1` sentinel store are literal.
pub unsafe fn fn_80af3540(this: usize) {
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_778(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_77c());
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_77c(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_780());
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_780(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_784());
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_784(0xFFFF_FFFF);
}

/// Rebinds the `guide_wait` clip on the guide sub-object.
///
/// # Original
/// - Ghidra: `FUN_80af2520` at `0x80AF2520` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2520_FUN_80af2520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - guide sub-object (`+0x7BC` of the actor); its model holder is
///   at `+0x04` and its animation holder at `+0x44`.
///
/// # Side effects
/// Calls the holder vtable `+0x1C`, binds `guide_wait` with mode 0 and sets a
/// `1.0` rate and blend.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - the three calls and the two `1.0` constants are literal.
pub unsafe fn fn_80af2520(this: usize) {
    let update = platform::read_u32(platform::read_u32(this + 4) as usize + 0x1C) as usize;
    call1(update, (this + 4) as u32);
    let mut clip = call2(FN_8023A0B0, this as u32, crate::platform::rel(BURST_NAME_GUIDE_WAIT));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x44) as u32,
        (this + 4) as u32,
        clip_word.as_mut_ptr() as u32,
        0,
    );
    let one = read_f32(crate::platform::rel(0x80B3_139C));
    call2_f64(FN_801680E0, one as f64, (this + 0x44) as u32);
    call3_f64(FN_80169F80, one as f64, (this + 4) as u32, (this + 0x44) as u32);
}

/// Rebuilds the guide sub-object's matrix from its position and angles and
/// commits it to the model holder.
///
/// # Original
/// - Ghidra: `FUN_80af25a0` at `0x80AF25A0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af25a0_FUN_80af25a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - guide sub-object; position at `+0xAC`, Euler angles at
///   `+0xB8..+0xBC`.
///
/// # Side effects
/// Calls the holder vtable `+0x1C` and `+0x14`, builds a matrix with
/// `0x80064AF0`/`0x801C0BD0`, applies the three angles with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, then commits it through
/// `0x8016A170` and `+0xC0` through `0x8016A150`.
///
/// # Safety
/// The holder at `+0x04` must be a valid model object.
///
/// # Confidence
/// medium - the matrix pipeline is literal; the `+0xC0` vector role is
/// inferred.
pub unsafe fn fn_80af25a0(this: usize) {
    let update = platform::read_u32(platform::read_u32(this + 4) as usize + 0x1C) as usize;
    call1(update, (this + 4) as u32);

    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0xB8),
        platform::read_u16(this + 0xBA),
        platform::read_u16(this + 0xBC),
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
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        x as f64,
        y as f64,
        z as f64,
        matrix.as_mut_ptr() as u32,
    );

    // observed: the export feeds the middle angle to 0x8016EDD0, the first to
    // 0x8016ECB0 and the third to 0x8016EEF0.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        matrix.as_mut_ptr() as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        matrix.as_mut_ptr() as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        matrix.as_mut_ptr() as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (this + 4) as u32, matrix.as_mut_ptr() as u32);
    call2(FN_8016A150, (this + 4) as u32, (this + 0xC0) as u32);
    call2(FN_8016A1A0, (this + 4) as u32, 0);

    let commit = platform::read_u32(platform::read_u32(this + 4) as usize + 0x14) as usize;
    call1(commit, (this + 4) as u32);
}

/// Binds the cannon model, its guide node and the `change_mark` clip.
///
/// # Original
/// - Ghidra: `FUN_80af2810` at `0x80AF2810` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2810_FUN_80af2810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x524` is a `0x20`-byte render block, `+0x540` the
///   resource and `+0x544` the model holder.
///
/// # Side effects
/// Loads and binds the cannon model, creates the guide sub-object at `+0x7BC`,
/// clears the six per-player/latch bytes and finishes by calling `0x800690E0`.
///
/// # Safety
/// `this` must be a fully constructed actor and the REL data section mapped.
///
/// # Confidence
/// medium - all calls are literal; the render-block argument and the two
/// stack word pairs are typed from their use.
pub unsafe fn da_en_remocon_cannon_create_model(this: usize) {
    call5(
        FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(BURST_DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        FN_800DF180,
        platform::read_u32(BURST_DAT_8042A038).wrapping_add(4),
        crate::platform::rel(BURST_NAME_MODEL),
        crate::platform::rel(BURST_MODEL_RESOURCE),
    );
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_540(resource);
    let node = call2(FN_80239E30, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_MODEL));
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BF0, (this + 0x544) as u32);
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_CHANGE_MARK));
    let mut clip_pair = crate::platform::GuestLocal::new( [node, clip]);
    call5(
        FN_801650D0,
        (this + 0x8C4) as u32,
        clip_pair.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr().add(1) as u32,
        (this + 0x524) as u32,
        0,
    );
    let node2 = call2(FN_8023A200, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_MODEL));
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_894(node2);
    let mut node_pair = crate::platform::GuestLocal::new( [node, node2]);
    let mut node2_word = crate::platform::GuestLocal::new( [node2]);
    call6(
        FN_80166830,
        (this + 0x898) as u32,
        node_pair.as_mut_ptr() as u32,
        node2_word.as_mut_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let mut node2_copy = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_894()]);
    call5(
        FN_80166BD0,
        (this + 0x898) as u32,
        (this + 0x544) as u32,
        node2_copy.as_mut_ptr() as u32,
        0,
        1,
    );
    let attach = platform::read_u32(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_544() as usize + 0x18) as usize;
    call2(attach, (this + 0x544) as u32, (this + 0x898) as u32);

    let zero = read_f32(crate::platform::rel(0x80B3_13A0));
    call3_f64(FN_80166EF0, zero as f64, (this + 0x898) as u32, 0);
    call3_f64(FN_80166F10, zero as f64, (this + 0x898) as u32, 0);
    platform::in_frame(crate::platform::rel(0x80AF_22F0u32), || fn_80af22f0(this + 0x7BC, this + 0x524));
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b4c(0);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b4d(0);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b4e(0);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b4f(0);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_888(0);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b50(0);
    call1(FN_800690E0, (this + 0x524) as u32);
}

/// Binds the shockwave cannon to the player named by the ring head.
///
/// # Original
/// - Ghidra: `FUN_80af2bf0` at `0x80AF2BF0` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2bf0_FUN_80af2bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x778` is the head controller id.
///
/// # Side effects
/// Picks a `1.0`/`2.0`/`3.0`/`4.0` rate from the player's colour field
/// (`+0x14D4`), applies it to the `+0x898` animation holder, plays sound
/// `0x2A6`, places the cannon through `0x80AF2400`, sets `+0x888 = 1`, stores
/// the id at `+0xB54` and registers the tail through `0x800B3600`.
///
/// # Safety
/// The ring head must name a live player object.
///
/// # Confidence
/// medium - the colour-to-rate table is literal; the rate/place calls are
/// identified only by their argument shapes.
pub unsafe fn da_en_remocon_cannon_set_body_color(this: usize) {
    let id = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778() as i32;
    if id >= 0 {
        let player = call1(FN_8005F900, id as u32) as usize;
        let mut rate = read_f32(crate::platform::rel(0x80B3_13A0));
        if player != 0 {
            let colour = platform::read_u32(player + 0x14D4);
            rate = match colour {
                0 => read_f32(crate::platform::rel(0x80B3_139C)),
                1 => read_f32(crate::platform::rel(0x80B3_13A4)),
                2 => read_f32(crate::platform::rel(0x80B3_13A8)),
                3 => read_f32(crate::platform::rel(0x80B3_13C4)),
                _ => rate,
            };
            call3_f64(FN_80166EF0, rate as f64, (this + 0x898) as u32, 0);
            call3_f64(
                FN_80166F10,
                read_f32(crate::platform::rel(0x80B3_13A0)) as f64,
                (this + 0x898) as u32,
                0,
            );
            call3(0x8005_7E70, player as u32, 0x2A6, 0);
        }
        call2(crate::platform::rel(BURST_FN_80AF2400), (this + 0x7BC) as u32, id as u32);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_888(1);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b54(id as u32);
        call2(BURST_FN_800B3600, id as u32, 0xF);
    }
}

/// Per-player tail cleanup: removes the tail effect from every live player
/// whose `+0xB4C` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80af2f60` at `0x80AF2F60` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2f60_FUN_80af2f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; four per-player flags at `+0xB4C..+0xB4F`.
///
/// # Side effects
/// Calls `0x806F8FD0(registry, slot)` for each matching player.
///
/// # Safety
/// The per-player registry pointer at `0x8082ED60` must be readable.
///
/// # Confidence
/// medium - the four-slot loop and both guards are literal; the callee role is
/// inferred from the "tail" effect names used by the block.
pub unsafe fn da_en_remocon_cannon_undef_80a95c00(this: usize) {
    for slot in 0..4usize {
        let player = call1(FN_8005F900, slot as u32);
        if player != 0
            && call2(FN_80056CF0, player, 0x7D) != 0
            && platform::read_u8(this + slot + 0xB4C) != 0
            && platform::read_u32(crate::platform::rel(BURST_DAT_8082ED60)) != 0
        {
            call2(
                crate::platform::rel(0x806F_8FD0),
                platform::read_u32(crate::platform::rel(BURST_DAT_8082ED60)),
                slot as u32,
            );
        }
    }
}

/// Returns `1` when every occupied ring slot names a dead player (or the ring
/// is empty).
///
/// # Original
/// - Ghidra: `FUN_80af2ff0` at `0x80AF2FF0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2ff0_FUN_80af2ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - base of the four-slot ring at `+0x778`.
///
/// # Returns
/// `0` at the first slot whose player is still alive, `1` when the ring ends
/// or all four slots were scanned.
///
/// # Side effects
/// Only the two predicate calls.
///
/// # Safety
/// The ring words must be readable.
///
/// # Confidence
/// medium - the export drops the register arguments of `0x8005F900` and
/// `0x8013FAC0`; the slot just read is passed to both, which is the only
/// reading consistent with the loop.
pub unsafe fn fn_80af2ff0(this: usize) -> u32 {
    let mut index = 0u32;
    let mut probe = this;
    loop {
        let slot = platform::read_i32(probe + 0x778);
        if slot == -1 {
            return 1;
        }
        // inferred: the export shows `func_0x8005f900();` with no argument.
        let player = call1(FN_8005F900, slot as u32);
        if call1(BURST_FN_8013FAC0, player) == 0 {
            return 0;
        }
        index += 1;
        probe += 4;
        if index > 3 {
            return 1;
        }
    }
}

/// Returns `1` when no player can currently be targeted.
///
/// # Original
/// - Ghidra: `FUN_80af3060` at `0x80AF3060` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3060_FUN_80af3060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` as soon as a player exists and is not in state `0x5A`, `1` when all
/// four slots are empty or in that state.
///
/// # Side effects
/// Four player lookups and up to four state predicates.
///
/// # Safety
/// The player table behind `0x8005F900` must be valid.
///
/// # Confidence
/// high - the guard, the `0x5A` comparison and the four-slot bound are
/// literal.
pub unsafe fn fn_80af3060() -> u32 {
    let mut slot = 0u32;
    loop {
        let player = call1(FN_8005F900, slot);
        let free = player != 0 && call2(FN_80056CF0, player, 0x5A) == 0;
        if free {
            return 0;
        }
        slot += 1;
        if slot > 3 {
            return 1;
        }
    }
}

/// Narrow x-band contact test against one player object.
///
/// # Original
/// - Ghidra: `FUN_80af30c0` at `0x80AF30C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af30c0_FUN_80af30c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; its x is at `+0xAC`.
/// * `player` - candidate object; x at `+0xAC`, mode at `+0x1090`.
///
/// # Returns
/// `1` when the player's x lies inside the six-unit band (two units when the
/// mode is 3).
///
/// # Side effects
/// None; pure comparison.
///
/// # Safety
/// Both objects must be readable.
///
/// # Confidence
/// high - both comparisons and the two constants (`6.0`, `2.0`, `14.0`) are
/// literal; the latter two were verified in the REL image.
pub unsafe fn fn_80af30c0(this: usize, player: usize) -> u32 {
    let mut margin = read_f32(crate::platform::rel(0x80B3_13CC));
    if platform::read_i32(player + 0x1090) == 3 {
        margin = read_f32(crate::platform::rel(0x80B3_13A4));
    }
    let actor_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let player_x = read_f32(player + 0xAC);
    let tolerance = read_f32(crate::platform::rel(0x80B3_13D0));
    if margin + player_x <= tolerance + actor_x && actor_x - tolerance <= player_x - margin {
        1
    } else {
        0
    }
}

/// Ring coverage predicate: true when the player has fired exactly the
/// controllers currently in the ring.
///
/// # Original
/// - Ghidra: `FUN_80af3130` at `0x80AF3130` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3130_FUN_80af3130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x778` ring, `+0x7B4` ring mode.
///
/// # Returns
/// `1` when the ring is non-empty and holds exactly the controller ids
/// reported by the per-frame input table.
///
/// # Side effects
/// Fills a four-word stack array in [`fn_80af3210`].
///
/// # Safety
/// The ring and the controller table must be readable.
///
/// # Confidence
/// medium - the nested comparison and the "remaining == 0" idiom are literal;
/// the ring/controller meaning is inferred from the surrounding block.
pub unsafe fn fn_80af3130(this: usize) -> u32 {
    let mut ids = crate::platform::GuestLocal::new( [0xFFFF_FFFFu32; 4]);
    let count = fn_80af3210(this, ids.as_mut_ptr());
    if platform::in_frame(crate::platform::rel(0x80AF_2FF0u32), || fn_80af2ff0(this)) == 0 {
        return 0;
    }
    if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7b4() as i32) < 1 {
        return 1;
    }
    let filled = fn_80af3300(this);
    if count != filled {
        return 0;
    }
    let mut remaining = count;
    for i in 0..count as usize {
        let mut probe = this;
        for _ in 0..count {
            if ids[i] == platform::read_u32(probe + 0x778) {
                remaining -= 1;
            }
            probe += 4;
        }
    }
    // observed 0x80AF31E8 `cntlzw` + 0x80AF31F0 `rlwnm r3,r3,r0,31,31`: the result
    // is 1 when clz is 0 or 32, i.e. `remaining <= 0` signed (clz=0 means bit 31 set).
    ((remaining as i32) <= 0) as u32
}

/// Enumerates the four controller slots that report a plugged pad.
///
/// # Original
/// - Ghidra: `FUN_80af3210` at `0x80AF3210` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3210_FUN_80af3210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_this` - unused by the body; kept for the original call shape.
/// * `out` - four-word output; initialised to `0xFFFFFFFF`.
///
/// # Returns
/// The number of plugged controllers written, 0 to 4.
///
/// # Side effects
/// Writes the four words at `out`.
///
/// # Safety
/// `out` must be writable for four words.
///
/// # Confidence
/// high - the bit tests and the two-store-per-iteration pattern are literal.
pub unsafe fn fn_80af3210(_this: usize, out: *mut u32) -> u32 {
    platform::write_u32(out as usize, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 4, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 8, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 12, 0xFFFF_FFFF);
    let flags = platform::read_u8(BURST_DAT_80429CA8);
    let mut count = 0u32;
    let mut cursor = out;
    if flags & 1 != 0 {
        platform::write_u32(cursor as usize, 0);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 2 != 0 {
        platform::write_u32(cursor as usize, 1);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 4 != 0 {
        platform::write_u32(cursor as usize, 2);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 8 == 0 {
        return count;
    }
    platform::write_u32(cursor as usize, 3);
    count + 1
}

/// Inserts a controller id into the first empty ring slot.
///
/// # Original
/// - Ghidra: `FUN_80af32b0` at `0x80AF32B0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af32b0_FUN_80af32b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`, mode at `+0x7B4`.
/// * `value` - controller id to store.
///
/// # Returns
/// `1` when a slot was free, `0` when the ring is full.
///
/// # Side effects
/// Clears `+0x7B4` and writes one ring word.
///
/// # Safety
/// `this` must be writable at the ring.
///
/// # Confidence
/// high - the reset, the `-1` test and the store are literal.
pub unsafe fn fn_80af32b0(this: usize, value: u32) -> u32 {
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7b4(0);
    for i in 0..4usize {
        if platform::read_i32(this + i * 4 + 0x778) == -1 {
            platform::write_u32(this + i * 4 + 0x778, value);
            return 1;
        }
    }
    0
}

/// Counts the occupied slots of the controller-id ring.
///
/// # Original
/// - Ghidra: `FUN_80af3300` at `0x80AF3300` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3300_FUN_80af3300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`.
///
/// # Returns
/// The index of the first empty slot, or 4 when all are occupied.
///
/// # Side effects
/// None.
///
/// # Safety
/// The four ring words must be readable.
///
/// # Confidence
/// high - the four `-1` tests are literal.
pub unsafe fn fn_80af3300(this: usize) -> u32 {
    if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778() as i32) == -1 {
        return 0;
    }
    if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_77c() as i32) == -1 {
        return 1;
    }
    if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_780() as i32) == -1 {
        return 2;
    }
    if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_784() as i32) == -1 {
        return 3;
    }
    4
}

/// Tests whether the ring head still names a live player that owns an
/// `+0xEA4` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80af3350` at `0x80AF3350` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3350_FUN_80af3350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; head id at `+0x778`.
///
/// # Returns
/// `1` when both lookups succeed, otherwise `0`.
///
/// # Side effects
/// Two lookups only.
///
/// # Safety
/// The player table must be valid.
///
/// # Confidence
/// medium - the two calls are literal; their roles are inferred from the
/// neighbouring ring helpers.
pub unsafe fn fn_80af3350(this: usize) -> u32 {
    let player = call1(FN_8005F900, crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778());
    if player == 0 {
        return 0;
    }
    if call1(BURST_FN_8005E570, player.wrapping_add(0xEA4)) == 0 {
        return 0;
    }
    1
}

/// Retires the oldest ring entry: emits its shockwave, shifts the ring and
/// reports whether the new head is empty.
///
/// # Original
/// - Ghidra: `FUN_80af33a0` at `0x80AF33A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af33a0_FUN_80af33a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`.
///
/// # Returns
/// `1` when the ring was already empty or the new head is empty.
///
/// # Side effects
/// Calls [`da_en_remocon_cannon_fire_player`] with the ring head as the player slot, then shifts the
/// ring through [`fn_80af3540`].
///
/// # Safety
/// The ring must be readable and writable.
///
/// # Confidence
/// high - the shift and the leading-zero test are literal, and the callee
/// operands are visible: `lwz r4,r3+0x778` at `0x80AF33B4` is still live at
/// `bl 0x80AF3400` (`0x80AF33C8`) with `r3 = this`.
pub unsafe fn fn_80af33a0(this: usize) -> u32 {
    let slot = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778();
    if slot == u32::MAX {
        return 1;
    }
    platform::in_frame(crate::platform::rel(0x80AF_3400u32), || da_en_remocon_cannon_fire_player(this, slot));
    fn_80af3540(this);
    let head = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778().wrapping_add(1);
    // observed: `countLeadingZeros(x) >> 5`, i.e. "head == 0".
    (head == 0) as u32
}

/// Samples the cannon node at index 2 into the guide position at `+0x798`.
///
/// # Original
/// - Ghidra: `FUN_80af3640` at `0x80AF3640` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3640_FUN_80af3640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; model holder at `+0x544`, output vector at `+0x798`.
///
/// # Side effects
/// Writes the twelve-byte position at `+0x798`.
///
/// # Safety
/// The holder must be a live model object.
///
/// # Confidence
/// high - the three-call sequence and the node index are literal.
pub unsafe fn fn_80af3640(this: usize) {
    call1(FN_80168400, (this + 0x544) as u32);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        FN_80168180,
        (this + 0x544) as u32,
        2,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        FN_8016F130,
        matrix.as_mut_ptr() as u32,
        (this + 0x798) as u32,
    );
}

/// Steps the steer angle toward a target by 800 units, probing three values
/// per iteration and clamping at the short-angle wrap points.
///
/// # Original
/// - Ghidra: `FUN_80af3690` at `0x80AF3690` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3690_FUN_80af3690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; current angle at `+0x7A4`.
/// * `target` - requested angle after the initial update.
///
/// # Returns
/// `1` when a probe angle was accepted, `0` after thirteen iterations.
///
/// # Side effects
/// Calls `0x80AF3840` first, then writes `+0x7A4` on success.
///
/// # Safety
/// `this` must be readable and writable at `+0x7A4`.
///
/// # Confidence
/// medium - the thirteen-by-three unrolled probes are literal; the argument
/// shape of `0x80AF3840` is taken from this call site.
pub unsafe fn fn_80af3690(this: usize, target: i16) -> u32 {
    let before = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a4() as i16;
    call2(crate::platform::rel(BURST_FN_80AF3840), this as u32, target as i32 as u32);
    let after = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a4() as i16;

    if before < after {
        let mut step: i32 = -0x3CE0;
        let mut rounds = 13;
        loop {
            for _ in 0..3 {
                let probe = step as i16;
                if before < probe && probe <= after {
                    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7a4(probe as u16);
                    return 1;
                }
                step += 800;
                if step > 0x8000 {
                    step = 0x8000;
                }
            }
            rounds -= 1;
            if rounds == 0 {
                break;
            }
        }
    } else if after < before {
        let mut step: i32 = 0x3CE0;
        let mut rounds = 13;
        loop {
            for _ in 0..3 {
                let probe = step as i16;
                if probe < before && after <= probe {
                    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7a4(probe as u16);
                    return 1;
                }
                step -= 800;
                if step < -0x8000 {
                    step = -0x8000;
                }
            }
            rounds -= 1;
            if rounds == 0 {
                break;
            }
        }
    }
    0
}

/// Contact responder: samples the cannon position and records the controller
/// id of a player that is inside the band.
///
/// # Original
/// - Ghidra: `FUN_80af3950` at `0x80AF3950` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3950_FUN_80af3950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; owner slot at `+0x394`, latch at `+0xB50`.
/// * `player` - candidate player object; mode byte at `+0x38C`.
///
/// # Side effects
/// May insert into the ring through [`fn_80af32b0`] and set `+0xB50`.
///
/// # Safety
/// The owner chain and the player object must be valid.
///
/// # Confidence
/// medium - the guard chain is literal; the two role-specific calls are
/// identified by their position in the chain.
pub unsafe fn fn_80af3950(this: usize, player: usize) {
    if platform::read_u8(player + 0x38C) != 1 {
        return;
    }
    let owner_fn = platform::read_u32(platform::read_u32(this + 0x394) as usize + 0x28) as usize;
    // observed: `lwzu r12,0x394(r3)`: r3 = this + 0x394 at the `bctrl`.
    let owner = call1(owner_fn, (this + 0x394) as u32) as usize;
    let owner_test = platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize;
    let matched = call2(owner_test, owner as u32, crate::platform::rel(BURST_STATE_FIRST));
    if matched != 0
        && crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b50() == 0
        && call1(BURST_FN_8005E500, (player + 0xEA4) as u32) != 0
        && fn_80af30c0(this, player) != 0
    {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        call2(
            crate::platform::rel(BURST_FN_80AF3570),
            position.as_mut_ptr() as u32,
            this as u32,
        );
        if call3(
            BURST_FN_8013F9E0,
            player as u32,
            position.as_mut_ptr() as u32,
            0,
        ) != 0
        {
            let slot_fn =
                platform::read_u32(platform::read_u32(player + 0x60) as usize + 0x6C) as usize;
            let slot = call1(slot_fn, player as u32) as usize;
            // observed 0x80AF3A20: `extsb r4,r0` before the call, so 0xFF is -1.
            fn_80af32b0(this, platform::read_u8(slot) as i8 as i32 as u32);
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b50(1);
        }
    }
}

/// Two-state frame step: waits for the ring head, then retires it.
///
/// # Original
/// - Ghidra: `FUN_80af3a90` at `0x80AF3A90` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3a90_FUN_80af3a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, ring at `+0x778`.
///
/// # Side effects
/// Writes `+0x360` and `+0x7B4`, and may switch to `0x80B77A70`.
///
/// # Safety
/// The player table and class vtable must be valid.
///
/// # Confidence
/// medium - the state machine is literal; `0x8005F900`/`0x8013FAC0` have
/// their arguments inferred, as in [`fn_80af2ff0`].
pub unsafe fn da_en_remocon_cannon_execute_state_wait(this: usize) {
    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        let head = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778() as i32;
        if head != -1 {
            // inferred: the export drops both arguments.
            let player = call1(FN_8005F900, head as u32);
            if call1(BURST_FN_8013FAC0, player) != 0 {
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
    } else if state == 2 {
        if platform::in_frame(crate::platform::rel(0x80AF_3060u32), || fn_80af3060()) != 0 {
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7b4(0);
        }
        if platform::in_frame(crate::platform::rel(0x80AF_3130u32), || fn_80af3130(this)) != 0 {
            let set_state =
                platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
            call2(set_state, this as u32, crate::platform::rel(BURST_STATE_SECOND));
        }
    }
}

/// Prepares the ring sweep: zeroes the velocity triple, derives the sweep
/// interval and the per-frame angle step, and emits sound `0x2A9`.
///
/// # Original
/// - Ghidra: `FUN_80af3b40` at `0x80AF3B40` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3b40_FUN_80af3b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; velocity at `+0xE8..+0xF0`, timer `+0x500`, step
///   `+0x788`.
///
/// # Side effects
/// Writes the three velocities, `+0x500 = 32` and `+0x788 = 0x400`; plays
/// sound `0x2A9` at the actor position.
///
/// # Safety
/// `this` must be writable and the effect manager mapped.
///
/// # Confidence
/// medium - the constants `24.0` and `0.75` were verified in the REL image;
/// the timer/step roles are inferred from their use in the frame steps.
pub unsafe fn da_en_remocon_cannon_initialize_state_waken(this: usize) {
    let interval = read_f32(crate::platform::rel(0x80B3_13E8)) / read_f32(crate::platform::rel(0x80B3_1378));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_13A0)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(0x80B3_1378)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(read_f32(crate::platform::rel(0x80B3_13A0)));

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
    call4(
        FN_80198C30,
        platform::read_u32(BURST_DAT_80429D60),
        0x2A9,
        position.as_mut_ptr() as u32,
        0,
    );

    let ticks = interval as i32;
    crate::game::layouts::DEn::at(this as usize).set_timer_0(ticks as u16);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_788((0x8000 / ticks) as u16);
}

/// Advances the spin angle by `+0x400` and returns to the first state when the
/// sweep completes.
///
/// # Original
/// - Ghidra: `FUN_80af3c00` at `0x80AF3C00` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3c00_FUN_80af3c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; spin at `+0x7AA`, sweep timer at `+0x500`, step at
///   `+0x788`.
///
/// # Side effects
/// Calls `0x8006CD40`, increments `+0x7AA`, advances the pitch and may switch
/// to `0x80B77A70`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// medium - the angle arithmetic is literal; `0x8006CD40` is shown with no
/// argument in the export.
pub unsafe fn da_en_remocon_cannon_execute_state_waken(this: usize) {
    call1(FN_8006CD40, this as u32);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7aa(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7aa().wrapping_add(0x400));
    let step = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_788() as i16 as i32 as u32;
    let done = call3(
        FN_8015F4F0,
        (this + 0x102) as u32,
        0xFFFF_8000,
        step,
    );
    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 && done != 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, crate::platform::rel(BURST_STATE_SECOND));
    }
}

/// Enters the sweep state: resets the steer angle, arms the countdown, binds
/// `change_mark` and raises the `Wm_en_burst_m` effect.
///
/// # Original
/// - Ghidra: `FUN_80af3c80` at `0x80AF3C80` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3c80_FUN_80af3c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`.
///
/// # Side effects
/// Writes `+0x102 = 0x8000`, `+0x7B8 = 13`, `+0x360 = 1` and `+0xB58 = 0x46`;
/// rebinds the `+0x8C4` clip; samples the cannon position through
/// [`fn_80af45b0`] and spawns the effect with its z forced to `5500.0`.
///
/// # Safety
/// The model holder and effect manager must be live.
///
/// # Confidence
/// medium - the stores and calls are literal; the stack block passed to
/// `0x8016C890` is typed as a vec3 from its use.
pub unsafe fn da_en_remocon_cannon_initialize_state_control(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8000 as u16) as i16);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7b8(0xD);
    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    platform::in_frame(crate::platform::rel(0x80AF_2BF0u32), || da_en_remocon_cannon_set_body_color(this));

    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_CHANGE_MARK));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x8C4) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    let one = read_f32(crate::platform::rel(0x80B3_139C));
    call2_f64(FN_801680E0, one as f64, (this + 0x8C4) as u32);
    call3_f64(FN_80169F80, one as f64, (this + 0x544) as u32, (this + 0x8C4) as u32);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::in_frame(crate::platform::rel(0x80AF_45B0u32), || fn_80af45b0(position.as_mut_ptr() as usize, this));
    // observed: the export overwrites the third word with 0x80B313C8 (5500.0)
    // before spawning the effect.
    position[2] = read_f32(crate::platform::rel(0x80B3_13C8)).to_bits();
    call5(
        0x8016_C890,
        crate::platform::rel(BURST_NAME_EFFECT),
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b58(0x46);
}

/// Main per-frame step of the `Wm_en_burst_m` actor.
///
/// Three states: `1` places the guide and starts the countdown, `2` waits for
/// the countdown, `3` steers the cannon every frame, emits the ring sound and
/// retires the head.
///
/// # Original
/// - Ghidra: `FUN_80af3d60` at `0x80AF3D60` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3d60_FUN_80af3d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, steer at `+0x7A4`/`+0x7A6`, spin at
///   `+0x7AA`, head at `+0xB54`.
///
/// # Side effects
/// Updates the guide matrix, the steer and spin angles, plays sounds `0x5F5`
/// and the tail sound, and may switch to `0x80B77AB0`.
///
/// # Safety
/// The actor, its holders and the player/effect tables must be valid.
///
/// # Confidence
/// medium - every branch and store is literal; three callees (`0x80AF3850`,
/// `0x800B3720`/`0x800B3750`) have inferred roles.
pub unsafe fn da_en_remocon_cannon_execute_state_control(this: usize) {
    let refresh = platform::read_u32(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_544() as usize + 0x1C) as usize;
    call1(refresh, (this + 0x544) as u32);
    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    let previous = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a4() as i16;

    if state == 1 {
        platform::in_frame(crate::platform::rel(0x80AF_2520u32), || fn_80af2520(this + 0x7BC));
        crate::game::layouts::DActor::at(this as usize).set_action_state((2) as u32);
    } else if state == 2 {
        let timer = (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7b8() as i32) - 1;
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7b8((timer) as u32);
        if timer < 1 {
            crate::game::layouts::DActor::at(this as usize).set_action_state((3) as u32);
        }
    } else if state == 3 {
        let steer = call1(crate::platform::rel(BURST_FN_80AF3850), this as u32) as i16;
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7a6(steer as u16);
        platform::in_frame(crate::platform::rel(0x80AF_3690u32), || fn_80af3690(this, steer));
        let current = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a4() as i16;

        if current < previous {
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7aa(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7aa().wrapping_sub(0x300));
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call5(
                FN_80199390,
                platform::read_u32(BURST_DAT_80429D60),
                0x5F5,
                platform::read_u32(this),
                position.as_mut_ptr() as u32,
                0,
            );
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b58(((crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b58() as i32) - 1) as u32);
        } else if previous < current {
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7aa(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7aa().wrapping_add(0x300));
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(FN_8006A4B0, position.as_mut_ptr() as u32, (this + 0xAC) as u32);
            call5(
                FN_80199390,
                platform::read_u32(BURST_DAT_80429D60),
                0x5F5,
                platform::read_u32(this),
                position.as_mut_ptr() as u32,
                0,
            );
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b58(((crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b58() as i32) - 1) as u32);
        }

        call1(
            FN_802DE514,
            (current as i32 - previous as i32) as u32,
        );

        if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b58() as i32) == 0 {
            call3(
                BURST_FN_800B3720,
                crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b54(),
                0xF,
                0x3C,
            );
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b58(((-1) as i32) as u32);
        }

        if platform::in_frame(crate::platform::rel(0x80AF_3350u32), || fn_80af3350(this)) != 0 {
            call6(
                BURST_FN_800D8B00,
                platform::read_u32(BURST_DAT_8042A008),
                // observed: `lwz r0,0x778` / `extsb r4,r0`: the word's low byte.
                crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778() as u8 as i8 as i32 as u32,
                8,
                2,
                0,
                0,
            );
            if (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b58() as i32) > 0 {
                call3(
                    BURST_FN_800B3750,
                    crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_b54(),
                    0xF,
                    0,
                );
            }
            crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b54(0xFFFF_FFFF);
            let set_state =
                platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
            call2(set_state, this as u32, crate::platform::rel(BURST_STATE_THIRD));
        }
    }
}

/// Spawns the two shockwave effects and the colour-selected tail at the
/// cannon position.
///
/// # Original
/// - Ghidra: `FUN_80af3f70` at `0x80AF3F70` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3f70_FUN_80af3f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads `this` from the
///   incoming `r3` (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the cannon actor; the incoming `r3`.
///
/// # Side effects
/// Writes the sampled position at `+0x78C..+0x794`, `+0x360 = 1` and
/// `+0x888 = 0`; rebinds the `shoot` clip; spawns `Wm_mg_discharge01`,
/// `Wm_mg_discharge02` and the colour-specific `Wm_mg_discharge03_*`.
///
/// # Safety
/// The model holder and the effect manager must be live.
///
/// # Confidence
/// medium - the spawn sequence is literal; when the colour field is outside
/// 0..3 the export reuses the player pointer as the effect name, which is
/// preserved literally.
pub unsafe fn da_en_remocon_cannon_initialize_state_fire(this: usize) {
    crate::game::layouts::DEn::at(this as usize).set_timer_0(0);

    let mut sampled = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(crate::platform::rel(BURST_FN_80AF3570), sampled.as_mut_ptr() as u32, this as u32);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_78c(sampled[0]);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_790(sampled[1]);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_794(sampled[2]);
    let mut world = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(FN_8006A4B0, world.as_mut_ptr() as u32, (this + 0x78C) as u32);
    call4(
        FN_80198C30,
        platform::read_u32(BURST_DAT_80429D60),
        0x5F6,
        world.as_mut_ptr() as u32,
        0,
    );

    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
    let shoot = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_SHOOT));
    let mut shoot_word = crate::platform::GuestLocal::new( [shoot]);
    call4(
        FN_801651F0,
        (this + 0x8C4) as u32,
        (this + 0x544) as u32,
        shoot_word.as_mut_ptr() as u32,
        1,
    );
    let one = read_f32(crate::platform::rel(0x80B3_139C));
    call2_f64(FN_801680E0, one as f64, (this + 0x8C4) as u32);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(0x80B3_13A0)) as f64,
        (this + 0x544) as u32,
        (this + 0x8C4) as u32,
    );

    let mut pos_sample = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(
        crate::platform::rel(BURST_FN_80AF3570),
        pos_sample.as_mut_ptr() as u32,
        this as u32,
    );
    let mut origin = crate::platform::GuestLocal::new( [
        pos_sample[0],
        pos_sample[1],
        read_f32(crate::platform::rel(0x80B3_13C8)).to_bits(),
    ]);
    let mut rotation = crate::platform::GuestLocal::new( [0u16; 3]);
    rotation[2] = (crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a6() as i16).wrapping_neg() as u16;

    call5(
        0x8016_C890,
        crate::platform::rel(BURST_NAME_DISCHARGE_01),
        0,
        origin.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        0,
    );
    call5(
        0x8016_C890,
        crate::platform::rel(BURST_NAME_DISCHARGE_02),
        0,
        origin.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        0,
    );

    let player = call1(FN_8005F900, crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778()) as usize;
    if player != 0 {
        let colour = platform::read_u32(player + 0x14D4);
        let mut name = player as u32;
        match colour {
            0 => name = crate::platform::rel(BURST_NAME_DISCHARGE_R),
            1 => name = crate::platform::rel(BURST_NAME_DISCHARGE_G),
            2 => name = crate::platform::rel(BURST_NAME_DISCHARGE_B),
            3 => name = crate::platform::rel(BURST_NAME_DISCHARGE_Y),
            _ => {}
        }
        call5(
            0x8016_C890,
            name,
            0,
            origin.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32,
            0,
        );
    }

    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_888(0);
}

/// Final frame step: waits out the sweep timer, then switches to the last
/// state.
///
/// # Original
/// - Ghidra: `FUN_80af4150` at `0x80AF4150` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4150_FUN_80af4150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, timer at `+0x500`.
///
/// # Side effects
/// Updates the `+0x544` holder and may switch to `0x80B77AF0`.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// high - the two states, the timer values `3`/`0x78` and both transitions are
/// literal.
pub unsafe fn da_en_remocon_cannon_execute_state_fire(this: usize) {
    let update = platform::read_u32(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_544() as usize + 0x1C) as usize;
    call1(update, (this + 0x544) as u32);
    let state = crate::game::layouts::DActor::at(this as usize).action_state() as i32;
    if state == 1 {
        if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
            if platform::in_frame(crate::platform::rel(0x80AF_33A0u32), || fn_80af33a0(this)) == 0 {
                crate::game::layouts::DEn::at(this as usize).set_timer_0(3);
            } else {
                crate::game::layouts::DEn::at(this as usize).set_timer_0(0x78);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
            }
        }
    } else if state == 2 && crate::game::layouts::DEn::at(this as usize).timer_0() == 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, crate::platform::rel(BURST_STATE_FOURTH));
    }
}

/// Resets the cannon animation to zero and rebinds `change_mark` with mode 3.
///
/// # Original
/// - Ghidra: `FUN_80af4210` at `0x80AF4210` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4210_FUN_80af4210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; cannon holder at `+0x898`, guide animation at `+0x8C4`.
///
/// # Side effects
/// Sets the rate and blend to `0.0`, rebinds `change_mark` and restores the
/// `1.0` blend.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// medium - the calls and constants are literal; the two-mode pairing is
/// inferred from `0x801680E0`/`0x80169F80` usage elsewhere in this file.
pub unsafe fn da_en_remocon_cannon_initialize_state_fire_end(this: usize) {
    let zero = read_f32(crate::platform::rel(0x80B3_13A0));
    call3_f64(FN_80166EF0, zero as f64, (this + 0x898) as u32, 0);
    call3_f64(FN_80166F10, zero as f64, (this + 0x898) as u32, 0);
    let mut clip = call2(FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(BURST_NAME_CHANGE_MARK));
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (this + 0x8C4) as u32,
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        3,
    );
    let one = read_f32(crate::platform::rel(0x80B3_139C));
    call3_f64(FN_80169F80, one as f64, (this + 0x544) as u32, (this + 0x8C4) as u32);
    call2_f64(FN_801680E0, one as f64, (this + 0x8C4) as u32);
}

/// Reverse spin step: decrements `+0x7AA` by `0x400` and returns to the first
/// state when the sweep completes.
///
/// # Original
/// - Ghidra: `FUN_80af43c0` at `0x80AF43C0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af43c0_FUN_80af43c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; spin at `+0x7AA`, timer at `+0x500`, step at `+0x788`.
///
/// # Side effects
/// Calls `0x8006CD40`, decrements `+0x7AA`, advances the pitch and may switch
/// to `0x80B779F0`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - the mirrored arithmetic and the state switch are literal.
pub unsafe fn da_en_remocon_cannon_execute_state_recover(this: usize) {
    call1(FN_8006CD40, this as u32);
    crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7aa(crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7aa().wrapping_sub(0x400));
    let step = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_788() as i16 as i32 as u32;
    let done = call3(FN_8015F4F0, (this + 0x102) as u32, 0, step);
    if crate::game::layouts::DEn::at(this as usize).timer_0() == 0 && done != 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, crate::platform::rel(BURST_STATE_FIRST));
    }
}

/// Turns the `+0x778` slot into a clamped angle of `1.4` units per slot step.
///
/// # Original
/// - Ghidra: `FUN_80af38b0` at `0x80AF38B0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af38b0_FUN_80af38b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x778` is the slot word handed to `0x800B3980` (`-1`
///   short-circuits to `0`).
///
/// # Returns
/// The scaled slot angle, clamped to `-13500..=13500`. Values inside the range
/// are returned untruncated, as the shipped `lwz` does.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the guard, both constants, the `2^52` conversion, the `1.4`
/// multiply and both clamps are literal; `0x800B3980`'s contract is inferred
/// from its callers in `game::bases`.
pub unsafe fn fn_80af38b0(this: usize) -> u32 {
    let slot = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_778();
    if slot == 0xFFFF_FFFF {
        return 0;
    }

    let raw = w136_call_f32x2_u32(
        W136_FN_800B3980,
        read_f32(crate::platform::rel(W136_DAT_80B31384)),
        read_f32(crate::platform::rel(W136_DAT_80B31388)),
        slot,
    );
    // observed: `extsh` + the `2^52 + 2^31` bias make the conversion exact, so
    // the value is the signed halfword returned by the callee.
    let scaled = ((raw as i16) as f32 * read_f32(crate::platform::rel(W136_DAT_80B313D8))) as i32;

    let narrow = scaled as i16;
    if narrow > 13500 {
        return 13500;
    }
    if narrow < -13500 {
        return (-13500i32) as u32;
    }
    scaled as u32
}

// --- 128c.8 `0x80AF2CF0` four-player colour/position marker publisher --------

/// Publishes one colour/position marker per live, non-flagged player slot.
///
/// For all four slots the body skips a missing player, a player carrying flag
/// `125`, and an empty `+0xB4C` byte. A live slot copies the player's x/y with a
/// fixed `5500.0` z, selects one of four colour pairs from that player's
/// `+0x14D4` mode, and hands both pairs to the two effect objects at `+0x8FC` and
/// `+0xA24` (`Wm_mg_dischargetail01`/`02`) through the `+0xA0`, `+0x5C` and
/// `+0x60` slots.
///
/// # Original
/// - Ghidra: `FUN_80af2cf0` at `0x80AF2CF0` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2cf0_FUN_80af2cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the marker actor; `+0xB4C` the four slot bytes, `+0x8FC`/`+0xA24`
///   the two effect objects.
///
/// # Side effects
/// Six virtual calls per live slot and one position copy.
///
/// # Safety
/// Both effect objects, their vtables and the player table must be live.
///
/// # Confidence
/// high - the four colour words, both descriptor strings and the three virtual
/// slots are literal. The colour mode is read from the player, not the actor:
/// the raw stream loads it through `r31`, which the loop sets to the player
/// object at `0x80AF2D5C` (`docs/SPEC_WAVE145_ENEMIES.md` has this as `this`).
pub unsafe fn da_en_remocon_cannon_effect_discharge_tail(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut slot = 0usize;
    while slot < 4 {
        let player = call1(FN_8005F900, slot as u32) as usize;
        if player != 0
            && call2(FN_80056CF0, player as u32, 0x7D) == 0
            && platform::read_u8(this + slot + 0xB4C) != 0
        {
            position[0] = platform::read_u32(player + 0xAC);
            position[1] = platform::read_u32(player + 0xB0);
            position[2] = read_f32(crate::platform::rel(W146_F32_80B313C8)).to_bits();

            let mut first = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
            let mut second = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
            // observed: `lwz r0,0x14D4(r31)` where `r31` is the player object
            // (`mr r31,r3` at `0x80AF2D5C`), so the colour mode is per player.
            let mode = platform::read_i32(player + 0x14D4);
            if mode == 0 {
                *first = 0xFFCC_DDFF;
                *second = 0xFF29_70FF;
            } else if mode == 1 {
                *first = 0xCCFF_CEFF;
                *second = 0x29FF_33FF;
            } else if mode == 2 {
                *first = 0x00FF_FFFF;
                *second = 0x006C_FFFF;
            } else if mode == 3 {
                *first = 0xFFFF_ACFF;
                *second = 0xFFFF_00FF;
            }

            let mut index = 0usize;
            while index < 2 {
                let object = if index == 0 { this + 0x8FC } else { this + 0xA24 };
                let descriptor = if index == 0 {
                    crate::platform::rel(W146_STR_80B62BDC)
                } else {
                    crate::platform::rel(W146_STR_80B62BF4)
                };
                let vtable = platform::read_u32(object) as usize;
                call6(
                    platform::read_u32(vtable + 0xA0) as usize,
                    object as u32,
                    descriptor as u32,
                    0,
                    position.as_ptr() as u32,
                    0,
                    0,
                );
                call5(
                    platform::read_u32(vtable + 0x5C) as usize,
                    object as u32,
                    (first.as_ptr() as *const u32) as u32,
                    (second.as_ptr() as *const u32) as u32,
                    0,
                    3,
                );
                call5(
                    platform::read_u32(vtable + 0x60) as usize,
                    object as u32,
                    *first & 0xFF,
                    *second & 0xFF,
                    0,
                    3,
                );
                index += 1;
            }
        }
        slot += 1;
    }
}

// --- 133b.13 `0x80AF3400` player-slot launch ---------------------------------

/// Launches one player slot with a per-slot radius and the actor's heading.
///
/// The player from `0x8005F900(slot)` is attached to `this + 0x78C` through
/// `0x8013FAA0`. The radius is one of the four words at `0x80B3138C`
/// (`15`, `7`, `7`, `7`), selected by the low two bits of `*(u32 *)(this + 4)`.
/// The `s16` angle at `+0x7A4` is widened as `(f32)(u16)` (a `qr3` load), scaled
/// by `1/256` and fed to the table sine and cosine; `0x80146E20` stores
/// `(radius * cos, radius * sin)` with id `1000`, sound `142` is requested, and
/// the byte at `+0xB4C + (s8)index` is raised, where `index` comes from the
/// player's `+0x6C` virtual.
///
/// # Original
/// - Ghidra: `FUN_80af3400` at `0x80AF3400` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3400_FUN_80af3400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the launcher; `+0x78C` the attachment record, `+0x7A4` the launch
///   angle, `+4` the radius selector word.
/// - `slot`: player slot index (incoming `r4`).
///
/// # Side effects
/// Attaches, sets two motion values, requests sound `142` and raises one flag
/// byte in the `+0xB4C` table.
///
/// # Safety
/// The slot must resolve to a live player and the `+0x60` vtable slot `+0x6C`
/// must return a valid index pointer.
///
/// # Confidence
/// medium - the radius table, the `qr3` widen, the `1/256` scale and both trig
/// calls are literal; the contracts of `0x8013FAA0` and `0x80146E20` and the
/// meaning of the four radius words are `// inferred:`.
pub unsafe fn da_en_remocon_cannon_fire_player(this: usize, slot: u32) {
    let player = call1(FN_8005F900, slot) as usize;
    if player == 0 {
        return;
    }

    call2(W151_FN_8013FAA0, player as u32, (this + 0x78C) as u32);

    let radius_index = (platform::read_u32(this + 4) & 3) as usize;
    let radius = read_f32(crate::platform::rel(0x80B3_138C) + radius_index * 4);
    let angle = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_7a4() as f32 * read_f32(crate::platform::rel(0x80B3_13D4));
    let sine = w141_sin16(angle);
    let cosine = w141_cos16(angle);

    w151_motion_pair(
        W151_FN_80146E20,
        player as u32,
        1000,
        radius * cosine,
        radius * sine,
    );
    call2(W89_FN_80056C70, player as u32, 0x8E);

    let vtable = platform::read_u32(player + 0x60) as usize;
    let index = call1(platform::read_u32(vtable + 0x6C) as usize, player as u32) as usize;
    let offset = platform::read_u8(index) as i8 as i32;
    platform::write_u8(
        (this as i32 + 0xB4C + offset) as usize,
        1,
    );
}

// --- 134b.10 `0x80AF2400` `Wm_en_burst_m` cannon placement -------------------

/// Selects the guide colour rate and binds the `guide_st` cannon clip.
///
/// The player's `+0x14D4` colour word maps to `1.0`, `2.0` or `3.0` (anything
/// else stays `0.0`). The body resets the `+0x80` animation holder, applies the
/// rate and clears the holder weight, then binds `guide_st` into `+0x44`,
/// sets its weight to `1.0` and clears the guide blend.
///
/// # Original
/// - Ghidra: `FUN_80af2400` at `0x80AF2400` (284 bytes; the `blr` at
///   `0x80AF251C` is one word past the TSV extent)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2400_FUN_80af2400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the cannon actor; `+0x80` the cannon holder, `+0x44` the guide
///   holder and `+4` the model root.
/// - `player`: player slot passed to `0x8005F900`.
///
/// # Side effects
/// Writes the `+0x80`/`+0x44` animation state and binds the guide clip.
///
/// # Safety
/// Both holders must be live; `player` must be a legal slot.
///
/// # Confidence
/// high - all four rates, both clip calls and the `guide_st` name are literal;
/// the sole open item was the four-byte-early extent, and the trailing `blr`
/// belongs to this body.
pub unsafe fn da_en_remocon_cannon_setup_guide(actor: usize, player: u32) {
    let target = call1(FN_8005F900, player) as usize;
    let mut rate = read_f32(crate::platform::rel(W152_F32_80B313A0));

    if target != 0 {
        match platform::read_u32(target + 0x14D4) {
            1 => rate = read_f32(crate::platform::rel(W152_F32_80B3139C)),
            2 => rate = read_f32(crate::platform::rel(W152_F32_80B313A4)),
            3 => rate = read_f32(crate::platform::rel(W152_F32_80B313A8)),
            _ => {}
        }
        call3(FN_80166F40, (actor + 0x80) as u32, 1, 0);
        call3_f64(
            FN_80169F80,
            read_f32(crate::platform::rel(W152_F32_80B313A0)) as f64,
            (actor + 4) as u32,
            (actor + 0x80) as u32,
        );
        call3_f64(FN_80166EF0, rate as f64, (actor + 0x80) as u32, 0);
        call3_f64(
            FN_80166F10,
            read_f32(crate::platform::rel(W152_F32_80B313A0)) as f64,
            (actor + 0x80) as u32,
            0,
        );
    }

    let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, actor as u32, crate::platform::rel(W152_STR_80B62BC4) as u32)]);
    call4(
        FN_801651F0,
        (actor + 0x44) as u32,
        (actor + 4) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(W152_F32_80B3139C)) as f64,
        (actor + 0x44) as u32,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(W152_F32_80B313A0)) as f64,
        (actor + 4) as u32,
        (actor + 0x44) as u32,
    );
}

// --- 136b.8 `0x80AF3570` cannon guide world position -------------------------

/// Builds the cannon guide's world position from the guide angle.
///
/// The `+0x7A4` halfword is widened as an unsigned turn (`(f32)(u16)`, `GQR3`),
/// scaled by `1/256`, and both trig helpers are applied to the same turns. The
/// guide origin `+0x798/+0x79C/+0x7A0` becomes `out`: x takes
/// `origin.x + 32.0 * sin`, y takes `origin.y + 32.0 * cos`, and z copies the
/// origin unchanged. The export's `unaff_GQR3`/`ldexpf` blocks are cosmetic.
///
/// # Original
/// - Ghidra: `FUN_80af3570` at `0x80AF3570` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3570_FUN_80af3570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: writable three-float destination.
/// - `src`: the cannon guide; `+0x798`/`+0x79C`/`+0x7A0` the origin and
///   `+0x7A4` the angle in turns.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must be writable and `src` must cover `+0x7A8`.
///
/// # Confidence
/// high - both `qr3` widens, the `32.0` radius and the three stores are
/// literal; the trig helpers are already translated.
pub unsafe fn da_en_remocon_cannon_calc_tilt_pos(out: usize, src: usize) {
    let turns = platform::read_u16(src + 0x7A4) as f32 * read_f32(crate::platform::rel(W154_F32_80B313D4));
    let sine = w141_sin16(turns);
    let cosine = w141_cos16(turns);
    let radius = read_f32(crate::platform::rel(W154_F32_80B313B0));

    // observed: the stores run `+8`, `+0`, `+4`.
    write_f32(out + 8, read_f32(src + 0x7A0));
    write_f32(out, read_f32(src + 0x798) + radius * sine);
    write_f32(out + 4, read_f32(src + 0x79C) + radius * cosine);
}

// --- 136c.5 `0x80AF42C0` cannon-sweep tail helper ----------------------------

/// Sweeps the guide angle back to zero and retires to `0x80B779F0`.
///
/// The `+0x544` owner step runs, then [`W154_FN_80AF3840`] steps `+0x7A4`
/// toward `0` by `0x400` and reports arrival. Only when it arrives **and** the
/// `+0x8C4` controller answers non-zero does the actor switch to
/// `0x80B779F0` and clear the `+0xB50` byte.
///
/// # Original
/// - Ghidra: `FUN_80af42c0` at `0x80AF42C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af42c0_FUN_80af42c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the pointer-cannon actor; `+0x544` the animation owner, `+0x7A4`
///   the guide angle, `+0x8C4` the controller.
///
/// # Side effects
/// Advances `+0x7A4`, may dispatch one BSS state object and clears `+0xB50`.
///
/// # Safety
/// The owner vtable and the controller must be live.
///
/// # Confidence
/// medium - the two conditions and the two stores are literal; `0x80AF3840`
/// has no export row and is decoded as the 16-byte `0x8015F4F0` tail thunk
/// (`extsh r4` / `li r5,0x400` / `+0x7A4`).
pub unsafe fn da_en_remocon_cannon_execute_state_fire_end(this: usize) {
    let owner = crate::game::layouts::DaEnRemoconCannon::at(this as usize).unk_544() as usize;
    call1(platform::read_u32(owner + 0x1C) as usize, (this + 0x544) as u32);

    let arrived = call2(crate::platform::rel(W154_FN_80AF3840), this as u32, 0);
    if arrived != 0 && call1(FN_80169020, (this + 0x8C4) as u32) != 0 {
        w130_state_call(this, crate::platform::rel(W154_STATE_80B779F0));
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_b50(0);
    }
}

// --- 137c.2 `0x80AF3850` burst-cannon steer-target snap ---------------------

/// Snaps the burst cannon's guide angle to the nearest multiple of `800`.
///
/// The angle comes from [`fn_80af38b0`] (clamped to `-13500..=13500`) and is
/// first biased by `+400` for a non-negative value or `-400` for a negative
/// one; the biased value is then divided by `800` with the compiler's
/// `0x51EB851F` reciprocal-multiply sequence, which truncates toward zero, and
/// multiplied back. The result is a `s16` angle: `-1200 -> -1600`,
/// `-1199 -> -800`, `399 -> 0`, `400 -> 800`, `13500 -> 13600`.
///
/// # Original
/// - Ghidra: `FUN_80af3850` at `0x80AF3850` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3850_FUN_80af3850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x778` is the controller-id ring read by
///   [`fn_80af38b0`].
///
/// # Returns
/// The steer target as a sign-extended `s16` angle in the same units as
/// `+0x7A4`: a multiple of `800`.
///
/// # Side effects
/// None. The call to [`fn_80af38b0`] only reads the actor and its controller
/// record.
///
/// # Safety
/// `this` and the `+0x778` slot must be live.
///
/// # Confidence
/// high - the bias, the reciprocal multiply, the sign fix and the final `extsh`
/// are literal, and the only callee is translated ([`fn_80af38b0`]).
pub unsafe fn fn_80af3850(this: usize) -> i32 {
    // observed: `bl 0x80AF38B0` then `extsh r0,r0` on the `r3` result.
    let value = (platform::in_frame(crate::platform::rel(0x80AF_38B0u32), || fn_80af38b0(this)) as u16) as i16;
    // observed: `addi r0,r3,-400` / `addi r0,r3,400` with `blt` between them.
    let biased = if value < 0 {
        value.wrapping_sub(400)
    } else {
        value.wrapping_add(400)
    };
    // observed: `mulhw` with `0x51EB851F`, `srawi 8`, plus one for a negative
    // quotient - that is exactly a truncating divide by 800.
    let quotient = (biased as i32) / 800;
    // observed: `mulli r0,r0,800` then `extsh r3,r0`.
    ((quotient * 800) as u16 as i16) as i32
}

// --- 137f.2 `0x80AF3840` guide-angle step thunk -----------------------------

/// Steps the `+0x7A4` guide angle toward an incoming halfword and returns the
/// step helper's verdict.
///
/// `r4` is sign-extended from its low half with `extsh`, `r5` is the literal
/// `400` (the step bound) and `r3` is the address of the angle, then
/// the 16-byte body tail-branches to `0x8015F4F0`.
///
/// # Original
/// - Ghidra: `FUN_80af3840` at `0x80AF3840` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3840_FUN_80af3840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7A4` is the current guide angle (`s16`).
/// - `angle`: the target angle; only the low 16 bits are used and they are
///   sign-extended.
///
/// # Returns
/// The helper's `r3` verdict.
///
/// # Safety
/// `this + 0x7A4` must be a valid `s16` angle word.
///
/// # Confidence
/// medium - the four instructions are literal; the callee's argument roles are
/// inferred from the `(s16*, s16, size)` shape and its callers.
pub unsafe fn da_en_remocon_cannon_undef_80a964e0(this: usize, angle: i32) -> u32 {
    // observed: `extsh r4,r4` / `li r5,400` / `addi r3,r3,0x7A4`.
    let halfword = (angle as u16) as i16;
    call3(
        FN_8015F4F0,
        (this + 0x7A4) as u32,
        (halfword as i32) as u32,
        400,
    )
}


/// `obj_tobira` registration/dispose callback.
///
/// Re-initialises the descriptor name through `0x8015F800` and, for a positive
/// mode, hands the descriptor to `0x802B9280` for retirement.
///
/// # Original
/// - Ghidra: `FUN_80af4bf0` at `0x80AF4BF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4bf0_FUN_80af4bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, the comma-operator order and both calls are literal.
pub unsafe fn fn_80af4bf0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Deleting-destructor forwarder of the `obj_tobira` block.
///
/// # Original
/// - Ghidra: `FUN_80af4d10` at `0x80AF4D10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4d10_FUN_80af4d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80af4d10(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the `obj_tobira` deleting-destructor forwarder.
///
/// # Original
/// - Ghidra: `FUN_80af4d40` at `0x80AF4D40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4d40_FUN_80af4d40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80af4d40(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// `Wm_en_burst_m` constructor: allocates `0xB60` bytes and initialises the
/// model, animation and two `0x128`-byte sub-objects.
///
/// # Original
/// - Ghidra: `FUN_80af20f0` at `0x80AF20F0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af20f0_FUN_80af20f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the unused `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The image ends `mr r3,r27` /
///   `bl _restgpr_26`, so the `this` the old `call1` passed to the helper is the
///   return value.
///
/// # Returns
/// The newly allocated actor, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates one actor, writes its class vtable at `+0x60`, four embedded
/// holders and the two-element container at `+0x8FC`.
///
/// # Safety
/// Requires the `main.dol` allocator and the REL data section to be mapped.
///
/// # Confidence
/// high - every allocation, initialiser and vtable store is literal.
pub unsafe fn da_en_remocon_cannon_c_class_init() -> usize {
    let this = call1(FN_801628C0, 0xB60) as usize;
    if this != 0 {
        call1(FN_80094E80, this as u32);
        platform::write_u32(this + crate::game::layouts::DaEnRemoconCannon::OFFSET_VPTR, crate::platform::rel(BURST_VT_CLASS));
        call1(FN_80069020, (this + 0x524) as u32);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_540(0);
        call1(FN_80169CD0, (this + 0x544) as u32);
        platform::write_u32(this + 0x584, BURST_ANIM_VT_TEMP);
        platform::write_u32(this + 0x588, 0);
        platform::write_u32(this + 0x58C, 0);
        call1(FN_8016A5E0, (this + 0x590) as u32);
        platform::write_u32(this + 0x584, BURST_ANIM_VT_HOLDER);
        platform::write_u32(this + 0x5AC, 0);
        call1(FN_8007F7A0, (this + 0x5B0) as u32);
        call1(FN_8007F7A0, (this + 0x694) as u32);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_7a4(0);
        platform::write_u32(this + 0x7BC, 0);
        call1(FN_80169CD0, (this + 0x7C0) as u32);
        call1(FN_80168D10, (this + 0x800) as u32);
        platform::write_u32(this + 0x800, crate::platform::rel(BURST_VT_SUB));
        platform::write_u32(this + 0x838, 0);
        platform::write_u32(this + 0x83C, BURST_ANIM_VT_TEMP);
        platform::write_u32(this + 0x840, 0);
        platform::write_u32(this + 0x844, 0);
        call1(FN_8016A5E0, (this + 0x848) as u32);
        platform::write_u32(this + 0x83C, BURST_ANIM_VT_SECOND);
        platform::write_u32(this + 0x864, 0);
        platform::write_u32(this + 0x88C, crate::platform::rel(BURST_VT_CALLBACK));
        platform::write_u32(this + 0x890, this as u32);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_unk_894(0);
        platform::write_u32(this + 0x898, BURST_ANIM_VT_TEMP);
        platform::write_u32(this + 0x89C, 0);
        platform::write_u32(this + 0x8A0, 0);
        call1(FN_8016A5E0, (this + 0x8A4) as u32);
        platform::write_u32(this + 0x898, BURST_ANIM_VT_SECOND);
        platform::write_u32(this + 0x8C0, 0);
        call1(FN_80168D10, (this + 0x8C4) as u32);
        platform::write_u32(this + 0x8C4, crate::platform::rel(BURST_VT_SUB));
        call5(
            FN_802DC9A0,
            (this + 0x8FC) as u32,
            crate::platform::rel(BURST_FN_80AF2290) as u32,
            crate::platform::rel(0x80A0_5DF0),
            0x128,
            2,
        );
    }
    this
}

/// Constructor of the `0x128`-byte sub-object stored at `+0x8FC`.
///
/// # Original
/// - Ghidra: `FUN_80af2290` at `0x80AF2290` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2290_FUN_80af2290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - uninitialised `0x128`-byte sub-object.
///
/// # Returns
/// `this`, so the container constructor can chain it.
///
/// # Side effects
/// Installs vtable `0x80329958` at `+0x00` and clears `+0x114..+0x124`.
///
/// # Safety
/// `this` must be writable for `0x128` bytes.
///
/// # Confidence
/// high - the vtable store and the six constant stores are literal.
pub unsafe fn fn_80af2290(this: usize) -> usize {
    // observed 0x80AF2290: the export prints `func_0x802d7aa0()`, but `r3`
    // still holds `this`, which `0x802D7AA0` initialises as its object.
    call1(FN_802D7AA0, this as u32);
    platform::write_u32(this, BURST_SUB_VT);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(0));
    platform::write_u8(this + 0x11C, 0);
    platform::write_u8(this + 0x11D, 0);
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(0);
    platform::write_u32(this + 0x124, 0);
    this
}

/// Initialises the cannon sub-object at `+0x7BC` (model, guide node and two
/// clip params).
///
/// # Original
/// - Ghidra: `FUN_80af22f0` at `0x80AF22F0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af22f0_FUN_80af22f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - cannon sub-object; model pointer lands at `+0x00`.
/// * `holder` - parent model holder passed to the binders.
///
/// # Side effects
/// Loads `g3d/MG_remo_cannon.brres`, binds the `MG_remo_cannon_guide` node and
/// the `guide_wait` clip, and writes `1.0f` at `+0xC0..+0xC8`.
///
/// # Safety
/// `this` and `holder` must be valid mapped objects.
///
/// # Confidence
/// medium - the calls and stores are literal; the role of the `+0xC0` triple
/// is inferred to be an animation blend triple.
pub unsafe fn fn_80af22f0(this: usize, holder: usize) {
    let resource = call3(
        FN_800DF180,
        platform::read_u32(BURST_DAT_8042A038).wrapping_add(4),
        crate::platform::rel(BURST_NAME_MODEL),
        crate::platform::rel(BURST_MODEL_RESOURCE),
    );
    platform::write_u32(this, resource);
    let guide = call2(FN_80239E30, this as u32, crate::platform::rel(BURST_NAME_GUIDE));
    let mut guide_word = crate::platform::GuestLocal::new( [guide]);
    call6(
        FN_80169D90,
        (this + 4) as u32,
        guide_word.as_mut_ptr() as u32,
        holder as u32,
        0x23,
        1,
        0,
    );
    let mut clip = call2(FN_8023A0B0, this as u32, crate::platform::rel(BURST_NAME_GUIDE_WAIT));
    let mut clip_pair = crate::platform::GuestLocal::new( [guide, clip]);
    call5(
        FN_801650D0,
        (this + 0x44) as u32,
        clip_pair.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr().add(1) as u32,
        holder as u32,
        0,
    );
    let node = call2(FN_8023A200, this as u32, crate::platform::rel(BURST_NAME_GUIDE));
    platform::write_u32(this + 0x7C, node);
    let mut node_pair = crate::platform::GuestLocal::new( [guide, node]);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80166830,
        (this + 0x80) as u32,
        node_pair.as_mut_ptr() as u32,
        node_word.as_mut_ptr() as u32,
        holder as u32,
        0,
        1,
    );
    let one = read_f32(crate::platform::rel(0x80B3_139C));
    crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_z(one);
    crate::game::layouts::DBaseActor::at(this as usize).pos_change().set_x(one);
    crate::game::layouts::DBaseActor::at(this as usize).pos_change().set_y(one);
}

/// Samples the `mark` node of the cannon model into an output vector.
///
/// # Original
/// - Ghidra: `FUN_80af45b0` at `0x80AF45B0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af45b0_FUN_80af45b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` - twelve-byte output vector.
/// * `actor` - Actor; model holder at `+0x544`.
///
/// # Side effects
/// Writes `out`; looks up the `mark` node and uses its `+0xC` index.
///
/// # Safety
/// `out` must be writable and the model holder live.
///
/// # Confidence
/// medium - the call chain is literal; the `+0xC` field is used as the node
/// index, which is the only reading consistent with the following sample call.
pub unsafe fn fn_80af45b0(out: usize, actor: usize) {
    let mut holder = crate::platform::GuestLocal::new( call1(FN_80168400, (actor + 0x544) as u32));
    let node = call2(
        BURST_FN_8023B200,
        ((holder.as_mut_ptr() as *mut u32)) as u32,
        crate::platform::rel(BURST_NAME_MARK),
    ) as usize;
    let index = if node == 0 {
        0
    } else {
        platform::read_u32(node + 0xC)
    };
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 13]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        index,
        matrix.as_mut_ptr() as u32,
    );
    call2(FN_8016F130, matrix.as_mut_ptr() as u32, out as u32);
}
