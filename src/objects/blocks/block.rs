//! `daEnBlock_c`: 22 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a1cb70};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor, DEn};
use crate::game::layouts::{DaEnBlock, DaEnBlockMain, FBase};
use crate::game::layouts::{DaEnBlockBase};


/// Sends the `0x3C` message for the given player slot at the actor position.
///
/// The flag word of the message is `(slot << 16) | (word at +0x04)`, with the
/// two colour bits `0x0003_0000` cleared.
///
/// # Original
/// - Ghidra: `FUN_80a1cb70` at `0x80A1CB70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cb70_FUN_80a1cb70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
/// - `slot`: player index packed into the upper half of the flag word.
///
/// # Returns
/// The constant `0`, as the caller tests it.
///
/// # Side effects
/// One `0x80064610` message send.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the mask, the shift and the three position words are literal.
pub unsafe fn spawn_player_block_actor_80a1cb70(this: usize, slot: i32) -> u32 {
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let flags = ((slot as u32) << 16) | (FBase::at(this).params() & 0xFFFC_FFFF);
    call5(
        FN_80064610,
        0x3C,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    0
}

/// Spawns the `Wm_en_burst_s` impact, plays `0x296` and sends the `0x1F1`
/// message, all offset by the `+0x824` variant index.
///
/// The variant index is `+0x824 - 2`, clamped by writing `1` back into `+0x824`
/// when it would go negative; the two `0x80B2B650`/`0x80B2B658` tables are read
/// with that index either way.
///
/// # Original
/// - Ghidra: `FUN_80a1cbd0` at `0x80A1CBD0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cbd0_FUN_80a1cbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0x824`, one effect spawn, one sound and one message.
///
/// # Safety
/// `this` must be live and the effect/sound systems initialised.
///
/// # Confidence
/// medium - every call and table is literal; the role of the two Z words
/// (`0x80B2B660` and `0x80B2B664`) is inferred from their use as the z component
/// of the two consecutive records.
pub unsafe fn spawn_brick_impact_80a1cbd0(this: usize) {
    let raw = DaEnBlock::at(this).variant_index().wrapping_sub(2);
    if (raw as i8) < 0 {
        DaEnBlock::at(this).set_variant_index(1);
    }
    let index = raw as usize * 4;

    let mut effect = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B650) + index)).to_bits(),
        platform::read_u32(crate::platform::rel(EN116_DAT_80B2B660)),
    ]);
    call5(
        FN_8016C890,
        crate::platform::rel(EN116_STR_80B383B0) as u32,
        0,
        effect.as_mut_ptr() as u32,
        0,
        0,
    );

    // observed: `r1 + 0x1C`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B658) + index)).to_bits(),
        platform::read_u32(crate::platform::rel(EN116_DAT_80B2B664)),
    ]);
    let mut packed = crate::platform::GuestLocal::new( [0u32; 4]);
    call2(FN_8006A4B0, packed.as_mut_ptr() as u32, position.as_mut_ptr() as u32);
    call4(
        FN_80198C30,
        platform::read_u32(DAT_80429D60),
        0x296,
        packed.as_ptr() as u32,
        0,
    );
    call5(
        FN_80064610,
        0x1F1,
        0x1000_0000,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Drains one step of the `+0x80C` hit counter: sends one `0x191` message per
/// call and hands a non-zero reply to `0x80A40F30`.
///
/// # Original
/// - Ghidra: `FUN_80a1cce0` at `0x80A1CCE0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cce0_FUN_80a1cce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; the stored position begins at `+0x7E0`.
///
/// # Side effects
/// Decrements `+0x80C` and sends one message with flags `((count-1) << 4) | 7`.
///
/// # Safety
/// `this` must be live and `0x80064610`/`0x80A40F30` callable.
///
/// # Confidence
/// high - the counter, the flag packing, the position words and the two calls
/// are literal.
pub unsafe fn spawn_pending_block_actor_80a1cce0(this: usize) {
    let count = DaEnBlock::at(this).pending_messages();
    if count != 0 {
        // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame(8, [
            DaEnBlock::at(this).message_position().x().to_bits(),
            DaEnBlock::at(this).message_position().y().to_bits(),
            DaEnBlock::at(this).message_position().z().to_bits(),
        ]);
        let hit = call5(
            FN_80064610,
            0x191,
            ((count.wrapping_sub(1) as u32) * 0x10) | 7,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
        if hit != 0 {
            call2(crate::platform::rel(EN116_FN_80A40F30), hit, ActUnk80a1cb70::at(this).unk_0());
        }
        DaEnBlock::at(this).set_pending_messages(count.wrapping_sub(1));
    }
}

