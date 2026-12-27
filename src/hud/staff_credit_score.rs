//! `dStaffCreditScore_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DStaffCreditScore};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{UirStaffCreditScorePlayer};
use crate::game::layouts::{UirStaffCreditScoreRecord};
use crate::game::layouts::{StaffCreditScoreRow1, StaffCreditScoreRow4};


/// Constructs the screen whose interface context is `0x808276C0` in place.
///
/// Runs the actor base constructor, installs class vtable `0x807E1CA8`, builds
/// the layout at `+0x70`, the interface group at `+0x208..+0x21C`, and the NW4R
/// interface wrapper at `+0x220`. The class vtable is replaced by the derived
/// `0x807E1CF8`. The context `0x808276C0` is the first `dStaffCreditScore_c`
/// state descriptor, so the class is adjacent to that family.
///
/// # Original
/// `FUN_80640480`, `0x80640480`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/80640480_FUN_80640480.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`,
/// `+0x70`, `+0x208..+0x220` and `+0x278`.
///
/// # Safety
/// `actor` must point to at least `0x279` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// unknown:` and only the
/// shared descriptor context is inferred.
pub unsafe fn staff_credit_score_construct(actor: usize) -> usize {
    let staff_credit_score = DStaffCreditScore::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DStaffCreditScore::OFFSET_VPTR, crate::platform::rel(0x807E_1CA8));
    abi_call1!(0x800C_8950, actor + DStaffCreditScore::OFFSET_LAYOUT);
    platform::write_u32(staff_credit_score.state_mgr_addr() as usize, crate::platform::rel(0x807E_1D28));
    UiStateMgr::at(actor + DStaffCreditScore::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DStaffCreditScore::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807E_1D58));
    UiStateMgr::at(actor + DStaffCreditScore::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807E_1D70));
    UiStateMgr::at(actor + DStaffCreditScore::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DStaffCreditScore::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DStaffCreditScore::OFFSET_STATE_MGR + 0x18,
        actor + DStaffCreditScore::OFFSET_STATE_MGR + 0x4,
        actor + DStaffCreditScore::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_76C0u32)
    );
    staff_credit_score.set_unk_278(0);
    platform::write_u32(staff_credit_score.state_mgr_addr() as usize, crate::platform::rel(0x807E_1CF8));
    actor
}

// ---------------------------------------------------------------------------
// `dStaffCreditScore_c` helper tail (0x80640530..0x80641300)
//
// These are the member bodies of the screen whose in-place constructor is
// [`staff_credit_score_construct`] and whose eight-state table is [`register_staff_credit_states_806415d0`]. The class
// keeps four player columns at `+0x288/+0x28C/+0x290/+0x294` (current score),
// the matching `+0x298..+0x2A4` latches, the "column selected" bytes at
// `+0x281..+0x284`, a `+0x2B0` maximum, the winning column at `+0x2B4` and the
// layout at `+0x70`.
// ---------------------------------------------------------------------------

