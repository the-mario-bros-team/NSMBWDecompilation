//! `daWakiPukuPuku_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Ticks the four-slot join panel: travel tracking, re-arm, selection, redraw.
///
/// Ages the `+0x42E` state delay, accumulates each player's backward travel into
/// `+0x408 + slot*4`, advances or reloads the `+0x42A` countdown, and when it
/// reaches zero re-arms a randomised 320/576-frame delay, resets the four travel
/// accumulators, selects the next player whose rectangle test `0x8074C280`
/// succeeds, advances the panel state `1`/`2`/`3`, clears the two slot masks
/// `+0x426`/`+0x428`, randomises `+0x42E` from the four-entry table at
/// `0x807CE658`, and redraws through `0x8074C540`.
///
/// # Original
/// - Ghidra: `FUN_8074cba0` at `0x8074CBA0` (636 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074cba0_FUN_8074cba0.c`
///
/// # Arguments
/// * `this` - the four-slot join panel (draw/commit body [`fn_8074c540`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F8`, `+0x408`, `+0x41C`, `+0x420`, `+0x426`, `+0x428`, `+0x42A`
/// and `+0x42E`, and redraws through `0x8074C540`.
///
/// # Safety
/// `this` must be live; every slot object returned by `0x8005F900` must have a
/// readable `+0xAC`.
///
/// # Confidence
/// medium - every store, branch and constant is literal, but the contracts of
/// `0x8074C540` (draw/commit), `0x8074C990` (travel accumulator) and
/// `0x8074C280` (player-in-rectangle) are named by address only.
pub unsafe fn fn_8074cba0(this: usize) {
    // 1. State gate: age +0x42E only while the panel is waiting.
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_420() != 0 {
        let mut aged = false;
        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_420() == 1 {
            let delay = crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42e();
            if delay != 0 {
                crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42e(delay - 1);
                aged = true;
            }
        }
        if !aged {
            let player = abi_call1!(0x8005_F900, 0);
            abi_call3!(crate::platform::rel(0x8074_C540), this, player, 0);
        }
    }

    // 2. Per-slot travel: backward movement refreshes the +0x3F8 anchor,
    // forward movement is accumulated by 0x8074C990.
    let mut any = false;
    for i in 0..4usize {
        let player = abi_call1!(0x8005_F900, i as u32);
        if player != 0 {
            let x = platform::read_f32(player as usize + 0xAC);
            let d = x - platform::read_f32(this + 0x3F8 + i * 4);
            // observed: `fcmpo` + `cror 2,1,2` + `bne` takes the store when
            // `d < 0.0` (or unordered), which Ghidra prints as `d < 0.0`.
            if !(d >= 0.0) {
                platform::write_f32(this + 0x3F8 + i * 4, x);
            } else {
                abi_call2!(crate::platform::rel(0x8074_C990), this, player);
                any = true;
            }
        }
    }

    // 3. Net effect: +0x42A is unchanged when a slot moved, else +1 then -1.
    if !any {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a() + 1);
    }
    // observed: the +0x431 byte is loaded and compared with 6 twice at
    // 0x8074CC8C/0x8074CC94 and neither result is used (dead pair).
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a() != 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a() - 1);
    }

    // 4. Re-arm when the countdown reaches zero.
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a() == 0 {
        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_431() != 6 {
            let extra = abi_call1!(0x800B_2EE0, 64) as u16;
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(extra.wrapping_add(320));
        } else {
            let extra = abi_call1!(0x800B_2EE0, 32) as u16;
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(extra.wrapping_add(576));
        }

        for k in 0..4usize {
            platform::write_f32(this + 0x408 + k * 4, 0.0);
        }

        let mut found = false;
        let mut candidate = 0usize;
        let mut slot = 0usize;
        loop {
            if slot >= 4 {
                break;
            }
            let player = abi_call1!(0x8005_F900, slot as u32) as usize;
            if player != 0 && abi_call2!(crate::platform::rel(0x8074_C280), this, player) != 0 {
                candidate = player;
                found = true;
                if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_41c() != slot as u32 {
                    crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_41c(slot as u32);
                    break;
                }
            }
            slot += 1;
        }
        if !found {
            return;
        }
        // observed: `featured = (slot == 4) ? r26 : r30` at 0x8074CD64 is a
        // no-op because both registers hold the same player.
        let featured = candidate;

        if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_431() != 6 {
            let state = if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42c() & 7 == 5 { 2 } else { 1 };
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_420(state);
        } else {
            let state = if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42c() & 7 == 5 { 2 } else { 3 };
            crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_420(state);
        }
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_426(0);
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_428(0);
        let index = abi_call1!(0x800B_2EE0, 4) as usize;
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42e(platform::read_u16(crate::platform::rel(0x807C_E658) + index * 2));
        abi_call3!(crate::platform::rel(0x8074_C540), this, featured, 0);
    }
}

/// Re-scans the four player slots for an overlap and advances the
/// `+0x42A` countdown that re-tests the selected slot's rectangle.
///
/// # Original
/// - Ghidra: `FUN_8074ca70` at `0x8074CA70` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074ca70_FUN_8074ca70.c`
///
/// # Arguments
/// * `this` - owning panel; cached slot `+0x41C`, countdown `+0x42A`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x8005F900` lookups and four `fn_8074c280` rectangle tests. When
/// the first overlapping slot changes, it is latched at `+0x41C` and the scan
/// stops. On any overlap the `+0x42A` countdown decrements (reloaded from `0x1F`
/// at zero) and, while `fn_8074c350` reports slot `< 2`, `fn_8074c3d0` is called
/// with the overlapping player.
///
/// # Safety
/// `this` must be live and every non-zero player returned by `0x8005F900` valid.
///
/// # Confidence
/// high - the scan, the `+0x41C` latch compare, the two `+0x42A` halfword
/// accesses and the `0x1F` reload are literal. The export's
/// `func_0x802dcd74()`/`func_0x802dcdc0()` pair is the `_savegpr_27` /
/// `_restgpr_27` helper, so `this` is the surviving `r3`; its
/// `if (iVar5 == 4) iVar3 = unaff_r30` collapse just means "last overlapping
/// player", which `last` already holds.
pub unsafe fn fn_8074ca70(this: usize) {
    let mut found = false;
    let mut last = 0usize;
    let mut index = 0u32;
    while index < 4 {
        let player = abi_call1!(0x8005_F900, index) as usize;
        if player != 0 && fn_8074c280(this, player) != 0 {
            found = true;
            last = player;
            if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_41c() != index {
                crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_41c(index);
                break;
            }
        }
        index += 1;
    }

    if !found {
        return;
    }

    let countdown = crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a();
    if countdown != 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(countdown - 1);
    }
    if crate::game::layouts::DaWakiPukuPuku::at(this as usize).unk_42a() == 0 {
        crate::game::layouts::DaWakiPukuPuku::at(this as usize).set_unk_42a(0x1F);
        let slot = fn_8074c350(this);
        if slot < 2 {
            fn_8074c3d0(this, last, slot as u32);
        }
    }
}