/// Enters the shared "grabbed" handler once when the actor sits in state `2`
/// with no pending hit and no global grab in progress.
///
/// # Original
/// - Ghidra: `FUN_80a1cd70` at `0x80A1CD70` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cd70_FUN_80a1cd70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Calls `0x80A1C8F0(this, 0)` once and latches `+0x822`.
///
/// # Safety
/// `this` must be live; the callee is the mutex-guarded handler that is not
/// translated in this pass.
///
/// # Confidence
/// high - the five guard terms, the call and the latch are literal.
pub unsafe fn create_block_items_once_80a1cd70(this: usize) {
    if DaEnBlock::at(this).state() as u32 == 2
        && DaEnBlock::at(this).pending_messages() == 0
        && DaEnBlock::at(this).handler_latch() == 0
        && platform::read_u32(EN116_DAT_80429CA0) != 1
        && DaEnBlockMain::at(this).unk_660() == 0
    {
        call2(crate::platform::rel(EN116_FN_80A1C8F0), this as u32, 0);
        DaEnBlock::at(this).set_handler_latch(1);
    }
}

/// Sends the `0xB0` message at a Y offset chosen from the `+0x824` variant.
///
/// The variant index is `+0x824 - 2`, forced to `1` when the signed difference
/// is negative; the `0x80B2B670` table is indexed with it.
///
/// # Original
/// - Ghidra: `FUN_80a1cdf0` at `0x80A1CDF0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cdf0_FUN_80a1cdf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One `0x80064610` message send with flag word `0`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the table, the clamp and the call are literal; the meaning of the
/// `0xB0` message id is not established.
pub unsafe fn spawn_variant_actor_80a1cdf0(this: usize) {
    let raw = DaEnBlock::at(this).variant_index().wrapping_sub(2);
    let index = if (raw as i8) < 0 { 1 } else { raw as u32 };
    // observed: `r1 + 0x14`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x14, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B670) + index as usize * 4)).to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    call5(FN_80064610, 0xB0, 0, position.as_mut_ptr() as u32, 0, 0);
}