/// Releases a `dStaffCreditScore_c` state object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80640530` at `0x80640530` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640530_FUN_80640530.c`
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `state`, so the caller can chain the result.
///
/// # Side effects
/// Frees `state` when `free > 0`.
///
/// # Safety
/// `state` must be null or a live object from this class.
///
/// # Confidence
/// high - the null/positive guard, the free call and the returned value are
/// literal; the second byte of `80640570` is the same body at another address.
pub unsafe fn free_staff_credit_state_when_flagged_80640530(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Releases a `dStaffCreditScore_c` state object and returns it.
///
/// # Original
/// - Ghidra: `FUN_80640570` at `0x80640570` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640570_FUN_80640570.c`
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Frees `state` when `free > 0`.
///
/// # Safety
/// `state` must be null or a live object from this class.
///
/// # Confidence
/// high - byte-identical to [`free_staff_credit_state_when_flagged_80640530`]; the export is literal.
pub unsafe fn free_staff_credit_state_when_flagged_80640570(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Destroys the `+0x18` sub-object of a credit state and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806405b0` at `0x806405b0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806405b0_FUN_806405b0.c`
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Destroys the member at `+0x18` through `0x8015F9F0` and frees when asked.
///
/// # Safety
/// `state` must be null or a live object from this class.
///
/// # Confidence
/// high - the nested guard and both calls are literal; the `+0x18` comparison
/// against zero is preserved even though it can only fail for `state == -0x18`.
pub unsafe fn destroy_staff_credit_member_when_flagged_806405b0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys the `+0x18` sub-object of a credit state and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80640610` at `0x80640610` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640610_FUN_80640610.c`
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `free` - when positive the storage is released through `0x802B9280`.
///
/// # Returns
/// `state`.
///
/// # Side effects
/// Same as [`destroy_staff_credit_member_when_flagged_806405b0`]; the extra four bytes are alignment padding.
///
/// # Safety
/// `state` must be null or a live object from this class.
///
/// # Confidence
/// high - the C body is identical to `806405b0`.
pub unsafe fn destroy_staff_credit_member_when_flagged_80640610(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads the `staffCredit` layout and binds its score panes.
///
/// Opens `staffCredit/staffCredit.arc`, loads the `staffCredit_00.brlyt` layout,
/// binds the five `staffCredit_00_inPlayerScore` panes, the `0xE`-entry
/// `A00_1P` pane set with the float table `0x807C8218`, the six `T_coin_00`
/// panes at `+0x248`, the six `N_mario_00` panes at `+0x260`, and publishes the
/// root pane at `+0x244`.
///
/// # Original
/// - Ghidra: `FUN_80640890` at `0x80640890` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640890_FUN_80640890.c`
///
/// # Arguments
/// * `this` - credit screen; layout context at `+0x70`.
///
/// # Returns
/// `true` when the archive opened, matching the C's `iVar1 != 0`.
///
/// # Side effects
/// Opens/loads layout resources, writes `+0x244`, `+0x248..` and `+0x260..`,
/// and sets one pane text through `0x800C9A60` with the `0x131` message id.
///
/// # Safety
/// `this` must be a live screen and the NW4R layout manager initialised.
///
/// # Confidence
/// medium - every string address, count and store is literal; the roles of the
/// unprototyped layout calls `0x800C8FB0`/`0x800C90F0`/`0x800C8EB0` are
/// `// inferred:` from neighbouring layout loaders in this file.
pub unsafe fn staff_credit_score_create_layout(this: usize) -> bool {
    let staff_credit_score = DStaffCreditScore::at(this);
    // unknown: 0x800C8CB0 mounts an archive; the first argument is the layout
    // context, the second the archive name, the third a load-mode word.
    let loaded = abi_call3!(0x800C_8CB0, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1C68u32), 0);
    if loaded != 0 {
        // observed: the layout vtable lives at `+0x78`, eight bytes past the
        // context, so the receiver is still `this + 0x70`.
        let vtable = staff_credit_score.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1C84u32), 0);
        // observed: 0x807E1B18 is the first of five pane-name pointers.
        abi_call3!(0x800C_8FB0, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1B18u32), 5);
        abi_call4!(0x800C_90F0, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1B58u32), crate::platform::rel(0x807C_8218u32), 0xE);
        staff_credit_score.set_root_pane(abi_call1!(0x8000_7220, this + DStaffCreditScore::OFFSET_LAYOUT));
        abi_call4!(0x800C_8EB0, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1BE0u32), this + 0x248, 6);
        abi_call5!(
            0x800C_9A60,
            staff_credit_score.unk_25c(),
            call0_ret(0x800C_DC60),
            0x131,
            1,
            0
        );
        abi_call4!(0x800C_8D60, this + DStaffCreditScore::OFFSET_LAYOUT, crate::platform::rel(0x807E_1C50u32), this + 0x260, 6);
    }
    loaded != 0
}

/// Re-applies the winning column to the four `+0x298..+0x2A4` latches.
///
/// # Original
/// - Ghidra: `FUN_80640b40` at `0x80640b40` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640b40_FUN_80640b40.c`
///
/// # Arguments
/// * `this` - credit screen with the four score columns.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For every column whose latch differs from its score, stores the score and
/// calls `0x80640AC0(owner, column)`.
///
/// # Safety
/// `this + 0x288..0x2A8` must be writable.
///
/// # Confidence
/// high - the loop bound, both offsets and the store are literal, and the
/// callee `0x80640AC0` now has a translated body.
pub unsafe fn staff_credit_score_update_coin_counts(this: usize) {
    for slot in 0..4usize {
        let current = StaffCreditScoreRow4::at(this + slot * 4).unk_298();
        let wanted = StaffCreditScoreRow4::at(this + slot * 4).unk_288();
        if current != wanted {
            StaffCreditScoreRow4::at(this + slot * 4).set_unk_298(wanted);
            staff_credit_score_set_coin_count(this, slot);
        }
    }
}