/// Sends the `0x3C` message at the actor position offset by the `+0x348` side
/// byte, with the `0x0400_0000` flag raised.
///
/// # Original
/// - Ghidra: `FUN_80a1cea0` at `0x80A1CEA0` (136 bytes)
/// - Symbol: `daEnBlock_c::create_sub_item()`
/// - Extent: `0x80A1CEA0..0x80A1CF28` (136 bytes), closing `blr` at `0x80A1CF24`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cea0_FUN_80a1cea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One `0x80064610` message send.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the two table reads, the mask and the flag word are literal.
pub unsafe fn create_sub_item(this: usize) {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::En116Dat80b2b678Record::at(crate::platform::rel(EN116_DAT_80B2B678)).entry(side)).to_bits(),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B680))).to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let flags = (FBase::at(this).params() & 0x80FF_FF7F) | 0x0400_0000;
    call5(
        FN_80064610,
        0x3C,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Sends the `0x191` message at the actor position offset by the `+0x348` side
/// byte, with the side byte packed into the flag word.
///
/// # Original
/// - Ghidra: `FUN_80a1cf30` at `0x80A1CF30` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cf30_FUN_80a1cf30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One `0x80064610` message send with flags `(side << 16) | 10`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table read, the shift and the constant `10` are literal.
pub unsafe fn spawn_side_actor_80a1cf30(this: usize) {
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        (crate::game::layouts::DBaseActor::at(this as usize).pos().x() + crate::game::layouts::En116Dat80b2b688Record::at(crate::platform::rel(EN116_DAT_80B2B688)).entry(side)).to_bits(),
        (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B680))).to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    call5(
        FN_80064610,
        0x191,
        ((side as u32) << 16) | 10,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

/// Predicate: true when the actor is in variant `1` of state `4`.
///
/// # Original
/// - Ghidra: `FUN_80a1cfb0` at `0x80A1CFB0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cfb0_FUN_80a1cfb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `1` when `+0x804 == 1` and `+0x800 == 4`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the two compared words are the whole body.
pub unsafe fn check_variant_state_80a1cfb0(this: usize) -> u32 {
    if DaEnBlock::at(this).variant() as u32 == 1 && DaEnBlock::at(this).state() as u32 == 4 {
        1
    } else {
        0
    }
}

/// Sends the `0x80077860` stage message whose id is chosen from the `+0x800`
/// state and the `+0x804` variant.
///
/// The selector starts at `+0x804`; variant `1` promotes state `4` to state
/// `0xF` (id `6`), state `2` to `0xF` (id `0`), any other state to id `0`, and
/// every state to id `0` while `+0x7FC` is set or `+0x804` is `8`.
///
/// # Original
/// - Ghidra: `FUN_80a1cfe0` at `0x80A1CFE0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1cfe0_FUN_80a1cfe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// May write `+0x800` and sends one `0x80077860` message.
///
/// # Safety
/// `this` must be live and the stage message system initialised.
///
/// # Confidence
/// medium - the selector, the two state promotions and the masked position are
/// literal; the meaning of the `0x80B2B690` ids is inferred from their use as
/// the message argument.
pub unsafe fn set_block_tile_80a1cfe0(this: usize) {
    let mut selector = DaEnBlock::at(this).variant();
    if selector == 1 {
        if DaEnBlock::at(this).state() as u32 == 0xF {
            let controller = call2(EN116_FN_800D87B0, platform::read_u32(DAT_8042A000), 0);
            if DaEnBlock::at(this).unk_820() as u32 != controller
                && call2(EN116_FN_800D87B0, platform::read_u32(DAT_8042A000), 0) == 0
            {
                selector = 7;
            }
        }
        let state = DaEnBlock::at(this).state();
        if state == 4 {
            DaEnBlock::at(this).set_state(0xF);
            selector = 6;
        } else if state == 2 {
            DaEnBlock::at(this).set_state(0xF);
            selector = 0;
        } else if state != 0xF {
            selector = 0;
        }
        if DaEnBlock::at(this).suppress_stage_msg() != 0 {
            selector = 0;
        }
    }
    if DaEnBlock::at(this).variant() as u32 == 8 {
        selector = 0;
    }
    let x = (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - read_f32(crate::platform::rel(EN116_DAT_80B2B614))) as i32 as u32;
    let y = -(read_f32(crate::platform::rel(EN116_DAT_80B2B618)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y()) as i32 as u32;
    call5(
        FN_80077860,
        platform::read_u32(DAT_80429DD0),
        x & 0xFFFF,
        y & 0xFFFF,
        0,
        // `lhzx`: a table of halfwords.
        crate::game::layouts::En116Dat80b2b690Record::at(crate::platform::rel(EN116_DAT_80B2B690)).entry(selector as usize) as u32,
    );
}

/// Per-frame dispatcher over the `+0x800` state word.
///
/// States `2` and `3` do nothing but suppress the shared handler; `5`, `0xA`,
/// `0xC`, `0xD`, `0x18` and `0x1E` each run their own step; every other state
/// (and every case that reports "not handled") falls into `0x80A1C8F0(this, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80a1d130` at `0x80A1D130` (508 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d130_FUN_80a1d130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One branch of the per-state chain. In state `5` the `0x238` sound plays only when
/// `+0x81C` is non-zero or the variant index (`+0x824`) is `2`.
///
/// # Safety
/// `this` must be live and every called interface valid.
///
/// # Confidence
/// medium - the switch, the guards and the state ids are literal, but the
/// export prints the arguments of `0x80A1CBD0`, `0x80A1CDF0` and `0x80022390`
/// without the receiver, so `this` is supplied from `r3`.
pub unsafe fn dispatch_block_state_80a1d130(this: usize) {
    let state = DaEnBlock::at(this).state() as u32;
    if state == 0xF {
        return;
    }
    let mut handled = false;
    match state {
        2 | 3 => handled = true,
        5 => {
            handled = true;
            // observed: `r1 + 0x10`, which 0x800667B0/0x80066740 hand to
            // 0x80064610; it keeps the address in `0x80429D98`.
            let mut position = crate::platform::GuestLocal::at_frame(0x10, [
                crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
            ]);
            if DaEnBlock::at(this).unk_81c() == 0 && DaEnBlock::at(this).variant_index() != 2 {
                position[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - read_f32(crate::platform::rel(EN116_DAT_80B2B614))).to_bits();
                call4(
                    EN116_FN_800667B0,
                    platform::read_u32(DAT_80429D40),
                    position.as_mut_ptr() as u32,
                    5,
                    0,
                );
            } else {
                position[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(EN116_DAT_80B2B618))).to_bits();
                call4(
                    EN116_FN_80066740,
                    platform::read_u32(DAT_80429D40),
                    position.as_mut_ptr() as u32,
                    5,
                    0,
                );
                let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
                call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
                call4(
                    FN_80198C30,
                    platform::read_u32(DAT_80429D60),
                    0x238,
                    point.as_ptr() as u32,
                    0,
                );
            }
        }
        0xA => {
            handled = true;
            call3(
                EN116_FN_80021A20,
                this as u32,
                0,
                DaEnBlock::at(this).variant_index() as u32,
            );
        }
        0xC => {
            handled = true;
            let side = (FBase::at(this).params() >> 0x12) & 3;
            if call1(EN116_FN_80022390, this as u32) == 0
                || DaEnBlock::at(this).variant() as u32 == 1
            {
                call2(EN116_FN_80021BD0, this as u32, side);
            } else {
                call2(EN116_FN_80021C80, this as u32, side);
            }
        }
        0xD => {
            handled = true;
            // inferred: the export drops the receiver of 0x80A1CBD0; r3 holds `this`.
            call1(crate::platform::rel(EN116_FN_80A1CBD0), this as u32);
        }
        0x18 => {
            handled = true;
            let side = (FBase::at(this).params() >> 0x12) & 3;
            if call1(EN116_FN_80022390, this as u32) == 0
                || DaEnBlock::at(this).variant() as u32 == 1
            {
                call2(EN116_FN_80021EA0, this as u32, side);
            } else {
                call2(EN116_FN_80021F50, this as u32, side);
            }
        }
        0x1E => {
            handled = true;
            // inferred: the export drops the receiver of 0x80A1CDF0; r3 holds `this`.
            call1(crate::platform::rel(EN116_FN_80A1CDF0), this as u32);
        }
        _ => {}
    }
    if !handled {
        call2(crate::platform::rel(EN116_FN_80A1C8F0), this as u32, 1);
    }
}

/// Per-frame wrapper: sends the stage message, then runs the state dispatcher.
///
/// # Original
/// - Ghidra: `FUN_80a1d330` at `0x80A1D330` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d330_FUN_80a1d330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One `0x80077860` message plus one state step.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the export prints `FUN_80a1cfe0()` without an argument; `r3` still
/// holds `this`, which is what the callee reads.
pub unsafe fn call_80a1cfe0_and_dispatch_block_state_80a1d330(this: usize) {
    // inferred: the export drops the argument of FUN_80a1cfe0; r3 holds `this`.
    call1(crate::platform::rel(EN116_FN_80A1CFE0), this as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A1_D130u32), || dispatch_block_state_80a1d130(this));
}

/// Per-frame wrapper: sends the stage message, then runs the shared base step.
///
/// # Original
/// - Ghidra: `FUN_80a1d4f0` at `0x80A1D4F0` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d4f0_FUN_80a1d4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One `0x80077860` message and `0x80162510`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the export prints `FUN_80a1cfe0()` without an argument; `r3` still
/// holds `this`, which is what the callee reads.
pub unsafe fn call_80a1cfe0_and_delete_request_80a1d4f0(this: usize) {
    // inferred: the export drops the argument of FUN_80a1cfe0; r3 holds `this`.
    call1(crate::platform::rel(EN116_FN_80A1CFE0), this as u32);
    call1(FN_80162510, this as u32);
}

/// Re-seeds the swing state: snapshots the current Y, lifts the `+0x7EC`
/// anchor by the `+0x348` side offset, clears the `+0x818`/`+0x81A` angles and
/// runs the angle-to-position step.
///
/// # Original
/// - Ghidra: `FUN_80a1d600` at `0x80A1D600` (116 bytes)
/// - Symbol: `daEnBlock_c::initializeState_EggMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d600_FUN_80a1d600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0x7F0`, `+0x818`, `+0x81A`, `+0x7EC`, `+0x81E`, `+0x67F` and
/// `+0x814`, then calls `0x80A1D530`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - every store is literal; the callee `0x80A1D530` is the GQR step
/// that is not translated in this pass, so it is called by address.
pub unsafe fn initialize_state_egg_move(this: usize) {
    DaEnBlock::at(this).set_base_y(crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let lift = crate::game::layouts::En116Dat80b2b6b0Record::at(crate::platform::rel(EN116_DAT_80B2B6B0)).entry(side);
    DaEnBlock::at(this).set_working_angle(0);
    DaEnBlock::at(this).set_swing_angle(0);
    DaEnBlock::at(this).set_base_x(crate::game::layouts::DBaseActor::at(this as usize).pos().x() + lift);
    DaEnBlock::at(this).set_swing_phase(0);
    // inferred: the export prints FUN_80a1d530() without an argument.
    call1(crate::platform::rel(EN116_FN_80A1D530), this as u32);
    DaEnBlockMain::at(this).set_head_hit(0);
    DaEnBlock::at(this).set_peak_fired(0);
}

/// Advances the `+0x81A` swing angle by `0x300` per frame, flips direction at
/// `0x1800`, fires the thumbnail message once at `0x1000` and re-runs the
/// angle-to-position step.
///
/// # Original
/// - Ghidra: `FUN_80a1d690` at `0x80A1D690` (212 bytes)
/// - Symbol: `daEnBlock_c::executeState_EggMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d690_FUN_80a1d690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes `+0x81A`, `+0x814`, `+0x81E`, may call [`create_sub_item`] or
/// [`spawn_side_actor_80a1cf30`], and always calls `0x80A1D530`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the two thresholds and the `0x300` step are literal; the export
/// prints `FUN_80a1c7a0()` without an argument, so the receiver comes from
/// `r3`.
pub unsafe fn execute_state_egg_move(this: usize) {
    // inferred: the export drops the argument of FUN_80a1c7a0; r3 holds `this`.
    call1(crate::platform::rel(EN116_FN_80A1C7A0), this as u32);
    if DaEnBlock::at(this).swing_phase() == 0 {
        let angle = DaEnBlock::at(this).swing_angle() as i32 + 0x300;
        DaEnBlock::at(this).set_swing_angle((angle as u16) as i16);
        if angle > 0xFFF && DaEnBlock::at(this).peak_fired() == 0 {
            DaEnBlock::at(this).set_peak_fired(1);
            if DaEnBlock::at(this).state() as u32 == 0 {
                crate::platform::in_frame(crate::platform::rel(0x80A1_CEA0u32), || create_sub_item(this));
            } else {
                crate::platform::in_frame(crate::platform::rel(0x80A1_CF30u32), || spawn_side_actor_80a1cf30(this));
            }
        }
        if DaEnBlock::at(this).swing_angle() as i32 > 0x17FF {
            DaEnBlock::at(this).set_swing_angle(0x1800);
            DaEnBlock::at(this).set_swing_phase(DaEnBlock::at(this).swing_phase() + 1);
        }
    } else {
        let angle = DaEnBlock::at(this).swing_angle() as i32 - 0x300;
        DaEnBlock::at(this).set_swing_angle((angle as u16) as i16);
        if angle < 0 {
            DaEnBlock::at(this).set_swing_angle(0);
            call1(FN_80162510, this as u32);
        }
    }
    // inferred: the export prints FUN_80a1d530() without an argument.
    call1(crate::platform::rel(EN116_FN_80A1D530), this as u32);
}

// --- 125l. `0x80A1D530` mirrored 32-unit offset ------------------------------

/// Offsets the actor 32 units from its cached base point with a mirrored angle.
///
/// On side 0 the working angle is `-0x8000 - src` (a half-turn mirror) and the
/// published `+0x816` keeps `src`; on the other side the working angle is `src`
/// and `+0x816` is `-src`. Only the working angle `+0x818` feeds the trig pair,
/// and the result is added to the cached base `+0x7EC/+0x7F0`.
///
/// # Original
/// - Ghidra: `FUN_80a1d530` at `0x80A1D530` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d530_FUN_80a1d530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x81A` the source angle, `+0x348` the side byte,
///   `+0x7EC/0x7F0` the base point.
///
/// # Side effects
/// Writes `+0x816`, `+0x818` and the position `+0x0AC/0x0B0`.
///
/// # Safety
/// None beyond `this`: the base point is read, never recomputed here.
///
/// # Confidence
/// high - the `-0x8000 - src` / `-src` split and the `32.0` radius are literal
/// in the export.
pub unsafe fn offset_block_from_base_80a1d530(this: usize) {
    let source = DaEnBlock::at(this).swing_angle();
    let working;
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        DaEnBlock::at(this).set_mirror_angle(source as u16);
        // observed: `subfic r0,r0,-32768` is an exact `s16` half-turn mirror.
        working = (-0x8000i32 - source as i32) as i16;
        DaEnBlock::at(this).set_working_angle(working as u16);
    } else {
        working = source;
        DaEnBlock::at(this).set_working_angle(working as u16);
        DaEnBlock::at(this).set_mirror_angle(source.wrapping_neg() as u16);
    }

    let angle = (working as u16) as f32 * read_f32(crate::platform::rel(W143_F32_80B2B6A4));
    let radius = read_f32(crate::platform::rel(W143_F32_80B2B6A8));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(DaEnBlock::at(this).base_x() + radius * w141_cos16(angle));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(DaEnBlock::at(this).base_y() + radius * w141_sin16(angle));
}