/// Clears the credit layout, the four score latches and the two flag bytes.
///
/// # Original
/// - Ghidra: `FUN_80640bb0` at `0x80640bb0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640bb0_FUN_80640bb0.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the layout through `0x800C9500`, clears bit 0 of the root pane's
/// `+0xBB` visibility byte, sets the four scores to zero and their latches to
/// `-1`, re-runs [`staff_credit_score_update_coin_counts`] and clears `+0x27E`/`+0x27F`.
///
/// # Safety
/// `this` must be a live screen whose `+0x244` pane pointer is valid.
///
/// # Confidence
/// high - the visibility bit, the eight stores and the call are literal.
pub unsafe fn staff_credit_score_initialize_state_on_stage_wait(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    // unknown: 0x800C9500 releases an NW4R layout context.
    abi_call1!(0x800C_9500, this + DStaffCreditScore::OFFSET_LAYOUT);
    let pane = staff_credit_score.root_pane() as usize;
    LytPane::at(pane).set_flags_bb(LytPane::at(pane).flags_bb() & 0xFE);
    staff_credit_score.set_unk_288(0);
    staff_credit_score.set_unk_298(0xFFFF_FFFF);
    staff_credit_score.set_unk_28c(0);
    staff_credit_score.set_unk_29c(0xFFFF_FFFF);
    staff_credit_score.set_unk_290(0);
    staff_credit_score.set_unk_2a0(0xFFFF_FFFF);
    staff_credit_score.set_unk_294(0);
    staff_credit_score.set_unk_2a4(0xFFFF_FFFF);
    crate::platform::in_frame(crate::platform::rel(0x8064_0B40u32), || staff_credit_score_update_coin_counts(this));
    staff_credit_score.set_unk_27e(0);
    staff_credit_score.set_unk_27f(0);
}

/// Shows the four per-player score panes by playing their `0..3` animations.
///
/// # Original
/// - Ghidra: `FUN_80640c80` at `0x80640c80` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640c80_FUN_80640c80.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays layout animation `slot` for every non-zero `+0x27A + slot` byte, then
/// animation `8`, and sets bit 0 of the root pane's `+0xBB` visibility byte.
///
/// # Safety
/// `this` must be a live screen whose `+0x244` pane pointer is valid.
///
/// # Confidence
/// high - the four-way guard, animation indices and visibility bit are literal.
pub unsafe fn staff_credit_score_initialize_state_on_stage_anime_end_wait(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    for slot in 0..4usize {
        if StaffCreditScoreRow1::at(this + slot).unk_27a() != 0 {
            abi_call3!(0x800C_92F0, this + DStaffCreditScore::OFFSET_LAYOUT, slot, 0);
        }
    }
    abi_call3!(0x800C_92F0, this + DStaffCreditScore::OFFSET_LAYOUT, 8, 0);
    let pane = staff_credit_score.root_pane() as usize;
    LytPane::at(pane).set_flags_bb((LytPane::at(pane).flags_bb() & 0xFE) | 1);
}

/// Queues the "no winner" message when the credit layout animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80640d10` at `0x80640d10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640d10_FUN_80640d10.c`
///
/// # Arguments
/// * `this` - credit screen; message interface at `+0x208`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface slot `+0x18` with the parameter block `0x80827740` when
/// `0x800C9610(context, -1)` reports no running animation.
///
/// # Safety
/// `this` must be a live screen with a valid `+0x208` interface.
///
/// # Confidence
/// high - the animation query and virtual dispatch are literal.
pub unsafe fn staff_credit_score_execute_state_on_stage_anime_end_wait(this: usize) {
    // unknown: 0x800C9610 queries an NW4R layout animation; -1 means "any".
    if abi_call2!(0x800C_9610, this + DStaffCreditScore::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7740));
    }
}

/// Shows the four "remaining" score panes by playing animations `4..7`.
///
/// # Original
/// - Ghidra: `FUN_80640d80` at `0x80640d80` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640d80_FUN_80640d80.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Plays layout animation `slot + 4` for every non-zero `+0x27A + slot` byte.
///
/// # Safety
/// `this` must be a live screen with a valid layout context at `+0x70`.
///
/// # Confidence
/// high - the guard, the index bias and the four-way loop are literal.
pub unsafe fn staff_credit_score_initialize_state_now_disp(this: usize) {
    for slot in 0..4usize {
        if StaffCreditScoreRow1::at(this + slot).unk_27a() != 0 {
            abi_call3!(0x800C_92F0, this + DStaffCreditScore::OFFSET_LAYOUT, slot + 4, 0);
        }
    }
}