// --- 129b.6 `0x80A1C8F0` player-attack collision dispatcher -----------------

/// Emits the actor's player-attack hits for the current frame.
///
/// The `+0x648` latch is consumed once per frame. State `0x15` with the
/// "real attack" flag can be filtered through `0x80022180`. The 31-entry
/// jump table at `0x80B38334` splits the states into a single-hit path
/// (states `2, 3, 4, 10, 12, 13, 18, 29, 30`, plus empty hit lists) and a
/// multi-hit path that walks `+0x650 + i*4` for `0 ..= hits`.
///
/// # Original
/// - Ghidra: `FUN_80a1c8f0` at `0x80A1C8F0` (636 bytes)
/// - Symbol: `daEnBlock_c::create_items( int param )`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c8f0_FUN_80a1c8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the attacking actor; `+0x800` state id, `+0x804` hit latch,
///   `+0x823` owner index, `+0x824` arc mode, `+0x650` hit records.
/// - `arg`: the caller's "real attack" flag (`1`) or normal flag (`0`).
///
/// # Returns
/// `1` when a hit was registered, `0` when the frame was already consumed
/// or the state-`0x15` filter rejected it.
///
/// # Side effects
/// Writes `+0x648`, may lower `pos.y`, and calls `0x80064610`/`0x80022490`.
///
/// # Safety
/// `this` and the two attack helpers must be live.
///
/// # Confidence
/// high - the jump table was read from `0x80B38334` (31 entries); the set of
/// "special" states and both flag words are literal.
pub unsafe fn create_items(this: usize, arg: u32) -> u32 {
    if DaEnBlockMain::at(this).item_created() != 0 {
        return 0;
    }

    let word = FBase::at(this).params();
    // observed: `r1 + 8`, whose address 0x80064610 keeps in `0x80429D98`.
    let mut pos = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let owner = DaEnBlock::at(this).owner_index() as u32;
    let state = DaEnBlock::at(this).state() as u32;

    if state == 0x15
        && arg == 1
        && call2(0x8002_2180, this as u32, owner) != 0
    {
        return 0;
    }

    // observed: `0x80B38334` maps these nine state ids to `li r27,1`
    // (`0x80A1C9A8`); every other in-range id maps to the `special = 0` arm.
    let special = matches!(state, 2 | 3 | 4 | 10 | 12 | 13 | 18 | 29 | 30);
    let hits = call1(0x8002_2390, this as u32) as i32;

    if hits == 0 || DaEnBlock::at(this).variant() as u32 != 0 || special {
        if state == 0x15
            && arg == 0
            && call2(0x8002_2180, this as u32, owner) != 0
        {
            pos[1] = (f32::from_bits(pos[1]) - read_f32(crate::platform::rel(0x80B2_B614))).to_bits();
        }

        let mask = if DaEnBlock::at(this).unk_81c() == 0 {
            word & 0xF0FF_FF7F
        } else {
            (word & 0x8003_001F) | 0x0300_0000
        };
        call5(
            0x8006_4610,
            0x3C,
            mask,
            pos.as_mut_ptr() as u32,
            0,
            0,
        );
        DaEnBlockMain::at(this).set_item_created(1);
        call6(
            0x8002_2490,
            this as u32,
            pos.as_mut_ptr() as u32,
            state,
            owner,
            0,
            0,
        );
        return 1;
    }

    call2(0x8002_21E0, this as u32, word & 0x1F);
    let flags = if DaEnBlock::at(this).variant_index() == 3 {
        pos[1] = (f32::from_bits(pos[1]) - read_f32(crate::platform::rel(0x80B2_B614))).to_bits();
        0x0C00_0000
    } else {
        pos[1] = (f32::from_bits(pos[1]) + read_f32(crate::platform::rel(0x80B2_B618))).to_bits();
        0x0B00_0000
    };

    for i in 0..=hits {
        let offset = i as usize * 4;
        let record = platform::read_u32(this + DaEnBlockMain::OFFSET_PLAYER_ITEM_MODE + offset);
        let flags_i = record
            | platform::read_u32(crate::platform::rel(0x80B2_B630) + offset)
            | platform::read_u32(crate::platform::rel(0x80B2_B640) + offset)
            | flags;
        call5(
            0x8006_4610,
            0x3C,
            flags_i,
            pos.as_mut_ptr() as u32,
            0,
            crate::game::layouts::DActor::at(this as usize).layer() as u32,
        );
        call6(
            0x8002_2490,
            this as u32,
            pos.as_mut_ptr() as u32,
            record,
            owner,
            1,
            0,
        );
    }

    DaEnBlockMain::at(this).set_item_created(1);
    1
}