/// Re-latches the score columns and dispatches the result message.
///
/// # Original
/// - Ghidra: `FUN_80640de0` at `0x80640de0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640de0_FUN_80640de0.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-runs [`staff_credit_score_update_coin_counts`], then sends one of three parameter blocks to the
/// `+0x208` interface slot `+0x18` depending on `+0x27E`, `+0x27F` and
/// `+0x280`.
///
/// # Safety
/// `this` must be a live screen with a valid `+0x208` interface.
///
/// # Confidence
/// high - the three-way flag ladder and all three block addresses are literal.
pub unsafe fn staff_credit_score_execute_state_now_disp(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    // observed: the export drops the `this` argument of 0x80640B40.
    crate::platform::in_frame(crate::platform::rel(0x8064_0B40u32), || staff_credit_score_update_coin_counts(this));
    if staff_credit_score.unk_27e() == 0 {
        if staff_credit_score.unk_27f() == 0 {
            if staff_credit_score.unk_280() != 0 {
                vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7800));
            }
        } else {
            vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_77C0));
        }
    } else {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7780));
    }
}

/// Scans the four score columns, marks every maximum and plays its sound.
///
/// Runs inside the `0x802DCD70`/`0x802DCDBC` save/restore frame of the credit
/// screen (`r3`). Raises `+0x2B0` to the
/// largest column, records the winning index at `+0x2B4`, sets the per-column
/// `+0x281..+0x284` marker for every column that reaches the maximum and plays
/// sound `9`/`10`/`12`/`11` according to the character id in the
/// `0x80354E60` table. Finally it raises the `+0x2AC` running maximum.
///
/// # Original
/// - Ghidra: `FUN_80640ea0` at `0x80640ea0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640ea0_FUN_80640ea0.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the credit screen, so `r3` is the
///   incoming argument rather than a getter result.
///
/// # Arguments
/// - `this`: the credit/save screen, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x281..+0x285`, `+0x2AC`, `+0x2B0`, `+0x2B4`, the global
/// `0x80429CF8`-adjacent state through `0x8005CB70`/`0x8019C4D0` and plays one
/// layout sound per tied column.
///
/// # Safety
/// `this` must be a live credit screen and `0x80354E60` must hold four
/// readable words.
///
/// # Confidence
/// medium - every offset and branch is literal, but the export leaves the
/// sound id in `unaff_r27` for table values outside `0..3`, so that case is
/// modelled as sound `0`.
pub unsafe fn staff_credit_score_initialize_state_high_score_check(this: usize) {
    staff_credit_score_initialize_state_high_score_check_with_r27(this, 0);
}