/// Allocates and constructs one `daEnBlock_c` actor (size `0x828`).
///
/// Observed layout: temporary class vtable `0x80301EA8` at `+0x060`, an
/// animation object at `+0x534`, then the final vtable `0x80B3843C`, an
/// `0x800145B0` sub-object at `+0x698`, two zero words at `+0x6BC`/`+0x6C0`,
/// and a second animation object at `+0x6C4`.
///
/// # Original
/// - Ghidra: `FUN_80a1c0e0` at `0x80A1C0E0` (124 bytes)
/// - Symbol: `daEnBlock_c_classInit()`
/// - Extent: `0x80A1C0E0..0x80A1C15C` (124 bytes), closing `blr` at `0x80A1C158`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c0e0_FUN_80a1c0e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and every store are explicit; the class label comes
/// from the `daEnBlock_c` class-table entry (size `0x828`).
pub unsafe fn alloc_black_pakkun_actor() -> usize {
    let base = call1(FN_801628C0, 0x828) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, 0x8030_1EA8);
        call1(FN_8007F7A0, (base + 0x534) as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(0x80B3_843C));
        call1(FN_800145B0, (base + 0x698) as u32);
        DaEnBlockBase::at(base).set_unk_6bc(0);
        DaEnBlockBase::at(base).set_unk_6c0(0);
        call1(FN_8007F7A0, (base + 0x6C4) as u32);
    }
    base
}