/// r27 retains its incoming value until a matching character selects an animation.
///
/// # Safety
/// Same object and guest-memory requirements as the high score check.
pub unsafe fn staff_credit_score_initialize_state_high_score_check_with_r27(
    this: usize,
    mut sound: u32,
) {
    let staff_credit_score = DStaffCreditScore::at(this);
    abi_call1!(0x8005_CB70, platform::read_u32(0x8042_9C94));
    staff_credit_score.set_unk_285(1);

    let mut winner = -1i32;
    if (staff_credit_score.unk_2b0() as i32) <= (staff_credit_score.unk_288() as i32) {
        staff_credit_score.set_unk_2b0((staff_credit_score.unk_288() as i32) as u32);
        winner = 0;
    }
    staff_credit_score.set_unk_281(0);
    if (staff_credit_score.unk_2b0() as i32) <= (staff_credit_score.unk_28c() as i32) {
        staff_credit_score.set_unk_2b0((staff_credit_score.unk_28c() as i32) as u32);
        winner = 1;
    }
    staff_credit_score.set_unk_282(0);
    if (staff_credit_score.unk_2b0() as i32) <= (staff_credit_score.unk_290() as i32) {
        staff_credit_score.set_unk_2b0((staff_credit_score.unk_290() as i32) as u32);
        winner = 2;
    }
    staff_credit_score.set_unk_283(0);
    if (staff_credit_score.unk_2b0() as i32) <= (staff_credit_score.unk_294() as i32) {
        staff_credit_score.set_unk_2b0((staff_credit_score.unk_294() as i32) as u32);
        winner = 3;
    }
    staff_credit_score.set_unk_284(0);
    staff_credit_score.set_unk_2b4((winner) as u32);

    if winner >= 0 {
        for slot in 0..4usize {
            if (staff_credit_score.unk_2b0() as i32)
                == StaffCreditScoreRow4::at(this + slot * 4).unk_288()
            {
                let character = platform::read_i32(0x8035_4E60 + slot * 4);
                // unknown: the C reads `unaff_r27`, undefined outside 0..3.
                if character == 0 {
                    sound = 9;
                    StaffCreditScoreRow1::at(this + slot).set_unk_281(1);
                } else if character == 1 {
                    sound = 10;
                    StaffCreditScoreRow1::at(this + slot).set_unk_281(1);
                } else if character == 2 {
                    sound = 0xC;
                    StaffCreditScoreRow1::at(this + slot).set_unk_281(1);
                } else if character == 3 {
                    sound = 0xB;
                    StaffCreditScoreRow1::at(this + slot).set_unk_281(1);
                }
                if (staff_credit_score.unk_2b0() as i32) != 0 {
                    abi_call3!(
                        0x800C_92F0,
                        this + DStaffCreditScore::OFFSET_LAYOUT,
                        sound,
                        0
                    );
                }
            }
        }
        abi_call1!(0x8019_C4D0, platform::read_u32(0x8042_A4A8));
    }
    if (staff_credit_score.unk_2ac() as i32) < (staff_credit_score.unk_2b0() as i32) {
        staff_credit_score.set_unk_2ac((staff_credit_score.unk_2b0() as i32) as u32);
    }
}

/// Queues the "no winner" message once the credit animation has ended.
///
/// # Original
/// - Ghidra: `FUN_80641040` at `0x80641040` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641040_FUN_80641040.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sends `0x80827740` to the `+0x208` interface slot `+0x18` when no column was
/// selected (`+0x2B4 < 0`) or when the layout animation has finished.
///
/// # Safety
/// `this` must be a live screen with a valid `+0x208` interface.
///
/// # Confidence
/// high - both branches and the virtual dispatch are literal.
pub unsafe fn staff_credit_score_execute_state_high_score_check(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    if (staff_credit_score.unk_2b4() as i32) < 0 {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7740));
    } else if abi_call2!(0x800C_9610, this + DStaffCreditScore::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7740));
    }
}

/// Publishes the winning column's score into its result label.
///
/// # Original
/// - Ghidra: `FUN_806410d0` at `0x806410d0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806410d0_FUN_806410d0.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When a column is selected, formats `+0x2AC` with the `0x807E1CA0` format
/// string into the label at `+0x258`, then plays layout animation `0xD`.
///
/// # Safety
/// `this` must be a live screen and the formatter `0x800B3B60` initialised.
///
/// # Confidence
/// medium - the guards, offsets, count `1` and animation `0xD` are literal; the
/// label object at `+0x258` is `// inferred:` from its use as the formatter's
/// output slot.
pub unsafe fn staff_credit_score_initialize_state_high_score_anime_end_wait(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    if (staff_credit_score.unk_2b4() as i32) >= 0 && (staff_credit_score.unk_2b0() as i32) != 0 {
        abi_call4!(
            0x800B_3B60,
            this + 0x2AC,
            crate::platform::rel(0x807E_1CA0u32),
            staff_credit_score.unk_258(),
            1
        );
        abi_call3!(0x800C_92F0, this + DStaffCreditScore::OFFSET_LAYOUT, 0xD, 0);
    }
}

/// Queues the "no winner" message when the selected column has no score.
///
/// # Original
/// - Ghidra: `FUN_80641140` at `0x80641140` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641140_FUN_80641140.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sends `0x80827740` to the `+0x208` interface slot `+0x18` when no column is
/// selected, when the maximum is zero, or when the animation has finished.
///
/// # Safety
/// `this` must be a live screen with a valid `+0x208` interface.
///
/// # Confidence
/// high - the three-way guard and the dispatch are literal.
pub unsafe fn staff_credit_score_execute_state_high_score_anime_end_wait(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    if (staff_credit_score.unk_2b4() as i32) < 0 || (staff_credit_score.unk_2b0() as i32) == 0 {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7740));
    } else if abi_call2!(0x800C_9610, this + DStaffCreditScore::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7740));
    }
}