/// Returns one byte of the `0x80B2B5E0` table.
///
/// # Original
/// - Ghidra: `FUN_80a1c790` at `0x80A1C790` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c790_FUN_80a1c790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `index`: byte index into the table.
///
/// # Returns
/// The indexed byte.
///
/// # Side effects
/// None; a pure table read.
///
/// # Safety
/// `index` must stay inside the table; the export gives no length.
///
/// # Confidence
/// high - the whole body is one indexed load.
pub unsafe fn get_en116_dat_80a1c790(index: usize) -> u8 {
    platform::read_u8(crate::platform::rel(EN116_DAT_80B2B5E0) + index)
}

/// Turn/limit step: when the actor is idle and state `4` with no pending
/// cooldown, it picks the last valid player slot, reports it, plays the `0x237`
/// sound and bounces the `+0xEC` vertical speed.
///
/// The four `+0x66C..+0x66F` bytes are player indices; `0xFF` means "absent" and
/// the last present slot wins. `0x80A1CB70` sends the pick first and the effect
/// and sound only fire when it reports zero hits.
///
/// # Original
/// - Ghidra: `FUN_80a1c7a0` at `0x80A1C7A0` (336 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c7a0_FUN_80a1c7a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// The constant `0` the per-frame table expects.
///
/// # Side effects
/// Writes `+0x500` and `+0xEC`, emits the `0x237` sound and runs one of the two
/// base per-frame steps.
///
/// # Safety
/// `this` must be live and its base per-frame step callable.
///
/// # Confidence
/// medium - the four player bytes, the `0x500 == 0` guard and the sign flip are
/// literal; the role of the sound id `0x237` is inferred from its position in
/// the effect chain.
pub unsafe fn bounce_block_on_hit_80a1c7a0(this: usize) -> u32 {
    if DaEnBlockMain::at(this).hit_type() == 1
        && DEn::at(this).timer_0() == 0
        && DaEnBlock::at(this).state() as u32 == 4
        && DaEnBlock::at(this).unk_812() == 0
    {
        let mut player: u8 = 0;
        for offset in [0x66C, 0x66D, 0x66E, 0x66F] {
            let value = platform::read_u8(this + offset);
            if value != 0xFF {
                player = value;
            }
        }
        // observed: 0x80A1CB70 takes the 16-bit sign-extended player slot.
        if crate::platform::in_frame(crate::platform::rel(0x80A1_CB70u32), || spawn_player_block_actor_80a1cb70(this, player as i8 as i32)) == 0 {
            let colour = call1(EN116_FN_80069530, player as i8 as i32 as u32);
            let mut point = crate::platform::GuestLocal::new( [0u32; 4]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
            call4(
                FN_80198C30,
                platform::read_u32(DAT_80429D60),
                0x237,
                point.as_ptr() as u32,
                colour,
            );
            let limit = read_f32(crate::platform::rel(EN116_DAT_80B2B624));
            DEn::at(this).set_timer_0(8);
            let vertical = DBaseActor::at(this).speed().y();
            if vertical < limit {
                DBaseActor::at(this).speed().set_y(-vertical);
            }
        }
    }
    if DaEnBlock::at(this).unk_666() == 2 {
        call1(EN116_FN_80021600, this as u32);
    } else {
        call1(EN116_FN_800214F0, this as u32);
    }
    0
}

/// Registers `this` with `0x8015F800`, then releases it through `0x802B9280`
/// when `count` is positive.
///
/// # Original
/// - Ghidra: `FUN_80a1d950` at `0x80A1D950` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1d950_FUN_80a1d950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object, or `0` to do nothing.
/// - `count`: positive to also run the release call.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)` and, conditionally, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be `0` or a live object.
///
/// # Confidence
/// high - the zero guard, the comma-operator order and the returned object are
/// literal.
pub unsafe fn destruct_and_free_when_flagged_80a1d950(this: u32, count: i32) -> u32 {
    if this != 0 {
        call2(FN_8015F800, this, 0);
        if count > 0 {
            call1(FN_802B9280, this);
        }
    }
    this
}

// --- 133b.6 `0x80A1DA70` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1da70` at `0x80A1DA70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1da70_FUN_80a1da70.c`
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
pub unsafe fn call_interface_slot_18_80a1da70(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 133b.7 `0x80A1DAA0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a1daa0` at `0x80A1DAA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1daa0_FUN_80a1daa0.c`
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
pub unsafe fn call_interface_slot_24_80a1daa0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