/// Writes the achieved score into the player's own score pane.
///
/// # Original
/// - Ghidra: `FUN_806411d0` at `0x806411d0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806411d0_FUN_806411d0.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When a column is selected, resolves the player at `0x8042A040` and sets its
/// score to the low 16 bits of `+0x2AC` through `0x800CE120`; clears `+0x27F`.
///
/// # Safety
/// `this` must be a live screen and `0x8042A040` a valid manager pointer.
///
/// # Confidence
/// medium - the mask, the two calls and the flag store are literal; the callee
/// `0x800CE120` is `// inferred:` as the score writer from its argument shape.
pub unsafe fn staff_credit_score_finalize_state_high_score_anime_end_wait(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    if (staff_credit_score.unk_2b0() as i32) != 0 {
        let player = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
        abi_call2!(0x800C_E120, player, staff_credit_score.unk_2ac() & 0xFFFF);
    }
    staff_credit_score.set_unk_27f(0);
}

/// Puts every selected player into its "finished" state.
///
/// # Original
/// - Ghidra: `FUN_80641280` at `0x80641280` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641280_FUN_80641280.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each marked `+0x281 + slot` byte, resolves player `slot` through
/// `0x8005F900` and calls `0x80052290(player, 2)`.
///
/// # Safety
/// `this` must be a live screen; only runs when a column is selected.
///
/// # Confidence
/// high - the guard, marker test and both calls are literal.
pub unsafe fn staff_credit_score_initialize_state_no1_player_ki_me(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    if (staff_credit_score.unk_2b4() as i32) >= 0 {
        for slot in 0..4usize {
            if StaffCreditScoreRow1::at(this + slot).unk_281() != 0 {
                let player = abi_call1!(0x8005_F900, slot);
                if player != 0 {
                    abi_call2!(0x8005_2290, player, 2);
                }
            }
        }
    }
}

/// Queues the "wait" message while no selected player still owns an object.
///
/// # Original
/// - Ghidra: `FUN_80641300` at `0x80641300` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641300_FUN_80641300.c`
///
/// # Arguments
/// * `this` - credit screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Scans the four selected players' `+0xDE8 -> +4 -> +0x154` object chain; when
/// none is busy, sends `0x80827880` to the `+0x208` interface slot `+0x18`.
///
/// # Safety
/// `this` must be a live screen and every resolved player must expose the
/// `+0xDE8` pointer chain.
///
/// # Confidence
/// medium - the pointer chain and the dispatch are literal; the chain is
/// `// inferred:` as a live-object field from its null test.
pub unsafe fn staff_credit_score_execute_state_no1_player_ki_me(this: usize) {
    let staff_credit_score = DStaffCreditScore::at(this);
    let mut busy = false;
    if (staff_credit_score.unk_2b4() as i32) >= 0 {
        for slot in 0..4usize {
            if StaffCreditScoreRow1::at(this + slot).unk_281() != 0 {
                let player = abi_call1!(0x8005_F900, slot);
                let player_fields = UirStaffCreditScorePlayer::at(player as usize);
                if player != 0 {
                    let owner = player_fields.unk_de8() as usize;
                    let record = platform::read_u32(owner + 4) as usize;
                    let record_fields = UirStaffCreditScoreRecord::at(record);
                    if record_fields.unk_154() != 0 {
                        busy = true;
                    }
                }
            }
        }
    }
    if !busy {
        vmethod1(this + DStaffCreditScore::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_7880));
    }
}

/// Uploads one credit-screen score column.
///
/// Maps the column through the main.dol player table `0x80354E60` with the
/// literal permutation `0->0, 1->1, 2->3, 3->2` (and identity for anything
/// else), picks that seat's pane handle from `+0x248 + seat * 4`, and binds the
/// column's `+0x288 + column * 4` score word to it through `0x800B3B60` with
/// descriptor `0x807E1C9C` and selector `1`.
///
/// # Original
/// - Ghidra: `FUN_80640ac0` at `0x80640AC0` (116 bytes); the export is truncated
///   with "bad instruction data", so every word was read from the REL.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80640ac0_FUN_80640ac0.c`
///
/// # Arguments
/// * `this` - credit screen; four pane handles at `+0x248`, four score words at
///   `+0x288`.
/// * `column` - score column index `0..3`; the caller
///   (`staff_credit_score_update_coin_counts`) supplies exactly that range.
///
/// # Returns
/// Nothing (the `0x800B3B60` tail call is the last instruction).
///
/// # Side effects
/// One `0x800B3B60` text bind against the seat's pane.
///
/// # Safety
/// `0x80354E60` must hold initialised seat words and the `+0x248` handle table
/// must be live; the column is not range-checked in the original either.
///
/// # Confidence
/// high - the four compare arms (`cmpi 0..3`) with their `0/1/3/2` results, both
/// scale-by-four shifts, the three offsets and the `r6 = 1` selector are literal
/// in the words at `0x80640AC0..0x80640B30`.
pub unsafe fn staff_credit_score_set_coin_count(this: usize, column: usize) {
    // observed: 0x80354E60 is the main.dol player/seat word table.
    let seat = platform::read_u32(0x8035_4E60 + column * 4);
    // observed: the shipped switch maps 2 and 3 onto each other.
    let mapped = match seat {
        0 => 0u32,
        1 => 1,
        2 => 3,
        3 => 2,
        other => other,
    };
    let pane = StaffCreditScoreRow4::at(this + mapped as usize * 4).unk_248();
    // observed: r3 = this + column*4 + 0x288, r4 = &0x807E1C9C, r5 = pane, r6 = 1;
    // the `b` at 0x80640B30 makes this a tail call.
    abi_call4!(0x800B_3B60, this + column * 4 + 0x288, crate::platform::rel(0x807E_1C9Cu32), pane, 1);
}


/// Registers the eight `dStaffCreditScore_c` state descriptors.
///
/// The states are `OnStageWait`, `OnStageAnimeEndWait`, `NowDisp`,
/// `HighScoreCheck`, `HighScoreAnimeEndWait`, `No1PlayerKiMeStartWait`,
/// `No1PlayerKiMe` and `EndWait`. All use state vtable `0x807E2098` and
/// destructor [`destroy_staff_credit_state_80641c00`].
///
/// # Original
/// `FUN_806415d0`, `0x806415D0`, 1,576 bytes,
/// `work/ghidra/rel-d_basesNP/export/806415d0_FUN_806415d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds eight descriptors at `0x808276C0..0x808278AC` and pushes eight
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_staff_credit_states_806415d0() {
    register_state_desc(
        crate::platform::rel(0x8082_76C0),
        crate::platform::rel(0x807E_1F28), // dStaffCreditScore_c::StateID_OnStageWait
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1E08),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_76B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7700),
        crate::platform::rel(0x807E_1F54), // dStaffCreditScore_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1E2C),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_76F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7740),
        crate::platform::rel(0x807E_1F88), // dStaffCreditScore_c::StateID_NowDisp
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1E50),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_7730),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7780),
        crate::platform::rel(0x807E_1FB0), // dStaffCreditScore_c::StateID_HighScoreCheck
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1E74),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_7770),
    );
    register_state_desc(
        crate::platform::rel(0x8082_77C0),
        crate::platform::rel(0x807E_1FDC), // dStaffCreditScore_c::StateID_HighScoreAnimeEndWait
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1E98),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_77B0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7800),
        crate::platform::rel(0x807E_2010), // dStaffCreditScore_c::StateID_No1PlayerKiMeStartWait
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1EBC),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_77F0),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7840),
        crate::platform::rel(0x807E_2044), // dStaffCreditScore_c::StateID_No1PlayerKiMe
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1EE0),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_7830),
    );
    register_state_desc(
        crate::platform::rel(0x8082_7880),
        crate::platform::rel(0x807E_2070), // dStaffCreditScore_c::StateID_EndWait
        crate::platform::rel(0x807E_2098),
        crate::platform::rel(0x807E_1F04),
        crate::platform::rel(0x8064_1C00),
        crate::platform::rel(0x8082_7870),
    );
}

/// Destroys one registered `dStaffCreditScore_c` state object.
///
/// # Original
/// `FUN_80641c00`, `0x80641C00`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80641c00_FUN_80641c00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_staff_credit_state_80641c00(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80641570` at `0x80641570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641570_FUN_80641570.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80641570` at `0x80641570` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80641570_FUN_80641570.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_80641570(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806415a0` at `0x806415A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806415a0_FUN_806415a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_806415a0` at `0x806415A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806415a0_FUN_806415a0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_806415a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
