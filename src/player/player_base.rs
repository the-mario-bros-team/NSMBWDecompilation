//! `daPlBase_c`, the base class of the players and Yoshi: movement, terrain
//! collision, damage, power-ups and the demo (cutscene) states.
//!
//! Start at [`da_pl_base_ctor`], the constructor, then `create` (`0x80046A50`) and
//! the `executeState_*` and `executeDemo*` functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80047f10RecordArr, ActUnk80053940EntryArr, ActUnk800544f0BoxPtrArr, ActUnk80055330ObjectArr, ActUnk800569c0FirstArr, ActUnk800569c0SecondArr, ActUnkDaPlBaseIsBgPressThisArr};
use crate::game::layouts::{ActUnk8004ad90HitArr, ActUnk8004c560TableArr, ActUnk8004c620TableArr, ActUnk800556f0ProbeAddrArr, ActUnk800582f0FirstAddrArr, ActUnk800582f0SecondAddrArr, RecAnimRateTableC, RecAnimRateTableD, RecDropScaleTable802eea68, RecFootWaterScale, RecSandDiveTable, RecStateEffectTable, RecStateSoundTable, RecW18DirectionTable8042b840, RecW18IfaceTable80308450};
use crate::game::layouts::{ActUnk800460d0VtableView, ActUnk80046a50VtableView, ActUnk80047190VtableView, ActUnk80047390VtableView, ActUnk80047440VtableView, ActUnk80047c40VtableView, ActUnk80047dc0VtableView, ActUnk80047f10VtableView, ActUnk80049c70SpeedDataView, ActUnk80049d70SpeedDataView, ActUnk8004b730SpeedDataView, ActUnk8004b9a0SpeedDataView, ActUnk8004ba50SpeedDataView, ActUnk8004bac0SpeedDataView, ActUnk8004bc80SpeedDataView, ActUnk8004c310SpeedDataView, ActUnk8004d040VtableView, ActUnk80052080SpeedDataView, ActUnk800540f0VtableView, ActUnk8005b230VtableView, ActUnk8005b310VtableView, ActUnkDaPlBaseDemoAnmBossGladVtableView, ActUnkDaPlBaseDemoAnmNormalVtableView, ActUnkDaPlBaseExecuteDemoInDokanVtableView, ActUnkDaPlBaseExecuteDemoOutDokanLrVtableView, ActUnkDaPlBaseExecuteDemoOutDokanUdVtableView, ActUnkDaPlBaseHipActionAttackFallVtableView, ActUnkDaPlBaseInitDemoInDokanLrVtableView, ActUnkDaPlBaseInitDemoOutDokanLrVtableView, ActUnkDaPlBaseSetCloudOnVtableView, ActUnkDaPlBaseSetControlDemoKinopioWalkVtableView, ActUnkDaPlBaseSetFunsuiVtableView, ActUnkDaPlBaseSetItemCompleteVoiceVtableView, ActUnkPlbaseModelSlot5cVtableView};
use crate::game::layouts::{ActUnkDaPlBaseExecuteDemoInDokanMachine, ActUnkDaPlBaseExecuteDemoInDokanMachineVtable, ActUnkDaPlBaseExecuteDemoInDokanObject, ActUnkDaPlBaseExecuteDemoInDokanObjectVtable, ActUnkDaPlBaseExecuteDemoInDokanState, ActUnkDaPlBaseExecuteDemoInDokanStateVtable, ActUnkDaPlBaseHipActionAttackFallEntry, ActUnkDaPlBaseHipActionAttackFallPtr, ActUnkDaPlBaseInitDemoInDokanLrModel, ActUnkDaPlBaseInitDemoInDokanLrModelVtable, ActUnkDaPlBaseInitDemoInDokanUdModel, ActUnkDaPlBaseInitDemoInDokanUdModelVtable, ActUnkDaPlBaseInitGoalJumpTargetPtr, ActUnkDaPlBaseReleaseFunsuiMachine, ActUnkDaPlBaseReleaseFunsuiMachineVtable, ActUnkDaPlBaseReleaseFunsuiState, ActUnkDaPlBaseReleaseFunsuiStateVtable, ActUnkDaPlBaseSetControlDemoKinopioWalkVt2, ActUnkDaPlBaseSetFunsuiMachine, ActUnkDaPlBaseSetFunsuiMachineVtable, ActUnkDaPlBaseSetFunsuiState, ActUnkDaPlBaseSetFunsuiStateVtable, ActUnkDaPlBaseSetObjDokanInAnglePtr};
use crate::game::layouts::{PlUnk8008e3d0};
use crate::game::layouts::{MVec3, SFStateVirtualID};
use crate::game::layouts::{DaTagWind, PlUnk80429fc0, PlUnk8042a070};
use crate::game::layouts::{DCc, FBase};
use crate::game::layouts::{DBg, DBgCtr, DBgParameter, DPyMdlBase, DPyMdlMng, DScStage, DaPyDemoMng};
use crate::game::player::*;
use crate::game::layouts::{DActor, DBaseActor, DaPlBase};


// ---------------------------------------------------------------------------
// 0x80048C40 - spawn the "miss" hit effect
// ---------------------------------------------------------------------------

/// Spawns the player's `Wm_mr_misshit` effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80048C40` at `0x80048C40` (40 bytes)
/// - Symbol: `daPlBase_c::setVsPlHipAttackEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80048c40_FUN_80048c40.c`
///
/// # Arguments
/// - `actor`: player object. `+0x38D` is the owning-player index; `+0xAC` is
///   the position passed to the effect system.
///
/// # Returns
/// Nothing (the original tail-calls the effect spawner, so its result is the
/// caller's result but is not used).
///
/// # Side effects
/// `0x8008FB60(player, "Wm_mr_misshit", 0, position, 0, 0)`. The callee stores
/// the player index in an SDA global, calls the effect system `0x8016C890`,
/// and restores the global to `-1`.
///
/// # Safety
/// `actor` must be live; the string must remain NUL-terminated.
///
/// # Confidence
/// medium - the call and string are observed; "miss hit effect" is inferred
/// from the string name.
pub unsafe fn da_pl_base_set_vs_pl_hip_attack_effect(actor: usize) {
    // observed 0x80048C44: `lbz` then 0x80048C50 `extsb`; the index is
    // sign-extended before being passed.
    let player = DActor::at(actor as usize).owner_player() as i32 as u32;
    call6(
        0x8008_FB60,
        player,
        0x8030_7C38 /* "Wm_mr_misshit" in main.dol */,
        0,
        (actor + ACTOR_POS) as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8004B160 - "nearly stopped" predicate
// ---------------------------------------------------------------------------

/// Reports whether the player's horizontal speed is below `0.5` units and the
/// "on ground" flag is set.
///
/// # Original
/// - Ghidra: `FUN_8004B160` at `0x8004B160` (52 bytes)
/// - Symbol: `daPlBase_c::checkSakaReverse()`
/// - Evidence: `work/ghidra/main-gb/export/8004b160_FUN_8004b160.c`
///
/// # Arguments
/// - `player`: player object. `+0x10C` is a float, `+0x2A8` a byte of flags.
///
/// # Returns
/// `1` when `|speed| < 0.5` and bit 2 of `+0x2A8` is set; `0` otherwise.
///
/// # Side effects
/// None; two reads.
///
/// # Safety
/// `player` must point to a readable player object.
///
/// # Confidence
/// high - `lfs`, `fabs`, `fcmpu`, `bge`, `lbz` and the `0x04` mask are all
/// visible. The threshold comes from `0x8042B8C4` = `0.5f` (`r2-0x77BC`).
/// The "on ground" reading of bit 2 is inferred.
pub unsafe fn da_pl_base_check_saka_reverse(player: usize) -> u32 {
    // observed 0x8004B160: f1 = [player+0x10C]; 0x8004B164: f0 = [0x8042B8C4]
    // = 0.5f; fabs(f1); `fcmpo` + `bc 4,0` (branch if not less) skips the
    // body unless |speed| < 0.5, so NaN returns 0.
    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs();
    let threshold = 0.5; // observed: 0x8042B8C4 (r2-0x77BC)
    if speed < threshold && (crate::game::layouts::DActor::at(player as usize).bc().unk_bc() & 0x04) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004B1A0 - flag-0x80 predicate
// ---------------------------------------------------------------------------

/// Returns bit 7 of the player's `+0x10D8` flag word.
///
/// # Original
/// - Ghidra: `FUN_8004B1A0` at `0x8004B1A0` (28 bytes)
/// - Symbol: `daPlBase_c::isSaka()`
/// - Evidence: `work/ghidra/main-gb/export/8004b1a0_FUN_8004b1a0.c`
///
/// # Arguments
/// - `player`: player object.
///
/// # Returns
/// `1` when `(*(u32 *)(player + 0x10D8) & 0x80) != 0`, else `0`.
///
/// # Side effects
/// None; one read.
///
/// # Safety
/// `player` must point to a readable player object.
///
/// # Confidence
/// high - the mask and branch are directly observed.
pub unsafe fn da_pl_base_is_saka(player: usize) -> u32 {
    // observed 0x8004B1A0..0x8004B1B8: `lwz r0,0x10D8(r3)`; test `0x80`.
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x80) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004B1C0 - flag plus animation-state predicate
// ---------------------------------------------------------------------------

/// Reports whether [`da_pl_base_is_saka`] is set and the animation byte at `+0x1EC`
/// is not `10`.
///
/// # Original
/// - Ghidra: `FUN_8004B1C0` at `0x8004B1C0` (84 bytes)
/// - Symbol: `daPlBase_c::isSlipSaka()`
/// - Evidence: `work/ghidra/main-gb/export/8004b1c0_FUN_8004b1c0.c`
///
/// # Arguments
/// - `player`: player object.
///
/// # Returns
/// `1` when the flag is set **and** the low 16 bits returned by `0x80070720`
/// are not `10`; otherwise `0`.
///
/// # Side effects
/// None; two calls that only read animation state.
///
/// # Safety
/// `player` must be live; `+0x1EC` must be a valid animation controller.
///
/// # Confidence
/// high - `0x8004B1A0` is called with `player` in `r3` (Ghidra omits the
/// argument), and the second call is `0x80070720(player + 0x1EC)`, whose
/// result is masked to 16 bits and compared with `10`.
pub unsafe fn da_pl_base_is_slip_saka(player: usize) -> u32 {
    // observed 0x8004B1D0/0x8004B1D4: r3 = player; bl 0x8004B1A0.
    if da_pl_base_is_saka(player) == 0 {
        return 0;
    }

    // observed 0x8004B1E0..0x8004B1F0: 0x80070720(player + 0x1EC), low 16 bits
    // compared with 10.
    let anim = platform::call1(0x8007_0720, (player + ACTOR_ANIM) as u32) as u16;
    if anim != 10 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004B520 - animation rate table lookup
// ---------------------------------------------------------------------------

/// Looks up a float in the animation-rate table using the player's current
/// animation row and a caller-supplied direction flag.
///
/// # Original
/// - Ghidra: `FUN_8004B520` at `0x8004B520` (88 bytes)
/// - Symbol: `daPlBase_c::getSakaStopAccele(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8004b520_FUN_8004b520.c`
///
/// # Arguments
/// - `player`: player object; `+0x1EC` is the animation controller.
/// - `direction`: forwarded to `0x80070820`, which flips its result when this
///   equals `1`. Callers pass a byte (`0` or `1`); see `0x8004BAC0`.
///
/// # Returns
/// `table[direction][row]` where the table base is `0x802EE9B4`, the
/// direction stride is 4 bytes and the row stride is 0xC bytes. The values are
/// stored as `f32`; Ghidra renders the return as `double` because the caller
/// converts it, but the machine returns the float in `f1`.
///
/// # Side effects
/// None beyond two animation-controller calls.
///
/// # Safety
/// `player + 0x1EC` must be a valid animation controller; the computed row
/// must stay inside the table (the original does no bounds check).
///
/// # Confidence
/// high - the address arithmetic (`lis 0x802F`, `addi -0x164C`, `mulli 0xC`,
/// `slwi 2`, `lfsx`) is observed.
///
/// # Ghidra disagreement
/// Ghidra's signature has one argument and drops `direction`. The raw code
/// forwards `r4` into `0x80070820` at `0x8004B53C`, and caller `0x8004BAC0`
/// passes a second argument. The two-argument form below is the correct one.
pub unsafe fn da_pl_base_get_saka_stop_accele(player: usize, direction: u32) -> f32 {
    // observed 0x8004B538/0x8004B53C: 0x80070820(player + 0x1EC, direction).
    let column = platform::call2(0x8007_0820, (player + ACTOR_ANIM) as u32, direction);
    // observed 0x8004B544/0x8004B548: 0x80070760(player + 0x1EC).
    let row = platform::call1(0x8007_0760, (player + ACTOR_ANIM) as u32);

    // observed 0x8004B54C..0x8004B560:
    //   base = 0x802EE9B4; offset = column * 4 + row * 0xC; `lfsx`.
    read_f32(0x802E_E9B4 + (column as usize) * 4 + (row as usize) * 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8004BF00 - player pose state from flag bits
// ---------------------------------------------------------------------------

/// Classifies the player's current pose from three bits of `+0x10D4`, with an
/// early "no pose" result while an event flag is set.
///
/// # Original
/// - Ghidra: `FUN_8004BF00` at `0x8004BF00` (128 bytes)
/// - Symbol: `daPlBase_c::getPowerChangeType(bool)`
/// - Evidence: `work/ghidra/main-gb/export/8004bf00_FUN_8004bf00.c`
///
/// # Arguments
/// - `player`: player object.
/// - `ignore_event`: when `0`, the function first tests event flag `0xAD`
///   through `0x80056CF0` and returns `0` if it is set. Any non-zero value
///   skips that test.
///
/// # Returns
/// - `0` - event flag set, or none of the pose bits;
/// - `1` - bit `0x00800000` set (highest priority);
/// - `2` - bit `0x01000000` or `0x00400000` set.
///
/// # Side effects
/// One event-flag query when `ignore_event == 0`.
///
/// # Safety
/// `player` must be readable; `0x80056CF0` indexes the flag bitmap at
/// `+0x1014`.
///
/// # Confidence
/// high - branch order and masks are observed; the "pose" reading is inferred
/// from the three-way result and the animation consumers.
pub unsafe fn da_pl_base_get_power_change_type(player: usize, ignore_event: u32) -> u32 {
    // observed 0x8004BF08..0x8004BF30: if the second argument is zero, test
    // event flag 0xAD and return 0 when set.
    if ignore_event == 0 && platform::call2(0x8005_6CF0, player as u32, 0xAD) != 0 {
        return 0;
    }

    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if (flags & 0x0080_0000) != 0 {
        1
    } else if (flags & 0x0100_0000) != 0 {
        2
    } else if (flags & 0x0040_0000) != 0 {
        2
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004CD20 - state-7 smoke effect
// ---------------------------------------------------------------------------

/// When the player's state word is `7`, spawns the `Wm_mr_spsmoke` effect and
/// reports whether that state matched.
///
/// # Original
/// - Ghidra: `FUN_8004CD20` at `0x8004CD20` (92 bytes)
/// - Symbol: `daPlBase_c::setSandFunsuiLandEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004cd20_FUN_8004cd20.c`
///
/// # Arguments
/// - `player`: player object. `+0x111C` is an `int` state; `+0x38D` the
///   owning-player index; `+0xAC` the position.
///
/// # Returns
/// `true` when `*(int *)(player + 0x111C) == 7`.
///
/// # Side effects
/// On a match, `0x8008FB60(player, "Wm_mr_spsmoke", 0, position, 0, 0)`.
///
/// # Safety
/// `player` must be live; the effect system must be initialised.
///
/// # Confidence
/// high for the comparison and call; the effect name is observed, the
/// "smoke when in state 7" reading is inferred.
pub unsafe fn da_pl_base_set_sand_funsui_land_effect(player: usize) -> bool {
    // observed 0x8004CD30/0x8004CD34: `lwz` + `cmpwi 7`.
    let matched = crate::game::layouts::DaPlBase::at(player as usize).state() == 7;
    if matched {
        // observed 0x8004CD3C: `lbz` + `extsb` (signed player index);
        // 0x8004CD44: position = player + 0xAC.
        let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
        call6(
            0x8008_FB60,
            owner,
            0x8030_7E50 /* "Wm_mr_spsmoke" in main.dol */,
            0,
            (player + ACTOR_POS) as u32,
            0,
            0,
        );
    }
    matched
}

// ---------------------------------------------------------------------------
// Cluster: motion and animation-rate helpers (0x8004B290..0x8004C4F0)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8004B290 - "can play the fast animation" predicate
// ---------------------------------------------------------------------------

/// Reports whether the actor may enter the fast animation path, and calls the
/// class slot that starts it when so.
///
/// The result is `0` when either
/// * the horizontal speed `+0x10C` is `<= 0.0` **and** bit `0x00080000` of
///   `+0x10D4` is set, or
/// * bit `0x08` of `+0x10D8` is clear.
///
/// Otherwise the actor's vtable slot `+0x398` is called with the actor and the
/// result is `1`.
///
/// # Original
/// - Ghidra: `FUN_8004B290` at `0x8004B290` (96 bytes)
/// - Symbol: `daPlBase_c::checkSlip()`
/// - Evidence: `work/ghidra/main-gb/export/8004b290_FUN_8004b290.c`
///
/// # Arguments
/// - `player`: gameplay player object. `+0x10C` is `f32` speed; `+0x10D4`
///   and `+0x10D8` are `u32` flag words; `+0x60` is the class vtable.
///
/// # Returns
/// `0` when the path is refused, `1` after the vtable call.
///
/// # Side effects
/// Calls vtable slot `+0x398(actor)` on the `1` path.
///
/// # Safety
/// `player + 0x60` must hold a live vtable and the slot must accept one
/// argument.
///
/// # Confidence
/// medium - the predicate is fully explicit; Ghidra drops the argument of the
/// vtable call, so `player` is passed based on the live `r3` at the call site.
pub unsafe fn da_pl_base_check_slip(player: usize) -> u32 {
    let slow_and_flagged = crate::game::layouts::DBaseActor::at(player as usize).forward_speed() <= 0.0
        && (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0008_0000) != 0;
    if slow_and_flagged || (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x08) == 0 {
        return 0;
    }

    // observed: ELF 8004B2D0 passes only `player` in r3 (leaves r4 untouched).
    call_actor_slot1(player, 0x398);
    1
}

// ---------------------------------------------------------------------------
// 0x8004B2F0 - gated variant of the fast-animation predicate
// ---------------------------------------------------------------------------

/// Same decision as [`da_pl_base_check_slip`], with an extra `+0x10D4 & 0x4000` gate and
/// an animation-state test through [`da_pl_base_is_slip_saka`].
///
/// Returns `0` when:
/// * bit `0x4000` of `+0x10D4` is set;
/// * speed is `<= 0.0` and bit `0x00080000` is set; or
/// * bit `0x08` of `+0x10D8` is clear **and** [`da_pl_base_is_slip_saka`] returns `0`.
///
/// Otherwise calls vtable slot `+0x398(actor)` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8004B2F0` at `0x8004B2F0` (144 bytes)
/// - Symbol: `daPlBase_c::checkCrouchSlip()`
/// - Evidence: `work/ghidra/main-gb/export/8004b2f0_FUN_8004b2f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `0` or `1` as described above.
///
/// # Side effects
/// Calls [`da_pl_base_is_slip_saka`] and possibly vtable slot `+0x398`.
///
/// # Safety
/// As [`da_pl_base_check_slip`].
///
/// # Confidence
/// high - every condition and the vtable call are explicit.
pub unsafe fn da_pl_base_check_crouch_slip(player: usize) -> u32 {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x4000) != 0 {
        return 0;
    }

    let slow_and_flagged = !(crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
        > 0.0)
        && (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0008_0000) != 0;
    if slow_and_flagged
        || (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x08) == 0
            && platform::call1(0x8004_b1c0, player as u32) == 0
    {
        return 0;
    }

    call_actor_slot1(player, 0x398);
    1
}

// ---------------------------------------------------------------------------
// 0x8004B380 - movement-state / animation composite predicate
// ---------------------------------------------------------------------------

/// Reports whether the actor is in one of the "busy" movement states.
///
/// The function only runs when bit `0x01` of `+0x10D4` is set. It reads the
/// movement-state object at `+0xEA4` through four bit-test helpers and pairs
/// some of them with the animation id from `0x80070760` and the direction from
/// `0x800707E0`:
///
/// | condition | result |
/// |---|---|
/// | `+0x10D4 & 0x01 == 0` | `0` (early return) |
/// | `0x8005E500 != 0` | skip to the `0x8005E4F0` test |
/// | animation id `0` and `0x8005E4D0 != 0` | `1` |
/// | animation id non-zero, not `4`, `0x8005E510 != 0` and direction `0` | `1` |
/// | animation id non-zero, not `4`, `0x8005E520 != 0` and direction `1` | `1` |
/// | `0x8005E4F0 != 0` | `1` |
/// | otherwise | `0` |
///
/// # Original
/// - Ghidra: `FUN_8004B380` at `0x8004B380` (224 bytes)
/// - Symbol: `daPlBase_c::checkSlipEndKey()`
/// - Evidence: `work/ghidra/main-gb/export/8004b380_FUN_8004b380.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when one of the movement-state combinations matches, else `0`.
///
/// # Side effects
/// None beyond the state-object and animation-controller queries.
///
/// # Safety
/// `player + 0xEA4` and `player + 0x1EC` must be live.
///
/// # Confidence
/// high - the branch order and masks are visible; the flag names are inferred
/// from the four mask helpers.
pub unsafe fn da_pl_base_check_slip_end_key(player: usize) -> u32 {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x01) == 0 {
        return 0;
    }

    let state = (player + ACTOR_MOVE_STATE) as u32;
    if platform::call1(0x8005_E500, state) == 0 {
        let anim = platform::call1(0x8007_0760, (player + ACTOR_ANIM) as u32);
        if anim == 0 {
            if platform::call1(0x8005_E4D0, state) != 0 {
                return 1;
            }
        } else if anim != 4 {
            let direction_0 = platform::call1(0x8005_E510, state) != 0
                && platform::call1(0x8007_07E0, (player + ACTOR_ANIM) as u32) == 0;
            let direction_1 = platform::call1(0x8005_E520, state) != 0
                && platform::call1(0x8007_07E0, (player + ACTOR_ANIM) as u32) == 1;
            if direction_0 || direction_1 {
                return 1;
            }
        }
    }

    if platform::call1(0x8005_E4F0, state) != 0 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8004B460 - signed animation rate
// ---------------------------------------------------------------------------

/// Returns the actor's animation rate as `Â±4.0`, or `0.0` when the `+0x80`
/// flag is clear.
///
/// When [`da_pl_base_is_saka`] is set, the direction byte from `0x800707E0` selects
/// `+1.0` (direction `0`) or `-1.0` (direction `1`) from `0x8042B840`; the
/// result is multiplied by `4.0f`.
///
/// # Original
/// - Ghidra: `FUN_8004B460` at `0x8004B460` (88 bytes)
/// - Symbol: `daPlBase_c::getSlipMaxSpeedF()`
/// - Evidence: `work/ghidra/main-gb/export/8004b460_FUN_8004b460.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `4.0`, `-4.0`, or `0.0`.
///
/// # Side effects
/// None; one animation-controller query.
///
/// # Safety
/// `player + 0x1EC` must be a live animation controller.
///
/// # Confidence
/// high - the constants were verified in `main.elf`; the table index is only
/// `0` or `1` because `0x800707E0` returns a boolean.
pub unsafe fn da_pl_base_get_slip_max_speed_f(player: usize) -> f32 {
    // observed: Ghidra drops the argument of FUN_8004b1a0; it is `player`.
    if da_pl_base_is_saka(player) == 0 {
        return 0.0;
    }

    let direction =
        platform::call1(0x8007_07E0, (player + ACTOR_ANIM) as u32) as usize;
    ANIM_RATE_MULTIPLIER * platform::read_f32(ANIM_DIR_SCALE + direction * 4)
}

// ---------------------------------------------------------------------------
// 0x8004B4C0 - animation-rate table 0x802EE978
// ---------------------------------------------------------------------------

/// Looks up the first animation-rate table entry for the current animation row
/// and direction.
///
/// # Original
/// - Ghidra: `FUN_8004B4C0` at `0x8004B4C0` (88 bytes)
/// - Symbol: `daPlBase_c::getSakaMaxSpeedRatio(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8004b4c0_FUN_8004b4c0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `direction`: forwarded to `0x80070820`; `1` flips the returned column.
///
/// # Returns
/// `*(f32 *)(0x802EE978 + column * 4 + row * 0xC)`.
///
/// # Side effects
/// None; two animation-controller queries.
///
/// # Safety
/// `player + 0x1EC` must be live; the computed index is unchecked.
///
/// # Confidence
/// high - same shape as [`da_pl_base_get_saka_stop_accele`]; the base table is verified.
///
/// # Ghidra disagreement
/// Ghidra prints one argument and drops `direction`. The sibling
/// [`da_pl_base_get_saka_stop_accele`] and `0x8004BAC0` show that `0x80070820` takes the direction
/// in `r4`; the second argument is preserved here.
pub unsafe fn da_pl_base_get_saka_max_speed_ratio(player: usize, direction: u32) -> f32 {
    let column = platform::call2(
        0x8007_0820,
        (player + ACTOR_ANIM) as u32,
        direction,
    );
    let row = platform::call1(0x8007_0760, (player + ACTOR_ANIM) as u32);
    platform::read_f32(0x802E_E978 + (column as usize) * 4 + (row as usize) * 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8004B580 - animation-rate table 0x802EE9F0
// ---------------------------------------------------------------------------

/// Looks up the second animation-rate table entry for the current animation
/// row and direction.
///
/// # Original
/// - Ghidra: `FUN_8004B580` at `0x8004B580` (88 bytes)
/// - Symbol: `daPlBase_c::getSakaMoveAccele(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8004b580_FUN_8004b580.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `direction`: forwarded to `0x80070820`.
///
/// # Returns
/// `*(f32 *)(0x802EE9F0 + column * 4 + row * 0xC)`.
///
/// # Side effects
/// None.
///
/// # Safety
/// As [`da_pl_base_get_saka_max_speed_ratio`].
///
/// # Confidence
/// high - same shape as [`da_pl_base_get_saka_max_speed_ratio`], different table.
///
/// # Ghidra disagreement
/// As [`da_pl_base_get_saka_max_speed_ratio`]: `direction` is dropped by Ghidra but present in `r4`.
pub unsafe fn da_pl_base_get_saka_move_accele(player: usize, direction: u32) -> f32 {
    let column = platform::call2(
        0x8007_0820,
        (player + ACTOR_ANIM) as u32,
        direction,
    );
    let row = platform::call1(0x8007_0760, (player + ACTOR_ANIM) as u32);
    platform::read_f32(0x802E_E9F0 + (column as usize) * 4 + (row as usize) * 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8004B5E0 - animation-rate table 0x802EEA2C
// ---------------------------------------------------------------------------

/// Looks up the third animation-rate table entry, using the boolean direction
/// from `0x800707E0` instead of `0x80070820`.
///
/// # Original
/// - Ghidra: `FUN_8004B5E0` at `0x8004B5E0` (88 bytes)
/// - Symbol: `daPlBase_c::getIceSakaSlipOffSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/8004b5e0_FUN_8004b5e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `*(f32 *)(0x802EEA2C + column * 4 + row * 0xC)`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0x1EC` must be live; the table index is unchecked.
///
/// # Confidence
/// high - the three address components are explicit.
pub unsafe fn da_pl_base_get_ice_saka_slip_off_speed(player: usize) -> f32 {
    let column = platform::call1(0x8007_07E0, (player + ACTOR_ANIM) as u32);
    let row = platform::call1(0x8007_0760, (player + ACTOR_ANIM) as u32);
    platform::read_f32(0x802E_EA2C + (column as usize) * 4 + (row as usize) * 0x0C)
}

// ---------------------------------------------------------------------------
// 0x8004B640 - clamp horizontal speed from the movement state
// ---------------------------------------------------------------------------

/// Derives a target horizontal speed from the movement state and clamps
/// `+0x10C` toward it.
///
/// The function returns immediately unless `+0x10D4` has bit `0x10000000` or
/// `0x08000000` set. It then:
/// 1. asks `0x8005E7A0(+0xEA4, &entry)` for a state index;
/// 2. if there is no state, stores `0.0` in `+0x110`;
/// 3. otherwise scales `entry[0]` by `0.5` when event flag `0x2B` is clear,
///    or takes the table value unchanged when it is set;
/// 4. writes that value to `+0x110`;
/// 5. if `speed * target < 0.0`, stores `0.0` in `+0x10C`;
/// 6. else if `|target| < |speed|`, stores `target` in `+0x10C`.
///
/// # Original
/// - Ghidra: `FUN_8004B640` at `0x8004B640` (232 bytes)
/// - Symbol: `daPlBase_c::setSandMoveSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/8004b640_FUN_8004b640.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the flag gate passed and `+0x110`/`+0x10C` were updated, else `0`.
///
/// # Side effects
/// Writes `+0x110` and possibly `+0x10C`; queries event flag `0x2B`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object; the stack entry is
/// written by the callee.
///
/// # Confidence
/// high - branches and clamp order are explicit; table and half constant were
/// verified in `main.elf`.
pub unsafe fn da_pl_base_set_sand_move_speed(player: usize) -> u32 {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) == 0 {
        return 0;
    }

    let mut entry = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u32; 5]);
    let has_state = platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        entry.as_mut_ptr() as u32,
    ) != 0;

    let target = if !has_state {
        0.0
    } else {
        let half = platform::call2(0x8005_6CF0, player as u32, 0x2B) == 0;
        let scale =
            platform::read_f32((ANIM_DIR_SCALE as u32).wrapping_add(entry[0] << 2) as usize);
        if half {
            SPEED_HALF * scale
        } else {
            scale
        }
    };
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(target);

    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    if !(speed * target >= 0.0) {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(0.0);
    } else if target.abs() < speed.abs() {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(target);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8004B9A0 - apply the movement scale to the vertical speed
// ---------------------------------------------------------------------------

/// Updates the vertical speed `+0x110` from the movement state and the model
/// scale when [`da_pl_base_set_sand_move_speed`] did not already handle it.
///
/// If the flag gate in [`da_pl_base_set_sand_move_speed`] fails, this function asks
/// `0x8005E7A0(+0xEA4, &entry)` again. With no state it stores `0.0`;
/// otherwise it multiplies the direction scale by the model's first float, or
/// by the model's `+0x08` float when `0x8005E610` reports the alternate model.
///
/// # Original
/// - Ghidra: `FUN_8004B9A0` at `0x8004B9A0` (176 bytes)
/// - Symbol: `daPlBase_c::simpleMoveSpeedSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004b9a0_FUN_8004b9a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x110`; two movement-state queries and one model getter.
///
/// # Safety
/// `player + 0xEA4` and the model returned by `0x80057650` must be live.
///
/// # Confidence
/// medium - the branches are explicit; the meaning of the two model floats is
/// inferred from their use as a scale.
pub unsafe fn da_pl_base_simple_move_speed_set(player: usize) {
    // observed: Ghidra drops the argument of FUN_8004B640; it is `player`.
    if da_pl_base_set_sand_move_speed(player) != 0 {
        return;
    }

    let mut entry = crate::platform::GuestLocal::new( [0u32; 5]);
    let has_state = platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        entry.as_mut_ptr() as u32,
    ) != 0;
    if !has_state {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(0.0);
        return;
    }

    let scale = platform::read_f32(ANIM_DIR_SCALE + (entry[0] as usize) * 4);
    // observed: the model getter is called *inside* each branch, after the
    // 0x8005E610 query; the call order is preserved.
    if platform::call1(0x8005_E610, (player + ACTOR_MOVE_STATE) as u32) == 0 {
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(scale * platform::read_f32(speed_data));
    } else {
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(scale * ActUnk8004b9a0SpeedDataView::at(speed_data).unk_8());
    }
}

// ---------------------------------------------------------------------------
// 0x8004BA50 - choose the horizontal-speed branch
// ---------------------------------------------------------------------------

/// Chooses between the normal horizontal-speed update and a direct copy from
/// the model transform.
///
/// When `+0x10D4` has neither bit `0x10000000` nor `0x08000000`, the function
/// queries event flag `0x30` and calls `0x8004BAC0(player, flag)`. Otherwise it
/// copies the model's `+0x1C` word into the actor's `+0x11C`.
///
/// # Original
/// - Ghidra: `FUN_8004BA50` at `0x8004BA50` (112 bytes)
/// - Symbol: `daPlBase_c::grandPowerSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004ba50_FUN_8004ba50.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the untranslated `0x8004BAC0` or writes `+0x11C`.
///
/// # Safety
/// `player` must be live; the model getter must return a transform object
/// with a readable `+0x1C` word.
///
/// # Confidence
/// medium - the branch is explicit; the role of model `+0x1C` is inferred
/// from the speed field it feeds.
pub unsafe fn da_pl_base_grand_power_set(player: usize) {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) == 0 {
        let flag = platform::call2(0x8005_6CF0, player as u32, 0x30) != 0;
        // unknown: 0x8004BAC0 is the untranslated horizontal-speed dispatcher.
        platform::call2(0x8004_BAC0, player as u32, flag as u32);
    } else {
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(f32::from_bits(ActUnk8004ba50SpeedDataView::at(speed_data).unk_1c()));
    }
}

// ---------------------------------------------------------------------------
// 0x8004C4F0 - choose the landing-speed branch
// ---------------------------------------------------------------------------

/// Chooses the landing/ground-speed branch based on `+0x106C` and a movement
/// query.
///
/// With `+0x106C == 0`, `0x8005E740(+0xEA4)` selects `0x8004C620` when it
/// returns `0`, and `0x8004C560` otherwise. A non-zero `+0x106C` simply clears
/// the speed field `+0x114` to `0.0`.
///
/// # Original
/// - Ghidra: `FUN_8004C4F0` at `0x8004C4F0` (100 bytes)
/// - Symbol: `daPlBase_c::setJumpGravity()`
/// - Evidence: `work/ghidra/main-gb/export/8004c4f0_FUN_8004c4f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one of two untranslated speed helpers or writes `+0x114 = 0.0`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// high - one branch and two calls are explicit.
pub unsafe fn da_pl_base_set_jump_gravity(player: usize) {
    if (crate::game::layouts::DaPlBase::at(player as usize).unk_106c() as i32) == 0 {
        if platform::call1(0x8005_E740, (player + ACTOR_MOVE_STATE) as u32) == 0 {
            platform::call1(0x8004_C620, player as u32);
        } else {
            platform::call1(0x8004_C560, player as u32);
        }
    } else {
        crate::game::layouts::DBaseActor::at(player as usize).set_gravity(0.0);
    }
}

// ---------------------------------------------------------------------------
// Cluster: landing and effect helpers (0x8004CD80..0x8004D210)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8004CD80 - landing effect dispatch
// ---------------------------------------------------------------------------

/// Dispatches the landing/smoke effect after the actor's `+0x01` state bit is
/// set.
///
/// If `+0x10D4` has neither `0x10000000` nor `0x08000000`, the function first
/// calls [`da_pl_base_set_sand_funsui_land_effect`] (the state-7 smoke path); when that returns `0` and
/// `param_2 == 1`, it calls `0x8004CC10(player)`. In the flag-set case it calls
/// `0x8004D510(player)` and sets event flag `0x0E` through `0x80056C70`.
///
/// # Original
/// - Ghidra: `FUN_8004CD80` at `0x8004CD80` (120 bytes)
/// - Symbol: `daPlBase_c::setStartJumpEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004cd80_FUN_8004cd80.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: `1` enables the extra `0x8004CC10` landing effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn effects and sets event flag `0x0E`.
///
/// # Safety
/// `player` must be live; the effect system must be initialised.
///
/// # Confidence
/// medium - the flow is explicit; `0x8004D510` has no printed argument, so
/// `player` is supplied from the live `r3`.
pub unsafe fn da_pl_base_set_start_jump_effect(player: usize, param_2: u32) {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x01) == 0 {
        return;
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) == 0 {
        if !da_pl_base_set_sand_funsui_land_effect(player) && param_2 == 1 {
            platform::call1(0x8004_CC10, player as u32);
        }
    } else {
        // observed: Ghidra prints FUN_8004D510() with no argument; r3 still
        // holds `player` at the call.
        platform::call1(0x8004_D510, player as u32);
        platform::call2(0x8005_6C70, player as u32, 0x0E);
    }
}

// ---------------------------------------------------------------------------
// 0x8004CE00 - alternate landing effect dispatch
// ---------------------------------------------------------------------------

/// Alternate landing path: calls vtable slot `+0x414` first, then the same
/// state-7/`0x8004CC10` decision as [`da_pl_base_set_start_jump_effect`].
///
/// # Original
/// - Ghidra: `FUN_8004CE00` at `0x8004CE00` (100 bytes)
/// - Symbol: `daPlBase_c::setLandJumpEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004ce00_FUN_8004ce00.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: `1` enables the extra `0x8004CC10` landing effect.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the actor's vtable slot `+0x414` and may spawn effects.
///
/// # Safety
/// `player` must be live and its vtable must provide slot `+0x414`.
///
/// # Confidence
/// high - both calls and the guards are literal in the listing.
pub unsafe fn da_pl_base_set_land_jump_effect(player: usize, param_2: u32) {
    // `r4` is still `param_2` at the virtual call (`0x8004CE10 mr r31,r4`;
    // nothing writes `r4` before `0x8004CE28 bcctr`).
    call_actor_slot(player, 0x414, param_2);
    if !da_pl_base_set_sand_funsui_land_effect(player) && param_2 == 1 {
        platform::call1(0x8004_CC10, player as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8004CE70 - foot-water effect
// ---------------------------------------------------------------------------

/// Spawns the `Wm_mr_foot_water` effect at the actor's position, with a scale
/// selected by the actor's `+0xE8` virtual slot.
///
/// The slot is called as `slot(actor, -1)`; its low byte indexes the nine-entry
/// scale table at `0x802EEACC`. The effect position is the actor position
/// `(+0xAC, +0xB0, +0xB4)` with the Y component raised by `10.0 * scale`; the
/// scale vector passed to `0x8008FBA0` is `(scale, scale, scale)`.
///
/// # Original
/// - Ghidra: `FUN_8004CE70` at `0x8004CE70` (176 bytes)
/// - Symbol: `daPlBase_c::setSlipOnWaterEffect(mEf::levelEffect_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8004ce70_FUN_8004ce70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `owner`: second argument of `0x8008FBA0`; callers pass a manager/scene
///   pointer (`player + 0x820` or `player + 0x948` from the siblings).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One vtable call and one effect-system call (`0x8008FBA0`, seven arguments).
///
/// # Safety
/// `player` must be live; the effect system must be initialised; `owner` must
/// be the object expected by `0x8008FBA0`.
///
/// # Confidence
/// medium - the call shape and string are observed; the scale table's role is
/// inferred from its use as the effect size.
pub unsafe fn da_pl_base_set_slip_on_water_effect(player: usize, owner: u32) {
    let raw_scale = call_actor_slot(player, 0xE8, 0xFFFF_FFFF);
    let scale = RecFootWaterScale::at(FOOT_WATER_SCALE).arr_0_x4(raw_scale as u8 as usize);

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits();
    position[1] = (crate::game::layouts::DBaseActor::at(player as usize).pos().y() + FOOT_WATER_Y * scale).to_bits();
    position[2] = crate::game::layouts::DBaseActor::at(player as usize).pos().z().to_bits();
    let scale_vector = crate::platform::GuestLocal::new( [scale.to_bits(); 3]);

    let owner_index = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
    call7(
        0x8008_FBA0,
        owner_index,
        owner,
        0x8030_7E60 /* "Wm_mr_foot_water" in main.dol */,
        0,
        position.as_ptr() as u32,
        0,
        scale_vector.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8004CFD0 - brake-smoke effect
// ---------------------------------------------------------------------------

/// Spawns the brake-smoke effect, or delegates to [`da_pl_base_set_slip_on_water_effect`] in state `5`.
///
/// The effect name is selected from the pointer table at `0x80308030` with
/// index `state * 2 + (stage != 3)`, where `state` is `+0x111C` and `stage` is
/// `+0x1090`. The effect position block is at `player + 0x948`.
///
/// # Original
/// - Ghidra: `FUN_8004CFD0` at `0x8004CFD0` (100 bytes)
/// - Symbol: `daPlBase_c::setBrakeSmokeEffect(mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/8004cfd0_FUN_8004cfd0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: forwarded as the fifth argument of `0x8008FC80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`da_pl_base_set_slip_on_water_effect`] or `0x8008FC80` (seven arguments).
///
/// # Safety
/// `player` must be live; the selected table entry must be a readable string
/// pointer; the effect system must be initialised.
///
/// # Confidence
/// medium - the table indexing and call shape are explicit; the meaning of
/// `param_2` and the string contents are inferred from the sibling effects.
pub unsafe fn da_pl_base_set_brake_smoke_effect(player: usize, param_2: u32) {
    let state = crate::game::layouts::DaPlBase::at(player as usize).state() as i32;
    if state == 5 {
        da_pl_base_set_slip_on_water_effect(player, (player + 0x948) as u32);
        return;
    }

    let stage_is_three = ((crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32) != 3) as i32;
    // observed: the C multiplies a signed `int` and adds the unsigned flag;
    // the signed index is preserved so a negative state reads before the table
    // exactly as the original would (no bounds check).
    let index = (state as isize)
        .wrapping_mul(2)
        .wrapping_add(stage_is_three as isize);
    let name = platform::read_u32(
        (BRAKE_SMOKE_TABLE as isize).wrapping_add(index * 4) as usize,
    );
    let owner_index = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
    call7(
        0x8008_FC80,
        owner_index,
        (player + 0x948) as u32,
        name,
        0,
        param_2,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8004D210 - one-shot interface teardown
// ---------------------------------------------------------------------------

/// Calls the interface object's vtable slot `+0x14` and clears the `+0x5AC`
/// latch when it was `1`.
///
/// # Original
/// - Ghidra: `FUN_8004D210` at `0x8004D210` (76 bytes)
/// - Symbol: `daPlBase_c::fadeOutTurnEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004d210_FUN_8004d210.c`
///
/// - observed: `lwzu r12,0x494(r3)` makes `r3` the interface; `r4` is never
///   written, so the slot `+0x14` call gets the incoming `r4` untouched.
///
/// # Arguments
/// - `player`: object owning the interface at `+0x494`.
/// - `arg4`: the incoming `r4`, passed on to the virtual call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and `player + 0x5AC = 0`.
///
/// # Safety
/// `player + 0x494` must hold a live interface whose vtable has slot `+0x14`.
///
/// # Confidence
/// medium - the latch and vtable slot are explicit; the base slot
/// (`0x802D7CE0`, table `0x803507B8`) does not read `r4`.
pub unsafe fn da_pl_base_fade_out_turn_effect(player: usize, arg4: u32) {
    if DaPlBase::at(player as usize).unk_5ac() == 1 {
        let interface = player + 0x494;
        call_interface_slot(interface, 0x14, arg4);
        DaPlBase::at(player as usize).set_unk_5ac(0);
    }
}

// ---------------------------------------------------------------------------
// Cluster: player state lookup (0x8004D5A0)
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8004D5A0 - preview-id lookup
// ---------------------------------------------------------------------------

/// Copies the preview id for the current player state from the int table at
/// `0x802EEAF0` into `+0xE9C`.
///
/// # Original
/// - Ghidra: `FUN_8004D5A0` at `0x8004D5A0` (28 bytes)
/// - Symbol: `daPlBase_c::setSoundPlyMode()`
/// - Evidence: `work/ghidra/main-gb/export/8004d5a0_FUN_8004d5a0.c`
///
/// # Arguments
/// - `player`: object with a state index at `+0x1090`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE9C`.
///
/// # Safety
/// The state index must stay inside the eight-entry table; the original does
/// no bounds check.
///
/// # Confidence
/// high - the table values were verified in `main.elf`.
pub unsafe fn da_pl_base_set_sound_ply_mode(player: usize) {
    let index = (DaPlBase::at(player as usize).powerup() as i32) as isize;
    let entry = (PREVIEW_ID_TABLE as isize).wrapping_add(index * 4) as usize;
    DaPlBase::at(player as usize).set_unk_e9c(FBase::at(entry).id());
}

// ---------------------------------------------------------------------------
// 0x8004BAC0 - horizontal-speed dispatcher
// ---------------------------------------------------------------------------

/// Chooses the horizontal animation/speed branch from the actor's fast-animation
/// predicate, movement state and event flags.
///
/// The function is the shared dispatcher used by the player state machine:
/// * when [`da_pl_base_is_saka`] is clear, it either writes a small `0.05`/`0.09`
///   animation rate and calls [`da_pl_base_ice_power_change`], or hands off to `0x8004BC80`;
/// * otherwise it takes the signed direction from the speed sign, reads
///   [`da_pl_base_get_saka_move_accele`], refines the rate through `0x80070820` and the
///   `0x802EEAC0` table, and finally consults the movement entry from
///   `0x8005E7A0` to choose [`da_pl_base_get_saka_stop_accele`], the model's `+0x18` float, or the
///   normal rate.
///
/// # Original
/// - Ghidra: `FUN_8004BAC0` at `0x8004BAC0` (440 bytes)
/// - Symbol: `daPlBase_c::slipPowerSet(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004bac0_FUN_8004bac0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: `1` selects the short animation-rate branch, `0` the full
///   movement-state branch. The value is also forwarded to [`da_pl_base_ice_power_change`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C` (animation rate) many times; calls the movement query
/// `0x8005E7A0`, the animation controller `0x80070820`, the model getter
/// `0x80057650`, and the event-flag test `0x80056CF0`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object, and `player + 0x1EC`
/// a live animation controller.
///
/// # Confidence
/// medium - the control flow and constants were verified against `main.elf`;
/// the individual state meanings are inferred from their use.
pub unsafe fn da_pl_base_slip_power_set(player: usize, param_2: u32) {
    let da_pl_base_ice_power_change = crate::platform::guest_fn!(0x8004_C1E0usize, fn(usize, u32));
    let da_pl_base_get_saka_move_accele =
        crate::platform::guest_fn!(0x8004_B580usize, fn(usize, u32) -> f32);
    let da_pl_base_get_saka_stop_accele =
        crate::platform::guest_fn!(0x8004_B520usize, fn(usize, u32) -> f32);
    if crate::platform::guest_fn!(0x8004_B1A0usize, fn(usize) -> u32)(player) == 0 {
        if param_2 == 1 {
            // observed 0x8004BB24: event flag 0x31 picks 0.05, clear picks 0.09.
            let rate = if platform::call2(0x8005_6CF0, player as u32, 0x31) == 0 {
                ANIM_RATE_FAST
            } else {
                ANIM_RATE_SLOW
            };
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(rate);
            da_pl_base_ice_power_change(player, 1);
        } else {
            // observed: 0x8004BC80 is the full animation-rate selection path;
            // it reads the same pose state and is called only here.
            crate::platform::guest_fn!(0x8004_BC80usize, fn(usize))(player);
        }
        return;
    }

    // observed 0x8004BAF8: `fcmpu` / `bge` skips the assignment, so the byte
    // is 1 only when `speed < 0.0`; it is reused by the 0x8004B520 lookup.
    let mut entry = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    entry[1] = (crate::game::layouts::DBaseActor::at(player as usize).forward_speed() < 0.0) as u32;
    crate::game::layouts::DBaseActor::at(player as usize)
        .set_accel(da_pl_base_get_saka_move_accele(player, entry[1]));

    if platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        entry.as_mut_ptr() as u32,
    ) != 0
    {
        // observed 0x8004BB2C..0x8004BB50: the animation controller returns a
        // column that indexes the 1.1/0.9/1.0 table.
        let column = platform::call2(0x8007_0820, (player + ACTOR_ANIM) as u32, entry[0] & 0xFF);
        let factor = platform::read_f32(ANIM_RATE_TABLE_B + (column as usize) * 4);
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(crate::game::layouts::DBaseActor::at(player as usize).accel() * factor);
    }

    if param_2 == 0 {
        if platform::call2(
            0x8005_E7A0,
            (player + ACTOR_MOVE_STATE) as u32,
            (entry.as_mut_ptr() as u32).wrapping_add(4),
        ) == 0
        {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_accel(da_pl_base_get_saka_stop_accele(player, entry[1] & 0xFF));
            if platform::call2(0x8005_6CF0, player as u32, 0x89) != 0 {
                crate::game::layouts::DBaseActor::at(player as usize).set_accel(
                    ANIM_RATE_BOOST * crate::game::layouts::DBaseActor::at(player as usize).accel(),
                );
            }
        } else {
            // observed 0x8004BBB0: terrain byte at +0x348 indexes the
            // 16-entry direction/scale table at 0x8042B840.
            let terrain = crate::game::layouts::DActor::at(player as usize).facing() as usize;
            let scaled = crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
                * platform::read_f32(ANIM_DIR_SCALE + terrain * 4);
            if scaled < 0.0 {
                let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
                crate::game::layouts::DBaseActor::at(player as usize)
                    .set_accel(ActUnk8004bac0SpeedDataView::at(speed_data).unk_18());
                if platform::call2(0x8005_6CF0, player as u32, 0x89) == 0 {
                    return;
                }
                crate::game::layouts::DBaseActor::at(player as usize).set_accel(
                    ANIM_RATE_BOOST * crate::game::layouts::DBaseActor::at(player as usize).accel(),
                );
                return;
            }
        }
    }

    da_pl_base_ice_power_change(player, param_2);
}

// ---------------------------------------------------------------------------
// 0x8004C1E0 - scale the animation rate from the pose state
// ---------------------------------------------------------------------------

/// Scales `+0x11C` (animation rate) by one of `0.375`, `0.25` or `0.004`
/// according to the three-way pose state and the movement entry.
///
/// It only acts when [`da_pl_base_get_power_change_type`] returns `1`, or `2` with `param_2 == 1`.
/// With a zero target speed `+0x110`, a fast-animation or `0.5 <= |speed|`
/// gate chooses `0.375`, otherwise the rate becomes `0.004`. With a non-zero
/// target, a negative `speed * target` still applies `0.375`; otherwise the
/// low-speed (`|speed| < 0.5`) case applies `0.25`.
///
/// # Original
/// - Ghidra: `FUN_8004C1E0` at `0x8004C1E0` (292 bytes)
/// - Symbol: `daPlBase_c::icePowerChange(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004c1e0_FUN_8004c1e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: forwarded from [`da_pl_base_slip_power_set`]; `1` treats pose state `2` as
///   active.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`; calls [`da_pl_base_get_power_change_type`] and [`da_pl_base_is_saka`].
///
/// # Safety
/// `player` must point to a readable/writable player object.
///
/// # Confidence
/// high - every constant and branch was checked against the instruction
/// stream at `0x8004C1E0..0x8004C304`.
pub unsafe fn da_pl_base_ice_power_change(player: usize, param_2: u32) {
    let da_pl_base_is_saka = crate::platform::guest_fn!(0x8004_B1A0usize, fn(usize) -> u32);
    let pose = crate::platform::guest_fn!(0x8004_BF00usize, fn(usize, u32) -> u32)(player, 0);
    if pose != 1 && !(pose == 2 && param_2 == 1) {
        return;
    }

    let target = crate::game::layouts::DBaseActor::at(player as usize).forward_speed_target();
    if target == 0.0 {
        // observed 0x8004C2A8: fast animation or |speed| >= 0.5 keeps 0.375.
        if da_pl_base_is_saka(player) != 0
            || 0.5 <= crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs()
        {
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_DAMP * crate::game::layouts::DBaseActor::at(player as usize).accel());
        } else {
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_STOP);
        }
        return;
    }

    if 0.0 <= crate::game::layouts::DBaseActor::at(player as usize).forward_speed() * target {
        if param_2 != 0 {
            return;
        }
        if da_pl_base_is_saka(player) == 0 {
            if crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs() < 0.5 {
                crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_DAMP_LOW * crate::game::layouts::DBaseActor::at(player as usize).accel());
            }
        } else {
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_DAMP * crate::game::layouts::DBaseActor::at(player as usize).accel());
        }
    } else {
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_DAMP * crate::game::layouts::DBaseActor::at(player as usize).accel());
    }
}

// ---------------------------------------------------------------------------
// 0x8004C480 - choose the ground/air speed source
// ---------------------------------------------------------------------------

/// Updates the target speed `+0x114` from the model or the landing helper.
///
/// When event flag `0x98` is clear, the ground flag bit `0x00000001` of
/// `+0x10D4` selects between [`da_pl_base_set_jump_gravity`] (flag clear) and the actor's
/// vtable `+0x3C4` first float (flag set).
///
/// # Original
/// - Ghidra: `FUN_8004C480` at `0x8004C480` (108 bytes)
/// - Symbol: `daPlBase_c::gravitySet()`
/// - Evidence: `work/ghidra/main-gb/export/8004c480_FUN_8004c480.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114`; may call [`da_pl_base_set_jump_gravity`] or the vtable `+0x3C4` method.
///
/// # Safety
/// `player + 0x60` must hold a live vtable when the flag is set.
///
/// # Confidence
/// high - the branch and the `lfs 0(r3)` copy were verified in `main.elf`.
pub unsafe fn da_pl_base_gravity_set(player: usize) {
    if platform::call2(0x8005_6CF0, player as u32, 0x98) != 0 {
        return;
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) == 0 {
        da_pl_base_set_jump_gravity(player);
    } else {
        let model = call_actor_slot1(player, 0x3C4) as usize;
        crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(FBase::at(model).id()));
    }
}

// ---------------------------------------------------------------------------
// 0x8004C560 - landing-speed table (stride 0x14)
// ---------------------------------------------------------------------------

/// Picks the landing-speed entry whose threshold is below `+0xEC`.
///
/// The actor's vtable `+0x3C4` returns a structure: `+0x44` is the default
/// speed, `+0x04 + i*4` are five thresholds, and `+0x30 + i*4` the matching
/// speeds. The function copies the first threshold that is strictly below
/// `+0xEC`; when none matches it leaves the default in place.
///
/// # Original
/// - Ghidra: `FUN_8004C560` at `0x8004C560` (184 bytes)
/// - Symbol: `daPlBase_c::setButtonJumpGravity()`
/// - Evidence: `work/ghidra/main-gb/export/8004c560_FUN_8004c560.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114`; calls vtable `+0x3C4` up to eleven times.
///
/// # Safety
/// `player + 0x60` must hold a live vtable whose `+0x3C4` method returns a
/// readable structure.
///
/// # Confidence
/// high - the loop bound, strides and stores were verified in `main.elf`.
pub unsafe fn da_pl_base_set_button_jump_gravity(player: usize) {
    let table = call_actor_slot1(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(ActUnk8004c560TableArr::at(table).unk_44());

    let mut i = 0usize;
    while i < 5 {
        // The original re-invokes the virtual getter for every probe.
        let table = call_actor_slot1(player, 0x3C4) as usize;
        if ActUnk8004c560TableArr::at(table).arr_4_x4(i) < crate::game::layouts::DBaseActor::at(player as usize).speed().y() {
            let table = call_actor_slot1(player, 0x3C4) as usize;
            crate::game::layouts::DBaseActor::at(player as usize).set_gravity(ActUnk8004c560TableArr::at(table).arr_30_x4(i));
            return;
        }
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8004C620 - landing-speed table (stride 0x18)
// ---------------------------------------------------------------------------

/// Picks the landing-speed entry from the alternate table layout.
///
/// This is the sibling of [`da_pl_base_set_button_jump_gravity`]: it first requests movement mode `4`
/// from `0x8005E460` when `+0xEC <= 1.5`, then copies the default `+0x2C` and
/// probes five thresholds at `+0x04 + i*4`, storing `+0x18 + i*4` on a match.
///
/// # Original
/// - Ghidra: `FUN_8004C620` at `0x8004C620` (220 bytes)
/// - Symbol: `daPlBase_c::setNormalJumpGravity()`
/// - Evidence: `work/ghidra/main-gb/export/8004c620_FUN_8004c620.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8005E460(+0xEA4, 4)`; writes `+0x114`; calls vtable `+0x3C4`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable and `+0xEA4` a live movement state.
///
/// # Confidence
/// high - the `1.5` threshold (`0x8042B89C`), offsets and loop were verified.
pub unsafe fn da_pl_base_set_normal_jump_gravity(player: usize) {
    if crate::game::layouts::DBaseActor::at(player as usize).speed().y() <= 1.5 {
        platform::call2(0x8005_E460, (player + ACTOR_MOVE_STATE) as u32, 4);
    }

    let table = call_actor_slot1(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(ActUnk8004c620TableArr::at(table).unk_2c());

    let mut i = 0usize;
    while i < 5 {
        let table = call_actor_slot1(player, 0x3C4) as usize;
        if ActUnk8004c620TableArr::at(table).arr_4_x4(i) < crate::game::layouts::DBaseActor::at(player as usize).speed().y() {
            let table = call_actor_slot1(player, 0x3C4) as usize;
            crate::game::layouts::DBaseActor::at(player as usize).set_gravity(ActUnk8004c620TableArr::at(table).arr_18_x4(i));
            return;
        }
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x8004CB30 - landing-smoke dispatcher
// ---------------------------------------------------------------------------

/// Spawns the landing smoke/sound variant for the current player state.
///
/// State `7` delegates to [`da_pl_base_set_sand_funsui_land_effect`] (the state-7 smoke path). State `5`
/// builds a scale vector (`1.0`, or `0.6` in water, or `0.8` on ground) and
/// calls `0x8008FB60`; every other state calls `0x8008FC40` with the same
/// effect-name table but no scale vector.
///
/// # Original
/// - Ghidra: `FUN_8004CB30` at `0x8004CB30` (220 bytes)
/// - Symbol: `daPlBase_c::setLandSmokeEffect(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004cb30_FUN_8004cb30.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: variant index into the `state * 3 + variant` name table
///   (usually `0`, `1` or `2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn an effect and set no actor fields.
///
/// # Safety
/// The table index is unchecked; `state * 3 + param_2` must stay inside the
/// 30-entry table at `0x80307D8C`.
///
/// # Confidence
/// medium - the branch, scales and name table were verified; the trigger roles
/// are inferred from the `Wm_mr_landsmoke*` strings.
pub unsafe fn da_pl_base_set_land_smoke_effect(player: usize, param_2: u32) {
    let state = (DaPlBase::at(player).state()) as i32;
    if state == 7 {
        // observed: Ghidra prints 0x8004CD20() without an argument; `r3` is
        // still `player` at the call.
        let _ = da_pl_base_set_sand_funsui_land_effect(player);
        return;
    }

    let index = (state as usize) * 3 + param_2 as usize;
    let name = platform::read_u32(LAND_SMOKE_TABLE + index * 4);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;

    if state == 5 {
        let mut scale = 1.0f32;
        let stage = crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32;
        if stage == 3 {
            scale = LAND_SMOKE_SCALE_WATER;
        } else if stage == 0 {
            scale = LAND_SMOKE_SCALE_GROUND;
        }
        let mut scale3 = crate::platform::GuestLocal::new( [0u32; 3]);
        for slot in scale3.iter_mut() {
            *slot = scale.to_bits();
        }
        call6(
            0x8008_FB60,
            owner,
            name,
            0,
            (player + ACTOR_POS) as u32,
            0,
            scale3.as_ptr() as u32,
        );
    } else {
        call6(
            0x8008_FC40,
            owner,
            name,
            0,
            (player + ACTOR_POS) as u32,
            0,
            0,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8004CC10 - landing-smoke effect with terrain scale
// ---------------------------------------------------------------------------

/// Spawns `Wm_mr_cmnlandsmoke` (or the sound-only variant) at the actor
/// position, using a terrain-dependent scale.
///
/// The position is `(+0xAC, +0xB0, +0xB4)`; when the scene query
/// `0x800CD2C0(player)` is non-zero, `+0x38F` is zero and `+0x1035 == 1`, the
/// Z coordinate is replaced by `3700.0`. The scale is one word from the BSS
/// table `0x80370DA8`, indexed by a terrain byte reached through
/// `+0xDE8 -> +0x04 -> +0x152`.
///
/// If flag `0x04000000` of `+0x10D4` is clear, `Wm_mr_cmnlandsmoke` is spawned.
/// Otherwise state `7` delegates to [`da_pl_base_set_sand_funsui_land_effect`], and when the
/// `0x18000000` mask is clear `Wm_mr_cmnsndlandsmk` is spawned instead.
///
/// # Original
/// - Ghidra: `FUN_8004CC10` at `0x8004CC10` (272 bytes)
/// - Symbol: `daPlBase_c::setLandSmokeEffectLight()`
/// - Evidence: `work/ghidra/main-gb/export/8004cc10_FUN_8004cc10.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One scene query (`0x800CD2C0`) and at most one effect call
/// (`0x8008FB60`, six arguments); may call [`da_pl_base_set_sand_funsui_land_effect`].
///
/// # Safety
/// `player + 0xDE8` and its `+0x04` object must be readable; the terrain index
/// is unchecked against the table size.
///
/// # Confidence
/// medium - the branches, flags and string names are observed; the terrain
/// table's exact length is unknown.
pub unsafe fn da_pl_base_set_land_smoke_effect_light(player: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits();
    position[1] = DBaseActor::at(player).pos().y().to_bits();
    position[2] = DBaseActor::at(player).pos().z().to_bits();

    // observed 0x8004CC3C: `r3` is still `player`; Ghidra drops the argument.
    if platform::call1(0x800C_D2C0, player as u32) != 0
        && crate::game::layouts::DActor::at(player as usize).layer() == 0
        && crate::game::layouts::DaPlBase::at(player as usize).unk_1035() == 1
    {
        position[2] = LAND_SMOKE_Z.to_bits();
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let terrain_object = DPyMdlMng::at(sub).model() as usize;
    let terrain = DPyMdlBase::at(terrain_object).unk_152() as usize;
    let scale = platform::read_u32(TERRAIN_SCALE_TABLE + terrain * 4);
    let scale3 = crate::platform::GuestLocal::new( [scale; 3]);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0400_0000) == 0 {
        call6(
            0x8008_FB60,
            owner,
            0x8030_7E3C /* "Wm_mr_cmnlandsmoke" in main.dol */,
            0,
            position.as_ptr() as u32,
            0,
            scale3.as_ptr() as u32,
        );
    } else if (DaPlBase::at(player).state()) as i32 == 7 {
        let _ = da_pl_base_set_sand_funsui_land_effect(player);
    } else if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) == 0 {
        call6(
            0x8008_FB60,
            owner,
            0x8030_7E28 /* "Wm_mr_cmnsndlandsmk" in main.dol */,
            0,
            position.as_ptr() as u32,
            0,
            scale3.as_ptr() as u32,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8004CF20 - slip-smoke effect
// ---------------------------------------------------------------------------

/// Spawns the slip smoke for the current state, or foot-water when state is 5.
///
/// State `5` delegates to [`da_pl_base_set_slip_on_water_effect`] with the owner object at `+0x820`.
/// Every other state asks `0x800D5790` for the actor sub-object's position
/// (one float) and calls `0x8008FC80` with the `Wm_mr_slipsmoke*` name selected
/// by `state * 2 + (stage != 3)`.
///
/// # Original
/// - Ghidra: `FUN_8004CF20` at `0x8004CF20` (164 bytes)
/// - Symbol: `daPlBase_c::setSlipSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004cf20_FUN_8004cf20.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D5790` and the effect spawner `0x8008FC80`; may call
/// [`da_pl_base_set_slip_on_water_effect`].
///
/// # Safety
/// `player + 0xDE8` must lead to a live actor sub-object.
///
/// # Confidence
/// medium - the index expression and table base `0x80307F18` are observed; the
/// `state * 2` grouping is inferred from the string pairs.
pub unsafe fn da_pl_base_set_slip_smoke_effect(player: usize) {
    if (DaPlBase::at(player).state()) as i32 == 5 {
        da_pl_base_set_slip_on_water_effect(player, (player + 0x820) as u32);
        return;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let owner_object = DPyMdlMng::at(sub).model();
    let mut position = crate::platform::GuestLocal::new( [0u32; 5]);
    platform::call3(0x800D_5790, owner_object, position.as_mut_ptr() as u32, 1);

    let state = (DaPlBase::at(player).state()) as i32;
    let stage_is_not_water = ((crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32) != 3) as isize;
    let index = (state as isize) * 2 + stage_is_not_water;
    let name = platform::read_u32((SLIP_SMOKE_TABLE as isize + index * 4) as usize);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;

    call7(
        0x8008_FC80,
        owner,
        (player + 0x820) as u32,
        name,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x8004D040 - turn effect and turn-sound table
// ---------------------------------------------------------------------------

/// Plays the turn sound/effect for the current state and refreshes the turn
/// smoke when the actor is moving.
///
/// While `+0x10C` is non-zero the function lazily fills the 13-byte sound-id
/// table at `0x803546F8` and calls `0x80057F60(player, table[state], 0)`.
/// It then asks `0x800D5790` for the scene position. Unless state is `5` and
/// the actor is still above `+0x1138 - 4.0`, it either reuses the active
/// interface at `+0x494` (when `+0x5AC == 1` and `+0x5A8 == state`) or spawns
/// the `Wm_mr_turn_*` effect and records that state.
///
/// # Original
/// - Ghidra: `FUN_8004D040` at `0x8004D040` (456 bytes)
/// - Symbol: `daPlBase_c::setTurnSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004d040_FUN_8004d040.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the BSS table `0x803546F8`, the BSS flag `0x80429C8A`, `+0x5A8` and
/// `+0x5AC`; calls the interface's `+0xB0` slot or `0x8008FBF0`.
///
/// # Safety
/// The state index into `0x803546F8` and `0x80308188` is unchecked; the
/// interface at `+0x494` must be live when `+0x5AC == 1`.
///
/// # Confidence
/// medium - the table contents, state fields and branches were read from the
/// image; the semantic meaning of state `5` is inferred.
pub unsafe fn da_pl_base_set_turn_smoke_effect(player: usize) {
    let initial_state = (DaPlBase::at(player).state()) as i32;

    if crate::game::layouts::DBaseActor::at(player as usize).forward_speed() != 0.0 {
        if platform::read_u8(TURN_SOUND_TABLE_READY) == 0 {
            // observed 0x8004D068..0x8004D0AC: 13 sound ids, first-use init.
            const IDS: [u8; 13] = [
                0xEC, 0xEE, 0xEF, 0xED, 0xEC, 0xF0, 0xEC, 0xEF, 0xEC, 0xEF, 0xEC, 0xEC, 0xEC,
            ];
            for (i, id) in IDS.iter().enumerate() {
                // `stw`: one word per id (0x8004D090..0x8004D0C0).
                platform::write_u32(TURN_SOUND_TABLE + i * 4, *id as u32);
            }
            platform::write_u8(TURN_SOUND_TABLE_READY, 1);
        }
        let sound = platform::read_u32(TURN_SOUND_TABLE + initial_state as usize * 4);
        platform::call3(0x8005_7F60, player as u32, sound, 0);
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let owner_object = DPyMdlMng::at(sub).model();
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    platform::call3(0x800D_5790, owner_object, position.as_mut_ptr() as u32, 1);

    // observed 0x8004D0A8: the state is re-read after the scene query.
    let state = (DaPlBase::at(player).state()) as i32;
    if state == 5
        && !(crate::game::layouts::DaPlBase::at(player as usize).unk_1138() - 4.0
            <= DBaseActor::at(player).pos().y())
    {
        // observed 0x8004D124: `r4` is whatever `0x800D5790` left; the slot does not read it.
        da_pl_base_fade_out_turn_effect(player, 0);
        return;
    }
    // observed 0x8004D12C `stfs f1,0x18(r1)`: in state 5 the effect's height is `+0x1138`
    // (the position starts at `r1+0x14`).
    if state == 5 {
        let height = DaPlBase::at(player).unk_1138();
        platform::write_f32(position.as_mut_ptr() as usize + 4, height);
    }

    let raw_scale = call_actor_slot(player, 0xE8, 0xFFFF_FFFF);
    let scale = RecAnimRateTableC::at(ANIM_RATE_TABLE_C).arr_0_x4(raw_scale as u8 as usize);
    let scale3 = crate::platform::GuestLocal::new( [scale; 3]);

    if crate::game::layouts::DaPlBase::at(player as usize).unk_5ac() == 1
        && crate::game::layouts::DaPlBase::at(player as usize).unk_5a8() == state
    {
        // observed 0x8004D0C4: four-argument call through the interface's
        // `+0xB0` slot; `r3` is the interface at `player + 0x494`.
        let interface = player + 0x494;
        let vtable = platform::read_u32(interface) as usize;
        let method = ActUnk8004d040VtableView::at(vtable).unk_b0() as usize;
        platform::call4(
            method,
            interface as u32,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    } else {
        let terrain = crate::game::layouts::DActor::at(player as usize).facing() as usize;
        let index = (state as usize) * 2 + terrain;
        let name = platform::read_u32(TURN_EFFECT_TABLE + index * 4);
        let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
        call7(
            0x8008_FBF0,
            owner,
            (player + 0x494) as u32,
            name,
            0,
            position.as_mut_ptr() as u32,
            0,
            scale3.as_ptr() as u32,
        );
        record_turn_state(player);
    }
}

// ---------------------------------------------------------------------------
// 0x8004D260 - foot-effect spawner
// ---------------------------------------------------------------------------

/// Spawns the terrain foot effect for states `1..3`, `5`, `7` and `9`.
///
/// The gate requires the `0x18000000` mask to be clear and event flag `0x62`
/// to be set, followed by one of the listed states. The effect name comes from
/// the `Wm_mr_foot_*` pointer table at `0x80308248`, the position from
/// `0x800D5790`, and the scale from the low byte of the actor's `+0xE8` slot
/// through `0x802EEAE4`.
///
/// # Original
/// - Ghidra: `FUN_8004D260` at `0x8004D260` (236 bytes)
/// - Symbol: `daPlBase_c::setRunFootEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004d260_FUN_8004d260.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One scene query and one `0x8008FBA0` effect call (seven arguments).
///
/// # Safety
/// `player + 0xDE8` must lead to a live scene object; the state index is
/// unchecked against the six meaningful table entries.
///
/// # Confidence
/// medium - the gates, state list, table and string family are observed.
pub unsafe fn da_pl_base_set_run_foot_effect(player: usize) {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) != 0 {
        return;
    }
    if platform::call2(0x8005_6CF0, player as u32, 0x62) == 0 {
        return;
    }

    let state = (DaPlBase::at(player).state()) as i32;
    let allowed = (state > 0 && state < 4) || state == 5 || state == 7 || state == 9;
    if !allowed {
        return;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let owner_object = DPyMdlMng::at(sub).model();
    let mut position = crate::platform::GuestLocal::new( [0u32; 6]);
    platform::call3(
        0x800D_5790,
        owner_object,
        position.as_mut_ptr() as u32,
        1,
    );

    let raw_scale = call_actor_slot(player, 0xE8, 0xFFFF_FFFF);
    let scale = RecAnimRateTableD::at(ANIM_RATE_TABLE_D).arr_0_x4(raw_scale as u8 as usize);
    let scale3 = crate::platform::GuestLocal::new( [scale; 3]);
    let name = platform::read_u32(FOOT_EFFECT_TABLE + (state as usize) * 4);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;

    call7(
        0x8008_FBA0,
        owner,
        (player + 0xA70) as u32,
        name,
        0,
        position.as_mut_ptr() as u32,
        0,
        scale3.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x8004D350 - sand splash, quicksand and sand-dive effects
// ---------------------------------------------------------------------------

/// Emits the three sand/water effects around the actor.
///
/// Event flags `0x4E` and `0x4B` disable the whole function. The first effect
/// (`Wm_mr_sandsplash`) appears when the `0x18000000` mask is set without
/// `0x20000000`, or when event flag `0x0E` is set. `Wm_mr_quicksand` appears
/// when bit `0x10000000` is set. The final sand-dive effect requires the mask,
/// a clear second flag word, the actor below `+0x1144 - 8.0` and `+0x1054`
/// negative; its variant and speed reset come from `+0x1090`.
///
/// # Original
/// - Ghidra: `FUN_8004D350` at `0x8004D350` (444 bytes)
/// - Symbol: `daPlBase_c::setSandEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004d350_FUN_8004d350.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three `0x8008FBA0` / `0x8008FB60` calls, one `0x8006CED0` position
/// query, and a possible `+0x10C = 0.0` reset.
///
/// # Safety
/// `player + 0xDE8` must lead to a live scene object; the sand-dive table
/// index is unchecked.
///
/// # Confidence
/// medium - the flags, constants and table are observed; "quicksand" and
/// "sand dive" roles come from the effect strings.
pub unsafe fn da_pl_base_set_sand_effect(player: usize) {
    if platform::call2(0x8005_6CF0, player as u32, 0x4E) != 0 {
        return;
    }
    if platform::call2(0x8005_6CF0, player as u32, 0x4B) != 0 {
        return;
    }

    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let owner_object = DPyMdlMng::at(sub).model();

    if ((flags & 0x1800_0000) != 0 && (flags & 0x2000_0000) == 0)
        || platform::call2(0x8005_6CF0, player as u32, 0x0E) != 0
    {
        let mut position = crate::platform::GuestLocal::new( [0u32; 6]);
        platform::call3(
            0x800D_5790,
            owner_object,
            position.as_mut_ptr() as u32,
            8,
        );
        call7(
            0x8008_FBA0,
            owner,
            (player + 0xB98) as u32,
            0x8030_82C0 /* "Wm_mr_sandsplash" in main.dol */,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    if (flags & 0x1000_0000) != 0 {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        platform::call2(
            0x8006_CED0,
            position.as_mut_ptr() as u32,
            player as u32,
        );
        call7(
            0x8008_FBA0,
            owner,
            (player + 0xCC0) as u32,
            0x8030_82D8 /* "Wm_mr_quicksand" in main.dol */,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    if (flags & 0x1800_0000) != 0
        && (crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 0x1800_0000) == 0
        && crate::game::layouts::DaPlBase::at(player as usize).unk_1144() - 8.0 < DBaseActor::at(player).pos().y()
        && crate::game::layouts::DaPlBase::at(player as usize).unk_1054() < 0.0
    {
        let mut variant = 2u32;
        let stage = crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32;
        if (crate::game::layouts::DaPlBase::at(player as usize).unk_1054() < -4.0
            || 58.0 + crate::game::layouts::DaPlBase::at(player as usize).unk_1144()
                < crate::game::layouts::DaPlBase::at(player as usize).unk_105c())
            && stage != 3
        {
            // observed 0x8004D420: `cntlzw(stage) >> 5` is 1 only for stage 0.
            variant = (stage == 0) as u32;
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(0.0);
        }

        let position = crate::platform::GuestLocal::new( [
            crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits(),
            crate::game::layouts::DaPlBase::at(player as usize).unk_1144().to_bits(),
            DBaseActor::at(player).pos().z().to_bits(),
        ]);
        let name = RecSandDiveTable::at(SAND_DIVE_TABLE).arr_0_x4(variant as usize);
        call6(
            0x8008_FB60,
            owner,
            name,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x8004D510 - sand-dive position guard
// ---------------------------------------------------------------------------

/// Spawns `Wm_mr_sanddive_s` when the actor is below the sand surface.
///
/// With the `0x18000000` mask clear the function returns `0`. Otherwise it
/// compares `16.0 + y + +0x1030` with `+0x1144` and spawns the effect only when
/// the sum is strictly greater.
///
/// # Original
/// - Ghidra: `FUN_8004D510` at `0x8004D510` (140 bytes)
/// - Symbol: `daPlBase_c::setSandJumpEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8004d510_FUN_8004d510.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the effect was spawned, `0` otherwise.
///
/// # Side effects
/// One `0x8008FB60` effect call.
///
/// # Safety
/// `player` must point to a readable player object.
///
/// # Confidence
/// high - the `16.0` constant, comparison and return values are explicit.
pub unsafe fn da_pl_base_set_sand_jump_effect(player: usize) -> u32 {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) == 0 {
        return 0;
    }

    let surface = crate::game::layouts::DaPlBase::at(player as usize).unk_1144();
    if 16.0 + DBaseActor::at(player).pos().y() + crate::game::layouts::DaPlBase::at(player as usize).unk_1030()
        <= surface
    {
        return 0;
    }

    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits(),
        crate::game::layouts::DaPlBase::at(player as usize).unk_1144().to_bits(),
        DBaseActor::at(player).pos().z().to_bits(),
    ]);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
    call6(
        0x8008_FB60,
        owner,
        0x8030_82E8 /* "Wm_mr_sanddive_s" in main.dol */,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
    1
}

// ===========================================================================
// Shared actor field accessors, 0x80056C70..0x80057AD0.
//
// These leaves are called from the motion/effect paths above and from the
// player state machine outside this file. The event-flag trio is a bit array
// at `+0x1014`; the others read the model-variant selector and two small
// player fields.
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x80056C70 - set an event flag
// ---------------------------------------------------------------------------

/// Sets bit `flag` in the actor's event-flag array at `+0x1014`.
///
/// # Original
/// - Ghidra: `FUN_80056C70` at `0x80056C70` (60 bytes)
/// - Symbol: `daPlBase_c::onStatus(int)`
/// - Evidence: `work/ghidra/main-gb/export/80056c70_FUN_80056c70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `flag`: event-flag id; bit `flag & 31` of the word at
///   `+0x1014 + (flag >> 5) * 4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes one `u32` in the actor.
///
/// # Safety
/// The flag id must select a word inside the actor's flag array; the original
/// does no bounds check.
///
/// # Confidence
/// high - the shift/mask pair is the standard PowerPC bit-array idiom.
pub unsafe fn da_pl_base_on_status(player: usize, flag: u32) {
    let word = event_flag_word(player, flag);
    let rem = ((flag as i32) % 32) as u32 & 63;
    let mask = 1u32.checked_shl(rem).unwrap_or(0);
    FBase::at(word as usize).set_id(FBase::at(word as usize).id() | mask);
}

// ---------------------------------------------------------------------------
// 0x80056CB0 - clear an event flag
// ---------------------------------------------------------------------------

/// Clears bit `flag` in the actor's event-flag array at `+0x1014`.
///
/// # Original
/// - Ghidra: `FUN_80056CB0` at `0x80056CB0` (60 bytes)
/// - Symbol: `daPlBase_c::offStatus(int)`
/// - Evidence: `work/ghidra/main-gb/export/80056cb0_FUN_80056cb0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `flag`: event-flag id, as in [`da_pl_base_on_status`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes one `u32` in the actor.
///
/// # Safety
/// The flag id must select a word inside the actor's flag array.
///
/// # Confidence
/// high - same idiom as [`da_pl_base_on_status`], with an inverted mask.
pub unsafe fn da_pl_base_off_status(player: usize, flag: u32) {
    let word = event_flag_word(player, flag);
    let bit = flag & 0x1F;
    FBase::at(word as usize).set_id(FBase::at(word as usize).id() & !(1u32 << bit));
}

// ---------------------------------------------------------------------------
// 0x80056CF0 - test an event flag
// ---------------------------------------------------------------------------

/// Returns `1` when bit `flag` of the actor's event-flag array is set.
///
/// # Original
/// - Ghidra: `FUN_80056CF0` at `0x80056CF0` (68 bytes)
/// - Symbol: `daPlBase_c::isStatus(int)`
/// - Evidence: `work/ghidra/main-gb/export/80056cf0_FUN_80056cf0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `flag`: event-flag id, as in [`da_pl_base_on_status`].
///
/// # Returns
/// `1` when the bit is set, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The flag id must select a word inside the actor's flag array.
///
/// # Confidence
/// high - the `(-u | u) >> 31` result is the compiler's "non-zero to 1"
/// pattern and was verified in `main.elf`.
pub unsafe fn da_pl_base_is_status(player: usize, flag: u32) -> u32 {
    let word = event_flag_word(player, flag);
    let bit = flag & 0x1F;
    ((FBase::at(word as usize).id() >> bit) & 1) as u32
}

// ---------------------------------------------------------------------------
// 0x80057650 - model-variant float block
// ---------------------------------------------------------------------------

/// Returns the model-variant float block selected by vtable `+0x3D4`.
///
/// `+0x1060` is used when the virtual slot returns `0`, `+0x1064` otherwise.
/// Both fields hold a pointer to a small float block (the callers read `+0x00`,
/// `+0x04`, `+0x08` and `+0x18`).
///
/// # Original
/// - Ghidra: `FUN_80057650` at `0x80057650` (76 bytes)
/// - Symbol: `daPlBase_c::getSpeedData()`
/// - Evidence: `work/ghidra/main-gb/export/80057650_FUN_80057650.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// The `u32` stored at `+0x1060` or `+0x1064`.
///
/// # Side effects
/// One vtable call.
///
/// # Safety
/// `player + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the virtual slot and the two fields are explicit.
pub unsafe fn da_pl_base_get_speed_data(player: usize) -> u32 {
    if call_actor_slot1(player, 0x3D4) == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).unk_1060()
    } else {
        crate::game::layouts::DaPlBase::at(player as usize).unk_1064()
    }
}

// ---------------------------------------------------------------------------
// 0x800577D0 - set the actor Z position and a flag
// ---------------------------------------------------------------------------

/// Stores `z` in the actor position and sets event flag `0x99`.
///
/// # Original
/// - Ghidra: `FUN_800577D0` at `0x800577D0` (64 bytes)
/// - Symbol: `daPlBase_c::setZPositionDirect(float)`
/// - Evidence: `work/ghidra/main-gb/export/800577d0_FUN_800577d0.c`
///
/// Ghidra prints `(double param_1, int param_2)` because it models the float
/// argument as a double and shifts the integer parameter to `r4`. The
/// instruction stream is `fmr f31,f1` with the object in `r3`, so the real
/// signature is `(player, z)`; this translation uses that order.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `z`: new world Z coordinate (`+0xB4`, the third position float).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB4` and sets event flag `0x99`.
///
/// # Safety
/// `player` must point to a writable player object.
///
/// # Confidence
/// high - the float register, object register and `+0xB4` store were checked in
/// `main.elf`.
pub unsafe fn da_pl_base_set_z_position_direct(player: usize, z: f32) {
    da_pl_base_on_status(player, 0x99);
    DBaseActor::at(player).pos().set_z(z);
}

// ---------------------------------------------------------------------------
// 0x80057820 - clamp and store a player float
// ---------------------------------------------------------------------------

/// Clamps `value` to `[-2.0, 2.0]` and stores it at `+0x14C4`.
///
/// The write is skipped entirely while flag bit `0x00000001` of `+0x10D4` is
/// set.
///
/// # Original
/// - Ghidra: `FUN_80057820` at `0x80057820` (60 bytes)
/// - Symbol: `daPlBase_c::setJumpAddSpeedF(float)`
/// - Evidence: `work/ghidra/main-gb/export/80057820_FUN_80057820.c`
///
/// Ghidra prints the argument as `(double param_1, int param_2)`; the real
/// signature is `(player, value)` with the value in `f1`.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: value to clamp and store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14C4` unless the flag bit is set.
///
/// # Safety
/// `player` must point to a writable player object.
///
/// # Confidence
/// high - both `2.0` constants (`0x8042B968`, `0x8042B8D8`) and the flag test
/// were verified in `main.elf`.
pub unsafe fn da_pl_base_set_jump_add_speed_f(player: usize, value: f32) {
    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0 {
        return;
    }
    let mut clamped = value;
    if 2.0 <= clamped {
        clamped = 2.0;
    }
    if clamped <= -2.0 {
        clamped = -2.0;
    }
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c4(clamped);
}

// ---------------------------------------------------------------------------
// 0x800578D0 - slip predicate
// ---------------------------------------------------------------------------

/// Reports whether the actor is fast enough to start a slip/skid.
///
/// Requires the movement-state query `0x8005E6F0` to return non-zero, an
/// absolute speed above `1.3`, at least one of `+0x10E4`/`+0x10E8` to be
/// non-zero, and [`hash_6_ee3_e681_5_ce4_ae53`] to accept.
///
/// # Original
/// - Ghidra: `FUN_800578D0` at `0x800578D0` (164 bytes)
/// - Symbol: `daPlBase_c::setDelayHelpJump()`
/// - Evidence: `work/ghidra/main-gb/export/800578d0_FUN_800578d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the slip should start, `0` otherwise.
///
/// # Side effects
/// Calls the movement query and [`hash_6_ee3_e681_5_ce4_ae53`] (which may start an effect).
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// medium - the threshold and field tests are explicit; the slip semantics are
/// inferred from the call to [`hash_6_ee3_e681_5_ce4_ae53`].
pub unsafe fn da_pl_base_set_delay_help_jump(player: usize) -> u32 {
    let movement = platform::call1(0x8005_E6F0, (player + ACTOR_MOVE_STATE) as u32);
    if movement == 0
        || !(SLIP_MIN_SPEED < crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs())
    {
        return 0;
    }

    let eligible = DaPlBase::at(player as usize).unk_10e4() != 0
        || DaPlBase::at(player as usize).unk_10e8() != 0;
    // 0x80057948: its jump block sits in 0x800579C0's own frame below ours.
    if eligible && platform::in_frame(0x8005_79C0, || hash_6_ee3_e681_5_ce4_ae53(player, 1, 1)) != 0 {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80057AD0 - slip availability predicate
// ---------------------------------------------------------------------------

/// Reports whether the actor may enter the slip path.
///
/// Requires flag bit `0x00000001`, a clear `0x00000100` bit in `+0x10D8`, and
/// [`hash_6_ee3_e681_5_ce4_ae53`] to accept.
///
/// # Original
/// - Ghidra: `FUN_80057AD0` at `0x80057AD0` (84 bytes)
/// - Symbol: `daPlBase_c::checkJumpTrigger()`
/// - Evidence: `work/ghidra/main-gb/export/80057ad0_FUN_80057ad0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the slip path is available, `0` otherwise.
///
/// # Side effects
/// May start the slip path through [`hash_6_ee3_e681_5_ce4_ae53`].
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be readable.
///
/// # Confidence
/// medium - the gates are explicit; the "availability" role is inferred from
/// the sibling predicate.
pub unsafe fn da_pl_base_check_jump_trigger(player: usize) -> u32 {
    if (DaPlBase::at(player as usize).flags_10d4() & 1) == 0
        || (DaPlBase::at(player as usize).flags_10d8() & 0x100) != 0
        // 0x80057AFC: its jump block sits in 0x800579C0's own frame below ours.
        || platform::in_frame(0x8005_79C0, || hash_6_ee3_e681_5_ce4_ae53(player, 1, 1)) == 0
    {
        0
    } else {
        1
    }
}

// ===========================================================================
// Wave-5 player actor state, damage, movement and effect helpers
// (`0x8004A2C0..0x8004F700`).
//
// This cluster continues the gameplay actor immediately before and after the
// wave-4 speed/landing functions. Field roles are the ones already documented
// above (`+0xAC` position X, `+0xB0` Y, `+0xB4` Z, `+0x10C` speed,
// `+0x110` speed target, `+0x11C` animation rate, `+0x111C` state) plus the
// state-effect and knockback fields called out on each function.
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x8004A2C0 - conditionally copy two coordinates into the actor position
// ---------------------------------------------------------------------------

/// Queries the player's attached interface and, when it accepts the name
/// `&DAT_8035455C`, writes the two coordinates into position X/Y.
///
/// The original stores the **second** float argument at `+0xAC` (X) and the
/// **first** at `+0xB0` (Y); the Ghidra C prints the two stores in the opposite
/// order. The indirect method at interface `+0x28` returns the object whose
/// `+0x10` slot performs the name query.
///
/// # Original
/// - Ghidra: `FUN_8004A2C0` at `0x8004A2C0` (136 bytes)
/// - Symbol: `daPlBase_c::updateFunsuiPos(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/8004a2c0_FUN_8004a2c0.c`
///
/// # Arguments
/// - `player`: gameplay player object; the attached interface is at `+0x1464`.
/// - `first`: value stored at `+0xB0` (Y).
/// - `second`: value stored at `+0xAC` (X).
///
/// # Returns
/// `1` when the interface accepted the name and the coordinates were written,
/// `0` otherwise.
///
/// # Side effects
/// Writes `+0xAC` / `+0xB0` on success and performs two virtual calls.
///
/// # Safety
/// `player + 0x1464` must be a live interface object with a `+0x28` slot, and
/// the returned object must have a `+0x10` name-query slot.
///
/// # Confidence
/// high - both calls and the two stores were checked in `main.elf`; only the
/// interface name's meaning is unknown.
pub unsafe fn da_pl_base_update_funsui_pos(player: usize, first: f32, second: f32) -> u32 {
    let interface = player + 0x1464;
    let getter_vtable = FBase::at(interface as usize).id() as usize;
    let getter = FBase::at(getter_vtable).manager().execute_node().next() as usize;
    let object = platform::call1(getter, interface as u32) as usize;

    let query_vtable = FBase::at(object).id() as usize;
    let query = FBase::at(query_vtable).manager().connect_node().parent() as usize;
    if platform::call2(query, object as u32, IFACE_NAME_8035455C) == 0 {
        return 0;
    }

    // 0x8004A2D0/0x8004A2D8: f30 = f1 (the first argument) -> +0xAC (X),
    // f31 = f2 (the second argument) -> +0xB0 (Y).
    crate::game::layouts::DBaseActor::at(player as usize).pos().set_x(first);
    DBaseActor::at(player).pos().set_y(second);
    1
}

// ---------------------------------------------------------------------------
// 0x8004A400 - cancel the active state and notify the owner
// ---------------------------------------------------------------------------

/// Sets event flag `0x7F`, damps horizontal speed to 70 %, clears the speed
/// target and the active-state counter, then sends effect `0x8A` through the
/// player's attached interface.
///
/// When the owner index at `+0x38D` is non-negative, it also calls the actor's
/// `+0x434` slot, tells the owner table `0x800D8BB0(..., 7, 0, 0)` and arms
/// the eight-frame timer at `+0x14A8`.
///
/// # Original
/// - Ghidra: `FUN_8004A400` at `0x8004A400` (204 bytes)
/// - Symbol: `daPlBase_c::initializeState_Funsui()`
/// - Evidence: `work/ghidra/main-gb/export/8004a400_FUN_8004a400.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the event flag, `+0x114`, `+0x10C`, `+0xEC`, `+0x14A4`,
/// `+0x14A8`; performs one interface call and up to two class/owner calls.
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be a live interface object, and `+0x60`
/// must hold a vtable with a `+0x434` slot.
///
/// # Confidence
/// high - the 0.7 constant at `0x8042B8F4` and every call argument were
/// verified in `main.elf`.
pub unsafe fn da_pl_base_initialize_state_funsui(player: usize) {
    platform::call2(0x8005_6C70, player as u32, 0x7F);
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(
        crate::game::layouts::DBaseActor::at(player as usize).forward_speed() * SPEED_FACTOR_07,
    );
    crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .set_y(0.0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let interface = DPyMdlMng::at(sub).model() as usize;
    call_interface_slot_f32x3(
        interface,
        0x5C,
        platform::read_f32(EFFECT_A_80371444),
        platform::read_f32(EFFECT_B_80371448),
        0.0,
        0x8A,
    );

    let owner = (crate::game::layouts::DActor::at(player as usize).owner_player() as u8) as i8;
    if owner >= 0 {
        call_actor_slot3(player, 0x434, 0x32, 0);
        platform::call5(
            0x800D_8BB0,
            platform::read_u32(OWNER_TABLE_8042A008),
            crate::game::layouts::DActor::at(player as usize).owner_player() as i8 as u32,
            7,
            0,
            0,
        );
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(8);
    }
}

// ---------------------------------------------------------------------------
// 0x8004A4D0 - clear the active flag and request movement mode 4
// ---------------------------------------------------------------------------

/// Clears event flag `0x7F` and asks the movement-state object at `+0xEA4` to
/// enter mode `4`.
///
/// # Original
/// - Ghidra: `FUN_8004A4D0` at `0x8004A4D0` (60 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Funsui()`
/// - Evidence: `work/ghidra/main-gb/export/8004a4d0_FUN_8004a4d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one event flag and calls `0x8005E460`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// high - two calls with explicit arguments.
pub unsafe fn da_pl_base_finalize_state_funsui(player: usize) {
    platform::call2(0x8005_6CB0, player as u32, 0x7F);
    platform::call2(0x8005_E460, (player + ACTOR_MOVE_STATE) as u32, 4);
}

// ---------------------------------------------------------------------------
// 0x8004A830 - reset motion and start effect/movement mode 7
// ---------------------------------------------------------------------------

/// Resets the horizontal/target speeds, stores `0.1` in the vertical-speed
/// field `+0xEC`, starts event flag `0x4E`, and sends effect `7` with the BSS
/// position pair at `0x80370E20`/`0x80370E24`.
///
/// Finally sets bit `0x04` of the byte at `+0x30C`.
///
/// # Original
/// - Ghidra: `FUN_8004A830` at `0x8004A830` (144 bytes)
/// - Symbol: `daPlBase_c::initializeState_Cloud()`
/// - Evidence: `work/ghidra/main-gb/export/8004a830_FUN_8004a830.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114`, `+0xEC`, `+0x10C`, `+0x110`, `+0x30C`; calls
/// `0x80057E70`, `0x80056C70` and the interface `+0x5C` method.
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be a live interface object.
///
/// # Confidence
/// high - all three stores and the `0.1` constant were checked.
pub unsafe fn da_pl_base_initialize_state_cloud(player: usize) {
    platform::call3(0x8005_7E70, player as u32, 0x163, 0);
    platform::call2(0x8005_6C70, player as u32, 0x4E);

    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(SPEED_RAMP_KNEE);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(0.0);

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let interface = DPyMdlMng::at(sub).model() as usize;
    call_interface_slot_f32x3(
        interface,
        0x5C,
        platform::read_f32(EFFECT_POS_A_80370E20),
        platform::read_f32(EFFECT_POS_B_80370E24),
        0.0,
        7,
    );

    let flags = crate::game::layouts::DActor::at(player as usize).rc().unk_30();
    crate::game::layouts::DActor::at(player as usize).rc().set_unk_30(flags | 0x04);
}

// ---------------------------------------------------------------------------
// 0x8004A8C0 - clear the ride/effect state
// ---------------------------------------------------------------------------

/// Clears the `u16` at `+0x100`, calls the mount/attach cleanup `0x8004A790`,
/// clears event flags `0x4E` and `0x51`, and clears bit `0x04` of `+0x30C`.
///
/// # Original
/// - Ghidra: `FUN_8004A8C0` at `0x8004A8C0` (88 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Cloud()`
/// - Evidence: `work/ghidra/main-gb/export/8004a8c0_FUN_8004a8c0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x100`, two event flags and `+0x30C`; calls `0x8004A790`.
///
/// # Safety
/// The cleanup at `0x8004A790` must accept the player object in `r3` (the
/// Ghidra C drops the argument, but `r3` is still the player at the call).
///
/// # Confidence
/// high - field writes and the live `r3` were verified in `main.elf`.
pub unsafe fn da_pl_base_finalize_state_cloud(player: usize) {
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);
    platform::call1(0x8004_A790, player as u32);
    platform::call2(0x8005_6CB0, player as u32, 0x4E);
    platform::call2(0x8005_6CB0, player as u32, 0x51);
    let flags = crate::game::layouts::DActor::at(player as usize).rc().unk_30();
    crate::game::layouts::DActor::at(player as usize).rc().set_unk_30(flags & 0xFB);
}

// ---------------------------------------------------------------------------
// 0x8004A920 - copy a linked actor's transform when it exists
// ---------------------------------------------------------------------------

/// Looks up the actor referenced by `+0x1008` and, when it exists and the
/// movement state is idle, copies its position, three `u16` fields (inferred
/// rotation) and terrain byte into the player.
///
/// On the copy path the function also calls the class slot `+0x3AC`, clears
/// `+0xEC`, adds the slot result to `+0xB0` (the bytes show the result is
/// discarded and `0.0` is added instead), and copies the three `u16` fields
/// and the `+0x348` terrain byte when event flag `0x2B` is clear.
///
/// # Original
/// - Ghidra: `FUN_8004A920` at `0x8004A920` (296 bytes)
/// - Symbol: `daPlBase_c::updateCloudMove()`
/// - Evidence: `work/ghidra/main-gb/export/8004a920_FUN_8004a920.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the lookup or movement-state test refused the copy, `0` after a
/// successful copy.
///
/// # Side effects
/// Copies the position fields, writes `+0xEC` and possibly `+0x100`,
/// `+0x102`, `+0x104`, `+0x348`; calls `0x80162D00`, `0x8005E6F0`,
/// `0x80056C70`, `0x80056CF0` and two class slots.
///
/// # Safety
/// `+0x1008` must be a valid lookup handle and the linked actor must be live.
///
/// # Confidence
/// medium - the copied fields are explicit; the `+0x3AC` result handling is
/// taken from the instruction stream because the Ghidra C claims it is added.
pub unsafe fn da_pl_base_update_cloud_move(player: usize) -> u32 {
    let linked = platform::call1(0x8016_2D00, crate::game::layouts::DaPlBase::at(player as usize).unk_1008()) as usize;

    if linked == 0 {
        call_actor_slot3(player, 0x294, IFACE_NAME_8035431C, 0);
        return 1;
    }

    if platform::call1(0x8005_E6F0, (player + ACTOR_MOVE_STATE) as u32) != 0 {
        call_actor_slot3(player, 0x294, ACTOR_SLOT_8035429C, 0);
        return 1;
    }

    platform::call2(0x8005_6C70, player as u32, 0x82);
    crate::game::layouts::DBaseActor::at(player as usize).pos().set_x(DBaseActor::at(linked).pos().x());
    DBaseActor::at(player).pos().set_y(DBaseActor::at(linked).pos().y());
    DBaseActor::at(player).pos().set_z(DBaseActor::at(linked).pos().z());

    let dy = call_actor_slot_f32_ret(player, 0x3AC);
    let y = DBaseActor::at(player).pos().y();
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(0.0);
    DBaseActor::at(player).pos().set_y(y + dy);

    if platform::call2(0x8005_6CF0, player as u32, 0x2B) == 0 {
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_x(((DBaseActor::at(linked).angle().x()) as u16) as i16);
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_y(((DBaseActor::at(linked).angle().y()) as u16) as i16);
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_z(((DBaseActor::at(linked).angle().z()) as u16) as i16);
        crate::game::layouts::DActor::at(player as usize).set_facing(DActor::at(linked).facing());
    }

    0
}

// ---------------------------------------------------------------------------
// 0x8004AC10 - one-shot interface effect
// ---------------------------------------------------------------------------

/// Sends effect `0x93` once, while `+0x14A4` is still zero, then increments
/// that counter and clears event flag `3`.
///
/// # Original
/// - Ghidra: `FUN_8004AC10` at `0x8004AC10` (124 bytes)
/// - Symbol: `daPlBase_c::DemoAnmBossSetUp()`
/// - Evidence: `work/ghidra/main-gb/export/8004ac10_FUN_8004ac10.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the interface `+0x5C` method with the `f32` pair at `0x803714B0`,
/// writes `+0x14A4`, clears event flag `3`.
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be a live interface object.
///
/// # Confidence
/// high - the one-shot counter and both constants were verified.
pub unsafe fn da_pl_base_demo_anm_boss_set_up(player: usize) {
    if (crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32) != 0 {
        return;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let interface = DPyMdlMng::at(sub).model() as usize;
    call_interface_slot_f32x3(
        interface,
        0x5C,
        platform::read_f32(EFFECT_C_803714B0),
        platform::read_f32(EFFECT_D_803714B4),
        0.0,
        0x93,
    );

    let count = crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32;
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4((count + 1) as u32);
    platform::call2(0x8005_6CB0, player as u32, 3);
}

// ---------------------------------------------------------------------------
// 0x8004AD90 - probe the ground position and choose an effect
// ---------------------------------------------------------------------------

/// Probes `0x80069270` with the three floats at sub-object `+0xCC..+0xD4` and
/// compares the returned X against the player's X.
///
/// When the X coordinates are equal, `+0x348` becomes `1` (ground level
/// matched); otherwise it becomes `0`. The Ghidra C prints `<=` for this test,
/// but the instruction stream extracts only the `EQ` condition bit.
///
/// The one-shot counter `+0x14A4` then selects:
/// * `0`: send effect `0x91` (no match) or `0x90` (match), increment to `1`;
/// * `1`: call the class slot `+0x444`, feed the returned short to
///   `0x8015F340(player + 0x102, value, 0x800)` and, on success, increment to
///   `2` and clear event flag `3`.
///
/// # Original
/// - Ghidra: `FUN_8004AD90` at `0x8004AD90` (388 bytes)
/// - Symbol: `daPlBase_c::DemoAnmBossAttention()`
/// - Evidence: `work/ghidra/main-gb/export/8004ad90_FUN_8004ad90.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x14A4`, event flag `3`; performs an interface effect
/// call and two class calls.
///
/// # Safety
/// The probe global, the sub-object and the returned actor must be live.
///
/// # Confidence
/// medium - the equality test was corrected from `main.elf`; the exact
/// meaning of the probe result is inferred.
pub unsafe fn da_pl_base_demo_anm_boss_attention(player: usize) {
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let object = DPyMdlMng::at(sub).model() as usize;
    let mut probe = crate::platform::GuestLocal::at_frame(
        0x10,
        [
            DPyMdlBase::at(object).unk_cc(),
            DPyMdlBase::at(object).unk_d0(),
            DPyMdlBase::at(object).unk_d4(),
        ],
    );
    let hit = platform::call2(
        0x8006_9270,
        platform::read_u32(GROUND_PROBE_80429D50),
        probe.as_mut_ptr() as u32,
    ) as usize;

    if hit != 0 {
        let mut out = crate::platform::GuestLocal::at_frame_unwritten(8, [0.0f32; 2]);
        let vtable = ActUnk8004ad90HitArr::at(hit).unk_60() as usize;
        let method = platform::read_u32(vtable + 0x70) as usize;
        platform::call2(method, out.as_mut_ptr() as u32, hit as u32);

        // observed 0x8004ADF0..0x8004AE18: rlwinm selects CR0.GT.
        if !(out[0]
            > crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .x())
        {
            crate::game::layouts::DActor::at(player as usize).set_facing(1);
        } else {
            crate::game::layouts::DActor::at(player as usize).set_facing(0);
        }
    }

    let stage = crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32;
    if stage == 0 {
        let interface = crate::game::layouts::DPyMdlMng::at(
            crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize,
        )
        .model() as usize;
        if crate::game::layouts::DActor::at(player as usize).facing() == 0 {
            call_interface_slot_f32x3(
                interface,
                0x5C,
                platform::read_f32(EFFECT_E_80371498),
                platform::read_f32(EFFECT_F_8037149C),
                0.0,
                0x91,
            );
        } else {
            call_interface_slot_f32x3(
                interface,
                0x5C,
                platform::read_f32(EFFECT_G_8037148C),
                platform::read_f32(EFFECT_H_80371490),
                0.0,
                0x90,
            );
        }
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
    } else if stage == 1 {
        let flags = crate::game::layouts::DActor::at(player as usize).facing();
        let raw = call_actor_slot(player, 0x444, flags as u32);
        let value = (raw as u16 as i16) as i32;
        if platform::call3(0x8015_F340, (player + 0x102) as u32, value as u32, 0x800) != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
            platform::call2(0x8005_6CB0, player as u32, 3);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004B730 - horizontal-speed target dispatcher
// ---------------------------------------------------------------------------

/// Recomputes the target horizontal speed `+0x110` from the movement state,
/// the model scale and the direction table at `0x8042B840`.
///
/// The early-out is [`da_pl_base_set_sand_move_speed`] or event flag `0x96`. With no movement
/// entry the function zeroes `+0x110`; if the actor is nearly stopped it also
/// zeroes `+0x10C`, otherwise pose state `1` selects [`da_pl_base_get_ice_saka_slip_off_speed`].
///
/// The entry branch uses three candidate values:
/// * `scale * model[0]` (the model's first float),
/// * `scale * model[8]` (the model's `+0x08` float),
/// * `abs(speed) * scale`.
///
/// It picks `model[8]` when its magnitude is within the speed or the
/// alternate-model query says so; otherwise it picks `model[0]` when
/// `abs(speed)` reaches `abs(model[0])`, and the speed-scaled value otherwise.
/// The flag-bit-0 branch instead combines the model value with
/// [`da_pl_base_get_saka_max_speed_ratio`]. A final clamp keeps `abs(+0x10C)` within `model[8]` unless
/// event flag `0x88` is set.
///
/// # Original
/// - Ghidra: `FUN_8004B730` at `0x8004B730` (624 bytes)
/// - Symbol: `daPlBase_c::moveSpeedSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004b730_FUN_8004b730.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x110`, `+0x10C`, `+0x11C` indirectly through [`da_pl_base_get_saka_max_speed_ratio`];
/// queries `0x8005E7A0`, `0x80056CF0`, `0x8005E610` and `0x80057650`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object and the model getter
/// must return a readable transform.
///
/// # Confidence
/// high - the Ghidra C was checked against the full instruction stream,
/// including the `bgt`/`blt` condition bits at `0x8004B7F8..0x8004B834`.
pub unsafe fn da_pl_base_move_speed_set(player: usize) {
    let da_pl_base_set_sand_move_speed =
        crate::platform::guest_fn!(0x8004_B640usize, fn(usize) -> u32);
    let da_pl_base_get_power_change_type =
        crate::platform::guest_fn!(0x8004_BF00usize, fn(usize, u32) -> u32);
    let da_pl_base_get_ice_saka_slip_off_speed =
        crate::platform::guest_fn!(0x8004_B5E0usize, fn(usize) -> f32);
    let da_pl_base_get_saka_max_speed_ratio =
        crate::platform::guest_fn!(0x8004_B4C0usize, fn(usize, u32) -> f32);
    if da_pl_base_set_sand_move_speed(player) != 0
        || platform::call2(0x8005_6CF0, player as u32, 0x96) != 0
    {
        return;
    }

    let mut entry = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 1]);
    let has_entry = platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        entry.as_mut_ptr() as u32,
    ) != 0;

    if !has_entry {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(0.0);
        if crate::platform::guest_fn!(0x8004_B160usize, fn(usize) -> u32)(player) != 0 {
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(0.0);
        } else if da_pl_base_get_power_change_type(player, 0) == 1 {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed_target(da_pl_base_get_ice_saka_slip_off_speed(player));
        }
    } else if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) == 0 {
        let abs_speed = crate::game::layouts::DBaseActor::at(player as usize)
            .forward_speed()
            .abs();
        let scale =
            platform::read_f32((ANIM_DIR_SCALE as u32).wrapping_add(entry[0] << 2) as usize);

        let speed_data_a = platform::call1(0x8005_7650, player as u32) as usize;
        let model_first = scale * f32::from_bits(FBase::at(speed_data_a).id());

        let speed_data_b = platform::call1(0x8005_7650, player as u32) as usize;
        let scaled_speed = abs_speed * scale;
        let model_eighth = scale * platform::read_f32(speed_data_b + FBase::OFFSET_PROFILE_NAME);

        if model_eighth.abs() <= abs_speed
            || platform::call1(0x8005_E610, (player + ACTOR_MOVE_STATE) as u32) != 0
        {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed_target(model_eighth);
        } else if abs_speed <= model_first.abs() {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed_target(model_first);
        } else {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed_target(scaled_speed);
        }
    } else {
        let alternate = platform::call1(0x8005_E610, (player + ACTOR_MOVE_STATE) as u32) != 0;
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        let model_value = if alternate {
            ActUnk8004b730SpeedDataView::at(speed_data).unk_8()
        } else {
            platform::read_f32(speed_data)
        };
        let scale =
            platform::read_f32((ANIM_DIR_SCALE as u32).wrapping_add(entry[0] << 2) as usize);
        let product = scale * model_value;
        let rate = da_pl_base_get_saka_max_speed_ratio(player, entry[0] & 0xFF);
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_forward_speed_target(product * rate);
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) == 0
        && platform::call2(0x8005_6CF0, player as u32, 0x88) == 0
    {
        let abs_speed = crate::game::layouts::DBaseActor::at(player as usize)
            .forward_speed()
            .abs();
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        let limit = ActUnk8004b730SpeedDataView::at(speed_data).unk_8();
        if limit < abs_speed {
            let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
            let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
            let limit = ActUnk8004b730SpeedDataView::at(speed_data).unk_8();
            if !(speed < 0.0) {
                crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(limit);
            } else {
                crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(-limit);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004BC80 - animation-rate selection from pose and speed
// ---------------------------------------------------------------------------

/// Chooses the animation rate `+0x11C` from the pose block at `0x8004BF80`
/// and the direction scale table at `0x8042B840`.
///
/// When `abs(+0x10C)` exceeds the model's `+0x08` float the rate becomes
/// `0.75`. Otherwise the nine-float pose block is copied and the movement
/// entry `0x8005E7A0(+0xEA4, 0)` decides between two sets of thresholds:
///
/// * without an entry, a negative speed*scale selects pose word 2, a slow
///   actor selects word 1, and a fast actor selects word 0; state `1` with
///   `abs(speed) < 0.5` overrides with `0.004`, and event flag `0x89`
///   multiplies the result by `3.0`;
/// * with an entry, the pose word is selected by thresholds at
///   `0.5`, `model[0]` and `model[+4]`, using the absolute target speed as a
///   tie-breaker; the negative product path selects pose word 3 and applies
///   the same `3.0` flag boost.
///
/// # Original
/// - Ghidra: `FUN_8004BC80` at `0x8004BC80` (636 bytes)
/// - Symbol: `daPlBase_c::normalPowerSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004bc80_FUN_8004bc80.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`; calls [`da_pl_base_get_power_change_type`], [`hash_40536_d1_e_9_e6_f1_c48`], the model getter
/// and the event-flag test.
///
/// # Safety
/// `player + 0xEA4` must be live and the pose block must contain nine floats.
///
/// # Confidence
/// high - every threshold and pose-word index was checked in `main.elf`.
pub unsafe fn da_pl_base_normal_power_set(player: usize) {
    let abs_speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs();
    let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
    if ActUnk8004bc80SpeedDataView::at(speed_data).unk_8() < abs_speed {
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_075);
        return;
    }

    let state = da_pl_base_get_power_change_type(player, 0);
    let mut pose = crate::platform::GuestLocal::new( [0.0f32; 9]);
    hash_40536_d1_e_9_e6_f1_c48(player, pose.as_mut_ptr() as usize);

    let has_entry = platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        0,
    ) != 0;

    if !has_entry {
        let direction = crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
            * platform::read_f32(
                ANIM_DIR_SCALE + (crate::game::layouts::DActor::at(player as usize).facing() as usize) * 4,
            );
        let rate = if 0.0 <= direction {
            let abs_speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs();
            let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
            if platform::read_f32(speed_data) <= abs_speed {
                pose[0]
            } else {
                pose[1]
            }
        } else {
            pose[2]
        };
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(rate);

        if state == 1 && crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs() < SPEED_HALF {
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_STOP);
        }
        if platform::call2(0x8005_6CF0, player as u32, 0x89) != 0 {
            let rate = crate::game::layouts::DBaseActor::at(player as usize).accel();
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_BOOST * rate);
        }
        return;
    }

    let direction = crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
        * platform::read_f32(
            ANIM_DIR_SCALE + (crate::game::layouts::DActor::at(player as usize).facing() as usize) * 4,
        );
    if 0.0 <= direction {
        let abs_speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs();
        let abs_target = crate::game::layouts::DBaseActor::at(player as usize).forward_speed_target().abs();

        let rate = if SPEED_HALF <= abs_speed {
            let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
            if platform::read_f32(speed_data) <= abs_speed {
                let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
                if ActUnk8004bc80SpeedDataView::at(speed_data).unk_4() <= abs_speed {
                    let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
                    if ActUnk8004bc80SpeedDataView::at(speed_data).unk_4() <= abs_target {
                        pose[8]
                    } else {
                        pose[0]
                    }
                } else {
                    let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
                    if ActUnk8004bc80SpeedDataView::at(speed_data).unk_4() <= abs_target {
                        pose[7]
                    } else {
                        pose[0]
                    }
                }
            } else if platform::call1(0x8005_E610, (player + ACTOR_MOVE_STATE) as u32) == 0 {
                pose[5]
            } else {
                pose[6]
            }
        } else {
            pose[4]
        };
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(rate);
    } else {
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(pose[3]);
        if platform::call2(0x8005_6CF0, player as u32, 0x89) != 0 {
            let rate = crate::game::layouts::DBaseActor::at(player as usize).accel();
            crate::game::layouts::DBaseActor::at(player as usize).set_accel(ANIM_RATE_BOOST * rate);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004C310 - alternate animation-rate selection (seven-entry table)
// ---------------------------------------------------------------------------

/// Chooses `+0x11C` from the seven-entry rate table at `0x802F5580`.
///
/// The table has two halves of seven floats; the model-variant slot `+0x3D4`
/// selects the second half when non-zero. A missing movement entry selects
/// entry `0`; a negative speed*scale selects entry `6`; otherwise the
/// thresholds `0.5`, `model[0]` and `model[+4]` select entries `1..5`.
///
/// # Original
/// - Ghidra: `FUN_8004C310` at `0x8004C310` (320 bytes)
/// - Symbol: `daPlBase_c::airPowerSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004c310_FUN_8004c310.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`; calls the model-variant slot, `0x8005E7A0`,
/// `0x80057650` and `0x8005E610`.
///
/// # Safety
/// `player + 0xEA4` must be live and the model getter must return a readable
/// transform.
///
/// # Confidence
/// high - the two table halves and all five threshold branches were checked.
pub unsafe fn da_pl_base_air_power_set(player: usize) {
    let variant = call_actor_slot1(player, 0x3D4);
    // observed 0x8004C35C/0x8004C360: `mulli ...,28` adds +0x1C for a
    // non-zero variant; the Ghidra C prints the same selection as `-0x1C`.
    let table = ALT_ANIM_RATE_TABLE + if variant != 0 { 0x1C } else { 0 };

    // observed: the Ghidra stack slot is `int[4]`; only word 0 is read.
    let mut entry = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u32; 4]);
    let has_entry = platform::call2(
        0x8005_E7A0,
        (player + ACTOR_MOVE_STATE) as u32,
        entry.as_mut_ptr() as u32,
    ) != 0;

    if !has_entry {
        crate::game::layouts::DBaseActor::at(player as usize).set_accel(platform::read_f32(table));
        return;
    }

    let direction = crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
        * platform::read_f32((ANIM_DIR_SCALE as u32).wrapping_add(entry[0] << 2) as usize);
    if direction < 0.0 {
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(platform::read_f32(table + 0x18));
        return;
    }

    let abs_speed = crate::game::layouts::DBaseActor::at(player as usize)
        .forward_speed()
        .abs();
    if abs_speed < SPEED_HALF {
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(platform::read_f32(table + 0x04));
        return;
    }

    let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
    if !(abs_speed < platform::read_f32(speed_data)) {
        let speed_data = platform::call1(0x8005_7650, player as u32) as usize;
        let offset = if !(abs_speed < ActUnk8004c310SpeedDataView::at(speed_data).unk_4()) {
            0x14
        } else {
            0x10
        };
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(platform::read_f32(table + offset));
    } else if platform::call1(0x8005_E610, (player + ACTOR_MOVE_STATE) as u32) == 0 {
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(platform::read_f32(table + 0x08));
    } else {
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_accel(platform::read_f32(table + 0x0C));
    }
}

// ---------------------------------------------------------------------------
// 0x8004C780 - knockback/slide accumulator
// ---------------------------------------------------------------------------

/// Accumulates a signed slide value at `+0x14C0` while the actor is in a
/// knockback state.
///
/// The lookup `0x80162D50(0x79, 0)` supplies the state object; when it is
/// absent, or event flag `0xA0` is clear, or either movement bit
/// `0x10000000`/`0x08000000` is set, the accumulator is cleared.
///
/// Otherwise a transfer curve is applied to the object's `+0x394` float:
/// * `0.5 * curve` is the per-step delta,
/// * `3.0 * abs(curve)` is the limit, further scaled by `0.55` or `0.45`
///   when the flag-bit-0 branch is taken.
///
/// The accumulator is zeroed when it points into a blocked direction
/// (positive with flag `0x40`, or negative with flag `0x20`). Normal control
/// moves the accumulator when speed and accumulator have the same sign,
/// otherwise it moves the speed; the flag-bit-0 branch transfers the whole
/// accumulator into speed and starts a three-frame timer at `+0x14BC`.
///
/// # Original
/// - Ghidra: `FUN_8004C780` at `0x8004C780` (524 bytes)
/// - Symbol: `daPlBase_c::calcWindSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/8004c780_FUN_8004c780.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14C0`, `+0x10C`, `+0x14BC`, event flag `0x43`; calls
/// `0x80162D50`, `0x80056CF0`, `0x80056C70`, `0x80056CB0` and
/// [`hash_7_cc1596_c_3_a264_c7_d`].
///
/// # Safety
/// The state object returned by `0x80162D50` must be live when non-zero.
///
/// # Confidence
/// high - the constants `0.45/0.55/0.5/3.0` and all four branches were
/// checked in `main.elf`.
pub unsafe fn da_pl_base_calc_wind_speed(player: usize) {
    let hash_7_cc1596_c_3_a264_c7_d = crate::platform::guest_fn!(0x8004_C700usize, fn(f32) -> f32);
    let object = platform::call2(0x8016_2D50, 0x79, 0) as usize;
    if object == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(0.0);
        return;
    }

    if platform::call2(0x8005_6CF0, player as u32, 0xA0) == 0
        || (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000) != 0
    {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(0.0);
        return;
    }

    let curve = hash_7_cc1596_c_3_a264_c7_d(DaTagWind::at(object).unk_394());
    let delta = SPEED_HALF * curve;
    let mut limit = ANIM_RATE_BOOST * curve.abs();
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let value = crate::game::layouts::DaPlBase::at(player as usize).unk_14c0();

    if (0.0 < value && (flags & 0x40) != 0) || (value < 0.0 && (flags & 0x20) != 0) {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(0.0);
    }

    if (flags & 1) == 0 {
        if platform::call2(0x8005_6CF0, player as u32, 0x43) == 0 {
            platform::call2(0x8005_6C70, player as u32, 0x43);
        }

        if (crate::game::layouts::DaPlBase::at(player as usize).unk_14bc() as i32) == 0 {
            let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
            let value = crate::game::layouts::DaPlBase::at(player as usize).unk_14c0();
            if !(speed * value < 0.0) {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(value + delta);
            } else {
                crate::game::layouts::DBaseActor::at(player as usize)
                    .set_forward_speed(speed + delta);
            }
        } else {
            let frames = crate::game::layouts::DaPlBase::at(player as usize).unk_14bc() as i32;
            crate::game::layouts::DaPlBase::at(player as usize)
                .set_unk_14bc(frames.wrapping_sub(1) as u32);
        }
    } else {
        if platform::call2(0x8005_6CF0, player as u32, 0x43) != 0 {
            platform::call2(0x8005_6CB0, player as u32, 0x43);
            let transferred = crate::game::layouts::DaPlBase::at(player as usize).unk_14c0();
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(0.0);
            let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed(speed + transferred);
        }

        let factor = if platform::call2(0x8005_6CF0, player as u32, 0x5B) != 0 {
            KNOCKBACK_LIMIT_SHORT
        } else {
            KNOCKBACK_LIMIT_LONG
        };
        limit *= factor;
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14bc(3);
        crate::game::layouts::DaPlBase::at(player as usize)
            .set_unk_14c0(crate::game::layouts::DaPlBase::at(player as usize).unk_14c0() + delta);
    }

    let mut value = crate::game::layouts::DaPlBase::at(player as usize).unk_14c0();
    if limit < value {
        value = limit;
    } else if value < -limit {
        value = -limit;
    }
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c0(value);
}

// ---------------------------------------------------------------------------
// 0x8004CA60 - state-indexed sound selection
// ---------------------------------------------------------------------------

/// Selects a sound id from the state-indexed table at `0x803546C4`.
///
/// State `5` bypasses the table and calls `0x80057FD0(player, 0x11E,
/// (short)abs(speed), 0)`. For every other state the function lazily fills the
/// thirteen-entry table with ids `0xE5`/`0xE7`/`0xE8`/`0xE9`, guarded by the
/// ready byte at `0x80429C89`, then calls `0x80057F60(player, id, 0)`.
///
/// # Original
/// - Ghidra: `FUN_8004CA60` at `0x8004CA60` (208 bytes)
/// - Symbol: `daPlBase_c::setSlipSE()`
/// - Evidence: `work/ghidra/main-gb/export/8004ca60_FUN_8004ca60.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the BSS table and its ready byte on first use; calls one of the two
/// sound helpers.
///
/// # Safety
/// The player state must index the table in `0..13`.
///
/// # Confidence
/// high - all thirteen ids and the `0x11E` argument were read from
/// `main.elf`.
pub unsafe fn da_pl_base_set_slip_se(player: usize) {
    if (DaPlBase::at(player).state()) as i32 == 5 {
        let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs();
        platform::call4(
            0x8005_7FD0,
            player as u32,
            0x11E,
            (speed as i32 as i16 as i32) as u32,
            0,
        );
        return;
    }

    if platform::read_u8(STATE_SOUND_READY) == 0 {
        let ids = [
            0xE5u32, 0xE8, 0xE9, 0xE7, 0xE5, 0xE5, 0xE5, 0xE9, 0xE5, 0xE9, 0xE5, 0xE5,
            0xE5,
        ];
        let mut index = 0;
        while index < ids.len() {
            RecStateSoundTable::at(STATE_SOUND_TABLE).set_arr_0_x4(index, ids[index]);
            index += 1;
        }
        platform::write_u8(STATE_SOUND_READY, 1);
    }

    let state = (DaPlBase::at(player).state()) as i32 as usize;
    let id = platform::read_u32(STATE_SOUND_TABLE + state * 4);
    platform::call3(0x8005_7F60, player as u32, id, 0);
}

// ---------------------------------------------------------------------------
// 0x8004D5C0 - state-indexed effect after the damage predicate
// ---------------------------------------------------------------------------

/// Plays a state-indexed effect id when the damage predicate is active.
///
/// The function returns unless
/// * [`da_pl_base_is_demo`] is non-zero or flag bit `0` of `+0x10D4` is set,
/// * the global mode at `0x8042A204` is not `2`, and
/// * `0x800D6AB0(player->+0xDE8->+4)` is non-zero.
///
/// State `5` selects the single id `0xE1`; every other state lazily fills the
/// thirteen-entry table at `0x8035472C` (guarded by `0x80429C8B`) and calls
/// `0x80058110(player, id)`.
///
/// # Original
/// - Ghidra: `FUN_8004D5C0` at `0x8004D5C0` (300 bytes)
/// - Symbol: `daPlBase_c::setFootSound()`
/// - Evidence: `work/ghidra/main-gb/export/8004d5c0_FUN_8004d5c0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills the BSS table and ready byte on first use; calls the damage predicate
/// and one effect helper.
///
/// # Safety
/// `player + 0xDE8 -> +0x04` must be readable and the state must index the
/// table in `0..13`.
///
/// # Confidence
/// high - the gate order, both tables and all ids were read from `main.elf`.
pub unsafe fn da_pl_base_set_foot_sound(player: usize) {
    let damaged = da_pl_base_is_demo(player) != 0
        || (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0;
    if !damaged || platform::read_i32(GLOBAL_MODE_8042A204) == 2 {
        return;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let object = DPyMdlMng::at(sub).model();
    if platform::call1(0x800D_6AB0, object) == 0 {
        return;
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32) == 5 {
        platform::call2(0x8005_8110, player as u32, 0xE1);
        return;
    }

    if platform::read_u8(STATE_EFFECT_READY) == 0 {
        let ids = [
            199u32, 207, 203, 199, 197, 209, 215, 211, 213, 203, 217, 205, 219,
        ];
        let mut index = 0;
        while index < ids.len() {
            RecStateEffectTable::at(STATE_EFFECT_TABLE).set_arr_0_x4(index, ids[index]);
            index += 1;
        }
        platform::write_u8(STATE_EFFECT_READY, 1);
    }

    let state = (DaPlBase::at(player).state()) as i32 as usize;
    let id = platform::read_u32(STATE_EFFECT_TABLE + state * 4);
    platform::call2(0x8005_8110, player as u32, id);
}

// ---------------------------------------------------------------------------
// 0x8004DB40 - damage/state predicate dispatcher
// ---------------------------------------------------------------------------

/// Evaluates one of six named damage/state modes.
///
/// * `1`: `+0x1460` is non-zero and event flag `4` is set.
/// * `2`: class slot `+0x120` is non-zero.
/// * `3`: event flag `0x76` is set or `+0x1460` is non-zero.
/// * `4`: class slot `+0xE0` is zero, either flag `0x72`/`0x71` is set, and
///   the byte at `+0x3F4` is below `5`.
/// * `5`: class slot `+0xE0` is non-zero, either flag is set, and the byte is
///   below `8`.
/// * `6`: either flag is set and the byte is exactly `8`.
///
/// Any other mode returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8004DB40` at `0x8004DB40` (432 bytes)
/// - Symbol: `daPlBase_c::isDemoType(daPlBase_c::DemoType_e)`
/// - Evidence: `work/ghidra/main-gb/export/8004db40_FUN_8004db40.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: selector `1..6`.
///
/// # Returns
/// `1` when the selected predicate holds, `0` otherwise.
///
/// # Side effects
/// Calls `crate::runtime::cpp::da_pl_base_is_demo_mode`, the event-flag test and one class
/// slot depending on the mode.
///
/// # Safety
/// `+0x60` must hold a vtable with the `+0x120`/`+0xE0` slots used here.
///
/// # Confidence
/// high - the mode order and the two byte thresholds were checked against the
/// instruction stream.
pub unsafe fn da_pl_base_is_demo_type(player: usize, mode: u32) -> u32 {
    if mode == 1 {
        if crate::runtime::cpp::da_pl_base_is_demo_mode(player) != 0
            && platform::call2(0x8005_6CF0, player as u32, 4) != 0
        {
            return 1;
        }
        return 0;
    }

    if mode == 2 {
        return (call_actor_slot1(player, 0x120) != 0) as u32;
    }

    if mode == 3 {
        if platform::call2(0x8005_6CF0, player as u32, 0x76) != 0
            || crate::runtime::cpp::da_pl_base_is_demo_mode(player) != 0
        {
            return 1;
        }
        return 0;
    }

    if mode == 4 {
        if call_actor_slot1(player, 0xE0) == 0 {
            // observed: `||` preserves the C short-circuit (0x71 is only read
            // when 0x72 is clear).
            let flag = platform::call2(0x8005_6CF0, player as u32, 0x72) != 0
                || platform::call2(0x8005_6CF0, player as u32, 0x71) != 0;
            if flag && crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() < 5 {
                return 1;
            }
        }
        return 0;
    }

    if mode == 5 {
        if call_actor_slot1(player, 0xE0) != 0 {
            let flag = platform::call2(0x8005_6CF0, player as u32, 0x72) != 0
                || platform::call2(0x8005_6CF0, player as u32, 0x71) != 0;
            if flag && crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() < 8 {
                return 1;
            }
        }
        return 0;
    }

    if mode == 6 {
        let flag = platform::call2(0x8005_6CF0, player as u32, 0x72) != 0
            || platform::call2(0x8005_6CF0, player as u32, 0x71) != 0;
        if flag && crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() == 8 {
            return 1;
        }
    }

    0
}

// ---------------------------------------------------------------------------
// 0x8004DD00 - any of the three primary damage modes
// ---------------------------------------------------------------------------

/// Returns `1` when any of [`da_pl_base_is_demo_type`] modes `1`, `2` or `3` holds.
///
/// # Original
/// - Ghidra: `FUN_8004DD00` at `0x8004DD00` (108 bytes)
/// - Symbol: `daPlBase_c::isDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8004dd00_FUN_8004dd00.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when one of the three modes holds, `0` otherwise.
///
/// # Side effects
/// Calls [`da_pl_base_is_demo_type`] up to three times (short-circuit order).
///
/// # Safety
/// Same requirements as [`da_pl_base_is_demo_type`].
///
/// # Confidence
/// high - three explicit calls in order.
pub unsafe fn da_pl_base_is_demo(player: usize) -> u32 {
    if da_pl_base_is_demo_type(player, 1) != 0
        || da_pl_base_is_demo_type(player, 2) != 0
        || da_pl_base_is_demo_type(player, 3) != 0
    {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004DD70 - any of the three secondary damage modes
// ---------------------------------------------------------------------------

/// Returns `1` when any of [`da_pl_base_is_demo_type`] modes `4`, `5` or `6` holds.
///
/// # Original
/// - Ghidra: `FUN_8004DD70` at `0x8004DD70` (108 bytes)
/// - Symbol: `daPlBase_c::isControlDemoAll()`
/// - Evidence: `work/ghidra/main-gb/export/8004dd70_FUN_8004dd70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when one of the three modes holds, `0` otherwise.
///
/// # Side effects
/// Calls [`da_pl_base_is_demo_type`] up to three times (short-circuit order).
///
/// # Safety
/// Same requirements as [`da_pl_base_is_demo_type`].
///
/// # Confidence
/// high - three explicit calls in order.
pub unsafe fn da_pl_base_is_control_demo_all(player: usize) -> u32 {
    if da_pl_base_is_demo_type(player, 4) != 0
        || da_pl_base_is_demo_type(player, 5) != 0
        || da_pl_base_is_demo_type(player, 6) != 0
    {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004DDE0 - any damage mode
// ---------------------------------------------------------------------------

/// Returns `1` when either [`da_pl_base_is_demo`] or [`da_pl_base_is_control_demo_all`] reports a
/// damage state.
///
/// # Original
/// - Ghidra: `FUN_8004DDE0` at `0x8004DDE0` (80 bytes)
/// - Symbol: `daPlBase_c::isDemoAll()`
/// - Evidence: `work/ghidra/main-gb/export/8004dde0_FUN_8004dde0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when any of the six modes holds, `0` otherwise.
///
/// # Side effects
/// Calls [`da_pl_base_is_demo`] and, when it returns `0`, [`da_pl_base_is_control_demo_all`].
///
/// # Safety
/// Same requirements as [`da_pl_base_is_demo_type`].
///
/// # Confidence
/// high - the two calls and the short-circuit are explicit.
pub unsafe fn da_pl_base_is_demo_all(player: usize) -> u32 {
    if da_pl_base_is_demo(player) != 0 || da_pl_base_is_control_demo_all(player) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004F1C0 - move X toward a target and test arrival
// ---------------------------------------------------------------------------

/// Moves position X toward `*(player + 0x3FC)` and reports whether the
/// remaining distance is at most `tolerance`.
///
/// The move helper `0x8015F470` receives `(player + 0xAC, target, step)`;
/// the return test compares `abs(+0xAC - +0x3FC)` with the first float
/// argument. The Ghidra C's `param_2` naming is shifted because it groups the
/// two float registers into an `undefined8`.
///
/// # Original
/// - Ghidra: `FUN_8004F1C0` at `0x8004F1C0` (116 bytes)
/// - Symbol: `daPlBase_c::demo_dokan_move_x(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/8004f1c0_FUN_8004f1c0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `tolerance`: maximum remaining X distance.
/// - `step`: forwarded to the move helper.
///
/// # Returns
/// `1` when `abs(+0xAC - +0x3FC) <= tolerance`, `0` otherwise.
///
/// # Side effects
/// Writes `+0xAC` through `0x8015F470`.
///
/// # Safety
/// `player + 0xAC` and `+0x3FC` must be readable/writable floats.
///
/// # Confidence
/// high - the float registers at the call and the comparison were read from
/// `main.elf`.
pub unsafe fn da_pl_base_demo_dokan_move_x(player: usize, step: f32, tolerance: f32) -> u32 {
    // 0x8004F1C8..0x8004F1DC: f1 is the step (moved to f2 for 0x8015F470) and f2 the
    // tolerance (kept in f31); the call gets the target `+0x3FC` in f1.
    call_move_f32(
        player + ACTOR_POS,
        DaPlBase::at(player as usize).unk_3fc(),
        step,
    );
    let distance = platform::fsubs(
        crate::game::layouts::DBaseActor::at(player as usize).pos().x() as f64,
        DaPlBase::at(player as usize).unk_3fc() as f64,
    )
    .abs();
    (distance <= tolerance) as u32
}

// ---------------------------------------------------------------------------
// 0x8004F240 - move Y toward the offset target
// ---------------------------------------------------------------------------

/// Moves position Y toward `*(player + 0x400) + value`.
///
/// The move helper receives `(player + 0xB0, target, value)`, i.e. the same
/// value is both the offset and the step.
///
/// # Original
/// - Ghidra: `FUN_8004F240` at `0x8004F240` (24 bytes)
/// - Symbol: `daPlBase_c::demo_dokan_move_y(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/8004f240_FUN_8004f240.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: offset added to the field at `+0x400` and used as the step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0` through `0x8015F470`.
///
/// # Safety
/// `player + 0xB0` and `+0x400` must be readable/writable floats.
///
/// # Confidence
/// high - the tail call's three arguments are explicit.
pub unsafe fn da_pl_base_demo_dokan_move_y(player: usize, step: f32, offset: f32) -> u32 {
    let function = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
    function(
        (player + ACTOR_POS + 4) as u32,
        platform::fadds(DaPlBase::at(player as usize).unk_400() as f64, offset as f64),
        step,
    )
}

// ---------------------------------------------------------------------------
// 0x8004F260 - no active damage/effect flag
// ---------------------------------------------------------------------------

/// Reports whether none of the damage modes and none of event flags `4`, `6`,
/// `8` or `0x53` are active.
///
/// # Original
/// - Ghidra: `FUN_8004F260` at `0x8004F260` (152 bytes)
/// - Symbol: `daPlBase_c::isEnableDokanInStatus()`
/// - Evidence: `work/ghidra/main-gb/export/8004f260_FUN_8004f260.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when [`da_pl_base_is_demo`] and all four flags are clear, `0` otherwise.
///
/// # Side effects
/// Calls [`da_pl_base_is_demo`] and up to four event-flag tests.
///
/// # Safety
/// Same requirements as [`da_pl_base_is_demo_type`].
///
/// # Confidence
/// high - the four flag ids and the call order are explicit.
pub unsafe fn da_pl_base_is_enable_dokan_in_status(player: usize) -> u32 {
    if da_pl_base_is_demo(player) != 0 {
        return 0;
    }
    if platform::call2(0x8005_6CF0, player as u32, 4) != 0
        || platform::call2(0x8005_6CF0, player as u32, 6) != 0
        || platform::call2(0x8005_6CF0, player as u32, 8) != 0
        || platform::call2(0x8005_6CF0, player as u32, 0x53) != 0
    {
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8004F670 - reset motion and start the stop effect
// ---------------------------------------------------------------------------

/// Zeroes the horizontal/target speeds, the three vertical-motion fields at
/// `+0xE8..+0xF0`, and the `u16` at `+0x100`.
///
/// It then calls the actor's `+0x428` slot with `-1800.0` and starts effect
/// `0xC4`, or `0x141` when flag `0x4000` is set.
///
/// # Original
/// - Ghidra: `FUN_8004F670` at `0x8004F670` (140 bytes)
/// - Symbol: `daPlBase_c::initDemoOutDokan()`
/// - Evidence: `work/ghidra/main-gb/export/8004f670_FUN_8004f670.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five floats and one halfword; performs one class call and one
/// `0x80057E70` call.
///
/// # Safety
/// `+0x60` must hold a vtable with a `+0x428` slot that accepts one `f32`.
///
/// # Confidence
/// high - the `-1800.0` constant and the flag branch were checked.
pub unsafe fn da_pl_base_init_demo_out_dokan(player: usize) {
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_x(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_z(0.0);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);

    call_actor_slot_f32(player, 0x428, STOP_IMPULSE_Y);

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x4000) == 0 {
        platform::call3(0x8005_7E70, player as u32, 0xC4, 0);
    } else {
        platform::call3(0x8005_7E70, player as u32, 0x141, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x8004F700 - clear two event flags
// ---------------------------------------------------------------------------

/// Clears event flags `0x2A` and `0x5E`.
///
/// # Original
/// - Ghidra: `FUN_8004F700` at `0x8004F700` (60 bytes)
/// - Symbol: `daPlBase_c::endDemoOutDokan()`
/// - Evidence: `work/ghidra/main-gb/export/8004f700_FUN_8004f700.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears two bits in the event-flag array.
///
/// # Safety
/// The event-flag words must be inside the object.
///
/// # Confidence
/// high - two explicit calls.
pub unsafe fn da_pl_base_end_demo_out_dokan(player: usize) {
    platform::call2(0x8005_6CB0, player as u32, 0x2A);
    platform::call2(0x8005_6CB0, player as u32, 0x5E);
}


// ===========================================================================


// ---------------------------------------------------------------------------
// 0x80051aa0 - set state/value fields
// ---------------------------------------------------------------------------

/// Sets +0x1458 to value and +0x3F4 to state.
///
/// # Original
/// - Ghidra: FUN_80051AA0 at 0x80051AA0 (12 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051aa0_FUN_80051aa0.c
///
/// # Arguments
/// - player: gameplay player object.
/// - alue: written to +0x1458.
/// - state: written to +0x3F4.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two stores.
///
/// # Safety
/// player must be writable.
///
/// # Confidence
/// high - direct stores.
///
/// Symbol: `daPlBase_c::setDemoGoalMode(int, int)`
pub unsafe fn da_pl_base_set_demo_goal_mode(player: usize, value: u32, state: u8) {
    DaPlBase::at(player as usize).set_unk_1458(value);
    DaPlBase::at(player as usize).set_unk_3f4(state);
}


// ---------------------------------------------------------------------------
// 0x80051cb0 - set event flag 0x6c and clear +0x3f0
// ---------------------------------------------------------------------------

/// Sets event flag 0x6C and clears +0x3F0.
///
/// # Original
/// - Ghidra: FUN_80051CB0 at 0x80051CB0 (56 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051cb0_FUN_80051cb0.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls da_pl_base_on_status for flag 0x6C; writes +0x3F0 = 0.
///
/// # Safety
/// player must be writable.
///
/// # Confidence
/// high - calls known helper and direct store.
///
/// Symbol: `daPlBase_c::initDemoKimePose()`
pub unsafe fn da_pl_base_init_demo_kime_pose(player: usize) {
    da_pl_base_on_status(player, 0x6c);
    DaPlBase::at(player as usize).set_unk_3f0(0);
}


// ---------------------------------------------------------------------------
// 0x80051ef0 - test flag 0x72 and call da_pl_base_change_normal_action
// ---------------------------------------------------------------------------

/// If event flag 0x72 is set, calls da_pl_base_change_normal_action(player).
///
/// # Original
/// - Ghidra: FUN_80051EF0 at 0x80051EF0 (64 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051ef0_FUN_80051ef0.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls da_pl_base_is_status and possibly da_pl_base_change_normal_action.
///
/// # Safety
/// player must be valid.
///
/// # Confidence
/// high - control flow is explicit.
///
/// Symbol: `daPlBase_c::endControlDemo(int)`
pub unsafe fn da_pl_base_end_control_demo(player: usize) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        da_pl_base_change_normal_action(player);
    }
}


// ---------------------------------------------------------------------------
// 0x80051fd0 - test flag 0x72 and reset animation state
// ---------------------------------------------------------------------------

/// If event flag 0x72 is set, sets +0x3F4 to 0 and calls actor vtable slot +0x294 with animation name &DAT_8035425c (param2 1).
///
/// # Original
/// - Ghidra: FUN_80051FD0 at 0x80051FD0 (96 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051fd0_FUN_80051fd0.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write +0x3F4 and call vtable slot.
///
/// # Safety
/// player must be valid.
///
/// # Confidence
/// high - control flow is explicit.
///
/// Symbol: `daPlBase_c::setControlDemoWait()`
pub unsafe fn da_pl_base_set_control_demo_wait(player: usize) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        DaPlBase::at(player as usize).set_unk_3f4(0);
        call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 1);
    }
}


// ---------------------------------------------------------------------------
// 0x80052030 - predicate based on flag 0x72 and state
// ---------------------------------------------------------------------------

/// Returns 1 if flag 0x72 is clear OR byte at +0x3F4 != 0, otherwise 0.
///
/// # Original
/// - Ghidra: FUN_80052030 at 0x80052030 (80 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052030_FUN_80052030.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Returns
/// 0 or 1.
///
/// # Safety
/// player must be valid.
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::isControlDemoWait()`
pub unsafe fn da_pl_base_is_control_demo_wait(player: usize) -> u32 {
    let flag = da_pl_base_is_status(player, 0x72);
    if flag == 0 || DaPlBase::at(player as usize).unk_3f4() != 0 {
        0
    } else {
        1
    }
}


// ---------------------------------------------------------------------------
// 0x80051d00 - send animation/effect via actor slot +0x434
// ---------------------------------------------------------------------------

/// Chooses animation id based on game state/player params and calls actor vtable slot +0x434.
///
/// # Original
/// - Ghidra: FUN_80051D00 at 0x80051D00 (368 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051d00_FUN_80051d00.c
///
/// # Arguments
/// - player: gameplay player object.
/// - param_2: selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Vtable calls with selected id.
///
/// # Safety
/// player must be valid.
///
/// # Confidence
/// medium - uses globals (DAT_80315b98) and helpers.
///
/// Symbol: `daPlBase_c::startKimePoseVoice(daPlBase_c::ClearType_e)`
pub unsafe fn da_pl_base_start_kime_pose_voice(player: usize, param_2: u32) {
    let unaff_r13 = 0x8042_f680usize; // r13 base hint
    let iVar1: i32;
    if param_2 == 0 {
        // *(int *)(*(int *)(unaff_r13 + -0x59ec) + 0x1c)
        let base = platform::read_u32(unaff_r13 - 0x59ec) as usize;
        iVar1 = crate::game::layouts::DaPyDemoMng::at(base).unk_1c() as i32;
    } else {
        // call FUN_8005cad0
        let base = platform::read_u32(unaff_r13 - 0x59ec) as u32;
        iVar1 = platform::call1(0x8005_cad0, base) as i32;
    }
    let mode = platform::read_u32(0x8031_5b98) as i32;
    if mode == 1 {
        if iVar1 < 2 {
            call_actor_slot3(player, 0x434, 0x3c, 0);
        } else {
            call_actor_slot3(player, 0x434, 0x3b, 0);
        }
    } else if param_2 == 2 {
        call_actor_slot3(player, 0x434, 0x3e, 0);
    } else if iVar1 < 2 {
        if param_2 == 0 {
            let base = platform::read_u32(unaff_r13 - 0x59ec) as usize;
            if crate::game::layouts::DaPyDemoMng::at(base).unk_14() == 0 {
                call_actor_slot3(player, 0x434, 0x39, 0);
            } else {
                call_actor_slot3(player, 0x434, 0x3a, 0);
            }
        } else {
            call_actor_slot3(player, 0x434, 0x3d, 0);
        }
    } else {
        call_actor_slot3(player, 0x434, 0x3b, 0);
    }
}


// ---------------------------------------------------------------------------
// 0x80053040 - set movement mode 7 and clear flags
// ---------------------------------------------------------------------------

/// Calls movement mode setter for +0xEA4 with 7, clears flags 0x76 and 0x7A.
///
/// # Original
/// - Ghidra: FUN_80053040 at 0x80053040 (76 bytes)
/// - Evidence: work/ghidra/main-gb/export/80053040_FUN_80053040.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls d_ac_py_key_off_status (unknown addr) and event flag clears.
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::finalizeState_DemoNextGotoBlock()`
pub unsafe fn da_pl_base_finalize_state_demo_next_goto_block(player: usize) {
    platform::call2(0x8005_e460, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 7);
    da_pl_base_off_status(player, 0x76);
    da_pl_base_off_status(player, 0x7a);
}


// ---------------------------------------------------------------------------
// 0x80054280 - clear flag 0x23 and +0x1010
// ---------------------------------------------------------------------------

/// Clears event flag 0x23 and sets +0x1010 to 0.
///
/// # Original
/// - Ghidra: FUN_80054280 at 0x80054280 (56 bytes)
/// - Evidence: work/ghidra/main-gb/export/80054280_FUN_80054280.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::clearHipAttackDamagePlayer()`
pub unsafe fn da_pl_base_clear_hip_attack_damage_player(player: usize) {
    da_pl_base_off_status(player, 0x23);
    DaPlBase::at(player as usize).set_unk_1010(0);
}


// ---------------------------------------------------------------------------
// 0x800538e0 - test flags 0x35 and 0x36
// ---------------------------------------------------------------------------

/// Returns 1 if either flag 0x35 or 0x36 is set, else 0.
///
/// # Original
/// - Ghidra: FUN_800538E0 at 0x800538E0 (88 bytes)
/// - Evidence: work/ghidra/main-gb/export/800538e0_FUN_800538e0.c
///
/// # Arguments
/// - player: gameplay player object.
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::isActionRevisionY()`
pub unsafe fn da_pl_base_is_action_revision_y(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x35) == 0 && da_pl_base_is_status(player, 0x36) == 0 {
        0
    } else {
        1
    }
}


// ---------------------------------------------------------------------------
// 0x80052650 - check animation state vs table mask
// ---------------------------------------------------------------------------

/// Tests FUN_800557e0(player, param_2 & 0xff); if returns 0 and (flags & mask from r2 table) == 0 return 0 else 1.
///
/// # Original
/// - Ghidra: FUN_80052650 at 0x80052650 (104 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052650_FUN_80052650.c
///
/// # Arguments
/// - player: gameplay player object.
/// - param_2: selector.
///
/// # Confidence
/// medium - uses tables/helpers not fully mapped.
///
/// Symbol: `daPlBase_c::isHitWallKinopioWalk(int)`
pub unsafe fn da_pl_base_is_hit_wall_kinopio_walk(player: usize, param_2: u32) -> u32 {
    // unknown tables; follow control flow as observed
    let res = platform::call2(0x8005_57e0, player as u32, param_2 & 0xff);
    if res == 0 {
        // test against table at r2-0x76d0 + param_2*4
        let r2_base = 0x8043_3080usize; // common r2
        let mask = platform::read_u32(r2_base.wrapping_sub(0x76d0) + (param_2 as usize) * 4);
        if (DaPlBase::at(player as usize).flags_10d4() & mask) == 0 {
            return 0;
        }
    }
    1
}


// ---------------------------------------------------------------------------
// 0x800526c0 - wrapper around da_pl_base_is_hit_wall_kinopio_walk and da_pl_base_is_hit_ground_kinopio_walk
// ---------------------------------------------------------------------------

/// If da_pl_base_is_hit_wall_kinopio_walk returns 0, calls da_pl_base_is_hit_ground_kinopio_walk with a constant from r2 and returns boolean; else returns 1.
///
/// # Original
/// - Ghidra: FUN_800526C0 at 0x800526C0 (100 bytes)
/// - Evidence: work/ghidra/main-gb/export/800526c0_FUN_800526c0.c
///
/// # Confidence
/// medium.
///
/// Symbol: `daPlBase_c::checkKinopioWaitBG(int)`
pub unsafe fn da_pl_base_check_kinopio_wait_bg(player: usize, param_2: u32) -> u32 {
    // observed 0x800526f0: `f1 = *(f32 *)(r2 - 0x77DC)` (10.0), `r3 = player`,
    // `r4 = param_2`, `r5 = 0`.
    if platform::call2(0x8005_2650, player as u32, param_2) == 0 {
        // observed 0x80052704: `cntlzw`/`rlwinm` turns a zero return into 1.
        if crate::platform::guest_fn!(0x8005_2500usize, fn(u32, u32, u32, f32) -> u32)(
            player as u32,
            param_2,
            0,
            W18_TEN,
        ) == 0
        {
            1
        } else {
            0
        }
    } else {
        1
    }
}

// The full `0x80052500` body now lives in the Wave 18 section at the end of
// this module; [`da_pl_base_check_kinopio_wait_bg`] above calls it directly.


// ---------------------------------------------------------------------------
// 0x80050d80 - check multiple event flags
// ---------------------------------------------------------------------------

/// Returns 1 if none of flags 4,6,0x53,0x6f,0x76,0x8d are set, else 0.
///
/// # Original
/// - Ghidra: FUN_80050D80 at 0x80050D80 (168 bytes)
/// - Evidence: work/ghidra/main-gb/export/80050d80_FUN_80050d80.c
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::isDispOutCheckOn()`
pub unsafe fn da_pl_base_is_disp_out_check_on(player: usize) -> u32 {
    if da_pl_base_is_status(player, 4) == 0 && da_pl_base_is_status(player, 6) == 0 && da_pl_base_is_status(player, 0x53) == 0
        && da_pl_base_is_status(player, 0x6f) == 0 && da_pl_base_is_status(player, 0x76) == 0 && da_pl_base_is_status(player, 0x8d) == 0 {
        1
    } else {
        0
    }
}


// ---------------------------------------------------------------------------
// 0x80053490 - get byte
// ---------------------------------------------------------------------------

/// If flags2 has bits set return +0x1035 else return 3.
///
/// # Original
/// - Ghidra: FUN_80053490 at 0x80053490 (28 bytes)
/// - Evidence: work/ghidra/main-gb/export/80053490_FUN_80053490.c
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::getCcLineKind()`
pub unsafe fn da_pl_base_get_cc_line_kind(player: usize) -> u8 {
    if (DaPlBase::at(player as usize).flags_10d8() & 0x180000) != 0 {
        DaPlBase::at(player as usize).unk_1035()
    } else {
        3
    }
}


// ---------------------------------------------------------------------------
// 0x800518a0 - state transitions
// ---------------------------------------------------------------------------

/// Handles state transitions based on flags 0x6b and 0x6d.
///
/// # Original
/// - Ghidra: FUN_800518A0 at 0x800518A0 (132 bytes)
/// - Evidence: work/ghidra/main-gb/export/800518a0_FUN_800518a0.c
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::executeDemoGoal_Wait()`
pub unsafe fn da_pl_base_execute_demo_goal_wait(player: usize) {
    if da_pl_base_is_status(player, 0x6b) != 0 {
        da_pl_base_off_status(player, 0x6b);
        da_pl_base_on_status(player, 0x6c);
        da_pl_base_set_demo_goal_mode(player, 2, 0);
    }
    if da_pl_base_is_status(player, 0x6d) != 0 {
        da_pl_base_set_demo_goal_mode(player, 3, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80052290 - set state 3 and call animation
// ---------------------------------------------------------------------------

/// If flag 0x72 set, sets +0x3F4=3 and calls animation slot +0x294 with &DAT_8035461C.
///
/// # Original
/// - Ghidra: FUN_80052290 at 0x80052290 (108 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052290_FUN_80052290.c
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::setAnimePlayStandardType(int)`
pub unsafe fn da_pl_base_set_anime_play_standard_type(player: usize, param_2: u32) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        DaPlBase::at(player as usize).set_unk_3f4(3);
        call_actor_slot3(player, 0x294, ANIM_NAME_8035461C as u32, param_2);
    }
}


// ---------------------------------------------------------------------------
// 0x80052300 - check interface and damage state
// ---------------------------------------------------------------------------

/// Queries interface object from +0x1418; if fails or state conditions met calls da_pl_base_change_demo_state.
///
/// # Original
/// - Ghidra: FUN_80052300 at 0x80052300 (144 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052300_FUN_80052300.c
///
/// # Confidence
/// medium.
///
/// Symbol: `daPlBase_c::setControlDemoKinopioWalk()`
pub unsafe fn da_pl_base_set_control_demo_kinopio_walk(player: usize) {
    // The object at +0x1418 is embedded: its vtable word is +0x1418 itself.
    let iface = player + 0x1418;
    {
        let vtable = DaPlBase::at(player as usize).unk_1418() as usize;
        let method = ActUnkDaPlBaseSetControlDemoKinopioWalkVtableView::at(vtable).unk_28() as usize;
        let obj = platform::call1(method, iface as u32) as usize;
        let vt2 = platform::read_u32(obj) as usize;
        let m2 = ActUnkDaPlBaseSetControlDemoKinopioWalkVt2::at(vt2).unk_10() as usize;
        let res = platform::call2(m2, obj as u32, 0x8035_476c);
        if res != 0 {
            platform::call3(0x8004_e290, player as u32, 0x8035_4bec, 5);
            return;
        }
    }
    if da_pl_base_is_demo_type(player, 5) != 0 && DaPlBase::at(player as usize).unk_3f4() != 5 {
        platform::call3(0x8004_e290, player as u32, 0x8035_4bec, 5);
    }
}


// ---------------------------------------------------------------------------
// 0x80052470 - predicate
// ---------------------------------------------------------------------------

/// Returns 1 if various conditions hold, else 0.
///
/// # Original
/// - Ghidra: FUN_80052470 at 0x80052470 (132 bytes)
/// - Evidence: work/ghidra/main-gb/export/80052470_FUN_80052470.c
///
/// # Confidence
/// high.
///
/// Symbol: `daPlBase_c::isBossDemoLand()`
pub unsafe fn da_pl_base_is_boss_demo_land(player: usize) -> u32 {
    if ((DaPlBase::at(player as usize).flags_10d4() & 1) != 0) && da_pl_base_is_status(player, 0x14) == 0 && da_pl_base_is_status(player, 0x4e) == 0
        && ((DaPlBase::at(player as usize).flags_10d4() & 0x18000000) == 0) && DaPlBase::at(player).unk_468() == 0 {
        1
    } else {
        0
    }
}


// ---------------------------------------------------------------------------
// 0x80051b40 - move vertically
// ---------------------------------------------------------------------------

/// Moves player vertically based on parameters.
///
/// # Original
/// - Ghidra: FUN_80051B40 at 0x80051B40 (136 bytes)
/// - Evidence: work/ghidra/main-gb/export/80051b40_FUN_80051b40.c
///
/// # Confidence
/// medium.
///
/// Symbol: `daPlBase_c::initGoalJump(mVec3_c&, float)`
pub unsafe fn da_pl_base_init_goal_jump(player: usize, param1_f: f32, target_ptr: *const f32) {
    let r2_base = 0x8043_3080usize;
    DBaseActor::at(player as usize).speed().set_y(param1_f);
    let mut iVar6: i32 = 0;
    let mut fVar1 = DBaseActor::at(player as usize).pos().y();
    let fVar2 = platform::read_f32(r2_base.wrapping_sub(0x7808));
    let fVar3 = platform::read_f32(r2_base.wrapping_sub(0x76dc));
    let fVar4 = platform::read_f32(r2_base.wrapping_sub(0x77a0));
    loop {
        DBaseActor::at(player as usize).set_gravity(fVar3);
        let old_speed = crate::game::layouts::DBaseActor::at(player).speed().y();
        let old_y = fVar1;
        let fVar5 = DBaseActor::at(player as usize).speed().y() + fVar3;
        DBaseActor::at(player as usize).speed().set_y(fVar5);
        if fVar5 < fVar4 {
            DBaseActor::at(player as usize).speed().set_y(fVar4);
        }
        fVar1 = fVar1 + DBaseActor::at(player as usize).speed().y();
        if DBaseActor::at(player as usize).speed().y() < fVar2
            && fVar1 <= unsafe { platform::read_f32(target_ptr as usize + (1) * 4) }
        {
            break;
        }
        // Stop only if the next iteration would repeat the same stalled trajectory.
        let speed = crate::game::layouts::DBaseActor::at(player).speed().y();
        if fVar1.is_nan() || (speed == old_speed && fVar1 == old_y) {
            break;
        }
        iVar6 = iVar6.wrapping_add(1);
    }
    DaPlBase::at(player as usize).set_unk_440(unsafe {
        ActUnkDaPlBaseInitGoalJumpTargetPtr::at(target_ptr as usize).unk_0()
    });
    DaPlBase::at(player as usize)
        .set_unk_444(unsafe { platform::read_f32(target_ptr as usize + (1) * 4) });
    DaPlBase::at(player as usize)
        .set_unk_448(unsafe { platform::read_f32(target_ptr as usize + (2) * 4) });
    DaPlBase::at(player as usize).set_unk_44c(iVar6);
    DBaseActor::at(player as usize).speed().set_y(param1_f);
}

// ---------------------------------------------------------------------------
// 0x800480D0 - attack effect 0x16
// ---------------------------------------------------------------------------

/// Starts the player's `0x16` attack effect, stores the animation rate at
/// `+0x110`, and sets attack state `+0x14A8 = 8`.
///
/// # Original
/// - Ghidra: `FUN_800480D0` at `0x800480D0` (152 bytes)
/// - Symbol: `daPlBase_c::initializeState_Slip()`
/// - Evidence: `work/ghidra/main-gb/export/800480d0_FUN_800480d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4`, `+0x110`, `+0x14A8` and `+0x490`; calls the interface
/// effect slot `+0x5C` and sets event flags `0x30` and `0x97`.
///
/// # Safety
/// `player` and the interface object at `[[player+0xDE8]+4]` must be live.
///
/// # Confidence
/// medium - the effect id and the three-float vector are observed, their
/// gameplay names are not.
pub unsafe fn da_pl_base_initialize_state_slip(player: usize) {
    let iface = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
    call_interface_slot_f32x3(
        iface,
        0x5C,
        platform::read_f32(EFFECT_VEC_80370ED4),
        platform::read_f32(EFFECT_VEC_80370ED8),
        ACTOR_ZERO,
        0x16,
    );

    let rate = da_pl_base_get_slip_max_speed_f(player);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(rate);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(8);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_490(0);
    da_pl_base_on_status(player, 0x30);
    da_pl_base_on_status(player, 0x97);
}

// ---------------------------------------------------------------------------
// 0x80048170 - clear the 0x30/0x97 pose flags
// ---------------------------------------------------------------------------

/// Clears event flags `0x30` and `0x97` and resets the halfword at `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_80048170` at `0x80048170` (68 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Slip()`
/// - Evidence: `work/ghidra/main-gb/export/80048170_FUN_80048170.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears two event flags and writes `0` to `+0x100`.
///
/// # Safety
/// `player` must be writable.
///
/// # Confidence
/// high - two flag helpers and one store.
pub unsafe fn da_pl_base_finalize_state_slip(player: usize) {
    da_pl_base_off_status(player, 0x30);
    da_pl_base_off_status(player, 0x97);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);
}

// ---------------------------------------------------------------------------
// 0x80048410 - attack effect 0x18
// ---------------------------------------------------------------------------

/// Starts the player's `0x18` attack effect when the pose guard
/// `0x80047EE0` reports zero.
///
/// # Original
/// - Ghidra: `FUN_80048410` at `0x80048410` (152 bytes)
/// - Symbol: `daPlBase_c::setSlipAction_ToStoop()`
/// - Evidence: `work/ghidra/main-gb/export/80048410_FUN_80048410.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears flags `0x30` and `0x3C`, sets `+0x14A4 = 1`, and calls interface
/// effect slot `+0x5C` with id `0x18`.
///
/// # Safety
/// `player` and the interface object at `[[player+0xDE8]+4]` must be live.
///
/// # Confidence
/// medium - `0x80047EE0` is printed without arguments by Ghidra; the raw
/// stream passes `player` in `r3`.
pub unsafe fn da_pl_base_set_slip_action_to_stoop(player: usize) {
    if platform::call1(0x8004_7EE0, player as u32) == 0 {
        da_pl_base_off_status(player, 0x30);
        if da_pl_base_is_status(player, 0x3C) != 0 {
            da_pl_base_off_status(player, 0x3C);
        }

        let iface =
            crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
        call_interface_slot_f32x3(
            iface,
            0x5C,
            platform::read_f32(EFFECT_VEC_80370EEC),
            platform::read_f32(EFFECT_VEC_80370EF0),
            ACTOR_ZERO,
            0x18,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x800484B0 - attack effect 0x17
// ---------------------------------------------------------------------------

/// Starts the player's `0x17` attack effect and stops horizontal and vertical
/// speed.
///
/// # Original
/// - Ghidra: `FUN_800484B0` at `0x800484B0` (160 bytes)
/// - Symbol: `daPlBase_c::setSlipAction_ToEnd()`
/// - Evidence: `work/ghidra/main-gb/export/800484b0_FUN_800484b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears flags `0x30`/`0x3C`, writes `+0x14A4 = 2`, zeroes `+0x10C` and
/// `+0x110`, and calls interface effect slot `+0x5C` with id `0x17`.
///
/// # Safety
/// `player` and the interface object at `[[player+0xDE8]+4]` must be live.
///
/// # Confidence
/// medium - effect id and vector are observed; gameplay names are inferred.
pub unsafe fn da_pl_base_set_slip_action_to_end(player: usize) {
    if platform::call1(0x8004_7EE0, player as u32) == 0 {
        da_pl_base_off_status(player, 0x30);
        if da_pl_base_is_status(player, 0x3C) != 0 {
            da_pl_base_off_status(player, 0x3C);
        }

        let iface =
            crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(ACTOR_ZERO);
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(ACTOR_ZERO);
        call_interface_slot_f32x3(
            iface,
            0x5C,
            platform::read_f32(EFFECT_VEC_80370EE0),
            platform::read_f32(EFFECT_VEC_80370EE4),
            ACTOR_ZERO,
            0x17,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x80048550 - land into the 0x17 attack if the move state is free
// ---------------------------------------------------------------------------

/// Clears flag `0x30`; when the movement state at `+0xEA4` is clear, starts
/// [`da_pl_base_set_slip_action_to_end`].
///
/// # Original
/// - Ghidra: `FUN_80048550` at `0x80048550` (72 bytes)
/// - Symbol: `daPlBase_c::setSlipActionEnd()`
/// - Evidence: `work/ghidra/main-gb/export/80048550_FUN_80048550.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One movement-state query and one conditional effect start.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// high - the call target is the `0x8005E500` thunk at `0x8005E830`.
pub unsafe fn da_pl_base_set_slip_action_end(player: usize) {
    da_pl_base_off_status(player, 0x30);
    let state = (player + ACTOR_MOVE_STATE) as u32;
    if platform::call1(0x8005_E830, state) == 0 {
        da_pl_base_set_slip_action_to_end(player);
    }
}

// ---------------------------------------------------------------------------
// 0x800485A0 - land into the 0x17 attack unless the player is in water
// ---------------------------------------------------------------------------

/// Like [`da_pl_base_set_slip_action_end`], but only starts the attack when the movement state is
/// clear or the player is in the special character/state combination
/// `+0x120C == 0`, `+0x120D == 5`, `+0x120E == 1` with flag bit `0x02` set.
///
/// # Original
/// - Ghidra: `FUN_800485A0` at `0x800485A0` (136 bytes)
/// - Symbol: `daPlBase_c::setSlipActionViewLimitEnd()`
/// - Evidence: `work/ghidra/main-gb/export/800485a0_FUN_800485a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears flag `0x30` and may start [`da_pl_base_set_slip_action_to_end`].
///
/// # Safety
/// `player + 0xEA4` and the four-player array at `0x8042A1C8` must be live.
///
/// # Confidence
/// medium - the three byte tests are exact; the terrain/character meaning is
/// inferred.
pub unsafe fn da_pl_base_set_slip_action_view_limit_end(player: usize) {
    da_pl_base_off_status(player, 0x30);
    let state = (player + ACTOR_MOVE_STATE) as u32;
    if platform::call1(0x8005_E830, state) == 0 {
        da_pl_base_set_slip_action_to_end(player);
        return;
    }

    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    if DScStage::at(players).unk_120c() == 0
        && DScStage::at(players).unk_120d() == 5
        && DScStage::at(players).unk_120e() == 1
        && (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x02) != 0
    {
        da_pl_base_set_slip_action_to_end(player);
    }
}

// ---------------------------------------------------------------------------
// 0x800488F0 - ground-direction turn handler
// ---------------------------------------------------------------------------

/// Turns the player when the movement state and facing direction disagree with
/// the horizontal speed, then plays the turn or idle animation.
///
/// The first block requires a strictly positive speed with `0x8005E510` and
/// direction `0`, or a strictly negative speed with `0x8005E520` and direction
/// `1`. The second block tests the same two helpers with the opposite speed
/// signs. A speed of exactly zero never turns.
///
/// # Original
/// - Ghidra: `FUN_800488F0` at `0x800488F0` (368 bytes)
/// - Symbol: `daPlBase_c::changeActionSlipEnd(daPlBase_c::AnmBlend_e)`
/// - Evidence: `work/ghidra/main-gb/export/800488f0_FUN_800488f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: forwarded to actor slot `+0x294` on the no-turn path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x102`, toggle `+0x348`, and call actor slots `+0x444` and
/// `+0x294`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// high - branch order and comparisons were checked in `main.elf`.
pub unsafe fn da_pl_base_change_action_slip_end(player: usize, param_2: u32) {
    let area = (player + ACTOR_MOVE_STATE) as u32;
    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    let direction = crate::game::layouts::DActor::at(player as usize).facing();

    if (platform::call1(0x8005_E510, area) != 0 && direction == 0 && speed > ACTOR_ZERO)
        || (platform::call1(0x8005_E520, area) != 0 && direction == 1 && speed < ACTOR_ZERO)
    {
        let value = call_actor_slot(player, 0x444, direction as u32);
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((value as u16) as i16);
        let current = crate::game::layouts::DActor::at(player as usize).facing();
        crate::game::layouts::DActor::at(player as usize).set_facing(current ^ 1);
        call_actor_slot3(player, 0x294, TURN_NAME_8035441C as u32, 0);
        return;
    }

    if (platform::call1(0x8005_E510, area) != 0 && direction == 0 && speed < ACTOR_ZERO)
        || (platform::call1(0x8005_E520, area) != 0 && direction == 1 && speed > ACTOR_ZERO)
    {
        let value = call_actor_slot(player, 0x444, direction as u32);
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((value as u16) as i16);
        let current = crate::game::layouts::DActor::at(player as usize).facing();
        crate::game::layouts::DActor::at(player as usize).set_facing(current ^ 1);
    }

    call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, param_2);
}

// ---------------------------------------------------------------------------
// 0x80048A60 - "can start the turn effect" predicate
// ---------------------------------------------------------------------------

/// Reports whether the player is moving fast enough, and in the direction that
/// matches the ground state, to start the `0x8035441C` turn effect.
///
/// # Original
/// - Ghidra: `FUN_80048A60` at `0x80048A60` (292 bytes)
/// - Symbol: `daPlBase_c::checkTurn()`
/// - Evidence: `work/ghidra/main-gb/export/80048a60_FUN_80048a60.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the effect was started, else `0`.
///
/// # Side effects
/// May call actor slot `+0x294` with `0x8035441C`.
///
/// # Safety
/// `player + 0xEA4` must be a live movement-state object.
///
/// # Confidence
/// high - the `0x8005E520`/`0x8005E510` pair and the strict speed edges were
/// checked against the raw `fcmpo`/`bc` sequence.
pub unsafe fn da_pl_base_check_turn(player: usize) -> u32 {
    if call_actor_slot1(player, 0x3C8) != 0 {
        return 0;
    }
    if da_pl_base_is_status(player, 0x74) != 0 {
        return 0;
    }

    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    if speed.abs() < SPEED_GATE_2_5 {
        return 0;
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0080_0000) == 0 {
        call_actor_slot3(player, 0x294, TURN_NAME_8035441C as u32, 0);
        return 1;
    }

    let area = (player + ACTOR_MOVE_STATE) as u32;
    let direction = crate::game::layouts::DActor::at(player as usize).facing();
    if (speed < ACTOR_ZERO && platform::call1(0x8005_E520, area) != 0 && direction == 0)
        || (speed > ACTOR_ZERO && platform::call1(0x8005_E510, area) != 0 && direction == 1)
    {
        call_actor_slot3(player, 0x294, TURN_NAME_8035441C as u32, 0);
        return 1;
    }

    0
}

// ---------------------------------------------------------------------------
// 0x80048BA0 - restart the turn animation
// ---------------------------------------------------------------------------

/// Queries actor slot `+0x444` with the facing byte, stores the result at
/// `+0x102`, and plays the `0x8035425C` animation.
///
/// # Original
/// - Ghidra: `FUN_80048BA0` at `0x80048BA0` (96 bytes)
/// - Symbol: `daPlBase_c::setTurnEnd()`
/// - Evidence: `work/ghidra/main-gb/export/80048ba0_FUN_80048ba0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x102` halfword and calls actor slots `+0x444` and `+0x294`.
///
/// # Safety
/// `player` must have a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - argument registers and both slots are visible.
pub unsafe fn da_pl_base_set_turn_end(player: usize) {
    let direction = crate::game::layouts::DActor::at(player as usize).facing();
    let value = call_actor_slot(player, 0x444, direction as u32);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((value as u16) as i16);
    call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 0);
}

// ---------------------------------------------------------------------------
// 0x80048D70 - Wm_mr_drop effect
// ---------------------------------------------------------------------------

/// Spawns the `Wm_mr_drop` effect at `player+0x5B0`, scaled by the table at
/// `0x802EEA68`.
///
/// # Original
/// - Ghidra: `FUN_80048D70` at `0x80048D70` (152 bytes)
/// - Symbol: `daPlBase_c::setHipAttackDropEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80048d70_FUN_80048d70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a 24-byte position buffer through `0x800D5790` and calls the effect
/// spawner `0x8008FBA0` with seven arguments.
///
/// # Safety
/// `player`, its interface object at `[[player+0xDE8]+4]`, and the effect
/// spawner must be live.
///
/// # Confidence
/// medium - the string and table are observed; the drop's gameplay trigger is
/// inferred.
pub unsafe fn da_pl_base_set_hip_attack_drop_effect(player: usize) {
    let source = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model();
    let mut position = crate::platform::GuestLocal::new( [0u32; 6]);
    platform::call3(
        0x800D_5790,
        source,
        position.as_mut_ptr() as u32,
        1,
    );

    let raw_scale = call_actor_slot(player, 0xE8, 0xFFFF_FFFF);
    let scale =
        RecDropScaleTable802eea68::at(DROP_SCALE_TABLE_802EEA68).arr_0_x4(raw_scale as u8 as usize);
    let scale_vector = crate::platform::GuestLocal::new( [scale; 3]);
    let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;

    call7(
        0x8008_FBA0,
        owner,
        (player + 0x5B0) as u32,
        0x8030_7C48 /* "Wm_mr_drop" in main.dol */,
        0,
        position.as_mut_ptr() as u32,
        0,
        scale_vector.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x80048E10 - pose-dependent flag 0xC4
// ---------------------------------------------------------------------------

/// Sets flag `0xC4` only when the pose word at `+0x1090` is neither `3` nor
/// `0`; otherwise clears it.
///
/// # Original
/// - Ghidra: `FUN_80048E10` at `0x80048E10` (36 bytes)
/// - Symbol: `daPlBase_c::setHipBlockBreak()`
/// - Evidence: `work/ghidra/main-gb/export/80048e10_FUN_80048e10.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets or clears event flag `0xC4`.
///
/// # Safety
/// `player` must be readable.
///
/// # Confidence
/// high - one compare and two flag helpers.
pub unsafe fn da_pl_base_set_hip_block_break(player: usize) {
    let pose = crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32;
    if pose != 3 && pose != 0 {
        da_pl_base_on_status(player, 0xC4);
    } else {
        da_pl_base_off_status(player, 0xC4);
    }
}

// ---------------------------------------------------------------------------
// 0x80048E40 - attack effect 0x10
// ---------------------------------------------------------------------------

/// Starts the player's `0x10` effect and writes `+0xEC = 1.0`.
///
/// # Original
/// - Ghidra: `FUN_80048E40` at `0x80048E40` (104 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_Ready()`
/// - Evidence: `work/ghidra/main-gb/export/80048e40_FUN_80048e40.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4 = 0`, `+0xEC = 1.0`, and calls interface effect slot `+0x5C`
/// with id `0x10`.
///
/// # Safety
/// `player` and the interface object at `[[player+0xDE8]+4]` must be live.
///
/// # Confidence
/// medium - effect id and vector are observed; the meaning of `+0xEC = 1.0`
/// is inferred.
pub unsafe fn da_pl_base_set_hip_attack_ready(player: usize) {
    let iface = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
    call_interface_slot_f32x3(
        iface,
        0x5C,
        platform::read_f32(EFFECT_VEC_80370E8C),
        platform::read_f32(EFFECT_VEC_80370E90),
        ACTOR_ZERO,
        0x10,
    );
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(ACTOR_ONE);
}

// ---------------------------------------------------------------------------
// 0x8004DE50 - mark the character bit in mask B
// ---------------------------------------------------------------------------

/// Sets this player's bit in mask B, clears it in mask A, and writes `1` to
/// `+0x1460`.
///
/// The index is the signed byte at `+0x38D`; `-1` means "no character" and
/// skips the update. Ghidra prints `0x8005F900` without arguments, but the raw
/// call passes the sign-extended index in `r3`.
///
/// # Original
/// - Ghidra: `FUN_8004DE50` at `0x8004DE50` (140 bytes)
/// - Symbol: `daPlBase_c::onDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8004de50_FUN_8004de50.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates two SDA masks and writes `+0x1460 = 1`.
///
/// # Safety
/// `0x8005F900` must return a live actor (or zero) for the index.
///
/// # Confidence
/// high - the argument-passing difference was checked in `main.elf`.
pub unsafe fn da_pl_base_on_demo(player: usize) {
    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    if index == -1 {
        return;
    }

    let target = platform::call1(0x8005_F900, index as i32 as u32) as usize;
    if target != 0 && call_actor_slot1(target, 0xE0) == 0 {
        let owner = crate::game::layouts::DActor::at(player).owner_player();
        let bit = 1u32.checked_shl(owner as u32 & 63).unwrap_or(0);
        let mask_a = platform::read_u32(MASK_A_80429CD0);
        let mask_b = platform::read_u32(MASK_B_80429CD8);
        platform::write_u32(MASK_A_80429CD0, mask_a & !bit);
        platform::write_u32(MASK_B_80429CD8, mask_b | bit);
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1460(1);
}

// ---------------------------------------------------------------------------
// 0x8004DEE0 - clear the character bit in mask B
// ---------------------------------------------------------------------------

/// Sets this player's bit in mask A, clears it in mask B, and writes `0` to
/// `+0x1460` (the inverse of [`da_pl_base_on_demo`]).
///
/// # Original
/// - Ghidra: `FUN_8004DEE0` at `0x8004DEE0` (140 bytes)
/// - Symbol: `daPlBase_c::offDemo()`
/// - Evidence: `work/ghidra/main-gb/export/8004dee0_FUN_8004dee0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates two SDA masks and writes `+0x1460 = 0`.
///
/// # Safety
/// `0x8005F900` must return a live actor (or zero) for the index.
///
/// # Confidence
/// high - same shape as [`da_pl_base_on_demo`] with the masks swapped.
pub unsafe fn da_pl_base_off_demo(player: usize) {
    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    if index == -1 {
        return;
    }

    let target = platform::call1(0x8005_F900, index as i32 as u32) as usize;
    if target != 0 && call_actor_slot1(target, 0xE0) == 0 {
        let owner = crate::game::layouts::DActor::at(player).owner_player();
        let bit = 1u32.checked_shl(owner as u32 & 63).unwrap_or(0);
        let mask_a = platform::read_u32(MASK_A_80429CD0);
        let mask_b = platform::read_u32(MASK_B_80429CD8);
        platform::write_u32(MASK_A_80429CD0, mask_a | bit);
        platform::write_u32(MASK_B_80429CD8, mask_b & !bit);
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1460(0);
}

// ---------------------------------------------------------------------------
// 0x8004DF70 - announce the active character
// ---------------------------------------------------------------------------

/// Records character change: sets flag `0x64`, marks the SDA state word, tells
/// the manager which character is active, and updates both live actors.
///
/// # Original
/// - Ghidra: `FUN_8004DF70` at `0x8004DF70` (204 bytes)
/// - Symbol: `daPlBase_c::changeNextScene(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004df70_FUN_8004df70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: when `1`, update the actors returned by `0x8005F900` and
///   `0x8005FA60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005D050(manager, index)`, writes manager `+0x80` and byte `+0x19`
/// of the UI object, and may set event flag `0x7D` on two actors.
///
/// # Safety
/// The manager, UI object, and both actor lookups must be valid.
///
/// # Confidence
/// medium - the manager/UI roles are inferred from the fields used.
pub unsafe fn da_pl_base_change_next_scene(player: usize, param_2: u32) {
    da_pl_base_on_status(player, 0x64);
    platform::write_u32(FLAG_80429CD4, 1);

    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    platform::call2(0x8005_D050, manager as u32, index as i32 as u32);

    if index as i32 == (DaPyDemoMng::at(manager).unk_70()) as i32 {
        let ui = platform::read_u32(UI_80429FC0) as usize;
        PlUnk80429fc0::at(ui).set_unk_19(1);
        DaPyDemoMng::at(manager).set_unk_80(index as u32);
    }

    if param_2 == 1 {
        let first = platform::call1(0x8005_F900, index as i32 as u32) as usize;
        if first != 0 {
            da_pl_base_on_status(first, 0x7D);
        }
        let second = platform::call1(0x8005_FA60, index as i32 as u32) as usize;
        if second != 0 {
            da_pl_base_on_status(second, 0x7D);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004E050 - release the character hold
// ---------------------------------------------------------------------------

/// When the SDA query `0x8004E040` is non-zero, ORs `0x0F` into the byte at
/// `0x80429CF8` and clears the "hold" bits on the current and partner actors.
///
/// # Original
/// - Ghidra: `FUN_8004E050` at `0x8004E050` (164 bytes)
/// - Symbol: `daPlBase_c::stopOther()`
/// - Evidence: `work/ghidra/main-gb/export/8004e050_FUN_8004e050.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the SDA flag byte, clears bit `0x02` at `+0x38E` on the actors
/// returned by `0x8005F900`/`0x8005FA60`, or bit `0x04` when `+0x38D == -1`
/// and `+0x38C == 2`.
///
/// # Safety
/// `player` and the two actor lookups must be valid.
///
/// # Confidence
/// medium - the bit meanings are inferred; masks and arguments are exact.
pub unsafe fn da_pl_base_stop_other(player: usize) {
    // 0x8004E040 is the 12-byte leaf `(read_u32(0x80429F80) >> 1) & 1`.
    if call0_u32(0x8004_E040) == 0 {
        return;
    }

    let flags = platform::read_u8(BYTE_FLAGS_80429CF8);
    platform::write_u8(BYTE_FLAGS_80429CF8, flags | 0x0F);

    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    if index == -1 {
        if crate::game::layouts::DActor::at(player as usize).kind() == 2 {
            let value = crate::game::layouts::DActor::at(player as usize).exec_stop_mask();
            crate::game::layouts::DActor::at(player as usize).set_exec_stop_mask(value & !0x04);
        }
    } else {
        let first = platform::call1(0x8005_F900, index as i32 as u32) as usize;
        if first != 0 {
            let value = DActor::at(first).exec_stop_mask();
            DActor::at(first).set_exec_stop_mask(value & !0x02);
        }
        let second = platform::call1(0x8005_FA60, index as i32 as u32) as usize;
        if second != 0 {
            let value = DActor::at(second).exec_stop_mask();
            DActor::at(second).set_exec_stop_mask(value & !0x02);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004E100 - re-apply the character hold
// ---------------------------------------------------------------------------

/// Clears the low nibble of the SDA flag byte at `0x80429CF8` and sets the
/// "hold" bits on the current and partner actors (the inverse of
/// [`da_pl_base_stop_other`]).
///
/// # Original
/// - Ghidra: `FUN_8004E100` at `0x8004E100` (156 bytes)
/// - Symbol: `daPlBase_c::playOther()`
/// - Evidence: `work/ghidra/main-gb/export/8004e100_FUN_8004e100.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the SDA flag byte and ORs `0x02` into `+0x38E` of the two actors, or
/// `0x04` on the player when `+0x38D == -1` and `+0x38C == 2`.
///
/// # Safety
/// `player` and the two actor lookups must be valid.
///
/// # Confidence
/// medium - the bit meanings are inferred; masks and arguments are exact.
pub unsafe fn da_pl_base_play_other(player: usize) {
    let flags = platform::read_u8(BYTE_FLAGS_80429CF8);
    platform::write_u8(BYTE_FLAGS_80429CF8, flags & 0xF0);

    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    if index == -1 {
        if crate::game::layouts::DActor::at(player as usize).kind() == 2 {
            let value = crate::game::layouts::DActor::at(player as usize).exec_stop_mask();
            crate::game::layouts::DActor::at(player as usize).set_exec_stop_mask(value | 0x04);
        }
    } else {
        let first = platform::call1(0x8005_F900, index as i32 as u32) as usize;
        if first != 0 {
            let value = DActor::at(first).exec_stop_mask();
            DActor::at(first).set_exec_stop_mask(value | 0x02);
        }
        let second = platform::call1(0x8005_FA60, index as i32 as u32) as usize;
        if second != 0 {
            let value = DActor::at(second).exec_stop_mask();
            DActor::at(second).set_exec_stop_mask(value | 0x02);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8004E1A0 - reset the player's animation interface
// ---------------------------------------------------------------------------

/// Resets the player's motion, starts the `0x8035425C` animation with argument
/// `1`, and then applies the `0x8035476C` interface through [`da_pl_base_change_demo_state`].
///
/// # Original
/// - Ghidra: `FUN_8004E1A0` at `0x8004E1A0` (120 bytes)
/// - Symbol: `daPlBase_c::changeNormalAction()`
/// - Evidence: `work/ghidra/main-gb/export/8004e1a0_FUN_8004e1a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800543E0(player, 0)`, actor slots `+0x430` and `+0x294`, and
/// [`da_pl_base_change_demo_state`].
///
/// # Safety
/// `player` must have a valid class vtable and interface at `+0x1418`.
///
/// # Confidence
/// high - all three call shapes are visible in the raw stream.
pub unsafe fn da_pl_base_change_normal_action(player: usize) {
    platform::call2(0x8005_43E0, player as u32, 0);
    let _ = call_actor_slot1(player, 0x430);
    call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 1);
    da_pl_base_change_demo_state(player, IFACE_8035476C, 0);
}

// ---------------------------------------------------------------------------
// 0x8004E220 - page/actor readiness predicate
// ---------------------------------------------------------------------------

/// Returns `1` when the page number at `[[0x8042A070]+4]` is zero and actor
/// slot `+0x274` returns non-zero.
///
/// # Original
/// - Ghidra: `FUN_8004E220` at `0x8004E220` (88 bytes)
/// - Symbol: `daPlBase_c::checkTimeOut()`
/// - Evidence: `work/ghidra/main-gb/export/8004e220_FUN_8004e220.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` or `0`.
///
/// # Side effects
/// One actor slot call.
///
/// # Safety
/// The SDA object and the actor vtable must be valid.
///
/// # Confidence
/// medium - the `(word + 0xFFF) >> 12` page computation is exact; the page's
/// meaning is inferred.
pub unsafe fn da_pl_base_check_time_out(player: usize) -> u32 {
    let object = platform::read_u32(PAGE_OBJECT_8042A070) as usize;
    let packed = PlUnk8042a070::at(object).unk_4();
    let page = ((packed.wrapping_add(0xFFF)) >> 12) as i16;
    if page == 0 && call_actor_slot1(player, 0x274) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004E290 - apply an interface or fall back to damage
// ---------------------------------------------------------------------------

/// `changeDemoState`: switches the player to another demo state.
///
/// Offers `iface` to the player's animation interface. If the interface refuses
/// it, or the actor slot `+0xE0` says "not busy", the pending character change
/// is committed and `iface` is installed; otherwise the damage interface
/// `0x80354BEC` is applied and the call recurses with mode `5`.
///
/// # Original
/// - Ghidra: `FUN_8004E290` at `0x8004E290` (196 bytes)
/// - Symbol: `daPlBase_c::changeDemoState(const sStateIDIf_c&, int)`
/// - Evidence: `work/ghidra/main-gb/export/8004e290_FUN_8004e290.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `iface`: interface object passed to slot `+0x14` and installed at
///   `player+0x1418`.
/// - `param_3`: value stored at `+0x1454` and forwarded to the install call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x1458`, writes `+0x1454`, calls [`da_pl_base_on_demo`] and the virtual
/// slot `+0x18` on `player+0x1418`; or recurses with `0x80354BEC`.
///
/// # Safety
/// `iface`, `player+0x1418`, and the actor vtable must be valid.
///
/// # Confidence
/// high - the recursive tail and the two branches are exact.
pub unsafe fn da_pl_base_change_demo_state(player: usize, iface: usize, param_3: u32) {
    let accepted = call_interface_slot(iface, 0x14, IFACE_8035476C as u32) != 0;
    if !accepted || call_actor_slot1(player, 0xE0) == 0 {
        da_pl_base_on_demo(player);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1458(0);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1454(param_3);
        call_interface_slot(player + 0x1418, 0x18, iface as u32);
    } else {
        da_pl_base_change_demo_state(player, IFACE_80354BEC, 5);
    }
}

// ---------------------------------------------------------------------------
// 0x8004E360 - per-frame character-change state
// ---------------------------------------------------------------------------

/// Advances the pending-character-change state.
///
/// It clears flag `0x79`, decrements the `+0x145C` timer, updates the
/// `player+0x1418` interface, and either reports completion (`1`) or asks the
/// damage interface to take over.
///
/// # Original
/// - Ghidra: `FUN_8004E360` at `0x8004E360` (240 bytes)
/// - Symbol: `daPlBase_c::executeDemoState()`
/// - Evidence: `work/ghidra/main-gb/export/8004e360_FUN_8004e360.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when `+0x1460` is non-zero (character ready), else `0`.
///
/// # Side effects
/// Clears flags `0x79`/`0x77`, decrements `+0x145C`, and may call
/// [`da_pl_base_change_demo_state`] with the damage interface.
///
/// # Safety
/// `player+0x1418` must be a live interface object.
///
/// # Confidence
/// high - all branches were checked in `main.elf`.
pub unsafe fn da_pl_base_execute_demo_state(player: usize) -> u32 {
    crate::platform::call2(0x8005_6CB0, player as u32, 0x79);

    let timer = crate::game::layouts::DaPlBase::at(player as usize).unk_145c();
    if timer != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_145c(timer - 1);
    }

    let _ = call_interface_slot0(player + 0x1418, 0x10);

    if crate::platform::call2(0x8005_6CF0, player as u32, 0x71) != 0 {
        let iface = call_interface_slot0(player + 0x1418, 0x28) as usize;
        if call_interface_slot(iface, 0x10, IFACE_8035476C as u32) != 0 {
            crate::platform::call3(0x8004_E290, player as u32, IFACE_80354BEC as u32, 0);
        }
    }

    if crate::platform::call1(0x8004_DE30, player as u32) == 0 {
        return 0;
    }

    if crate::platform::call2(0x8005_6CF0, player as u32, 0x79) != 0 {
        crate::platform::call2(0x8005_6C70, player as u32, 0x77);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8004E450 - begin the character-change delay
// ---------------------------------------------------------------------------

/// Starts the 15-frame character-change delay, releases the character hold,
/// and clears flag `0xBB`.
///
/// # Original
/// - Ghidra: `FUN_8004E450` at `0x8004E450` (104 bytes)
/// - Symbol: `daPlBase_c::initializeState_DemoNone()`
/// - Evidence: `work/ghidra/main-gb/export/8004e450_FUN_8004e450.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x145C = 15`, calls `0x8005D100(manager, index)`, [`da_pl_base_off_demo`],
/// optionally [`da_pl_base_play_other`], and clears flag `0xBB`.
///
/// # Safety
/// The manager pointer at `0x80429C94` must be valid.
///
/// # Confidence
/// high - the manager call and the sign-extended character index are exact.
pub unsafe fn da_pl_base_initialize_state_demo_none(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_145c(0xF);

    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    let index = crate::game::layouts::DActor::at(player as usize).owner_player();
    platform::call2(0x8005_D100, manager as u32, index as i32 as u32);

    da_pl_base_off_demo(player);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1454() != 1 {
        da_pl_base_play_other(player);
    }
    da_pl_base_off_status(player, 0xBB);
}

// ---------------------------------------------------------------------------
// 0x8004E710 - confirm the character slot
// ---------------------------------------------------------------------------

/// Confirms the selected character when the game is not paused (`mode == 2`).
///
/// # Original
/// - Ghidra: `FUN_8004E710` at `0x8004E710` (140 bytes)
/// - Symbol: `daPlBase_c::executeState_DemoStartWait()`
/// - Evidence: `work/ghidra/main-gb/export/8004e710_FUN_8004e710.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x800543E0(player, 0)` and [`da_pl_base_change_demo_state`] with `0x8035476C`.
///
/// # Safety
/// The mode word at `0x8042A204` and the notice object at `0x8042A440` must be
/// valid.
///
/// # Confidence
/// medium - `mode == 2` is exact; its pause/menu meaning is inferred from the
/// existing [`GLOBAL_MODE_8042A204`] documentation.
pub unsafe fn da_pl_base_execute_state_demo_start_wait(player: usize) {
    if platform::read_u32(GLOBAL_MODE_8042A204) == 2 {
        da_pl_base_change_demo_state(player, IFACE_8035476C, 0);
        return;
    }

    let notice = platform::read_u32(NOTICE_OBJECT_8042A440) as usize;
    let value = call_interface_slot0(notice, 0x10);
    let ready = value.wrapping_sub(1).leading_zeros() >> 5;
    if ready != 0 {
        platform::call2(0x8005_43E0, player as u32, 0);
        da_pl_base_change_demo_state(player, IFACE_8035476C, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x8004E920 - drop-height helper
// ---------------------------------------------------------------------------

/// Computes `16.0 + param_1 - min(+0xD4, limit)`, where `limit` is the table
/// entry at `0x802EEB10[player+0x14D4]` when `+0x38C == 1`, else `16.0`.
///
/// # Original
/// - Ghidra: `FUN_8004E920` at `0x8004E920` (84 bytes)
/// - Symbol: `daPlBase_c::getWaterDokanCenterOffset(float)`
/// - Evidence: `work/ghidra/main-gb/export/8004e920_FUN_8004e920.c`
///
/// # Arguments
/// - `param_1`: height/offset input in `f1`.
/// - `player`: gameplay player object.
///
/// # Returns
/// The computed single-precision value in `f1`.
///
/// # Side effects
/// None; two table/field reads.
///
/// # Safety
/// `player` must be readable and the table index must be sane.
///
/// # Confidence
/// high - the float operations were decoded from the raw `fadds`/`fsubs`/
/// `fcmpo`/`fsel` sequence; Ghidra's `double` return is an artefact.
pub unsafe fn da_pl_base_get_water_dokan_center_offset(param_1: f32, player: usize) -> f32 {
    let mut limit = DROP_BASE_16;
    if DActor::at(player as usize).kind() == 1 {
        let offset = (DaPlBase::at(player as usize).unk_14d4() as i32).wrapping_mul(4) as u32 as usize;
        limit = platform::read_f32(ANIM_LIMIT_TABLE_802EEB10 + offset);
    }

    let reference = DBaseActor::at(player as usize).pos().y();
    let mut delta = (reference + DBaseActor::at(player as usize).center_offset().y()) - reference;
    if limit < delta {
        delta = limit;
    }

    (DROP_BASE_16 + param_1) - delta
}

// ---------------------------------------------------------------------------
// 0x8004E980 - finish the character change
// ---------------------------------------------------------------------------

/// Finishes a character change: clears the movement rates, resets actor slot
/// `+0x428` with `-1800.0`, sets pose `+0x1074`, and optionally releases the
/// character hold.
///
/// # Original
/// - Ghidra: `FUN_8004E980` at `0x8004E980` (156 bytes)
/// - Symbol: `daPlBase_c::initDemoInDokan()`
/// - Evidence: `work/ghidra/main-gb/export/8004e980_FUN_8004e980.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0xEC`, `+0x1074`, `+0x1458`, sets flag `0x5E`, and may
/// call [`da_pl_base_stop_other`].
///
/// # Safety
/// The manager pointer at `0x80429C94` and the actor vtable must be valid.
///
/// # Confidence
/// high - the manager/index call and the float constant were checked in
/// `main.elf`.
pub unsafe fn da_pl_base_init_demo_in_dokan(player: usize) {
    da_pl_base_on_status(player, 0x5E);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(ACTOR_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(ACTOR_ZERO);
    call_actor_slot_f32(player, 0x428, RESET_RATE_MINUS_1800);

    if crate::game::layouts::DaPlBase::at(player as usize).unk_1454() == 1 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1074(0);
    } else {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1074(0x23);
        let manager = platform::read_u32(MANAGER_80429C94) as usize;
        let index = crate::game::layouts::DActor::at(player as usize).owner_player();
        if platform::call2(0x8005_D090, manager as u32, index as i32 as u32) != 0 {
            da_pl_base_stop_other(player);
        }
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1458(0);
}

// ---------------------------------------------------------------------------
// 0x8004E040 - co-op/character-hold predicate
// ---------------------------------------------------------------------------

/// Returns bit 1 of the SDA state word at `0x80429F80`.
///
/// This is the twelve-byte leaf used by the character-change paths to decide
/// whether the second player slot is active.
///
/// # Original
/// - Ghidra: `FUN_8004E040` at `0x8004E040` (12 bytes)
/// - Symbol: `daPlBase_c::isPlayerGameStop()`
/// - Evidence: `work/ghidra/main-gb/export/8004e040_FUN_8004e040.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when bit 1 is set, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The SDA word at `0x80429F80` must be mapped.
///
/// # Confidence
/// high - single load/shift/mask in `main.elf`.
pub unsafe fn da_pl_base_is_player_game_stop() -> u32 {
    (platform::read_u32(W18_FLAGS_80429F80) >> 1) & 1
}

// ---------------------------------------------------------------------------
// 0x8004F300 - animation-result dispatcher
// ---------------------------------------------------------------------------

/// Runs the animation-result query for the current movement mode and, on
/// success, forwards the recovered face id to [`da_pl_base_set_demo_out_dokan_action`].
///
/// Event flag `0x7E` short-circuits the whole function. Modes `2`/`3` use the
/// six-argument query `0x80071A60` with a pair of floats chosen from flags
/// `0x3A`/`0x17`; mode `1` and mode `0` use the alternate queries based on the
/// movement state at `player + 0xEA4`.
///
/// # Original
/// - Ghidra: `FUN_8004F300` at `0x8004F300` (376 bytes)
/// - Symbol: `daPlBase_c::setDokanIn(daPlBase_c::DokanDir_e)`
/// - Evidence: `work/ghidra/main-gb/export/8004f300_FUN_8004f300.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: animation/movement mode (`0`, `1`, `2` or `3`).
///
/// # Returns
/// `1` when the query result was `1` and [`da_pl_base_set_demo_out_dokan_action`] accepted the face id;
/// `0` otherwise.
///
/// # Side effects
/// Calls the animation controller at `player + 0x1EC` and may start a face
/// change through [`da_pl_base_set_demo_out_dokan_action`].
///
/// # Safety
/// `player + 0x1EC` must be a live animation controller and
/// `player + 0x3FC` a three-float position buffer.
///
/// # Confidence
/// high - the branch tree and both float choices were read from `main.elf`.
pub unsafe fn da_pl_base_set_dokan_in(player: usize, mode: u32) -> u32 {
    if da_pl_base_is_status(player, 0x7E) != 0 {
        return 0;
    }

    let mut out = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut result = 0u32;

    if mode.wrapping_sub(2) < 2 {
        // observed 0x8004F3BC..0x8004F400: the pair starts at (0, 0) and is
        // replaced by (2, -2) for flag 0x3A or (8, 8) for flag 0x17.
        let mut first = W18_ZERO;
        let mut second = W18_ZERO;
        if da_pl_base_is_status(player, 0x3A) != 0 {
            first = W18_TWO;
            second = W18_NEG_TWO;
        } else if da_pl_base_is_status(player, 0x17) != 0 {
            first = W18_EIGHT;
            second = W18_EIGHT;
        }
        result = w18_anim_query(
            first,
            second,
            player + 0x1EC,
            player + 0x3FC,
            crate::game::layouts::DActor::at(player as usize).facing() as u32,
            out.as_mut_ptr(),
        );
    } else if mode == 1 {
        if platform::call1(0x8005_E500, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            result = w18_anim_query_alt1(player + 0x1EC, player + 0x3FC, out.as_mut_ptr());
        }
    } else if mode == 0 {
        if platform::call1(0x8005_E4F0, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            result = w18_anim_query_alt2(player + 0x1EC, player + 0x3FC, out.as_mut_ptr());
        }
    }

    if result == 1 && da_pl_base_set_demo_out_dokan_action(player, out[0], mode) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004F480 - face/bonus application
// ---------------------------------------------------------------------------

/// Applies one face/bonus id to the player and reports whether the change was
/// accepted.
///
/// The id is stored at `+0x3F8`, resolved through the stage record and
/// `0x8008E3D0`, and classified into mode `1`/`2`/`3` from the entry's
/// `+0x10` halfword. Each mode talks to the resource manager
/// (`0x800CFDE0`/`0x800CFCA0`), the spawn manager (`0x800D90C0`) and finally
/// [`da_pl_base_change_demo_state`].
///
/// # Original
/// - Ghidra: `FUN_8004F480` at `0x8004F480` (484 bytes)
/// - Symbol: `daPlBase_c::setDemoOutDokanAction(int, daPlBase_c::DokanDir_e)`
/// - Evidence: `work/ghidra/main-gb/export/8004f480_FUN_8004f480.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `id`: face/bonus id, stored at `+0x3F8`; only the low byte is used for
///   lookups.
/// - `selector`: index into the interface table at `0x80308450`.
///
/// # Returns
/// `1` when the change was committed, `0` when it was deferred or rejected.
///
/// # Side effects
/// Writes `+0x3F8` and `+0x414`; may call `0x800CFCA0`, `0x800D90C0` and
/// [`da_pl_base_change_demo_state`].
///
/// # Safety
/// The manager pointers at `0x80429C94`/`0x80429FC0` and the stage record must
/// be valid.
///
/// # Confidence
/// high - every branch and the `entry + 1` mode word were checked.
pub unsafe fn da_pl_base_set_demo_out_dokan_action(player: usize, id: u32, selector: u32) -> u32 {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f8(id);

    let record = w18_stage_record();
    let entry = platform::call2(0x8008_E3D0, record as u32, id & 0xFF) as usize;

    // observed 0x8004F4D8: the default mode is `1`.
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_414(1);
    let entry_flags = PlUnk8008e3d0::at(entry).unk_10();
    if entry_flags & 0x0008 != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_414(2);
    } else if entry_flags & 0x0004 != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_414(3);
    }

    let mode = crate::game::layouts::DaPlBase::at(player as usize).unk_414();
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let slot = DScStage::at(players).unk_120e() as u32;
    let interface = RecW18IfaceTable80308450::at(W18_IFACE_TABLE_80308450).arr_0_x4(selector as usize) as usize;

    if mode == 1 {
        let resource = platform::read_u32(W18_RESOURCE_80429FC0);
        if platform::call3(0x800C_FDE0, resource, slot, id & 0xFF) != 0 {
            return 0;
        }
        let manager = platform::read_u32(MANAGER_80429C94) as usize;
        if DaPyDemoMng::at(manager).unk_5c() != 0 {
            return 0;
        }
        platform::call4(0x800C_FCA0, resource, slot, id & 0xFF, 5);
        if (PlUnk8008e3d0::at(entry).unk_b()) as i8 == 0x16 {
            da_pl_base_change_demo_state(player, W18_IFACE_80354AAC, 0);
        } else {
            da_pl_base_change_demo_state(player, interface, 0);
        }
        1
    } else if mode == 2 {
        platform::call1(0x800D_90C0, PlUnk8008e3d0::at(entry).unk_f() as u32);
        da_pl_base_change_demo_state(player, interface, 0);
        1
    } else if mode == 3 {
        if (PlUnk8008e3d0::at(entry).unk_b()) as i8 == 0x16 {
            da_pl_base_change_demo_state(player, W18_IFACE_80354AAC, selector);
        } else {
            da_pl_base_change_demo_state(player, interface, 0);
        }
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8004F740 - face-change pose reset
// ---------------------------------------------------------------------------

/// Stores a face-change mode and resets the pose, effect vector and motion
/// rates for the new face.
///
/// The animation name `0x8035425C` is restarted, the interface effect gets
/// `(0, 5, 85)` with id `0`, and `+0x424`/`+0x428` receive one of four
/// constants depending on the mode at `+0x414` and the character byte at
/// `+0x38C`.
///
/// # Original
/// - Ghidra: `FUN_8004F740` at `0x8004F740` (280 bytes)
/// - Symbol: `daPlBase_c::initDemoOutDokanUD(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8004f740_FUN_8004f740.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: face-change mode, stored as a byte at `+0x418`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x418`, `+0x424`, `+0x428`; calls the `+0x294`, `+0x280` and
/// `+0x5C` virtual slots and possibly [`da_pl_base_stop_other`].
///
/// # Safety
/// `player + 0xDE8` must reach the effect interface object.
///
/// # Confidence
/// high - the four `+0x424` constants and both gate fields were read from
/// `main.elf`.
pub unsafe fn da_pl_base_init_demo_out_dokan_ud(player: usize, mode: u32) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_418(mode as u8);
    let _ = call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 0);

    let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    let _ = call_interface_slot_f32x3(effect, 0x5C, W18_ZERO, W18_FIVE, W18_EIGHTY_FIVE, 0);

    if crate::game::layouts::DaPlBase::at(player as usize).unk_414() == 2 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_424(if mode == 0 { W18_ZERO } else { W18_NEG_THIRTY_FOUR });
    } else if mode == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_424(W18_TWO);
    } else if crate::game::layouts::DActor::at(player as usize).kind() == 2 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_424(W18_NEG_SIXTEEN);
    } else {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_424(W18_NEG_TEN);
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_428(W18_ZERO);

    if crate::game::layouts::DaPlBase::at(player as usize).unk_414() == 1
        && platform::read_u32(W18_MODE_80429CA0) == 1
    {
        da_pl_base_stop_other(player);
    }

    let _ = call_actor_slot1(player, 0x280);
}

// ---------------------------------------------------------------------------
// 0x800504B0 - reset motion and start the face effect
// ---------------------------------------------------------------------------

/// Starts the interface effect `(0x80370DCC, 0x80370DD0, 0)` with id `0` and
/// clears the horizontal/vertical motion fields.
///
/// # Original
/// - Ghidra: `FUN_800504B0` at `0x800504B0` (128 bytes)
/// - Symbol: `daPlBase_c::initializeState_DemoOutWaterTank()`
/// - Evidence: `work/ghidra/main-gb/export/800504b0_FUN_800504b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x110`, `+0xE8`, `+0xEC`, `+0xF0` (all `0.0`),
/// `+0x100 = 0` and `+0x102 = 0x8000`.
///
/// # Safety
/// `player + 0xDE8` must reach the effect interface object.
///
/// # Confidence
/// high - direct stores plus one five-argument interface call.
pub unsafe fn da_pl_base_initialize_state_demo_out_water_tank(player: usize) {
    let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    let _ = call_interface_slot_f32x3(
        effect,
        0x5C,
        read_f32(W18_EFFECT_TABLE_X_80370DCC),
        read_f32(W18_EFFECT_TABLE_Y_80370DD0),
        W18_ZERO,
        0,
    );

    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_x(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_z(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((0x8000 as u16) as i16);
}

// ---------------------------------------------------------------------------
// 0x80050A00 - apply the current bonus/face id
// ---------------------------------------------------------------------------

/// Reads the face/bonus id stored at `+0x3F8`, resolves it through the stage
/// record, and starts the matching interface effect.
///
/// The entry type byte at `+0xB` selects `0x8035482C` (`3`/`4`),
/// `0x803548AC` (`5`) or `0x803548EC` (`6`); the entry terrain byte at `+0xE`
/// is copied to `+0x38F` first.
///
/// # Original
/// - Ghidra: `FUN_80050A00` at `0x80050A00` (232 bytes)
/// - Symbol: `daPlBase_c::setExitRailDokan()`
/// - Evidence: `work/ghidra/main-gb/export/80050a00_FUN_80050a00.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38F` and may call [`da_pl_base_change_demo_state`] with selector `1`.
///
/// # Safety
/// `player + 0x3F8` must hold a valid face id and the stage record must be
/// readable.
///
/// # Confidence
/// high - three effect constants and the terrain copy are explicit.
pub unsafe fn da_pl_base_set_exit_rail_dokan(player: usize) {
    let record = w18_stage_record();
    let entry = platform::call2(
        0x8008_E3D0,
        record as u32,
        crate::game::layouts::DaPlBase::at(player as usize).unk_3f8() & 0xFF,
    ) as usize;

    crate::game::layouts::DActor::at(player as usize).set_layer(PlUnk8008e3d0::at(entry).unk_e());

    match PlUnk8008e3d0::at(entry).unk_b() {
        3 | 4 => da_pl_base_change_demo_state(player, W18_IFACE_8035482C, 1),
        5 => da_pl_base_change_demo_state(player, W18_IFACE_803548AC, 1),
        6 => da_pl_base_change_demo_state(player, W18_IFACE_803548EC, 1),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80050E60 - airborne throw/carry hand-off
// ---------------------------------------------------------------------------

/// Hands an airborne player to the carry/throw manager at the given position.
///
/// When manager word `+0x10` has bit `0x04` clear, the function writes the
/// position block at `player + 0x3FC`, starts the `0x8035421C` animation and
/// the `0x80354BAC` interface, resolves the actor slot through `0x8005B780`
/// and, when the slot is free, reserves it and probes the ground below the
/// start position. It then asks the character's `+0xE0` virtual slot whether
/// the throw is allowed and updates the manager counters.
///
/// # Original
/// - Ghidra: `FUN_80050E60` at `0x80050E60` (540 bytes)
/// - Symbol: `daPlBase_c::setDemoGoal(mVec3_c&, float, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80050e60_FUN_80050e60.c`
///
/// # Arguments
/// - `amount`: horizontal offset/height forwarded to the position block.
/// - `player`: gameplay player object.
/// - `position`: three-float source position; only `[0]` and `[1]` are used.
/// - `param_4`: value stored at `manager + 0x14`.
///
/// # Returns
/// `0xFFFFFFFF` in every path, matching the single `-1` return block.
///
/// # Side effects
/// Writes the position block, `+0x430`, the manager fields `+0x14`, `+0x42`,
/// `+0x48..+0x50`, `+0x80`, and calls the sound/spawn helpers.
///
/// # Safety
/// The manager at `0x80429C94` and the effect interface at `player+0xDE8`
/// must be valid.
///
/// # Confidence
/// high - the register-level float order and the `man+0x10 & 4` gate were
/// checked against `main.elf`.
pub unsafe fn da_pl_base_set_demo_goal(
    amount: f32,
    player: usize,
    position: *const f32,
    param_4: u32,
) -> u32 {
    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    if DaPyDemoMng::at(manager).unk_10() & 0x04 != 0 {
        return 0xFFFF_FFFF;
    }

    let x = unsafe { platform::read_f32(position as usize) };
    let y = unsafe { platform::read_f32(position as usize + (1) * 4) };
    let index = DActor::at(player as usize).owner_player();

    DBaseActor::at(player as usize).pos().set_x(x);
    let _ = call_actor_slot3(player, 0x294, W18_ANIM_NAME_8035421C as u32, 0);
    da_pl_base_change_demo_state(player, W18_IFACE_80354BAC, 0);

    DaPlBase::at(player as usize).set_unk_3fc(amount);
    DaPlBase::at(player as usize).set_unk_400(y);
    DaPlBase::at(player as usize).set_unk_404(W18_EIGHTY + x);

    let slot = platform::call2(0x8005_B780, manager as u32, index as i32 as u32);
    DaPlBase::at(player as usize).set_unk_430(slot);

    if slot == 0 {
        platform::call3(0x8005_B5C0, manager as u32, 1, 0);
        DaPyDemoMng::at(manager).set_unk_14(param_4);

        // observed 0x80050F28..0x80050F68: the probe point is
        // (amount - 112, y, 5500) and the result replaces the middle word.
        let mut probe = crate::platform::GuestLocal::new( [amount - W18_ONE_HUNDRED_TWELVE, y, W18_FIVE_THOUSAND_FIVE_HUNDRED]);
        DaPyDemoMng::at(manager).set_unk_80(index as i32 as u32);
        let mut ground = crate::platform::GuestLocal::<f32>::new(0.0f32);
        let found = w18_ground_probe(
            probe.as_ptr(),
            ground.as_mut_ptr(),
            DActor::at(player as usize).layer() as u32,
            1,
            0xFFFF_FFFF,
        );
        if found != 0 {
            probe[1] = W18_ONE_HUNDRED_TWELVE + *ground;
        }
        DaPyDemoMng::at(manager).set_unk_48(probe[0]);
        DaPyDemoMng::at(manager).set_unk_4c(probe[1]);
        DaPyDemoMng::at(manager).set_unk_50((probe[2]).to_bits());
    }

    let mut held = false;
    let item = platform::call1(0x8005_F900, index as i32 as u32) as usize;
    if item != 0 && call_actor_slot1(item, 0xE0) != 0 {
        held = true;
    }

    if held {
        DaPyDemoMng::at(manager).set_unk_42(1);
        platform::call2(0x800B_3780, index as i32 as u32, 8);
    } else if DaPlBase::at(player as usize).unk_430() != 0
        && DaPlBase::at(player as usize).unk_430() + 1 == call0_u32(0x8005_FEF0)
    {
        platform::call1(0x800C_E8C0, platform::read_u32(W18_SOUND_80429FB0));
    }

    let count_a = call0_u32(0x8006_0010);
    let count_b = call0_u32(0x8005_FEF0);
    if count_b.wrapping_add(count_a) == DaPlBase::at(player as usize).unk_430().wrapping_add(1) {
        platform::call1(0x8005_B810, manager as u32);
    }

    0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// 0x80051080 - clear the "carried" state
// ---------------------------------------------------------------------------

/// Clears the motion rates and starts the `+0x3A0` vtable pose when event flag
/// `0x65` is clear.
///
/// # Original
/// - Ghidra: `FUN_80051080` at `0x80051080` (112 bytes)
/// - Symbol: `daPlBase_c::setHideNotGoalPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/80051080_FUN_80051080.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when flag `0x65` was clear (the action ran), `0` otherwise.
///
/// # Side effects
/// Writes `+0x10C` and `+0xEC` as `0.0`, sets event flag `0x6F`, and calls
/// actor slot `+0x3A0`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the return value is the inverted flag test.
pub unsafe fn da_pl_base_set_hide_not_goal_player(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x65) != 0 {
        return 0;
    }

    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W18_ZERO);
    da_pl_base_on_status(player, 0x6F);
    let _ = call_actor_slot1(player, 0x3A0);
    1
}

// ---------------------------------------------------------------------------
// 0x800510F0 - suspend the carry bit on every matching actor
// ---------------------------------------------------------------------------

/// `stopGoalOther`: holds the other players still for the goal sequence.
///
/// Sets the low nibble of the SDA state byte and clears bit `0x02` of `+0x38E`
/// on the current and partner actors of every player slot that has flag `0x65`.
///
/// # Original
/// - Ghidra: `FUN_800510F0` at `0x800510F0` (164 bytes)
/// - Symbol: `daPlBase_c::stopGoalOther()`
/// - Evidence: `work/ghidra/main-gb/export/800510f0_FUN_800510f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80429CF8` and up to eight actor bytes; calls `0x8005FB90`,
/// `0x8005F900` and `0x8005FA60`.
///
/// # Safety
/// The player array and the two actor lookups must be valid.
///
/// # Confidence
/// high - the four-slot loop and the two identical clears are explicit.
pub unsafe fn da_pl_base_stop_goal_other() {
    if da_pl_base_is_player_game_stop() == 0 {
        return;
    }

    let flags = platform::read_u8(BYTE_FLAGS_80429CF8);
    platform::write_u8(BYTE_FLAGS_80429CF8, flags | 0x0F);

    let mut index = 0u32;
    while index < 4 {
        let actor = platform::call1(0x8005_FB90, index) as usize;
        if actor != 0 && da_pl_base_is_status(actor, 0x65) != 0 {
            let first = platform::call1(0x8005_F900, index) as usize;
            if first != 0 {
                let value = DActor::at(first).exec_stop_mask();
                DActor::at(first).set_exec_stop_mask(value & !0x02);
            }
            let second = platform::call1(0x8005_FA60, index) as usize;
            if second != 0 {
                let value = DActor::at(second).exec_stop_mask();
                DActor::at(second).set_exec_stop_mask(value & !0x02);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800511A0 - resume the carry bit on every matching actor
// ---------------------------------------------------------------------------

/// `playGoalOther`: lets the other players move again in the goal sequence.
///
/// Clears the low nibble of the SDA state byte and sets bit `0x02` of `+0x38E`
/// on the current and partner actors of every player slot whose flag `0x65` is
/// clear. This is the inverse of [`da_pl_base_stop_goal_other`].
///
/// # Original
/// - Ghidra: `FUN_800511A0` at `0x800511A0` (152 bytes)
/// - Symbol: `daPlBase_c::playGoalOther()`
/// - Evidence: `work/ghidra/main-gb/export/800511a0_FUN_800511a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x80429CF8` and up to eight actor bytes.
///
/// # Safety
/// The player array and the two actor lookups must be valid.
///
/// # Confidence
/// high - exact inverse of [`da_pl_base_stop_goal_other`].
pub unsafe fn da_pl_base_play_goal_other() {
    let flags = platform::read_u8(BYTE_FLAGS_80429CF8);
    platform::write_u8(BYTE_FLAGS_80429CF8, flags & 0xF0);

    let mut index = 0u32;
    while index < 4 {
        let actor = platform::call1(0x8005_FB90, index) as usize;
        if actor != 0 && da_pl_base_is_status(actor, 0x65) == 0 {
            let first = platform::call1(0x8005_F900, index) as usize;
            if first != 0 {
                let value = DActor::at(first).exec_stop_mask();
                DActor::at(first).set_exec_stop_mask(value | 0x02);
            }
            let second = platform::call1(0x8005_FA60, index) as usize;
            if second != 0 {
                let value = DActor::at(second).exec_stop_mask();
                DActor::at(second).set_exec_stop_mask(value | 0x02);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80051240 - full motion reset
// ---------------------------------------------------------------------------

/// Clears event flag `0x65`, optionally restarts the `0x1F` pose and flag
/// `0x7E`, and resets the whole motion block.
///
/// The effect interface receives `(0x803711C8, 0x803711CC, 0)` with id `0x55`;
/// the actor vtable receives `+0x40C`, `+0x3DC` and a `3000.0` argument to
/// `+0x42C`; `+0x118` is set to `-4.0`.
///
/// # Original
/// - Ghidra: `FUN_80051240` at `0x80051240` (268 bytes)
/// - Symbol: `daPlBase_c::initDemoGoalBase()`
/// - Evidence: `work/ghidra/main-gb/export/80051240_FUN_80051240.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the motion block, `+0x100`, `+0x3F4` and the interface/actor slots
/// listed above.
///
/// # Safety
/// `player + 0xDE8` and the actor vtable must be valid.
///
/// # Confidence
/// high - every slot and constant was read from `main.elf`.
pub unsafe fn da_pl_base_init_demo_goal_base(player: usize) {
    da_pl_base_on_status(player, 0x65);

    if crate::game::layouts::DaPlBase::at(player as usize).unk_1454() == 0 {
        let _ = call_actor_slot3(player, 0x434, 0x1F, 0);
        da_pl_base_on_status(player, 0x7E);
    }

    let _ = call_actor_slot(player, 0x40C, 0);
    let _ = call_actor_slot1(player, 0x3DC);
    da_pl_base_set_demo_goal_mode(player, 0, 0);

    let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    let _ = call_interface_slot_f32x3(
        effect,
        0x5C,
        read_f32(W18_EFFECT_X_803711C8),
        read_f32(W18_EFFECT_Y_803711CC),
        W18_ZERO,
        0x55,
    );

    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);
    call_actor_slot_f32(player, 0x42C, W18_THREE_THOUSAND);

    crate::game::layouts::DBaseActor::at(player as usize).speed().set_x(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(W18_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(W18_NEG_FOUR);
}

// ---------------------------------------------------------------------------
// 0x80051420 - active-slot Z offset
// ---------------------------------------------------------------------------

/// Returns the animation/effect Z coordinate for the active player slot.
///
/// The base is `+0x404 + 16 * slot_count`; once more than one slot is active,
/// `32 * (signed +0x434)` is subtracted.
///
/// # Original
/// - Ghidra: `FUN_80051420` at `0x80051420` (108 bytes)
/// - Symbol: `daPlBase_c::getDemoGoalLandPos()`
/// - Evidence: `work/ghidra/main-gb/export/80051420_FUN_80051420.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// The computed single-precision Z coordinate.
///
/// # Side effects
/// None.
///
/// # Safety
/// The manager at `0x80429C94` must be valid.
///
/// # Confidence
/// high - the signed-count comparison and both multipliers were checked.
pub unsafe fn da_pl_base_get_demo_goal_land_pos(player: usize) -> f32 {
    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    let count = (DaPyDemoMng::at(manager).unk_1c()) as i32;
    let mut value = crate::game::layouts::DaPlBase::at(player as usize).unk_404() + W18_SIXTEEN * count as f32;
    if count > 1 {
        value -= W18_THIRTY_TWO * (crate::game::layouts::DaPlBase::at(player as usize).unk_434() as i32) as f32;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80051490 - airborne landing pose
// ---------------------------------------------------------------------------

/// Clears event flag `0x7E`, probes the ground below the active slot and starts
/// the airborne landing pose.
///
/// The probe uses the computed [`da_pl_base_get_demo_goal_land_pos`] Z, the current Y and the
/// `0x803711EC`/`0x803711F0` effect vector. The vertical velocity is then set
/// from [`da_pl_base_init_goal_jump`] with `4.928` for `manager+0x1C < 2`, or `5.128`
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_80051490` at `0x80051490` (248 bytes)
/// - Symbol: `daPlBase_c::setDemoGoal_MultiJump()`
/// - Evidence: `work/ghidra/main-gb/export/80051490_FUN_80051490.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102 = 0x4000`, `+0x3F4 = 4`, the effect interface and the
/// vertical motion block through [`da_pl_base_init_goal_jump`].
///
/// # Safety
/// `player + 0xDE8` and the manager at `0x80429C94` must be valid.
///
/// # Confidence
/// high - the branch uses `manager+0x1C < 2` in the byte stream (Ghidra prints
/// the same comparison).
pub unsafe fn da_pl_base_set_demo_goal_multi_jump(player: usize) {
    da_pl_base_off_status(player, 0x7E);

    let z = crate::game::layouts::DBaseActor::at(player as usize).pos().z();
    let y = crate::game::layouts::DBaseActor::at(player as usize).pos().y();
    let mut probe = crate::platform::GuestLocal::new( [da_pl_base_get_demo_goal_land_pos(player), y, z]);

    let base = probe.as_mut_ptr();
    let _ = w18_ground_probe(
        base,
        base.add(1),
        crate::game::layouts::DActor::at(player as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    );

    crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((0x4000) as i16);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(4);

    let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    let _ = call_interface_slot_f32x3(
        effect,
        0x5C,
        read_f32(W18_EFFECT_X_803711EC),
        read_f32(W18_EFFECT_Y_803711F0),
        W18_ZERO,
        0x58,
    );

    let manager = platform::read_u32(MANAGER_80429C94) as usize;
    if ((DaPyDemoMng::at(manager).unk_1c()) as i32) < 2 {
        da_pl_base_init_goal_jump(player, W18_STEP_4_928, probe.as_ptr());
    } else {
        da_pl_base_init_goal_jump(player, W18_STEP_5_128, probe.as_ptr());
    }
}

// ---------------------------------------------------------------------------
// 0x80051930 - landing reaction dispatcher
// ---------------------------------------------------------------------------

/// Goal-sequence step, keyed on `+0x3F0`, in which the player strikes the pose at
/// the goal.
///
/// When `+0x3F0` is set and the effect probe `0x801690E0(107.0, ...)` and the
/// owning actor both succeed, the owning actor's `+0xE0` slot decides between
/// the sound path (`0x800CEA70`) and the actor-spawn path (`0x800E24B0` with
/// event `8` or `9`).
///
/// # Original
/// - Ghidra: `FUN_80051930` at `0x80051930` (352 bytes)
/// - Symbol: `daPlBase_c::executeDemoGoal_KimePose()`
/// - Evidence: `work/ghidra/main-gb/export/80051930_FUN_80051930.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x80195380`, `0x800CEA70`, `0x800E24B0` and [`da_pl_base_set_demo_goal_mode`].
///
/// # Safety
/// `player + 0xDE8` and the owner lookup `0x8005F900` must be valid.
///
/// # Confidence
/// high - the event ids and the `+0x1090` branch were read from `main.elf`.
pub unsafe fn da_pl_base_execute_demo_goal_kime_pose(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_3f0() != 0 {
        let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
        // observed 0x80051958: `f1 = 107.0`, `r3 = effect + 0x28`.
        let probe = crate::platform::guest_fn!(0x8016_90E0usize, fn(u32, f32) -> u32);
        if probe((effect + 0x28) as u32, W18_ONE_HUNDRED_SEVEN) != 0 {
            let index = crate::game::layouts::DActor::at(player as usize).owner_player();
            let owner = platform::call1(0x8005_F900, index as i32 as u32) as usize;
            if owner != 0 {
                if call_actor_slot1(owner, 0xE0) == 0 {
                    let flags = platform::read_u32(W18_FLAGS_80429F80);
                    if flags & 0x10 != 0 && flags & 0x40 != 0 {
                        if crate::game::layouts::DaPlBase::at(player as usize).unk_430() == 0 {
                            platform::call3(
                                0x8019_5380,
                                platform::read_u32(W18_UI_8042A488),
                                0x252,
                                1,
                            );
                        }
                        let stage_index = (crate::game::layouts::DaPlBase::at(player as usize).unk_434() as i32) as usize;
                        platform::call3(
                            0x800C_EA70,
                            platform::read_u32(W18_SOUND_80429FB0),
                            index as i32 as u32,
                            platform::read_u32(W18_STAGE_TABLE_802EEB50 + stage_index * 4),
                        );
                    }
                } else if crate::game::layouts::DaPlBase::at(player as usize).unk_3f0().wrapping_sub(2) < 2 {
                    let event = if DaPlBase::at(owner).powerup() == 0 {
                        8
                    } else {
                        9
                    };
                    platform::call4(
                        0x800E_24B0,
                        platform::read_u32(W18_ACTOR_MANAGER_8042A050),
                        event,
                        index as i32 as u32,
                        1,
                    );
                }
            }
        }
    }

    if call_actor_slot(player, 0x284, 0) != 0 {
        da_pl_base_set_demo_goal_mode(player, 1, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80051BD0 - gravity/velocity integration and ground snap
// ---------------------------------------------------------------------------

/// Advances the vertical motion by one frame and snaps to the stored ground
/// position when the player is falling and flag bit `0` is set.
///
/// If `+0x44C` is non-zero, the horizontal position is moved toward `+0x440`
/// in `+0x44C` equal steps. The vertical velocity gains `-0.28`, is clamped at
/// `-4.0`, and is integrated into `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80051BD0` at `0x80051BD0` (224 bytes)
/// - Symbol: `daPlBase_c::calcGoalJump()`
/// - Evidence: `work/ghidra/main-gb/export/80051bd0_FUN_80051bd0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the player teleported to `+0x440..+0x448`, `0` otherwise.
///
/// # Side effects
/// Writes `+0xAC`, `+0xEC`, `+0x114`, `+0xB0` and `+0x44C`.
///
/// # Safety
/// The position fields must be writable floats.
///
/// # Confidence
/// high - `-0.28`, the `-4.0` clamp edge and the strict `vy < 0.0` teleport
/// were read from `main.elf`.
pub unsafe fn da_pl_base_calc_goal_jump(player: usize) -> u32 {
    let count = crate::game::layouts::DaPlBase::at(player as usize).unk_44c();
    if count != 0 {
        let target = crate::game::layouts::DaPlBase::at(player as usize).unk_440();
        let current = crate::game::layouts::DBaseActor::at(player as usize).pos().x();
        let step = (target - current) / count as f32;
        call_move_f32(player + ACTOR_POS, target, step);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_44c(count - 1);
    }

    let gravity = W18_GRAVITY;
    let velocity = crate::game::layouts::DBaseActor::at(player as usize).speed().y() + gravity;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(gravity);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(velocity);
    if velocity < W18_NEG_FOUR {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W18_NEG_FOUR);
    }

    let y = crate::game::layouts::DBaseActor::at(player as usize).pos().y() + crate::game::layouts::DBaseActor::at(player as usize).speed().y();
    crate::game::layouts::DBaseActor::at(player as usize).pos().set_y(y);

    if crate::game::layouts::DBaseActor::at(player as usize).speed().y() < W18_ZERO
        && crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0000_0001 != 0
    {
        crate::game::layouts::DBaseActor::at(player as usize).pos().set_x(crate::game::layouts::DaPlBase::at(player as usize).unk_440());
        crate::game::layouts::DBaseActor::at(player as usize).pos().set_y(crate::game::layouts::DaPlBase::at(player as usize).unk_444());
        crate::game::layouts::DBaseActor::at(player as usize).pos().set_z(crate::game::layouts::DaPlBase::at(player as usize).unk_448());
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80051E70 - damage/carry mode hand-off
// ---------------------------------------------------------------------------

/// Puts this player under the control of a cutscene: chooses the demo state, or
/// raises status `0x71`, according to status flags `4` and `6`.
///
/// # Original
/// - Ghidra: `FUN_80051E70` at `0x80051E70` (128 bytes)
/// - Symbol: `daPlBase_c::startControlDemo()`
/// - Evidence: `work/ghidra/main-gb/export/80051e70_FUN_80051e70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when mode `4` or `6` is active, `0` after the `0x71` reset.
///
/// # Side effects
/// May call [`da_pl_base_change_demo_state`] with the damage interface or [`da_pl_base_on_status`].
///
/// # Safety
/// Same requirements as [`da_pl_base_is_demo_type`].
///
/// # Confidence
/// high - two explicit mode tests and one interface call.
pub unsafe fn da_pl_base_start_control_demo(player: usize) -> u32 {
    if da_pl_base_is_demo_type(player, 4) == 0 {
        if da_pl_base_is_demo_type(player, 6) == 0 {
            da_pl_base_on_status(player, 0x71);
            0
        } else {
            da_pl_base_change_demo_state(player, IFACE_80354BEC, 0);
            1
        }
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x80051F30 - set the terrain byte and restart the idle animation
// ---------------------------------------------------------------------------

/// Stores the terrain byte at `+0x348` and, when the `0x8035425C` animation is
/// not already playing, restarts it through the actor vtable.
///
/// # Original
/// - Ghidra: `FUN_80051F30` at `0x80051F30` (152 bytes)
/// - Symbol: `daPlBase_c::setControlDemoDir(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80051f30_FUN_80051f30.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `terrain`: terrain byte stored at `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`; may call the `player+0x1464` interface and actor slot
/// `+0x294`.
///
/// # Safety
/// `player + 0x1464` and the actor vtable must be valid.
///
/// # Confidence
/// high - the two-stage interface lookup is explicit.
pub unsafe fn da_pl_base_set_control_demo_dir(player: usize, terrain: u8) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        crate::game::layouts::DActor::at(player as usize).set_facing(terrain);

        let object = call_interface_slot0(player + 0x1464, 0x28) as usize;
        let playing = call_interface_slot(object, 0x10, ANIM_NAME_8035425C as u32);

        if playing == 0 {
            let _ = call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 1);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80052080 - start the `0x72` dash/charge state
// ---------------------------------------------------------------------------

/// Stores a float at `+0x450`, sets `+0x3F4 = 1` and clamps the absolute scale
/// at `+0x45C` to the model's `+0x08` limit.
///
/// # Original
/// - Ghidra: `FUN_80052080` at `0x80052080` (152 bytes)
/// - Symbol: `daPlBase_c::setControlDemoWalk(const float&, const float&)`
/// - Evidence: `work/ghidra/main-gb/export/80052080_FUN_80052080.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: pointer to the float stored at `+0x450`.
/// - `scale`: pointer to the float whose absolute value seeds `+0x45C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x450`, `+0x3F4` and `+0x45C`; calls [`da_pl_base_get_speed_data`] twice.
///
/// # Safety
/// The two pointers must be readable and the model block must be valid.
///
/// # Confidence
/// high - both operands are `lfs`/`stfs` and the limit is `model + 8`.
pub unsafe fn da_pl_base_set_control_demo_walk(player: usize, value: *const f32, scale: *const f32) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        let magnitude = unsafe { f32::from_bits(FBase::at(scale as usize).id()) }.abs();
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_450(unsafe { f32::from_bits(FBase::at(value as usize).id()) });
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(1);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_45c(magnitude);

        let speed_data = da_pl_base_get_speed_data(player) as usize;
        if ActUnk80052080SpeedDataView::at(speed_data).unk_8() < crate::game::layouts::DaPlBase::at(player as usize).unk_45c() {
            let speed_data = da_pl_base_get_speed_data(player) as usize;
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_45c(ActUnk80052080SpeedDataView::at(speed_data).unk_8());
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80052170 - start the `0x72` jump/turn state
// ---------------------------------------------------------------------------

/// Sets `+0x3F4 = 2`, restarts the `0x8035461C` animation and feeds the
/// per-character effect vector to the interface.
///
/// The vector is the pair `(0x80370DCC, 0x80370DD0)` at stride `0xC`, indexed
/// by `param_2 & 0xFF`; the id argument is the unmasked `param_2`.
///
/// # Original
/// - Ghidra: `FUN_80052170` at `0x80052170` (168 bytes)
/// - Symbol: `daPlBase_c::setControlDemoAnm(int)`
/// - Evidence: `work/ghidra/main-gb/export/80052170_FUN_80052170.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `param_2`: character/effect index (low byte indexes the table).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F4`; calls actor slot `+0x294` and interface slot `+0x5C`.
///
/// # Safety
/// `player + 0xDE8` must reach the effect interface object.
///
/// # Confidence
/// high - the `mulli 12` stride and the unmasked id were checked.
pub unsafe fn da_pl_base_set_control_demo_anm(player: usize, param_2: u32) {
    if da_pl_base_is_status(player, 0x72) != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(2);
        let _ = call_actor_slot3(player, 0x294, ANIM_NAME_8035461C as u32, 0);

        let effect = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
        let index = (param_2 & 0xFF) as usize;
        let a = read_f32(W18_EFFECT_TABLE_X_80370DCC + index * 0x0C);
        let b = read_f32(W18_EFFECT_TABLE_Y_80370DD0 + index * 0x0C);
        let _ = call_interface_slot_f32x3(effect, 0x5C, a, b, W18_ZERO, param_2);
    }
}

// ---------------------------------------------------------------------------
// 0x80052390 - damage fallback for the character-change interface
// ---------------------------------------------------------------------------

/// Commits the damage interface when the character-change interface is ready
/// or when damage mode `5` is active outside state `6`.
///
/// # Original
/// - Ghidra: `FUN_80052390` at `0x80052390` (144 bytes)
/// - Symbol: `daPlBase_c::setControlDemoKinopioSwim()`
/// - Evidence: `work/ghidra/main-gb/export/80052390_FUN_80052390.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`da_pl_base_change_demo_state`] with `0x80354BEC` and selector `6`.
///
/// # Safety
/// `player + 0x1418` must be a live interface object.
///
/// # Confidence
/// high - the two interface calls and the `!= 6` gate are explicit.
pub unsafe fn da_pl_base_set_control_demo_kinopio_swim(player: usize) {
    let object = call_interface_slot0(player + 0x1418, 0x28) as usize;
    let ready = call_interface_slot(object, 0x10, IFACE_8035476C as u32);

    if ready != 0
        || (da_pl_base_is_demo_type(player, 5) != 0 && crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() != 6)
    {
        da_pl_base_change_demo_state(player, IFACE_80354BEC, 6);
    }
}

// ---------------------------------------------------------------------------
// 0x80052420 - damage fallback for the current character
// ---------------------------------------------------------------------------

/// Commits the damage interface with selector `8` when no damage mode is
/// active.
///
/// # Original
/// - Ghidra: `FUN_80052420` at `0x80052420` (72 bytes)
/// - Symbol: `daPlBase_c::setControlDemoEndingDance()`
/// - Evidence: `work/ghidra/main-gb/export/80052420_FUN_80052420.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`da_pl_base_change_demo_state`] with `0x80354BEC` and selector `8`.
///
/// # Safety
/// Same requirements as [`da_pl_base_is_control_demo_all`].
///
/// # Confidence
/// high - `r3` is the player in the byte stream even though Ghidra drops it.
pub unsafe fn da_pl_base_set_control_demo_ending_dance(player: usize) {
    let da_pl_base_change_demo_state =
        crate::platform::guest_fn!(0x8004_E290usize, fn(usize, usize, u32));
    if crate::platform::guest_fn!(0x8004_DD70usize, fn(usize) -> u32)(player) == 0 {
        da_pl_base_change_demo_state(player, IFACE_80354BEC, 8);
    }
}

// ---------------------------------------------------------------------------
// 0x80052500 - swept landing/step query
// ---------------------------------------------------------------------------

/// Tests whether the player can step toward `direction` without leaving the
/// ground, and optionally checks the landing height.
///
/// The probe uses `x = +0xAC + amount * direction_sign`,
/// `y = +0xB0 + max(4.0, 1.2 * amount)` and the current Z. A zero probe result
/// or a rise smaller than the returned Y delta rejects the step. With
/// `flag == 1`, the query also rejects a step whose target height is below the
/// current Y or above the current Y minus `4.0`.
///
/// # Original
/// - Ghidra: `FUN_80052500` at `0x80052500` (336 bytes)
/// - Symbol: `daPlBase_c::isHitGroundKinopioWalk(int, float, int)`
/// - Evidence: `work/ghidra/main-gb/export/80052500_FUN_80052500.c`
///
/// # Arguments
/// - `amount`: step length.
/// - `player`: gameplay player object.
/// - `direction`: raw index into the `0x8042B840` table (`0` = `1.0`,
///   `1` = `-1.0`).
/// - `flag`: when `1`, apply the additional height rejection test.
///
/// # Returns
/// `0` when the step is blocked/landed, `1` when it is allowed.
///
/// # Side effects
/// None beyond the two probe calls.
///
/// # Safety
/// The position fields must be readable floats.
///
/// # Confidence
/// high - the `1.2`/`4.0` rise, the strict `<` test and the overlap of the
/// probe buffers were checked byte-for-byte.
pub unsafe fn da_pl_base_is_hit_ground_kinopio_walk(
    amount: f32,
    player: usize,
    direction: u32,
    flag: u32,
) -> u32 {
    let raise = W18_RISE_SCALE * amount;
    let sign =
        RecW18DirectionTable8042b840::at(W18_DIRECTION_TABLE_8042B840).arr_0_x4(direction as usize);

    let mut rise = W18_FOUR;
    if W18_FOUR < raise {
        rise = raise;
    }

    let mut probe = crate::platform::GuestLocal::at_frame(
        0x10,
        [
            DBaseActor::at(player as usize).pos().x() + amount * sign,
            DBaseActor::at(player as usize).pos().y() + rise,
            DBaseActor::at(player as usize).pos().z(),
        ],
    );

    let mut ground = crate::platform::GuestLocal::at_frame_unwritten(12, 0.0f32);
    let found = w18_ground_probe(
        probe.as_ptr(),
        ground.as_mut_ptr(),
        DActor::at(player as usize).layer() as u32,
        DaPlBase::at(player as usize).unk_1035() as u32,
        0xFFFF_FFFF,
    );

    if found == 0 || !((*ground - DBaseActor::at(player as usize).pos().y()).abs() < rise) {
        return 0;
    }

    if flag == 1 {
        // observed 0x800525B8: the probe Y is lowered by 4.0 before the
        // second height query.
        probe[1] = DBaseActor::at(player as usize).pos().y() - W18_FOUR;
        let mut height = crate::platform::GuestLocal::at_frame_unwritten(8, 0.0f32);
        let hit = w18_height_query(
            probe[0],
            probe[1],
            DActor::at(player as usize).layer() as u32,
            height.as_mut_ptr(),
        );
        if hit != 0
            && W18_ZERO <= DaPlBase::at(player as usize).unk_103c()
            && *ground <= *height
            && DBaseActor::at(player as usize).pos().y() <= *height - W18_FOUR
        {
            return 0;
        }
    }

    1
}

// ---------------------------------------------------------------------------
// 0x80048C70 - per-frame action effects and state-selected sounds
// ---------------------------------------------------------------------------

/// Runs the player's per-frame action-effect block.
///
/// When `+0x1008` is clear and the two "busy" bits (`0x18000000`) of `+0x10D4`
/// are clear, it asks the actor's `+0xE8` slot for a scale byte and forwards it
/// to the landing-smoke dispatcher [`da_pl_base_set_land_smoke_effect`]. It then starts one sound
/// selected by the current action state (`+0x111C`) and terrain type
/// (`+0x1090`): `0x153` for state 5, `0x107` for terrain 3, `0x106` for state
/// 7/11 and `0x105` for the remaining accepted states.
///
/// # Original
/// - Ghidra: `FUN_80048C70` at `0x80048C70` (256 bytes)
/// - Symbol: `daPlBase_c::setHipAttackEffect()`
/// - Evidence: `work/ghidra/main-gb/export/80048c70_FUN_80048c70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call [`da_pl_base_set_land_smoke_effect`] and `0x80057E70` (sound/event starter); reads
/// `+0x1008`, `+0x10D4`, `+0x111C` and `+0x1090`.
///
/// # Safety
/// `player` and `player + 0x60` (class vtable) must be valid.
///
/// # Confidence
/// high - the state/terrain compare tree and both call targets were checked
/// in `main.elf`; the sound ids are observed, their names are not.
pub unsafe fn da_pl_base_set_hip_attack_effect(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1008() != 0 {
        return;
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000 == 0 {
        let scale = call_actor_slot(player, 0xE8, 0xFFFF_FFFF) as u8;
        da_pl_base_set_land_smoke_effect(player, scale as u32);
    }

    if (DaPlBase::at(player).state()) as i32 == 5 {
        platform::call3(0x8005_7E70, player as u32, 0x153, 0);
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32) == 3 {
        platform::call3(0x8005_7E70, player as u32, 0x107, 0);
        return;
    }

    let state = (DaPlBase::at(player).state()) as i32;
    if (state < 0 || state > 6) && (state < 8 || state > 10) {
        if state == 7 || state == 0x0B {
            platform::call3(0x8005_7E70, player as u32, 0x106, 0);
            return;
        }
        if state != 0x0C {
            return;
        }
    }
    platform::call3(0x8005_7E70, player as u32, 0x105, 0);
}

// ---------------------------------------------------------------------------
// 0x80048EB0 - clear the two landing flags and start the drop sound
// ---------------------------------------------------------------------------

/// Clears event flags `0x7F`/`0x7A`, then starts sound `0x43C` when the
/// actor's `+0xE0` slot reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80048EB0` at `0x80048EB0` (124 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_KinopioStart()`
/// - Evidence: `work/ghidra/main-gb/export/80048eb0_FUN_80048eb0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls actor slots `+0x3A4` and `+0xE0`, clears two event flags, and may
/// call `0x80057E70(player, 0x43C, 0)`.
///
/// # Safety
/// `player + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the `beq` on the `+0xE0` result and both flag ids are direct.
pub unsafe fn da_pl_base_set_hip_attack_kinopio_start(player: usize) {
    let _ = call_actor_slot1(player, 0x3A4);
    da_pl_base_on_status(player, 0x7F);
    da_pl_base_on_status(player, 0x7A);

    if call_actor_slot1(player, 0xE0) != 0 {
        platform::call3(0x8005_7E70, player as u32, 0x43C, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80048F30 - attack pose 1 (effect 0x11)
// ---------------------------------------------------------------------------

/// Selects attack pose `1`, starts effect `0x11`, and clears the vertical
/// speed.
///
/// # Original
/// - Ghidra: `FUN_80048F30` at `0x80048F30` (112 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_AttackStart()`
/// - Evidence: `work/ghidra/main-gb/export/80048f30_FUN_80048f30.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4 = 1`, `+0x14A8 = 5`, `+0xEC = 0`; calls virtual `+0x5C`
/// on the effect interface with `(0x80370E98, 0x80370E9C, 0, 0x11)`.
///
/// # Safety
/// `[[player + 0xDE8] + 4]` must be a live effect interface.
///
/// # Confidence
/// high - pose/state stores and the effect vector were checked in `main.elf`.
pub unsafe fn da_pl_base_set_hip_attack_attack_start(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
    let iface = w22_effect_interface(player);
    let _ = call_interface_slot_f32x3(
        iface,
        0x5C,
        read_f32(W22_EFFECT_80370E98),
        read_f32(W22_EFFECT_80370E9C),
        W22_ZERO,
        0x11,
    );
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(5);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W22_ZERO);
}

// ---------------------------------------------------------------------------
// 0x80048FA0 - attack pose 2
// ---------------------------------------------------------------------------

/// Selects attack pose `2`, copies the model's first word into `+0x114`, and
/// starts the pose's vertical rate (`-2.0` for pose source 1, otherwise
/// `-6.0`).
///
/// # Original
/// - Ghidra: `FUN_80048FA0` at `0x80048FA0` (152 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_AttackFall()`
/// - Evidence: `work/ghidra/main-gb/export/80048fa0_FUN_80048fa0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4`, `+0x11C`, `+0x110`, `+0x114`, `+0x118`, `+0xEC`,
/// `+0x14A8`; sets event flag `0x1C`; calls [`da_pl_base_set_hip_block_break`].
///
/// # Safety
/// `player + 0x60` must hold a live vtable with a `+0x3C4` slot returning a
/// readable pointer.
///
/// # Confidence
/// high - the model pointer call and the `+0x14A0` branch were re-read from
/// the instruction stream.
pub unsafe fn da_pl_base_set_hip_attack_attack_fall(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
    crate::game::layouts::DBaseActor::at(player as usize).set_accel(W22_TENTH);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(W22_ZERO);

    let speed_data = call_actor_slot1(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(platform::read_u32(speed_data)));
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(W22_NEG_SIX);

    if (crate::game::layouts::DaPlBase::at(player as usize).unk_14a0() as i32) == 1 {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W22_NEG_TWO);
    } else {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W22_NEG_SIX);
    }

    da_pl_base_on_status(player, 0x1C);
    da_pl_base_set_hip_block_break(player);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(5);
}

// ---------------------------------------------------------------------------
// 0x80049050 - attack pose 4 (effect 0x12)
// ---------------------------------------------------------------------------

/// Selects attack pose `4`, starts effect `0x12`, and sets the
/// hit/pose flags `0x1E` and `0x9F`.
///
/// # Original
/// - Ghidra: `FUN_80049050` at `0x80049050` (184 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_StandNormal()`
/// - Evidence: `work/ghidra/main-gb/export/80049050_FUN_80049050.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A8 = 0x14`, `+0x14A4 = 4`, `+0x114`, `+0x118 = -6.0`,
/// `+0xEC = 0`; sets flag `0x1E`/`0x9F`, clears `0x1C`; calls virtual `+0x5C`
/// and `+0x3C4`.
///
/// # Safety
/// The effect interface and the actor vtable must be live.
///
/// # Confidence
/// high - the effect id, both flag operations and the model copy were
/// checked against `main.elf`.
pub unsafe fn da_pl_base_set_hip_attack_stand_normal(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(0x14);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(4);

    let iface = w22_effect_interface(player);
    let _ = call_interface_slot_f32x3(
        iface,
        0x5C,
        read_f32(W22_EFFECT_80370EA4),
        read_f32(W22_EFFECT_80370EA8),
        W22_ZERO,
        0x12,
    );

    crate::platform::call2(0x8005_6C70, player as u32, 0x1E);
    crate::platform::call2(0x8005_6CB0, player as u32, 0x1C);
    crate::platform::call2(0x8005_6C70, player as u32, 0x9F);

    let speed_data = call_actor_slot1(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize)
        .set_gravity(f32::from_bits(platform::read_u32(speed_data)));
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(W22_NEG_SIX);
    crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .set_y(W22_ZERO);
}

// ---------------------------------------------------------------------------
// 0x80049110 - attack pose 5 (effect 0x17)
// ---------------------------------------------------------------------------

/// Selects attack pose `5`, starts effect `0x17`, and clears flag `0x1E`.
///
/// # Original
/// - Ghidra: `FUN_80049110` at `0x80049110` (108 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_StandNormalEnd()`
/// - Evidence: `work/ghidra/main-gb/export/80049110_FUN_80049110.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4 = 5`; calls virtual `+0x5C` with
/// `(0x80370EE0, 0x80370EE4, 0, 0x17)`; clears event flag `0x1E`.
///
/// # Safety
/// The effect interface must be live.
///
/// # Confidence
/// high - the vector pair and id are directly visible in the byte stream.
pub unsafe fn da_pl_base_set_hip_attack_stand_normal_end(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(5);
    let iface = w22_effect_interface(player);
    let _ = call_interface_slot_f32x3(
        iface,
        0x5C,
        read_f32(EFFECT_VEC_80370EE0),
        read_f32(EFFECT_VEC_80370EE4),
        W22_ZERO,
        0x17,
    );
    da_pl_base_off_status(player, 0x1E);
}

// ---------------------------------------------------------------------------
// 0x80049180 - attack pose 6 (effect 0x13)
// ---------------------------------------------------------------------------

/// Selects attack pose `6`, starts effect `0x13`, and clears flag `0x1E`.
///
/// # Original
/// - Ghidra: `FUN_80049180` at `0x80049180` (108 bytes)
/// - Symbol: `daPlBase_c::setHipAttack_ToStoop()`
/// - Evidence: `work/ghidra/main-gb/export/80049180_FUN_80049180.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x14A4 = 6`; calls virtual `+0x5C` with
/// `(0x80370EB0, 0x80370EB4, 0, 0x13)`; clears event flag `0x1E`.
///
/// # Safety
/// The effect interface must be live.
///
/// # Confidence
/// high - the vector pair and id are directly visible in the byte stream.
pub unsafe fn da_pl_base_set_hip_attack_to_stoop(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(6);
    let iface = w22_effect_interface(player);
    let _ = call_interface_slot_f32x3(
        iface,
        0x5C,
        read_f32(W22_EFFECT_80370EB0),
        read_f32(W22_EFFECT_80370EB4),
        W22_ZERO,
        0x13,
    );
    da_pl_base_off_status(player, 0x1E);
}

// ---------------------------------------------------------------------------
// 0x80049540 - choose the air/ground action branch
// ---------------------------------------------------------------------------

/// Chooses the player's air/ground action branch for the current motion and
/// world query state.
///
/// The function first restarts effect `0x12` unless the sub-object's `+0x154`
/// word is already `0x12`. It then splits on bit 0 of `+0x10D4`:
/// * clear: if the movement state at `+0xEA4` reports "active", select attack
///   pose [`da_pl_base_set_hip_attack_attack_fall`];
/// * set: when the sub-object's `+0x28` query is clear, either start the
///   vertical pose [`da_pl_base_get_slip_max_speed_f`] plus slot `+0x398`, or call slot `+0x448`;
///   otherwise it either starts [`da_pl_base_set_hip_attack_stand_normal_end`] or [`da_pl_base_set_hip_attack_to_stoop`] after
///   updating the `+0x6D8` latch and the `+0x14A8` action state.
///
/// # Original
/// - Ghidra: `FUN_80049540` at `0x80049540` (400 bytes)
/// - Symbol: `daPlBase_c::HipAction_StandNormal()`
/// - Evidence: `work/ghidra/main-gb/export/80049540_FUN_80049540.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x14A8`, `+0x6D8`; may set/clear flags `0xAE`; starts
/// effect `0x12`; calls [`da_pl_base_is_slip_saka`], [`da_pl_base_get_slip_max_speed_f`], [`da_pl_base_set_hip_block_break`],
/// [`da_pl_base_set_hip_attack_attack_fall`], [`da_pl_base_set_hip_attack_stand_normal_end`] and [`da_pl_base_set_hip_attack_to_stoop`].
///
/// # Safety
/// The actor vtable, the sub-object at `+0xDE8` and the effect interface must
/// be valid.
///
/// # Confidence
/// high - the branch tree and latch offsets were checked in `main.elf`. The
/// Ghidra `thunk_FUN_8005e500` is the one-instruction thunk at `0x8005E830`
/// (`b 0x8005E500`), so the Rust calls `0x8005E500` directly.
pub unsafe fn da_pl_base_hip_action_stand_normal(player: usize) {
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;

    if DPyMdlBase::at(inner).unk_154() != 0x12 {
        let iface = w22_effect_interface(player);
        let _ = call_interface_slot_f32x3(
            iface,
            0x5C,
            read_f32(W22_EFFECT_80370EA4),
            read_f32(W22_EFFECT_80370EA8),
            W22_ZERO,
            0x12,
        );
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0 {
        // observed 0x800496A4: the thunk at 0x8005E830 jumps to 0x8005E500.
        if platform::call1(0x8005_E500, (player + ACTOR_MOVE_STATE) as u32) != 0 {
            da_pl_base_set_hip_attack_attack_fall(player);
        }
    } else if platform::call1(0x8016_9020, (inner + 0x28) as u32) == 0 {
        if da_pl_base_is_slip_saka(player) == 0 {
            let _ = call_actor_slot1(player, 0x448);
        } else {
            let rate = da_pl_base_get_slip_max_speed_f(player);
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(rate);
            let _ = call_actor_slot1(player, 0x398);
        }
    } else if platform::call1(0x8005_E500, (player + ACTOR_MOVE_STATE) as u32) != 0 {
        // observed 0x800495C4: `bc 4,2` (`bne`) selects 0x80048E10 for a
        // non-zero query result.
        da_pl_base_set_hip_block_break(player);

        if (crate::game::layouts::DaPlBase::at(player as usize).unk_6d8() as i32) == 0 {
            if crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x0040_0000 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(0x0F);
            }
            if platform::read_u8(W22_MODE_8042A21F) != 0
                && crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0
                && crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 2 == 0
            {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_6d8(1);
            }
        }

        if crate::game::layouts::DaPlBase::at(player as usize).unk_14a8() == 0 {
            da_pl_base_off_status(player, 0xAE);
            da_pl_base_set_hip_attack_to_stoop(player);
        }
    } else {
        da_pl_base_off_status(player, 0xAE);
        da_pl_base_set_hip_attack_stand_normal_end(player);
    }
}

// ---------------------------------------------------------------------------
// 0x800496D0 - animation/landing slot choice (flag 0x390)
// ---------------------------------------------------------------------------

/// Chooses between the ground slot `+0x448` and the `0x8035425C` animation
/// when the actor's `+0x390` predicate is clear.
///
/// # Original
/// - Ghidra: `FUN_800496D0` at `0x800496D0` (144 bytes)
/// - Symbol: `daPlBase_c::HipAction_StandNormalEnd()`
/// - Evidence: `work/ghidra/main-gb/export/800496d0_FUN_800496d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call actor slots `+0x390` and `+0x448`, or slot `+0x294` with
/// `&DAT_8035425c` and argument `1`.
///
/// # Safety
/// The actor vtable and `[[player + 0xDE8] + 4] + 0x28` must be valid.
///
/// # Confidence
/// high - the `beq` on `+0x390` and both slot ids are exact.
pub unsafe fn da_pl_base_hip_action_stand_normal_end(player: usize) {
    if call_actor_slot1(player, 0x390) != 0 {
        return;
    }

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;
    if platform::call1(0x8016_9020, (inner + 0x28) as u32) == 0 {
        let _ = call_actor_slot1(player, 0x448);
    } else {
        let _ = call_actor_slot3(player, 0x294, ANIM_NAME_8035425C as u32, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x80049760 - animation/landing slot choice (flag 0x439C)
// ---------------------------------------------------------------------------

/// Same shape as [`da_pl_base_hip_action_stand_normal_end`] but without the `+0x390` early-out and with
/// the `0x8035439C` animation.
///
/// # Original
/// - Ghidra: `FUN_80049760` at `0x80049760` (120 bytes)
/// - Symbol: `daPlBase_c::HipAction_ToStoop()`
/// - Evidence: `work/ghidra/main-gb/export/80049760_FUN_80049760.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls actor slot `+0x448` or `+0x294(player, &DAT_8035439c, 1)`.
///
/// # Safety
/// The actor vtable and the `+0xDE8` sub-object must be valid.
///
/// # Confidence
/// high - the branch and animation literal are exact.
pub unsafe fn da_pl_base_hip_action_to_stoop(player: usize) {
    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;
    if platform::call1(0x8016_9020, (inner + 0x28) as u32) == 0 {
        let _ = call_actor_slot1(player, 0x448);
    } else {
        let _ = call_actor_slot3(player, 0x294, W22_ANIM_NAME_8035439C as u32, 1);
    }
}

// ---------------------------------------------------------------------------
// 0x800497E0 - commit the ground animation and reset the motion rates
// ---------------------------------------------------------------------------

/// Starts the actor's terrain animation, clears the three motion rates, and
/// calls the pose-0/pose-1 handler selected by `+0x14A0`.
///
/// # Original
/// - Ghidra: `FUN_800497E0` at `0x800497E0` (160 bytes)
/// - Symbol: `daPlBase_c::initializeState_HipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/800497e0_FUN_800497e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `u16` result of slot `+0x444(player, +0x348)` at `+0x102`;
/// zeroes `+0x10C`, `+0x110`, `+0x114`; calls [`da_pl_base_set_hip_attack_ready`] or
/// [`da_pl_base_set_hip_attack_kinopio_start`]; sets flags `0xA8`, `0xAA`, `0xAE`.
///
/// # Safety
/// The actor vtable must be valid.
///
/// # Confidence
/// high - the `+0x14A0` dispatch and the `sth` width were checked.
pub unsafe fn da_pl_base_initialize_state_hip_attack(player: usize) {
    let terrain = crate::game::layouts::DActor::at(player as usize).facing() as u32;
    let animation = call_actor_slot(player, 0x444, terrain) as u16;
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((animation) as i16);

    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W22_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(W22_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(W22_ZERO);

    match crate::game::layouts::DaPlBase::at(player as usize).unk_14a0() as i32 {
        0 => da_pl_base_set_hip_attack_ready(player),
        1 => da_pl_base_set_hip_attack_kinopio_start(player),
        _ => {}
    }

    da_pl_base_on_status(player, 0xA8);
    da_pl_base_on_status(player, 0xAA);
    da_pl_base_on_status(player, 0xAE);
}

// ---------------------------------------------------------------------------
// 0x80049880 - reset the vertical rate and clear eleven action flags
// ---------------------------------------------------------------------------

/// Writes `-4.0` to the vertical speed and clears the action flags used by
/// the landing/damage handlers.
///
/// # Original
/// - Ghidra: `FUN_80049880` at `0x80049880` (184 bytes)
/// - Symbol: `daPlBase_c::finalizeState_HipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80049880_FUN_80049880.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x118 = -4.0`, clears flags `0x1C`, `0xA8`, `0xAA`, `0xC4`,
/// `0x22`, `0x1D`, `0x1E`, `0x9F`, `0xAE`, `0x7F`, `0x7A`, and writes `0`
/// at `+0x6D8`.
///
/// # Safety
/// `player` must be writable.
///
/// # Confidence
/// high - the constant and every flag id were re-read from `main.elf`.
pub unsafe fn da_pl_base_finalize_state_hip_attack(player: usize) {
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(W22_NEG_FOUR);

    for flag in [
        0x1Cu32, 0xA8, 0xAA, 0xC4, 0x22, 0x1D, 0x1E, 0x9F, 0xAE, 0x7F, 0x7A,
    ] {
        da_pl_base_off_status(player, flag);
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_6d8(0);
}

// ---------------------------------------------------------------------------
// 0x80049940 - slip/pose teardown and position restore
// ---------------------------------------------------------------------------

/// Tears down one slip/pose state: clears flag `0x1D`, stops the pose timers
/// when flag `0x1C` is set, and restores the stored position when event flag
/// `0x22` is active.
///
/// The static dispatch table at `0x80307C54` is indexed by `+0x14A4`; the
/// record at `0x80307C54 + 12 * pose` is the member-pointer descriptor
/// [`interface_call_desc`] hands to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80049940` at `0x80049940` (208 bytes)
/// - Symbol: `daPlBase_c::executeState_HipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80049940_FUN_80049940.c`
/// - observed: `lwz r0,0x14A4(r31)` / `mulli r0,r0,12` / `lis r4,0x8030` /
///   `addi r4,r4,31828` / `add r12,r4,r0` / `bl 0x802DCBFC` at
///   `0x800499AC..0x800499C4`.
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears flags `0x1D`, `0xAA`, `0x22`; may call [`da_pl_base_set_cc_at_hip_attack`],
/// [`da_pl_base_check_jump_trigger`] and `interface_call_desc`; copies `+0x14B0`/`+0x14B4` into
/// `+0xAC`/`+0xB0`.
///
/// # Safety
/// The pose table entry must be a readable 12-byte member pointer whose target
/// accepts `player`.
///
/// # Confidence
/// high - the branch tree, the `*12` index and the `0x80307C54` base are
/// literal.
pub unsafe fn da_pl_base_execute_state_hip_attack(player: usize) {
    da_pl_base_off_status(player, 0x1D);

    if da_pl_base_is_status(player, 0x1C) != 0 {
        da_pl_base_set_cc_at_hip_attack(player);
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0001_0000 != 0 {
        da_pl_base_off_status(player, 0xAA);
    }

    if (crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32) < 4 || da_pl_base_check_jump_trigger(player) == 0 {
        // observed: r3 = player, r4 = 0x80307C54, r12 = table + 12 * pose.
        let descriptor =
            W22_POSE_TABLE_80307C54 + crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as usize * 12;
        interface_call_desc(Descriptor::new(descriptor), player as u32);

        if da_pl_base_is_status(player, 0x22) != 0 {
            da_pl_base_off_status(player, 0x22);
            crate::game::layouts::DBaseActor::at(player as usize).pos().set_x(crate::game::layouts::DaPlBase::at(player as usize).unk_14b0());
            crate::game::layouts::DBaseActor::at(player as usize).pos().set_y(crate::game::layouts::DaPlBase::at(player as usize).unk_14b4());
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80049AB0 - clear the action flags and start effect 0x07
// ---------------------------------------------------------------------------

/// Clears the three action flags, stops the movement-state object, and starts
/// effect `0x07` unless the sub-object word at `+0x154` is `0x14`.
///
/// # Original
/// - Ghidra: `FUN_80049AB0` at `0x80049AB0` (168 bytes)
/// - Symbol: `daPlBase_c::initializeState_JumpDai()`
/// - Evidence: `work/ghidra/main-gb/export/80049ab0_FUN_80049ab0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets flags `0x15`, `0x86`, `0x14`; calls `0x8005E3B0(+0xEA4, 0)`; writes
/// `+0xEC = 0`, `+0x10C = 0`; either writes `+0x14A4 = 1` or calls virtual
/// `+0x5C` with `(0x80370E20, 0x80370E24, 0, 7)`.
///
/// # Safety
/// The `+0xDE8` sub-object and effect interface must be live.
///
/// # Confidence
/// high - the `0x14` action-state compare and the effect vector were checked
/// in `main.elf`.
pub unsafe fn da_pl_base_initialize_state_jump_dai(player: usize) {
    da_pl_base_on_status(player, 0x15);
    da_pl_base_on_status(player, 0x86);
    da_pl_base_on_status(player, 0x14);

    platform::call2(0x8005_E3B0, (player + ACTOR_MOVE_STATE) as u32, 0);
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W22_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W22_ZERO);

    let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
    let inner = DPyMdlMng::at(sub).model() as usize;
    if DPyMdlBase::at(inner).unk_154() == 0x14 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
    } else {
        let iface = w22_effect_interface(player);
        let _ = call_interface_slot_f32x3(
            iface,
            0x5C,
            read_f32(W22_EFFECT_80370E20),
            read_f32(W22_EFFECT_80370E24),
            W22_ZERO,
            7,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x80049C70 - accept a hit onto the current pose
// ---------------------------------------------------------------------------

/// Accepts a hit if the player is idle, placing it at the pose's height and
/// storing the hit object's first word at `+0x1008`.
///
/// The function reads the attacker model's `+4` height through the hit
/// object's `+0x3C0` slot, subtracts `4.0`, and runs the ground query
/// `0x800728C0` on `(player X, adjusted height, player Z)`. It accepts when
/// the query misses or when the adjusted height plus `+0x1030` is at or below
/// the queried ground height. Acceptance stores `*hit` at `+0x1008`
/// and starts `0x8035451C` through actor slot `+0x294`.
///
/// # Original
/// - Ghidra: `FUN_80049C70` at `0x80049C70` (236 bytes)
/// - Symbol: `daPlBase_c::setPlayerJumpDai(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80049c70_FUN_80049c70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `hit`: hit/interface object; its first word is stored on acceptance.
///
/// # Returns
/// `1` when the hit was accepted, `0` otherwise.
///
/// # Side effects
/// May write `+0x1008` and call actor slot `+0x294` with `0x8035451C`.
///
/// # Safety
/// `player + 0x1EC` must be an animation controller and `hit` must have a
/// live vtable with a `+0x3C0` slot returning a readable pointer.
///
/// # Confidence
/// high - the `fcmpo`/`bc 4,0` pair (`bge`) and the `<=` acceptance test were
/// checked against `main.elf`.
pub unsafe fn da_pl_base_set_player_jump_dai(player: usize, hit: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1008() != 0 {
        return 0;
    }

    // observed 0x80049CA0: the method table is at `[hit + 0x60]`, not at
    // `[hit]`, so this uses the actor-vtable helper and passes `hit` in r3.
    let speed_data = call_actor_slot1(hit, 0x3C0) as usize;
    let adjusted = ActUnk80049c70SpeedDataView::at(speed_data).unk_4() - W22_FOUR;
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(player as usize).pos().x(),
        adjusted,
        crate::game::layouts::DBaseActor::at(player as usize).pos().z(),
    ]);
    let mut ground = crate::platform::GuestLocal::<f32>::new( 0.0f32);
    let found = w22_ground_query(
        player + ACTOR_ANIM,
        position.as_ptr(),
        ground.as_mut_ptr() as *mut f32,
    );

    if found == 0 || adjusted + crate::game::layouts::DaPlBase::at(player as usize).unk_1030() <= *ground {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1008(crate::game::layouts::FBase::at(hit).id());
        let _ = call_actor_slot3(player, 0x294, W22_ANIM_NAME_8035451C as u32, 0);
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80049D70 - copy the attached actor's position into the player
// ---------------------------------------------------------------------------

/// Copies the position of the actor stored at `+0x1008` into the player,
/// offset by the player's `+0x6DC`/`+0x6E4` fields and lowered by `4.0`.
///
/// The vertical component is taken from the attached actor's model `+4`;
/// horizontal X/Z come from the attached actor's `+0xAC`/`+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80049D70` at `0x80049D70` (148 bytes)
/// - Symbol: `daPlBase_c::setPlayerJumoDaiPos()`
/// - Evidence: `work/ghidra/main-gb/export/80049d70_FUN_80049d70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0xB4` when the attached actor exists.
///
/// # Safety
/// `+0x1008` must name a live actor with a valid `+0x60` vtable.
///
/// # Confidence
/// high - all three stores, the `4.0` subtraction and the `+0x6DC`/`+0x6E4`
/// offsets were checked against `main.elf`.
pub unsafe fn da_pl_base_set_player_jumo_dai_pos(player: usize) {
    let other = platform::call1(0x8016_2D00, crate::game::layouts::DaPlBase::at(player as usize).unk_1008()) as usize;
    if other == 0 {
        return;
    }

    let z = crate::game::layouts::DaPlBase::at(player as usize).unk_6e4() + DBaseActor::at(other).pos().z();
    let speed_data = call_actor_slot1(other, 0x3C0) as usize;
    let y = ActUnk80049d70SpeedDataView::at(speed_data).unk_4() - W22_FOUR;
    let x = crate::game::layouts::DaPlBase::at(player as usize).unk_6dc() + DBaseActor::at(other).pos().x();

    crate::game::layouts::DBaseActor::at(player as usize).pos().set_z(z);
    crate::game::layouts::DBaseActor::at(player as usize).pos().set_y(y);
    crate::game::layouts::DBaseActor::at(player as usize).pos().set_x(x);
}

// ---------------------------------------------------------------------------
// 0x8004C450 - speed-table dispatcher
// ---------------------------------------------------------------------------

/// Dispatches to the ground/air speed-table selector.
///
/// Bit 0 of `+0x10D4` selects [`da_pl_base_grand_power_set`] (the "on ground" branch); when
/// it is clear the function forwards to [`da_pl_base_air_power_set`]. Both are tail calls
/// with `player` still in `r3`.
///
/// # Original
/// - Ghidra: `FUN_8004C450` at `0x8004C450` (20 bytes)
/// - Symbol: `daPlBase_c::powerSet()`
/// - Evidence: `work/ghidra/main-gb/export/8004c450_FUN_8004c450.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one of the two speed-table functions; no direct writes.
///
/// # Safety
/// The selected callee's requirements apply.
///
/// # Confidence
/// high - the `rlwinm` bit test and both tail branches are exact.
pub unsafe fn da_pl_base_power_set(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0 {
        crate::platform::guest_fn!(0x8004_BA50usize, fn(usize))(player);
    } else {
        crate::platform::guest_fn!(0x8004_C310usize, fn(usize))(player);
    }
}

// ---------------------------------------------------------------------------
// 0x80051590 - the nine-state motion/attack state machine
// ---------------------------------------------------------------------------

/// Runs the player's `+0x3F4` motion state machine.
///
/// The nine states cover: starting the `0x56` effect when the target query
/// succeeds (0); waiting for the target to be below the player before entering
/// the `-1.9` fall (1); clamping the fall to `+0x438` and starting `0x57` (2);
/// waiting for flag `0x69` before running the landing helper (3); running
/// gravity and starting `0x59` (4); starting `0x8F` and a five-frame timer
/// (5); waiting for that timer (6); waiting for manager bit `0x08` (7); and
/// finally handing control to `0x80051AA0` (8).
///
/// # Original
/// - Ghidra: `FUN_80051590` at `0x80051590` (772 bytes)
/// - Symbol: `daPlBase_c::executeDemoGoal_Pole()`
/// - Evidence: `work/ghidra/main-gb/export/80051590_FUN_80051590.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0x3F4` is the state byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3F4`, `+0xB0`, `+0xEC`, `+0x145C`; sets/clears event flags
/// `0x66`..`0x6A`; starts effects `0x56`, `0x57`, `0x59`, `0x8F`; calls
/// [`da_pl_base_set_demo_goal_multi_jump`], [`da_pl_base_calc_goal_jump`] and `0x80051AA0`.
///
/// # Safety
/// The player, manager `0x80429C94` and effect interface must be valid.
///
/// # Confidence
/// high - every switch case was read from `main.elf`. The case-1 target test
/// deliberately calls the flag helper on the *other* actor (the pointer
/// returned by `0x8005FB90`), not on `player`.
pub unsafe fn da_pl_base_execute_demo_goal_pole(player: usize) {
    let da_pl_base_on_status = crate::platform::guest_fn!(0x8005_6C70usize, fn(usize, u32));
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    match crate::game::layouts::DaPlBase::at(player as usize).unk_3f4() {
        0 => {
            let probe = platform::call3(0x8004_74E0, player as u32, (-0x4000i32) as u32, 10);
            if probe != 0 {
                return;
            }
            let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
            let inner = DPyMdlMng::at(sub).model() as usize;
            if platform::call1(0x8016_9020, (inner + 0x28) as u32) != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(1);
                let iface = w22_effect_interface(player);
                let _ = call_interface_slot_f32x3(
                    iface,
                    0x5C,
                    read_f32(W22_EFFECT_803711D4),
                    read_f32(W22_EFFECT_803711D8),
                    W22_ZERO,
                    0x56,
                );
                da_pl_base_on_status(player, 0x66);
            }
        }
        1 => {
            if da_pl_base_is_status(player, 0x67) == 0 {
                return;
            }

            let manager = platform::read_u32(MANAGER_80429C94) as usize;
            let owner =
                crate::game::layouts::DActor::at(player as usize).owner_player() as i32 as u32;
            let slot = platform::call2(0x8005_B840, manager as u32, owner);

            let mut enter = slot == 0xFFFF_FFFF;
            if !enter {
                let target = crate::platform::call1(0x8005_FB90, slot);
                if target == 0 {
                    enter = true;
                } else {
                    let target = target as usize;
                    let limit = DBaseActor::at(target).pos().y()
                        + W22_SEVEN_TENTHS * DaPlBase::at(target).unk_1030();
                    // observed 0x80051690: `bc 12,1` is `bgt`, so the
                    // state-2 body is entered when the target limit is below
                    // the player Y.
                    if limit
                        < crate::game::layouts::DBaseActor::at(player as usize)
                            .pos()
                            .y()
                    {
                        enter = true;
                    } else if da_pl_base_is_status(target, 0x68) != 0 {
                        enter = true;
                    }
                }
            }

            if enter {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(2);
                crate::platform::guest_fn!(0x8005_6CB0usize, fn(usize, u32))(player, 0x66);
                let manager = platform::read_u32(MANAGER_80429C94) as usize;
                DaPyDemoMng::at(manager).set_unk_10(DaPyDemoMng::at(manager).unk_10() | 1);
                crate::game::layouts::DBaseActor::at(player as usize)
                    .speed()
                    .set_y(W22_NEG_ONE_POINT_NINE);
            }
        }
        2 => {
            let y = crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
                + crate::game::layouts::DBaseActor::at(player as usize)
                    .speed()
                    .y();
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .set_y(y);
            let ground = crate::game::layouts::DaPlBase::at(player as usize).unk_438();
            // observed 0x800516E8: `fcmpo f1,f0` + `bc 4,0` (`bge`) returns
            // when the new Y is at or above the ground; clamp only below it.
            if y < ground {
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .set_y(ground);
                da_pl_base_on_status(player, 0x68);
                crate::game::layouts::DBaseActor::at(player as usize)
                    .speed()
                    .set_y(W22_ZERO);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(3);
                let iface = w22_effect_interface(player);
                let _ = call_interface_slot_f32x3(
                    iface,
                    0x5C,
                    read_f32(W22_EFFECT_803711E0),
                    read_f32(W22_EFFECT_803711E4),
                    W22_ZERO,
                    0x57,
                );
            }
        }
        3 => {
            if da_pl_base_is_status(player, 0x69) != 0 {
                crate::platform::guest_fn!(0x8005_1490usize, fn(usize))(player);
            }
        }
        4 => {
            if crate::platform::guest_fn!(0x8005_1BD0usize, fn(usize) -> u32)(player) != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(5);
                let iface = w22_effect_interface(player);
                let _ = call_interface_slot_f32x3(
                    iface,
                    0x5C,
                    read_f32(W22_EFFECT_803711F8),
                    read_f32(W22_EFFECT_803711FC),
                    W22_ZERO,
                    0x59,
                );
                let _ = call_actor_slot1(player, 0x414);
            }
        }
        5 => {
            let sub = crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize;
            let inner = DPyMdlMng::at(sub).model() as usize;
            if platform::call1(0x8016_9020, (inner + 0x28) as u32) != 0 {
                let iface = w22_effect_interface(player);
                let _ = call_interface_slot_f32x3(
                    iface,
                    0x5C,
                    read_f32(W22_EFFECT_80371480),
                    read_f32(W22_EFFECT_80371484),
                    W22_ZERO,
                    0x8F,
                );
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(6);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_145c(5);
            }
        }
        6 => {
            if crate::game::layouts::DaPlBase::at(player as usize).unk_145c() == 0 {
                da_pl_base_on_status(player, 0x6A);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(7);
            }
        }
        7 => {
            let manager = platform::read_u32(MANAGER_80429C94) as usize;
            if DaPyDemoMng::at(manager).unk_10() & 8 != 0
                && platform::call3(0x8004_74E0, player as u32, 0, 10) == 0
            {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_145c(7);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3f4(8);
            }
        }
        8 => {
            if crate::game::layouts::DaPlBase::at(player as usize).unk_145c() == 0 {
                crate::platform::guest_fn!(0x8005_1AA0usize, fn(usize, u32, u8))(player, 1, 0);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80053120 - damage gate and terrain/hand-state input handling
// ---------------------------------------------------------------------------

/// Runs the player's damage gate and the per-frame terrain/hand-state input
/// handling.
///
/// The gate is open only when the global enable byte `0x8042A21F` is set and
/// no "damage mode 4" is active. It reads the frame/actor array at
/// `0x80429F50` to decide whether an enemy target is present, then either
/// clears the 180-frame damage timer (target present) or advances it. With
/// damage mode 6 active it starts the reset helper when a target is present,
/// or, when no target is present and flag `0x45` is clear, samples the
/// controller bits and updates the terrain byte `+0x348` and the five
/// hand-state timers at `+0x46C`.
///
/// # Original
/// - Ghidra: `FUN_80053120` at `0x80053120` (700 bytes)
/// - Symbol: `daPlBase_c::updateEndingDance()`
/// - Evidence: `work/ghidra/main-gb/export/80053120_FUN_80053120.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x348`, `+0x46C`..`+0x47C`, `+0x480`; sets/clears flag `0x75`;
/// calls [`da_pl_base_is_demo_type`], [`da_pl_base_set_control_demo_ending_dance`], [`da_pl_base_end_control_demo`], the controller
/// mask query `0x8006A200`, and the movement-state setters `0x8005E910`,
/// `0x8005E930`, `0x8005E960`, `0x8005E980`.
///
/// # Safety
/// `0x80429F50`, `0x80429E00` and the selected frame entry must be readable;
/// negative owner indices are not expected.
///
/// # Confidence
/// high - the branch order, the 180-frame limit, the controller masks and the
/// scene-X comparison were checked against `main.elf`.
pub unsafe fn da_pl_base_update_ending_dance(player: usize) {
    let da_pl_base_is_demo_type =
        crate::platform::guest_fn!(0x8004_DB40usize, fn(usize, u32) -> u32);
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    crate::platform::guest_fn!(0x8005_6CB0usize, fn(usize, u32))(player, 0x75);

    if platform::read_u8(W22_MODE_8042A21F) == 0 || da_pl_base_is_demo_type(player, 4) != 0 {
        return;
    }

    let array = platform::read_u32(W22_FRAME_ARRAY_80429F50) as usize;
    let index = crate::game::layouts::DActor::at(player as usize).owner_player() as i32;
    // observed 0x80053178: 32-bit `addi`/`lwzx`; wrap in u32 so a guest
    // pointer >= 0x80000000 is not sign-extended to a 64-bit host usize.
    let entry_address = (array as u32)
        .wrapping_add(4)
        .wrapping_add((index as u32).wrapping_mul(4)) as usize;
    let entry = FBase::at(entry_address).id() as usize;

    let has_target =
        crate::game::layouts::PlUnk80429f50::at(entry).unk_14() != 0 || crate::game::layouts::PlUnk80429f50::at(entry).unk_8c() != 0;

    if da_pl_base_is_demo_type(player, 6) == 0 {
        if has_target {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_480(0);
        } else {
            let frames = crate::game::layouts::DaPlBase::at(player as usize).unk_480().wrapping_add(1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_480(frames);
            if frames >= 0xB4 {
                crate::platform::guest_fn!(0x8005_2420usize, fn(usize))(player);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_480(0);
            }
        }
    } else if has_target {
        // observed 0x800531FC: the call site also loads r4 = 0, but the
        // callee ignores every argument after the player.
        crate::platform::guest_fn!(0x8005_1EF0usize, fn(usize))(player);
    } else if da_pl_base_is_status(player, 0x45) == 0 {
        crate::platform::guest_fn!(0x8005_6C70usize, fn(usize, u32))(player, 0x75);

        if platform::call1(0x8006_A200, 2) != 0 {
            crate::game::layouts::DActor::at(player as usize).set_facing(0);
        } else if platform::call1(0x8006_A200, 4) != 0 {
            crate::game::layouts::DActor::at(player as usize).set_facing(1);
        } else if platform::call1(0x8006_A200, 8) != 0 {
            platform::call2(0x8005_E910, (player + ACTOR_MOVE_STATE) as u32, 1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_474(6);
        } else if platform::call1(0x8006_A200, 0x10) != 0 {
            platform::call2(0x8005_E960, (player + ACTOR_MOVE_STATE) as u32, 0x100);
            platform::call2(0x8005_E910, (player + ACTOR_MOVE_STATE) as u32, 0x100);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_478(5);
        } else if platform::call1(0x8006_A200, 0x20) != 0 {
            platform::call2(0x8005_E960, (player + ACTOR_MOVE_STATE) as u32, 0x100);
            platform::call2(0x8005_E910, (player + ACTOR_MOVE_STATE) as u32, 0x100);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_47c(0x1E);
        } else if platform::call1(0x8006_A200, 0x40) != 0 {
            platform::call1(0x8005_E980, (player + ACTOR_MOVE_STATE) as u32);
        } else if platform::call1(0x8006_A200, 0x80) != 0 {
            let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
            // observed 0x80053348: `bc 4,1` (`ble`) selects 1 when the
            // scene threshold is at or below the player X.
            // `ble` is "not greater", so an unordered compare also selects 1.
            let on_high_ground = !(crate::game::layouts::DBgParameter::at(scene).unk_48() > crate::game::layouts::DBaseActor::at(player as usize).pos().x());
            crate::game::layouts::DActor::at(player as usize).set_facing(on_high_ground as u8);
        }

        // observed 0x80053368: five consecutive timer words, one per hand.
        let mut index = 0u32;
        while index < 5 {
            let address = player + crate::game::layouts::DaPlBase::OFFSET_UNK_46C + (index as usize) * 4;
            let timer = platform::read_u32(address);
            if timer != 0 {
                let next = timer - 1;
                platform::write_u32(address, next);
                if next == 0 {
                    // observed 0x80053380: `bc 4,1` (`ble`) selects 0x100 for
                    // timers 3 and 4; timer 2 selects 1.
                    if index.wrapping_sub(3) < 2 {
                        platform::call2(
                            0x8005_E930,
                            (player + ACTOR_MOVE_STATE) as u32,
                            0x100,
                        );
                    } else if index == 2 {
                        platform::call2(0x8005_E930, (player + ACTOR_MOVE_STATE) as u32, 1);
                    }
                }
            }
            index += 1;
        }
    } else {
        for offset in [0x46Cu32, 0x470, 0x474, 0x478, 0x47C] {
            platform::write_u32(player + offset as usize, 0);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800533E0 - damage-mode gate
// ---------------------------------------------------------------------------

/// Commits the damage interface when event flag `0x60` is set and the
/// "riding/held" exception does not apply.
///
/// The exception requires all of: bit 1 of `+0x10D8`, a live `+0x244`
/// object, a live first-word object, and the short `0x1D4` at that object's
/// `+8`. When the exception applies the function returns `0` without side
/// effects; otherwise it starts the damage interface with selector `0` (if
/// damage mode 4 is clear) and zeroes both horizontal speeds.
///
/// # Original
/// - Ghidra: `FUN_800533E0` at `0x800533E0` (176 bytes)
/// - Symbol: `daPlBase_c::setEnemyStageClearDemo()`
/// - Evidence: `work/ghidra/main-gb/export/800533e0_FUN_800533e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when the damage path ran, `0` when it was suppressed.
///
/// # Side effects
/// May call [`da_pl_base_change_demo_state`] with `0x80354BEC` and selector `0`; writes
/// `+0xEC = 0`, `+0x10C = 0`.
///
/// # Safety
/// `+0x244` and its first-word object must be valid when the flags advertise
/// them.
///
/// # Confidence
/// high - the four-part exception condition and both zero stores were checked
/// against `main.elf`.
pub unsafe fn da_pl_base_set_enemy_stage_clear_demo(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x60) == 0 {
        return 0;
    }

    let flags2 = crate::game::layouts::DaPlBase::at(player as usize).flags_10d8();
    if flags2 & 2 != 0 {
        let holder = crate::game::layouts::DActor::at(player as usize).bc().unk_58() as usize;
        if holder != 0 {
            let object = crate::game::layouts::DBgCtr::at(holder).owner() as usize;
            if object != 0 && FBase::at(object).profile_name() == 0x1D4 {
                return 0;
            }
        }
    }

    if da_pl_base_is_demo_type(player, 4) == 0 {
        da_pl_base_change_demo_state(player, IFACE_80354BEC, 0);
    }

    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W22_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W22_ZERO);
    1
}

// ---------------------------------------------------------------------------
// 0x80053540 - reset the five model-effect records
// ---------------------------------------------------------------------------

/// Resets the five 0x100-byte model-effect records at `+0x148`, `+0x1164`,
/// `+0x1208`, `+0x12AC` and `+0x1350`.
///
/// Each record is first released through `0x8008C380`. The first two then
/// receive mode `0x1FF` and coordinate mask `0xFFBEFFFE`; the last three
/// receive mode `0xBD` and mask `0`, and their `+0x2D` byte is cleared.
///
/// # Original
/// - Ghidra: `FUN_80053540` at `0x80053540` (188 bytes)
/// - Symbol: `daPlBase_c::releaseCcData()`
/// - Evidence: `work/ghidra/main-gb/export/80053540_FUN_80053540.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls to `0x8008C380`; writes the `+0x30`, `+0x2D` and `+0x34`
/// fields of each record.
///
/// # Safety
/// The five records must be readable/writable; `0x8008C380` walks their
/// linked-list words.
///
/// # Confidence
/// medium - all offsets and constants are exact; the gameplay name of the
/// records is inferred from their repeated layout.
pub unsafe fn da_pl_base_release_cc_data(player: usize) {
    platform::call1(0x8008_C380, (player + W22_EFFECT_SLOT_0) as u32);
    DActor::at(player).cc().set_unk_30(0x1FF);
    DActor::at(player).cc().set_unk_2d(0);
    DActor::at(player).cc().set_unk_34(0xFFBE_FFFE);

    platform::call1(0x8008_C380, (player + W22_EFFECT_SLOT_1) as u32);
    DaPlBase::at(player).set_unk_1194(0x1FF);
    DaPlBase::at(player).set_unk_1191(0);
    DaPlBase::at(player).set_unk_1198(0xFFBE_FFFE);

    platform::call1(0x8008_C380, (player + W22_EFFECT_SLOT_2) as u32);
    DaPlBase::at(player).set_unk_1238(0xBD);
    DaPlBase::at(player).set_unk_1235(0);
    DaPlBase::at(player).set_unk_123c(0);

    platform::call1(0x8008_C380, (player + W22_EFFECT_SLOT_3) as u32);
    DaPlBase::at(player).set_unk_12dc(0xBD);
    DaPlBase::at(player).set_unk_12d9(0);
    DaPlBase::at(player).set_unk_12e0(0);

    platform::call1(0x8008_C380, (player + W22_EFFECT_SLOT_4) as u32);
    DaPlBase::at(player).set_unk_1380(0xBD);
    DaPlBase::at(player).set_unk_137d(0);
    DaPlBase::at(player).set_unk_1384(0);
}

// ---------------------------------------------------------------------------
// 0x80053650 - copy the player transform into two effect records
// ---------------------------------------------------------------------------

/// Copies the player's four-word transform at `+0x164..+0x170` into effect
/// records 1 and 2, and derives their mode words from `+0x178`.
///
/// Record 2 (`+0x12C8`) receives the transform, the caller's byte at
/// `+0x12D9`, and `+0x12DC = 7`. Record 1 (`+0x1224`) receives the
/// same transform and byte, and `+0x1238 = [+0x178] & ~7`.
///
/// # Original
/// - Ghidra: `FUN_80053650` at `0x80053650` (80 bytes)
/// - Symbol: `daPlBase_c::setCcAtBody(int)`
/// - Evidence: `work/ghidra/main-gb/export/80053650_FUN_80053650.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: byte stored at both record `+0x2D`/`+0x2D` positions
///   (`+0x12D9` and `+0x1235`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 12 words/bytes in the two effect records.
///
/// # Safety
/// `player` must be writable through `+0x1238`.
///
/// # Confidence
/// high - `addi r5,0,7` is `li r5,7` (rA = 0 reads as zero), so `+0x12DC`
/// is the constant `7`, as the Ghidra C prints it.
pub unsafe fn da_pl_base_set_cc_at_body(player: usize, mode: u8) {
    let value = crate::game::layouts::DActor::at(player as usize).cc().unk_30();

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12c8(crate::game::layouts::DActor::at(player as usize).cc().unk_1c().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12cc(crate::game::layouts::DActor::at(player as usize).cc().unk_20().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12d0(crate::game::layouts::DActor::at(player as usize).cc().unk_24().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12d4(crate::game::layouts::DActor::at(player as usize).cc().unk_28().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12d9(mode);
    // observed: `li r5,7` (`addi r5,0,7`: rA = 0 is the literal zero, not r0).
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12dc(7);

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1224(crate::game::layouts::DActor::at(player as usize).cc().unk_1c().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1228(crate::game::layouts::DActor::at(player as usize).cc().unk_20().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_122c(crate::game::layouts::DActor::at(player as usize).cc().unk_24().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1230(crate::game::layouts::DActor::at(player as usize).cc().unk_28().to_bits());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1235(mode);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1238(value & 0xFFFF_FFF8);
}

// ---------------------------------------------------------------------------
// 0x800536B0 - enable the ten-frame effect pose
// ---------------------------------------------------------------------------

/// When event flag `0x3C` is set, copies the transform into the two effect
/// records with mode `10` and sets both duration words to `0x400`.
///
/// # Original
/// - Ghidra: `FUN_800536B0` at `0x800536B0` (80 bytes)
/// - Symbol: `daPlBase_c::setCcAtPenguinSlip()`
/// - Evidence: `work/ghidra/main-gb/export/800536b0_FUN_800536b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_cc_at_body`] with `10`; writes `+0x12E0 = 0x400` and
/// `+0x123C = 0x400`.
///
/// # Safety
/// `player` must be writable.
///
/// # Confidence
/// high - the flag test, constant and both duration stores are exact.
pub unsafe fn da_pl_base_set_cc_at_penguin_slip(player: usize) {
    if da_pl_base_is_status(player, 0x3C) != 0 {
        da_pl_base_set_cc_at_body(player, 10);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_12e0(0x400);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_123c(0x400);
    }
}

// ---------------------------------------------------------------------------
// 0x80053700 - clear the seven-frame effect pose
// ---------------------------------------------------------------------------

/// Copies the transform into the two effect records with mode `7` and clears
/// both duration words.
///
/// # Original
/// - Ghidra: `FUN_80053700` at `0x80053700` (60 bytes)
/// - Symbol: `daPlBase_c::setCcAtHipAttack()`
/// - Evidence: `work/ghidra/main-gb/export/80053700_FUN_80053700.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_cc_at_body`] with `7`; writes `+0x12E0 = 0` and `+0x123C = 0`.
///
/// # Safety
/// `player` must be writable.
///
/// # Confidence
/// high - the mode argument and both duration stores are exact.
pub unsafe fn da_pl_base_set_cc_at_hip_attack(player: usize) {
    da_pl_base_set_cc_at_body(player, 7);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12e0(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_123c(0);
}

// ---------------------------------------------------------------------------
// 0x800534B0 - bind two words into the five effect records
// ---------------------------------------------------------------------------

/// Binds word `p2` into effect records `+0x148` and `+0x1164`, and word `p3`
/// into records `+0x1208`, `+0x12AC` and `+0x1350`, each with the player.
///
/// # Original
/// - Ghidra: `FUN_800534B0` at `0x800534B0` (144 bytes)
/// - Symbol: `daPlBase_c::initCollision(sCcDatNewF*, sCcDatNewF*)`
/// - Evidence: `work/ghidra/main-gb/export/800534b0_FUN_800534b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `p2`: word bound into the first two effect records.
/// - `p3`: word bound into the last three effect records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008C3E0` five times, once per effect-record slot.
///
/// # Safety
/// The five effect-record slots and the player must be writable.
///
/// # Confidence
/// high - the five calls, their slot order and their argument words are exact;
/// the callee's gameplay role is `// unknown:`.
pub unsafe fn da_pl_base_init_collision(player: usize, p2: u32, p3: u32) {
    platform::call3(
        EFFECT_RECORD_BIND,
        (player + W22_EFFECT_SLOT_0) as u32,
        player as u32,
        p2,
    );
    platform::call3(
        EFFECT_RECORD_BIND,
        (player + W22_EFFECT_SLOT_1) as u32,
        player as u32,
        p2,
    );
    platform::call3(
        EFFECT_RECORD_BIND,
        (player + W22_EFFECT_SLOT_2) as u32,
        player as u32,
        p3,
    );
    platform::call3(
        EFFECT_RECORD_BIND,
        (player + W22_EFFECT_SLOT_3) as u32,
        player as u32,
        p3,
    );
    platform::call3(
        EFFECT_RECORD_BIND,
        (player + W22_EFFECT_SLOT_4) as u32,
        player as u32,
        p3,
    );
}

// ---------------------------------------------------------------------------
// 0x80053600 - reset the five effect records
// ---------------------------------------------------------------------------

/// Resets the five effect records by calling `0x8008C2C0` on
/// `+0x148`, `+0x1164`, `+0x1208`, `+0x12AC` and `+0x1350`.
///
/// # Original
/// - Ghidra: `FUN_80053600` at `0x80053600` (80 bytes)
/// - Symbol: `daPlBase_c::clearCcData()`
/// - Evidence: `work/ghidra/main-gb/export/80053600_FUN_80053600.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008C2C0` five times, once per effect-record slot.
///
/// # Safety
/// The five effect-record slots must be valid.
///
/// # Confidence
/// high - the five calls and their slot order are exact.
pub unsafe fn da_pl_base_clear_cc_data(player: usize) {
    platform::call1(EFFECT_RECORD_RESET, (player + W22_EFFECT_SLOT_0) as u32);
    platform::call1(EFFECT_RECORD_RESET, (player + W22_EFFECT_SLOT_1) as u32);
    platform::call1(EFFECT_RECORD_RESET, (player + W22_EFFECT_SLOT_2) as u32);
    platform::call1(EFFECT_RECORD_RESET, (player + W22_EFFECT_SLOT_3) as u32);
    platform::call1(EFFECT_RECORD_RESET, (player + W22_EFFECT_SLOT_4) as u32);
}

// ---------------------------------------------------------------------------
// 0x800536A0 - five-frame effect pose
// ---------------------------------------------------------------------------

/// Copies the transform into the two effect records with mode `5`.
///
/// # Original
/// - Ghidra: `FUN_800536A0` at `0x800536A0` (8 bytes)
/// - Symbol: `daPlBase_c::setCcAtSlip()`
/// - Evidence: `work/ghidra/main-gb/export/800536a0_FUN_800536a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_cc_at_body`] with `5`.
///
/// # Safety
/// `player` must be writable through `+0x1238`.
///
/// # Confidence
/// high - the tail call and its mode argument are exact.
pub unsafe fn da_pl_base_set_cc_at_slip(player: usize) {
    da_pl_base_set_cc_at_body(player, 5);
}

// ---------------------------------------------------------------------------
// 0x80053740 - seed the record at +0x1191 and the shadow copy
// ---------------------------------------------------------------------------

/// `setCcAtStar`: turns the player's colliders into star attack colliders.
///
/// Writes `3` to `+0x175`, writes `3` to `+0x1191` when the low three bits of
/// `+0x12DC` are clear, and copies the four transform words from `+0x1224` to
/// `+0x136C` (plus `3` to `+0x137D`) when `+0x1235` is neither `0` nor `0x0F`;
/// then sets event flag `0x84`.
///
/// # Original
/// - Ghidra: `FUN_80053740` at `0x80053740` (92 bytes)
/// - Symbol: `daPlBase_c::setCcAtStar()`
/// - Evidence: `work/ghidra/main-gb/export/80053740_FUN_80053740.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets event flag `0x84`; writes `+0x175`, `+0x1191` and the `+0x136C` copy.
///
/// # Safety
/// `player` must be writable through `+0x137D`.
///
/// # Confidence
/// high - the two guards, the four-word copy and the flag id are exact.
pub unsafe fn da_pl_base_set_cc_at_star(player: usize) {
    crate::game::layouts::DActor::at(player as usize).cc().set_unk_2d(3);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_12dc() & 7 == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1191(3);
    }
    let mode = crate::game::layouts::DaPlBase::at(player as usize).unk_1235();
    if mode != 0 && mode != 0x0F {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_136c(crate::game::layouts::DaPlBase::at(player as usize).unk_1224());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1370(crate::game::layouts::DaPlBase::at(player as usize).unk_1228());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1374(crate::game::layouts::DaPlBase::at(player as usize).unk_122c());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1378(crate::game::layouts::DaPlBase::at(player as usize).unk_1230());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_137d(3);
    }
    da_pl_base_on_status(player, 0x84);
}

// ---------------------------------------------------------------------------
// 0x800537A0 - seventeen-frame effect pose
// ---------------------------------------------------------------------------

/// Copies the transform into the two effect records with mode `0x11`.
///
/// # Original
/// - Ghidra: `FUN_800537A0` at `0x800537A0` (8 bytes)
/// - Symbol: `daPlBase_c::setCcAtCannon()`
/// - Evidence: `work/ghidra/main-gb/export/800537a0_FUN_800537a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_cc_at_body`] with `0x11`.
///
/// # Safety
/// `player` must be writable through `+0x1238`.
///
/// # Confidence
/// high - the tail call and its mode argument are exact.
pub unsafe fn da_pl_base_set_cc_at_cannon(player: usize) {
    da_pl_base_set_cc_at_body(player, 0x11);
}

// ---------------------------------------------------------------------------
// 0x800537B0 - mirror run state into the five effect records
// ---------------------------------------------------------------------------

/// `entryCollision`: registers the player's colliders for this frame.
///
/// When event flags `4` and `6` are both clear, mirrors the run-state byte
/// from [`da_pl_base_get_cc_line_kind`] into the five effect records (XOR `3` when `+0x1235`
/// is `8`), copies the `+0x38F` byte into three run-state fields, drives the
/// `+0x180` flag bit from event flag `0x74`, and stops each record whose mode
/// condition holds.
///
/// # Original
/// - Ghidra: `FUN_800537B0` at `0x800537B0` (296 bytes)
/// - Symbol: `daPlBase_c::entryCollision()`
/// - Evidence: `work/ghidra/main-gb/export/800537b0_FUN_800537b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1E7`, `+0x1E8`, `+0x12A7`, `+0x12A8`, `+0x13EF`, `+0x13F0`,
/// `+0x180` and calls `0x8008C330` on the active effect records.
///
/// # Safety
/// `player` must be writable through `+0x13F0`.
///
/// # Confidence
/// high - the flag gate, the XOR, the five stop conditions and every store
/// are exact.
pub unsafe fn da_pl_base_entry_collision(player: usize) {
    if da_pl_base_is_status(player, 4) != 0 || da_pl_base_is_status(player, 6) != 0 {
        return;
    }

    let mut state = da_pl_base_get_cc_line_kind(player);
    crate::game::layouts::DActor::at(player as usize).cc().set_unk_9f(state);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1235() == 8 {
        state ^= 3;
    }
    let owner = crate::game::layouts::DActor::at(player as usize).layer();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12a7(state);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13ef(state);
    crate::game::layouts::DActor::at(player as usize).cc().set_unk_a0(owner);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_12a8(owner);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f0(owner);

    if da_pl_base_is_status(player, 0x74) != 0 {
        crate::game::layouts::DActor::at(player as usize).cc().set_unk_38(crate::game::layouts::DActor::at(player as usize).cc().unk_38() | 1);
    } else {
        crate::game::layouts::DActor::at(player as usize).cc().set_unk_38(crate::game::layouts::DActor::at(player as usize).cc().unk_38() & 0xFFFE);
    }

    if da_pl_base_is_status(player, 0x7A) == 0 {
        platform::call1(EFFECT_RECORD_STOP, (player + W22_EFFECT_SLOT_0) as u32);
        if da_pl_base_is_status(player, 0x78) != 0 {
            platform::call1(EFFECT_RECORD_STOP, (player + W22_EFFECT_SLOT_1) as u32);
        }
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1235() != 0 {
        platform::call1(EFFECT_RECORD_STOP, (player + W22_EFFECT_SLOT_2) as u32);
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_12d9() != 0 {
        platform::call1(EFFECT_RECORD_STOP, (player + W22_EFFECT_SLOT_3) as u32);
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_137d() != 0 {
        platform::call1(EFFECT_RECORD_STOP, (player + W22_EFFECT_SLOT_4) as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800540F0 - three-state +0x394 timer dispatcher
// ---------------------------------------------------------------------------

/// `calcReductionScale`: steps the shrink and grow animation of the scale.
///
/// Dispatches on the `+0x394` word: `1` becomes `2`; `2` calls actor slot
/// `+0x114`; `3` counts `+0x398` down through the `0x8015F480` helper with the
/// paired tables [`RANGE_LO_TABLE_802EEB60`]/[`RANGE_HI_TABLE_802EEB70`], and
/// clears `+0x394` when the count reaches zero.
///
/// # Original
/// - Ghidra: `FUN_800540F0` at `0x800540F0` (196 bytes)
/// - Symbol: `daPlBase_c::calcReductionScale()`
/// - Evidence: `work/ghidra/main-gb/export/800540f0_FUN_800540f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x394` and `+0x398`; may call actor slot `+0x114` and `0x8015F480`.
///
/// # Safety
/// `player` must be writable through `+0x398` and its vtable must be valid.
///
/// # Confidence
/// medium - the branch tree, table indices and countdown are exact, but the
/// `0x8015F480` helper and the slot `+0x114` identity are `// unknown:`.
pub unsafe fn da_pl_base_calc_reduction_scale(player: usize) {
    let state = crate::game::layouts::DaPlBase::at(player as usize).unk_394() as i32;
    if state == 1 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_394(2);
    } else if state == 2 {
        let vtable = platform::read_u32(player + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let method = ActUnk800540f0VtableView::at(vtable).unk_114() as usize;
        // observed 0x80054130: `r3` is still the player.
        platform::call1(method, player as u32);
    } else if state == 3 {
        let count = crate::game::layouts::DaPlBase::at(player as usize).unk_398();
        if count != 0 {
            let index = (count - 1) as usize * 4;
            let lo = read_f32(RANGE_LO_TABLE_802EEB60 + index) as f64;
            let hi = read_f32(RANGE_HI_TABLE_802EEB70 + index) as f64;
            if call_f64_u32(RANGE_F64_CALL, lo, hi, (player + 0x39C) as u32) != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_398(count - 1);
            }
        }
        if crate::game::layouts::DaPlBase::at(player as usize).unk_398() == 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_394(0);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800541C0 - symmetric three-float fill
// ---------------------------------------------------------------------------

/// Writes `1.0 + f`, `1.0 - f` and `1.0 + f` into `out`, `out + 4` and
/// `out + 8`, where `f` is the float at `object + 0x39C`.
///
/// # Original
/// - Ghidra: `FUN_800541C0` at `0x800541C0` (32 bytes)
/// - Symbol: `daPlBase_c::getReductionModelScale()`
/// - Evidence: `work/ghidra/main-gb/export/800541c0_FUN_800541c0.c`
///
/// # Arguments
/// - `out`: three writable floats.
/// - `object`: object holding the float at `+0x39C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three floats at `out`.
///
/// # Safety
/// `out..out + 12` must be writable and `object + 0x39C` readable.
///
/// # Confidence
/// high - the `1.0f` constant (`0x8042B874`, `r2 - 0x780C`) was re-read from
/// `work/dol/main.elf` and the three stores are exact.
pub unsafe fn da_pl_base_get_reduction_model_scale(out: usize, object: usize) {
    let f = DaPlBase::at(object).unk_39c();
    write_f32(out, 1.0 + f);
    write_f32(out + 4, 1.0 - f);
    write_f32(out + 8, 1.0 + f);
}

// ---------------------------------------------------------------------------
// 0x800541E0 - store the +0x3A8/+0x3AC pair
// ---------------------------------------------------------------------------

/// Stores `p2` at `+0x3A8` and `p3` at `+0x3AC`.
///
/// # Original
/// - Ghidra: `FUN_800541E0` at `0x800541E0` (12 bytes)
/// - Symbol: `daPlBase_c::setNoHitPlayer(const daPlBase_c*, int)`
/// - Evidence: `work/ghidra/main-gb/export/800541e0_FUN_800541e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `p2`: word stored at `+0x3A8`.
/// - `p3`: word stored at `+0x3AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3A8` and `+0x3AC`.
///
/// # Safety
/// `player` must be writable through `+0x3AC`.
///
/// # Confidence
/// high - the two stores are exact.
pub unsafe fn da_pl_base_set_no_hit_player(player: usize, p2: u32, p3: u32) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_3a8(p2);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_3ac(p3);
}

// ---------------------------------------------------------------------------
// 0x800541F0 - count down +0x3AC, then clear +0x3A8
// ---------------------------------------------------------------------------

/// Decrements `+0x3AC` when it is non-zero; when it reaches zero, clears
/// `+0x3A8`.
///
/// # Original
/// - Ghidra: `FUN_800541F0` at `0x800541F0` (44 bytes)
/// - Symbol: `daPlBase_c::updateNoHitPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/800541f0_FUN_800541f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3AC` and, on reaching zero, `+0x3A8`.
///
/// # Safety
/// `player` must be writable through `+0x3AC`.
///
/// # Confidence
/// high - the decrement and the zero-gated clear are exact.
pub unsafe fn da_pl_base_update_no_hit_player(player: usize) {
    let count = crate::game::layouts::DaPlBase::at(player as usize).unk_3ac() as i32;
    if count != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3ac((count - 1) as u32);
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).unk_3ac() as i32) == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3a8(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80054230 - raise flag 0x23 and store a word at +0x1010
// ---------------------------------------------------------------------------

/// Sets event flag `0x23` and stores `*source` at `+0x1010`.
///
/// # Original
/// - Ghidra: `FUN_80054230` at `0x80054230` (68 bytes)
/// - Symbol: `daPlBase_c::setHipAttackDamagePlayer(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80054230_FUN_80054230.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `source`: readable word pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets event flag `0x23`; writes `+0x1010`.
///
/// # Safety
/// `source` must be readable and `player` writable through `+0x1010`.
///
/// # Confidence
/// high - the flag id and the indirect store are exact.
pub unsafe fn da_pl_base_set_hip_attack_damage_player(player: usize, source: usize) {
    da_pl_base_on_status(player, 0x23);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1010(FBase::at(source).id());
}

// ---------------------------------------------------------------------------
// 0x800542D0 - count down +0x1124, then clear +0x240
// ---------------------------------------------------------------------------

/// Returns immediately when `+0x1124` is zero; otherwise decrements it and,
/// when it reaches zero, clears `+0x240`.
///
/// # Original
/// - Ghidra: `FUN_800542D0` at `0x800542D0` (36 bytes)
/// - Symbol: `daPlBase_c::calcNoHitObjBgTimer()`
/// - Evidence: `work/ghidra/main-gb/export/800542d0_FUN_800542d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1124` and, on reaching zero, `+0x240`.
///
/// # Safety
/// `player` must be writable through `+0x1124`.
///
/// # Confidence
/// high - the zero early-out and the countdown branch are exact.
pub unsafe fn da_pl_base_calc_no_hit_obj_bg_timer(player: usize) {
    let count = crate::game::layouts::DaPlBase::at(player as usize).unk_1124();
    if count == 0 {
        return;
    }
    let next = count - 1;
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1124(next);
    if next == 0 {
        crate::game::layouts::DActor::at(player as usize).bc().set_unk_54(0);
    }
}

// ---------------------------------------------------------------------------
// 0x80054300 - shift the 11-word history register down
// ---------------------------------------------------------------------------

/// Snapshots `+0x10D4`/`+0x10D8`/`+0x1104`, shifts the eleven history words at
/// `+0x10E8..+0x1108` down by one word, and writes the low bit of `+0x10D4`
/// into `+0x10E4`.
///
/// # Original
/// - Ghidra: `FUN_80054300` at `0x80054300` (104 bytes)
/// - Symbol: `daPlBase_c::setOldBGCross()`
/// - Evidence: `work/ghidra/main-gb/export/80054300_FUN_80054300.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10DC`, `+0x10E0`, the eleven history words and `+0x10E4`.
///
/// # Safety
/// `player` must be writable through `+0x1108`.
///
/// # Confidence
/// high - all twelve stores follow the listed word order exactly.
pub unsafe fn da_pl_base_set_old_bg_cross(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10dc(crate::game::layouts::DaPlBase::at(player as usize).flags_10d4());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10e0(crate::game::layouts::DaPlBase::at(player as usize).flags_10d8());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1108(crate::game::layouts::DaPlBase::at(player as usize).unk_1104());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1104(crate::game::layouts::DaPlBase::at(player as usize).unk_1100());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1100(crate::game::layouts::DaPlBase::at(player as usize).unk_10fc());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10fc(crate::game::layouts::DaPlBase::at(player as usize).unk_10f8());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10f8(crate::game::layouts::DaPlBase::at(player as usize).unk_10f4());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10f4(crate::game::layouts::DaPlBase::at(player as usize).unk_10f0());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10f0(crate::game::layouts::DaPlBase::at(player as usize).unk_10ec());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10ec(crate::game::layouts::DaPlBase::at(player as usize).unk_10e8());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10e8(crate::game::layouts::DaPlBase::at(player as usize).unk_10e4());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10e4(crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1);
}

// ---------------------------------------------------------------------------
// 0x80054370 - clear the flags and re-seed the history tail
// ---------------------------------------------------------------------------

/// Shifts the history register with [`da_pl_base_set_old_bg_cross`], zeroes `+0x10D4` and
/// `+0x10D8`, carries `+0x110C` into `+0x1110`, and re-seeds the `+0x10C4..`
/// floats and the `+0x1114`/`+0x1118` pair with `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80054370` at `0x80054370` (104 bytes)
/// - Symbol: `daPlBase_c::clearBgCheckInfo()`
/// - Evidence: `work/ghidra/main-gb/export/80054370_FUN_80054370.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_old_bg_cross`]; writes the flag words, `+0x110C..+0x1110` and the
/// `+0x10C4..+0x10D0` float block.
///
/// # Safety
/// `player` must be writable through `+0x111C`.
///
/// # Confidence
/// high - the shift call, the `0.0f` word (`0x8042B878`, `r2 - 0x7808`) and
/// every store are exact.
pub unsafe fn da_pl_base_clear_bg_check_info(player: usize) {
    da_pl_base_set_old_bg_cross(player);
    crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d8(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1110(crate::game::layouts::DaPlBase::at(player as usize).unk_110c());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_110c(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c4(W22_ZERO);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c8(W22_ZERO);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10cc(W22_ZERO);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10d0(W22_ZERO);
    crate::game::layouts::DaPlBase::at(player as usize).set_state(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1140(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1114(W22_ZERO);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1118(W22_ZERO);
}

// ---------------------------------------------------------------------------
// 0x800543E0 - movement-state reset dispatcher
// ---------------------------------------------------------------------------

/// `bgCheck`: runs the frame's terrain collision for the player.
///
/// Clears event flags `0x87`/`0x86`/`0x2C`/`0x5D`, snapshots `+0xB0` into
/// `+0x1120` when flag bit `1` is set, runs [`da_pl_base_clear_bg_check_info`] and the counter at
/// `+0x1134`, then dispatches `0x80055810` (when `mode == 1`), `0x800544F0`
/// plus actor slot `+0xFC` and [`da_pl_base_check_damage_bg`] plus actor slot `+0x100` each
/// gated on event flag `0x7E` being clear, with `0x80055330` always called.
///
/// # Original
/// - Ghidra: `FUN_800543E0` at `0x800543E0` (252 bytes)
/// - Symbol: `daPlBase_c::bgCheck(int)`
/// - Evidence: `work/ghidra/main-gb/export/800543e0_FUN_800543e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: `1` also runs `0x80055810`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears four event flags, shifts the history register, ticks the `+0x1134`
/// counter and dispatches the gated callees and actor slots.
///
/// # Safety
/// `player` must be writable through `+0x1140` and its vtable must be valid.
///
/// # Confidence
/// high - the flag clears, the snapshot, the counter tick and the four branch
/// gates are exact; the `0x800544F0`/`0x80055330`/`0x80055810` callee roles
/// are `// unknown:`.
pub unsafe fn da_pl_base_bg_check(player: usize, mode: u32) {
    da_pl_base_off_status(player, 0x87);
    da_pl_base_off_status(player, 0x86);
    da_pl_base_off_status(player, 0x2C);
    da_pl_base_off_status(player, 0x5D);
    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1120(crate::game::layouts::DBaseActor::at(player as usize).pos().y().to_bits());
    }
    da_pl_base_clear_bg_check_info(player);
    let _ = int_s_lib_calc_timer_int((player + 0x1134) as *mut u32);
    if mode == 1 {
        platform::call1(0x8005_5810, player as u32);
    }
    if da_pl_base_is_status(player, 0x7E) == 0 {
        platform::call1(0x8005_44F0, player as u32);
        let _ = call_actor_slot1(player, 0xFC);
    }
    platform::call1(0x8005_5330, player as u32);
    if da_pl_base_is_status(player, 0x7E) == 0 {
        da_pl_base_check_damage_bg(player);
    }
    let _ = call_actor_slot1(player, 0x100);
}

// ---------------------------------------------------------------------------
// 0x80054EF0 - indexed-entry predicate over the +0x250 table
// ---------------------------------------------------------------------------

/// `isCarryObjBgCarried`: whether a moving collision under the player carries the held
/// object.
///
/// Looks up the entry `*(player + (index & 0xFF) * 4 + 0x250)`; when it is
/// non-null, writes the `entry[0x28] - entry[0x2A]` float difference into the
/// matching `+0x1114` word, and returns `1` only when the entry's `0x800` flag
/// is set, its first word is non-zero and `0x80065FC0` accepts it.
///
/// # Original
/// - Ghidra: `FUN_80054EF0` at `0x80054EF0` (140 bytes)
/// - Symbol: `daPlBase_c::isCarryObjBgCarried(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80054ef0_FUN_80054ef0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `index`: table index, masked to its low byte.
///
/// # Returns
/// `1` when the entry passes every test, `0` otherwise.
///
/// # Side effects
/// Writes the difference float into `player + (index & 0xFF) * 4 + 0x1114`
/// whenever the entry pointer is non-null.
///
/// # Safety
/// `player` must be writable through the indexed `+0x1114` word, and the
/// entry pointed to by the `+0x250` table must be valid.
///
/// # Confidence
/// medium - the offsets, the `0x800` mask test and the store are exact, but
/// the `0x80065FC0` callee's role is `// unknown:`.
pub unsafe fn da_pl_base_is_carry_obj_bg_carried(player: usize, index: u32) -> u32 {
    let offset = (index & 0xFF) as usize * 4;
    let entry = platform::read_u32(player + crate::game::layouts::DActor::OFFSET_BC + 0x64 + offset) as usize;
    if entry != 0 {
        let diff = DBgCtr::at(entry).mid().x() - DBgCtr::at(entry).prev_mid().x();
        write_f32(player + crate::game::layouts::DaPlBase::OFFSET_UNK_1114 + offset, diff);
        if DBgCtr::at(entry).flags() & 0x800 != 0
            && crate::game::layouts::DBgCtr::at(entry).owner() != 0
            && platform::call2(ENTRY_PREDICATE, crate::game::layouts::DBgCtr::at(entry).owner(), 0) != 0
        {
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800552D0 - speed plus the indexed scale table
// ---------------------------------------------------------------------------

/// Returns `*(player + 0xB0) + SCALE_TABLE_802EEB80[slot_result & 0xFF]`,
/// where `slot_result` comes from actor slot `+0xE8` called with `-1`.
///
/// # Original
/// - Ghidra: `FUN_800552D0` at `0x800552D0` (84 bytes)
/// - Symbol: `daPlBase_c::getWaterCheckPosY()`
/// - Evidence: `work/ghidra/main-gb/export/800552d0_FUN_800552d0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// The speed plus the indexed table scale.
///
/// # Side effects
/// Calls actor slot `+0xE8` with `0xFFFF_FFFF`.
///
/// # Safety
/// `player` must be readable and its vtable must be valid.
///
/// # Confidence
/// medium - the slot call and the table index are exact, but the slot's
/// gameplay meaning is inferred.
pub unsafe fn da_pl_base_get_water_check_pos_y(player: usize) -> f32 {
    let slot_result = call_actor_slot(player, 0xE8, 0xFFFF_FFFF);
    let scale = read_f32(SCALE_TABLE_802EEB80 + (slot_result & 0xFF) as usize * 4);
    crate::game::layouts::DBaseActor::at(player as usize).pos().y() + scale
}

// ---------------------------------------------------------------------------
// 0x80055530 - copy the +0x2CC pair into +0x1148/+0x1149
// ---------------------------------------------------------------------------

/// `checkDamageBg`: notes damage from the terrain the player is touching.
///
/// When event flags `4`, `6`, `0x53` and `0x6F` are all clear (and either no
/// damage mode is active or damage mode `5` is), copies the bytes at
/// `+0x2CC`/`+0x2CD` into `+0x1148`/`+0x1149`, forcing `1`/`7` when `+0x114A`
/// is `3` and `1`/`8` when it is `4`.
///
/// # Original
/// - Ghidra: `FUN_80055530` at `0x80055530` (232 bytes)
/// - Symbol: `daPlBase_c::checkDamageBg()`
/// - Evidence: `work/ghidra/main-gb/export/80055530_FUN_80055530.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1148` and `+0x1149` when the flag/damage gate passes.
///
/// # Safety
/// `player` must be writable through `+0x1149`.
///
/// # Confidence
/// high - the four-flag gate, the damage condition and both forced pairs are
/// exact.
pub unsafe fn da_pl_base_check_damage_bg(player: usize) {
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_is_demo_all = crate::platform::guest_fn!(0x8004_DDE0usize, fn(usize) -> u32);
    let da_pl_base_is_demo_type =
        crate::platform::guest_fn!(0x8004_DB40usize, fn(usize, u32) -> u32);
    if da_pl_base_is_status(player, 4) != 0
        || da_pl_base_is_status(player, 6) != 0
        || da_pl_base_is_status(player, 0x53) != 0
        || da_pl_base_is_status(player, 0x6F) != 0
    {
        return;
    }
    if da_pl_base_is_demo_all(player) != 0 && da_pl_base_is_demo_type(player, 5) == 0 {
        return;
    }

    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1148(crate::game::layouts::DActor::at(player as usize).bc().unk_e0());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1149(DActor::at(player).bc().unk_e1());
    let mode = crate::game::layouts::DaPlBase::at(player as usize).unk_114a();
    if mode == 3 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1148(1);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1149(7);
    } else if mode == 4 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1148(1);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1149(8);
    }
}

// ---------------------------------------------------------------------------
// 0x80055620 - consume the +0x1148/+0x1149 request pair
// ---------------------------------------------------------------------------

/// `setBgDamage`: applies the damage noted by `checkDamageBg`.
///
/// When `+0x1148` is clear, returns `0`. Otherwise clears `+0x1148`, maps the
/// byte at `+0x1149` to a mode (`7`â†’`7`, `8`â†’`10`, `9`â†’`11`, else `1`), and
/// calls actor slot `+0x450` with `(player, 0, mode)` - except that mode `1`
/// returns `0` when actor slot `+0x3F0` is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80055620` at `0x80055620` (208 bytes)
/// - Symbol: `daPlBase_c::setBgDamage()`
/// - Evidence: `work/ghidra/main-gb/export/80055620_FUN_80055620.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `0` or the actor slot `+0x450` result.
///
/// # Side effects
/// Clears `+0x1148`; may call actor slots `+0x3F0` and `+0x450`.
///
/// # Safety
/// `player` must be writable through `+0x1149` and its vtable must be valid.
///
/// # Confidence
/// high - the byte-to-mode map and both slot ids are exact.
pub unsafe fn da_pl_base_set_bg_damage(player: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1148() == 0 {
        return 0;
    }
    let request = crate::game::layouts::DaPlBase::at(player as usize).unk_1149();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1148(0);

    let mode = match request {
        7 => 7,
        8 => 10,
        9 => 11,
        _ => 1,
    };
    if mode == 1 && call_actor_slot1(player, 0x3F0) != 0 {
        return 0;
    }
    call_actor_slot3(player, 0x450, 0, mode as u32)
}

// ---------------------------------------------------------------------------
// 0x800557E0 - flag-word mask test from the 0x8042B9E8 table
// ---------------------------------------------------------------------------

/// `0x8042B9E8` - flag-mask `u32` table at `r2 - 0x7698` read by
/// [`da_pl_base_check_bg_cross_wall`].
const FLAG_MASK_TABLE_8042B9E8: usize = 0x8042_B9E8;

/// Tests `+0x10D4` against [`FLAG_MASK_TABLE_8042B9E8`][`(index & 0xFF)`] and
/// returns `1` when the masked value is non-zero (`(-v | v) >> 31`), else `0`.
///
/// # Original
/// - Ghidra: `FUN_800557E0` at `0x800557E0` (36 bytes)
/// - Symbol: `daPlBase_c::checkBGCrossWall(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800557e0_FUN_800557e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `index`: mask-table index, masked to its low byte.
///
/// # Returns
/// `1` when `(flags & mask) != 0`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must be readable.
///
/// # Confidence
/// high - the table address (`r2 - 0x7698`), the mask test and the sign-fold
/// shift are exact; table contents were re-read from `work/dol/main.elf`.
pub unsafe fn da_pl_base_check_bg_cross_wall(player: usize, index: u32) -> u32 {
    // observed: `addi r4,r2,-30360`: r2 - 0x7698 = 0x8042B9E8 (the shared
    // `FLAG_MASK_TABLE_8042BAE8` constant is 0x100 too high).
    let mask = platform::read_u32(FLAG_MASK_TABLE_8042B9E8 + (index & 0xFF) as usize * 4);
    let value = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & mask;
    (0u32.wrapping_sub(value) | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x80057C80 - clear flag 0xAC, rotate +0x1084 into +0x1088
// ---------------------------------------------------------------------------

/// Clears event flag `0xAC`, copies the word at `+0x1084` into `+0x1088`, and
/// zeroes `+0x1084`.
///
/// # Original
/// - Ghidra: `FUN_80057C80` at `0x80057C80` (64 bytes)
/// - Symbol: `daPlBase_c::clearFollowMameKuribo()`
/// - Evidence: `work/ghidra/main-gb/export/80057c80_FUN_80057c80.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one event flag; writes `+0x1088` and `+0x1084`.
///
/// # Safety
/// `player` must be writable through `+0x1088`.
///
/// # Confidence
/// high - the flag id, both stores and their order are literal in the export.
pub unsafe fn da_pl_base_clear_follow_mame_kuribo(player: usize) {
    da_pl_base_off_status(player, 0xAC);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1088(crate::game::layouts::DaPlBase::at(player as usize).unk_1084());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1084(0);
}

// ---------------------------------------------------------------------------
// 0x80057CC0 - return the +0x1088 scratch word
// ---------------------------------------------------------------------------

/// Returns the word that [`da_pl_base_clear_follow_mame_kuribo`] rotates into `+0x1088`.
///
/// # Original
/// - Ghidra: `FUN_80057CC0` at `0x80057CC0` (8 bytes)
/// - Symbol: `daPlBase_c::getFollowMameKuribo()`
/// - Evidence: `work/ghidra/main-gb/export/80057cc0_FUN_80057cc0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// The `u32` at `+0x1088`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must be readable through `+0x1088`.
///
/// # Confidence
/// high - a single load at a literal offset.
pub unsafe fn da_pl_base_get_follow_mame_kuribo(player: usize) -> u32 {
    crate::game::layouts::DaPlBase::at(player as usize).unk_1088()
}

// ---------------------------------------------------------------------------
// 0x80057CD0 - both event flags 0x53 and 0x64 clear
// ---------------------------------------------------------------------------

/// Returns `1` when event flags `0x53` and `0x64` are both clear.
///
/// # Original
/// - Ghidra: `FUN_80057CD0` at `0x80057CD0` (88 bytes)
/// - Symbol: `daPlBase_c::isMaskDraw()`
/// - Evidence: `work/ghidra/main-gb/export/80057cd0_FUN_80057cd0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when both flags are clear, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must be readable through the event-flag array at `+0x1014`.
///
/// # Confidence
/// high - the two flag ids and the short-circuit order are explicit.
pub unsafe fn da_pl_base_is_mask_draw(player: usize) -> u32 {
    if da_pl_base_is_status(player, 0x53) == 0 && da_pl_base_is_status(player, 100) == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80057D70 - gate flag 0x58 on flag 0x59 and two speeds
// ---------------------------------------------------------------------------

/// Maintains event flag `0x58` from event flag `0x59` and two player speeds.
///
/// Flag `0x58` is cleared when flag `0x59` is clear or when the field at
/// `+0xEC` is above `0.0` (the `r2 - 0x7808` constant is `0.0f`). Otherwise the
/// function returns while `0x58` is already set, returns while `+0x1160` is
/// below the position Y at `+0xB0`, and sets `0x58` when that test passes.
///
/// # Original
/// - Ghidra: `FUN_80057D70` at `0x80057D70` (144 bytes)
/// - Symbol: `daPlBase_c::updateRideNat()`
/// - Evidence: `work/ghidra/main-gb/export/80057d70_FUN_80057d70.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May set or clear event flag `0x58`.
///
/// # Safety
/// `player` must be readable through `+0x1160` and `+0xB0`.
///
/// # Confidence
/// medium - the flag flow is literal; the `0.0f` constant was recovered from
/// `r2 - 0x7808` and the two float roles are inferred from the sibling motion
/// code.
pub unsafe fn da_pl_base_update_ride_nat(player: usize) {
    if da_pl_base_is_status(player, 0x59) == 0 || 0.0 < crate::game::layouts::DBaseActor::at(player as usize).speed().y() {
        da_pl_base_off_status(player, 0x58);
        return;
    }
    if da_pl_base_is_status(player, 0x58) != 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1160() < crate::game::layouts::DBaseActor::at(player as usize).pos().y() {
        return;
    }
    da_pl_base_on_status(player, 0x58);
}

// ---------------------------------------------------------------------------
// 0x80057E00 - playback-blocked predicate
// ---------------------------------------------------------------------------

/// Reports whether interface playback is blocked for the given mode.
///
/// Mode `1` is blocked by event flag `0x75`; every mode is blocked by event
/// flag `0xB5`.
///
/// # Original
/// - Ghidra: `FUN_80057E00` at `0x80057E00` (104 bytes)
/// - Symbol: `daPlBase_c::isSoundOff(daPlBase_c::SoundOffCheck_e)`
/// - Evidence: `work/ghidra/main-gb/export/80057e00_FUN_80057e00.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: playback mode; only `1` is special.
///
/// # Returns
/// `1` when playback is blocked, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player` must be readable through the event-flag array.
///
/// # Confidence
/// high - both flag ids and the mode test are literal.
pub unsafe fn da_pl_base_is_sound_off(player: usize, mode: u32) -> u32 {
    if mode == 1 && da_pl_base_is_status(player, 0x75) != 0 {
        return 1;
    }
    if da_pl_base_is_status(player, 0xB5) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80057E70 - dispatch interface slot +0x24
// ---------------------------------------------------------------------------

/// Calls interface slot `+0x24` with `(receiver, param_2, 0)` when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// # Original
/// - Ghidra: `FUN_80057E70` at `0x80057E70` (96 bytes)
/// - Symbol: `daPlBase_c::startSoundPlayer( unsigned long, daPlBase_c::SoundOffCheck_e )`
/// - Evidence: `work/ghidra/main-gb/export/80057e70_FUN_80057e70.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0xDEC` is the interface receiver.
/// - `param_2`: forwarded as the second argument.
/// - `mode`: forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through slot `+0x24`.
///
/// # Safety
/// `player + 0xDEC` must hold a live vtable pointer.
///
/// # Confidence
/// high - the predicate call, receiver and slot offset are literal.
pub unsafe fn da_pl_base_start_sound_player_80057e70(player: usize, param_2: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = call_interface_slot2(player + INTERFACE_0DEC, 0x24, param_2, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80057EE0 - dispatch interface slot +0x30
// ---------------------------------------------------------------------------

/// Calls interface slot `+0x30` with `(receiver, param_2, param_3, 0)` when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// # Original
/// - Ghidra: `FUN_80057EE0` at `0x80057EE0` (112 bytes)
/// - Symbol: `daPlBase_c::startSoundPlayer(unsigned long, short, daPlBase_c::SoundOffCheck_e)`
/// - Evidence: `work/ghidra/main-gb/export/80057ee0_FUN_80057ee0.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0xDEC` is the interface receiver.
/// - `param_2`: forwarded as the second argument.
/// - `param_3`: forwarded as the third argument.
/// - `mode`: forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through slot `+0x30`.
///
/// # Safety
/// `player + 0xDEC` must hold a live vtable pointer.
///
/// # Confidence
/// high - the predicate call, receiver and slot offset are literal.
pub unsafe fn da_pl_base_start_sound_player(player: usize, param_2: u32, param_3: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = call_interface_slot3(player + INTERFACE_0DEC, 0x30, param_2, param_3, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80057F60 - dispatch interface slot +0x28
// ---------------------------------------------------------------------------

/// Calls interface slot `+0x28` with `(receiver, param_2, 0)` when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// # Original
/// - Ghidra: `FUN_80057F60` at `0x80057F60` (96 bytes)
/// - Symbol: `daPlBase_c::holdSoundPlayer(unsigned long, daPlBase_c::SoundOffCheck_e)`
/// - Evidence: `work/ghidra/main-gb/export/80057f60_FUN_80057f60.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0xDEC` is the interface receiver.
/// - `param_2`: forwarded as the second argument.
/// - `mode`: forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through slot `+0x28`.
///
/// # Safety
/// `player + 0xDEC` must hold a live vtable pointer.
///
/// # Confidence
/// high - the predicate call, receiver and slot offset are literal.
pub unsafe fn da_pl_base_hold_sound_player_80057f60(player: usize, param_2: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = call_interface_slot2(player + INTERFACE_0DEC, 0x28, param_2, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80057FD0 - dispatch interface slot +0x34
// ---------------------------------------------------------------------------

/// Calls interface slot `+0x34` with `(receiver, param_2, param_3, 0)` when
/// [`da_pl_base_is_sound_off`] says playback is not blocked.
///
/// # Original
/// - Ghidra: `FUN_80057FD0` at `0x80057FD0` (112 bytes)
/// - Symbol: `daPlBase_c::holdSoundPlayer(unsigned long, short, daPlBase_c::SoundOffCheck_e)`
/// - Evidence: `work/ghidra/main-gb/export/80057fd0_FUN_80057fd0.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0xDEC` is the interface receiver.
/// - `param_2`: forwarded as the second argument.
/// - `param_3`: forwarded as the third argument.
/// - `mode`: forwarded to [`da_pl_base_is_sound_off`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through slot `+0x34`.
///
/// # Safety
/// `player + 0xDEC` must hold a live vtable pointer.
///
/// # Confidence
/// high - the predicate call, receiver and slot offset are literal.
pub unsafe fn da_pl_base_hold_sound_player_80057fd0(player: usize, param_2: u32, param_3: u32, mode: u32) {
    if da_pl_base_is_sound_off(player, mode) == 0 {
        let _ = call_interface_slot3(player + INTERFACE_0DEC, 0x34, param_2, param_3, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80058110 - spawn an effect with the absolute speed as position
// ---------------------------------------------------------------------------

/// Calls `0x8019A6D0` with the absolute value of the speed at `+0x10C`, the
/// interface object at `+0xDEC` and `param_2` when playback is not blocked.
///
/// # Original
/// - Ghidra: `FUN_80058110` at `0x80058110` (96 bytes)
/// - Symbol: `daPlBase_c::startFootSoundPlayer(unsigned long)`
/// - Evidence: `work/ghidra/main-gb/export/80058110_FUN_80058110.c`
///
/// # Arguments
/// - `player`: gameplay player object; `+0x10C` is the speed and `+0xDEC` the
///   interface object passed to the spawner.
/// - `param_2`: effect id forwarded in `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn one effect through `0x8019A6D0`.
///
/// # Safety
/// The interface object must be live and the `f64` ABI must match.
///
/// # Confidence
/// medium - the predicate, `fabs` and argument order are explicit; the spawner
/// takes the value as `f64` per the Ghidra prototype, matching
/// `src/game/worldmap.rs`.
pub unsafe fn da_pl_base_start_foot_sound_player(player: usize, param_2: u32) {
    if da_pl_base_is_sound_off(player, 1) == 0 {
        call_f64_u32_u32_u32(
            SPAWN_8019A6D0,
            crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs() as f64,
            (player + INTERFACE_0DEC) as u32,
            param_2,
            0,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x800581A0 - clear counter byte +0x1080
// ---------------------------------------------------------------------------

/// Stores zero in the counter byte at `+0x1080`.
///
/// # Original
/// - Ghidra: `FUN_800581A0` at `0x800581A0` (12 bytes)
/// - Symbol: `daPlBase_c::clearTreadCount()`
/// - Evidence: `work/ghidra/main-gb/export/800581a0_FUN_800581a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte.
///
/// # Safety
/// `player` must be writable through `+0x1080`.
///
/// # Confidence
/// high - a single byte store at a literal offset.
pub unsafe fn da_pl_base_clear_tread_count(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1080(0);
}

// ---------------------------------------------------------------------------
// 0x800581B0 - bump counter byte +0x1080
// ---------------------------------------------------------------------------

/// Increments the signed counter byte at `+0x1080` while it is below `limit`,
/// then returns the byte.
///
/// # Original
/// - Ghidra: `FUN_800581B0` at `0x800581B0` (32 bytes)
/// - Symbol: `daPlBase_c::calcTreadCount(int)`
/// - Evidence: `work/ghidra/main-gb/export/800581b0_FUN_800581b0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `limit`: exclusive upper bound compared as a signed byte.
///
/// # Returns
/// The new value of `+0x1080`.
///
/// # Side effects
/// May write one byte.
///
/// # Safety
/// `player` must be readable and writable through `+0x1080`.
///
/// # Confidence
/// high - the signed compare and the increment are explicit.
pub unsafe fn da_pl_base_calc_tread_count(player: usize, limit: i32) -> u8 {
    let current = crate::game::layouts::DaPlBase::at(player as usize).unk_1080() as i8;
    if (current as i32) < limit {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1080(current.wrapping_add(1) as u8);
    }
    crate::game::layouts::DaPlBase::at(player as usize).unk_1080()
}

// ---------------------------------------------------------------------------
// 0x80058250 - clear counter byte +0x1082
// ---------------------------------------------------------------------------

/// Stores zero in the counter byte at `+0x1082`.
///
/// # Original
/// - Ghidra: `FUN_80058250` at `0x80058250` (12 bytes)
/// - Symbol: `daPlBase_c::clearComboCount()`
/// - Evidence: `work/ghidra/main-gb/export/80058250_FUN_80058250.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte.
///
/// # Safety
/// `player` must be writable through `+0x1082`.
///
/// # Confidence
/// high - a single byte store at a literal offset.
pub unsafe fn da_pl_base_clear_combo_count(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1082(0);
}

// ---------------------------------------------------------------------------
// 0x80058260 - bump counter byte +0x1082
// ---------------------------------------------------------------------------

/// Increments the signed counter byte at `+0x1082` while it is below `limit`,
/// then returns the byte.
///
/// # Original
/// - Ghidra: `FUN_80058260` at `0x80058260` (32 bytes)
/// - Symbol: `daPlBase_c::calcComboCount(int)`
/// - Evidence: `work/ghidra/main-gb/export/80058260_FUN_80058260.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `limit`: exclusive upper bound compared as a signed byte.
///
/// # Returns
/// The new value of `+0x1082`.
///
/// # Side effects
/// May write one byte.
///
/// # Safety
/// `player` must be readable and writable through `+0x1082`.
///
/// # Confidence
/// high - the signed compare and the increment are explicit.
pub unsafe fn da_pl_base_calc_combo_count(player: usize, limit: i32) -> u8 {
    let current = crate::game::layouts::DaPlBase::at(player as usize).unk_1082() as i8;
    if (current as i32) < limit {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1082(current.wrapping_add(1) as u8);
    }
    crate::game::layouts::DaPlBase::at(player as usize).unk_1082()
}

// ---------------------------------------------------------------------------
// 0x80056370 - set a +0x3B0 bit and its +0x3B8 slot
// ---------------------------------------------------------------------------

/// Sets bit `index` of the `+0x3B0` word and stores the word pointed to by
/// `value` (or zero when `value` is null) into `+0x3B8 + index * 4`.
///
/// # Original
/// - Ghidra: `FUN_80056370` at `0x80056370` (68 bytes)
/// - Symbol: `daPlBase_c::setBgPressReq(dActor_c*, daPlBase_c::BgPress_e)`
/// - Evidence: `work/ghidra/main-gb/export/80056370_FUN_80056370.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: pointer to the word to copy, or null to store zero.
/// - `index`: bit/slot index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Read-modify-writes `+0x3B0` and writes one word in the `+0x3B8` array.
///
/// # Safety
/// `player` must be writable and `value`, when non-null, readable.
///
/// # Confidence
/// medium - the bit/slot stores are exact; the array's gameplay role is
/// inferred from the paired `+0x3B0` presence mask.
pub unsafe fn da_pl_base_set_bg_press_req(player: usize, value: usize, index: u32) {
    let bit = 1u32.checked_shl(index & 63).unwrap_or(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b0(crate::game::layouts::DaPlBase::at(player as usize).unk_3b0() | bit);
    let slot = (player as u32).wrapping_add(index.wrapping_mul(4)).wrapping_add(0x3B8) as usize;
    if value != 0 {
        FBase::at(slot as usize).set_id(FBase::at(value).id());
    } else {
        FBase::at(slot as usize).set_id(0);
    }
}

// ---------------------------------------------------------------------------
// 0x800565A0 - compare the +0x244/+0x248 sub-objects
// ---------------------------------------------------------------------------

/// Returns `0` when both sub-object pointers are non-null and either equal or
/// share the same `+0xE0` word; returns `1` otherwise.
///
/// # Original
/// - Ghidra: `FUN_800565A0` at `0x800565A0` (64 bytes)
/// - Symbol: `daPlBase_c::isEnablePressUD()`
/// - Evidence: `work/ghidra/main-gb/export/800565a0_FUN_800565a0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `0` for the "same object" case, `1` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both non-null pointers must be readable at `+0xE0`.
///
/// # Confidence
/// medium - the two fields and the `+0xE0` compare are exact; what the
/// sub-objects represent is inferred.
pub unsafe fn da_pl_base_is_enable_press_ud(player: usize) -> u32 {
    let first = crate::game::layouts::DActor::at(player as usize).bc().unk_58() as usize;
    let second = crate::game::layouts::DActor::at(player as usize).bc().unk_5c() as usize;
    if first != 0
        && second != 0
        && (first == second
            || DBgCtr::at(first).owner_serial() == DBgCtr::at(second).owner_serial())
    {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x800565E0 - compare the +0x254/+0x250 sub-objects
// ---------------------------------------------------------------------------

/// Returns `0` when both sub-object pointers are non-null and either equal or
/// share the same `+0xE0` word; returns `1` otherwise.
///
/// This is the sibling of [`da_pl_base_is_enable_press_ud`] using the fields at `+0x254` and
/// `+0x250` (the two are compared in that order).
///
/// # Original
/// - Ghidra: `FUN_800565E0` at `0x800565E0` (64 bytes)
/// - Symbol: `daPlBase_c::isEnablePressLR()`
/// - Evidence: `work/ghidra/main-gb/export/800565e0_FUN_800565e0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `0` for the "same object" case, `1` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both non-null pointers must be readable at `+0xE0`.
///
/// # Confidence
/// medium - the two fields and the `+0xE0` compare are exact; what the
/// sub-objects represent is inferred.
pub unsafe fn da_pl_base_is_enable_press_lr(player: usize) -> u32 {
    let first = DActor::at(player).bc().unk_68() as usize;
    let second = crate::game::layouts::DActor::at(player as usize).bc().unk_64() as usize;
    if first != 0
        && second != 0
        && (first == second
            || DBgCtr::at(first).owner_serial() == DBgCtr::at(second).owner_serial())
    {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x80046670 - release an object and return it
// ---------------------------------------------------------------------------

/// Releases `this` through `0x802B9280` when it is non-null and `destroy` is
/// positive, and returns it unchanged.
///
/// # Original
/// - Ghidra: `FUN_80046670` at `0x80046670` (64 bytes)
/// - Symbol: `sFState_c<daPlBase_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80046670_FUN_80046670.c`
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `destroy`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by the deallocator.
///
/// # Confidence
/// high - the guard and tail call are literal, identical to
/// [`d_circle_light_mask_destruct`].
pub unsafe fn s_f_state_da_pl_base_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 && destroy > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800466B0 - release an object and return it (second copy)
// ---------------------------------------------------------------------------

/// Second copy of [`s_f_state_da_pl_base_dtor`]; the decompiled bodies are identical.
///
/// # Original
/// - Ghidra: `FUN_800466B0` at `0x800466B0` (64 bytes)
/// - Symbol: `sFStateFct_c<daPlBase_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800466b0_FUN_800466b0.c`
///
/// # Arguments
/// - `this`: object to release, or `0`.
/// - `destroy`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by the deallocator.
///
/// # Confidence
/// high - the guard and tail call are literal and the size matches.
pub unsafe fn s_f_state_fct_da_pl_base_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 && destroy > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// Cluster: the `+0x348` facing byte and the `+0x52` flag
// (`0x80047490..0x800477B0`)
//
// An actor stores its facing in the byte at `+0x348` and its heading in the
// signed halfword at `+0x102`. Three shapes exist: ask the actor's own virtual
// slot `+0x444` for the heading, look it up in a shared angle table, or ease
// the current heading toward a caller-supplied one.
// ---------------------------------------------------------------------------

// 0x80047490 - heading from the actor's own slot +0x444

/// Asks actor slot `+0x444` for the heading that belongs to the current facing
/// byte and eases `+0x102` toward it.
///
/// # Original
/// - Ghidra: `FUN_80047490` at `0x80047490` (80 bytes)
/// - Symbol: `daPlBase_c::turnAngle()`
/// - Evidence: `work/ghidra/main-gb/export/80047490_FUN_80047490.c`
///
/// # Arguments
/// - `player`: actor with a vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call `(player, +0x348)` and one `0x8015F340` call that writes
/// the halfword at `+0x102`.
///
/// # Safety
/// `player + 0x60` must hold a valid vtable and `+0x102` must be writable.
///
/// # Confidence
/// high - the vtable slot, the argument byte and the `0x2000` step are
/// literal; the `short` return is read as the low half of `r3`, the same
/// convention [`da_pl_base_initialize_state_hip_attack`] already uses for slot `+0x444`.
pub unsafe fn da_pl_base_turn_angle(player: usize) {
    let facing = crate::game::layouts::DActor::at(player as usize).facing() as u32;
    let raw = call_actor_slot(player, 0x444, facing);
    let target = (raw as u16 as i16) as i32;
    platform::call3(W72_ANGLE_STEP_8015F340, (player + 0x102) as u32, target as u32, 0x2000);
}

// 0x800474E0 - ease the heading toward a caller-supplied target

/// Eases the heading at `+0x102` toward `target` with a caller-supplied
/// divisor, clamped to `0x2000` per step and snapping inside `0x400`.
///
/// # Original
/// - Ghidra: `FUN_800474E0` at `0x800474E0` (56 bytes)
/// - Symbol: `daPlBase_c::addCalcAngleY(short, short)`
/// - Evidence: `work/ghidra/main-gb/export/800474e0_FUN_800474e0.c`
///
/// # Arguments
/// - `player`: actor whose `+0x102` halfword is the current heading.
/// - `target`: wanted heading.
/// - `divisor`: the proportional-divisor argument of `0x8015F200`.
///
/// # Returns
/// The helper's `short` result, sign-extended: `1` when the heading reached the
/// target, `0` otherwise.
///
/// # Side effects
/// Writes the halfword at `+0x102`.
///
/// # Safety
/// `player + 0x102` must be a writable, 2-byte-aligned `i16`.
///
/// # Confidence
/// medium - the five arguments and the `short` truncation are literal, but the
/// export types the helper as `short FUN_8015f200` while the translated
/// `crate::game::task::step_angle_toward` describes the same arguments.
pub unsafe fn da_pl_base_add_calc_angle_y(player: usize, target: i16, divisor: i16) -> i32 {
    let raw = platform::call5(
        W72_ANGLE_APPROACH_8015F200,
        (player + 0x102) as u32,
        target as i32 as u32,
        divisor as i32 as u32,
        0x2000,
        0x400,
    );
    (raw as u16 as i16) as i32
}

// 0x80047520 - read the shared angle table

/// Reads one signed halfword from the shared angle table, indexed by the low
/// byte of `index`.
///
/// # Original
/// - Ghidra: `FUN_80047520` at `0x80047520` (16 bytes)
/// - Symbol: `daPlBase_c::getBesideMukiAngle(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80047520_FUN_80047520.c`
///
/// # Arguments
/// - `_this`: ignored by the original; kept so the signature matches the call
///   site in [`da_pl_base_turn_beside_angle`].
/// - `index`: table index; only the low eight bits are used.
///
/// # Returns
/// The table entry, read as a signed halfword.
///
/// # Side effects
/// None.
///
/// # Safety
/// The table base `0x8042B884` plus `2 * (index & 0xFF)` must be readable.
///
/// # Confidence
/// medium - the `r2 - 0x77FC` base resolves to `0x8042B884` because this file
/// already fixes `r2 = 0x80433080`; the element type is inferred from the
/// `* 2` stride and the `short` read.
pub unsafe fn da_pl_base_get_beside_muki_angle(_this: usize, index: u32) -> i16 {
    let addr = W72_ANGLE_TABLE_8042B884 + (index & 0xFF) as usize * 2;
    platform::read_u16(addr) as i16
}

// 0x80047530 - heading from the shared angle table

/// Looks the current facing byte up in the shared angle table and eases
/// `+0x102` toward that entry.
///
/// # Original
/// - Ghidra: `FUN_80047530` at `0x80047530` (68 bytes)
/// - Symbol: `daPlBase_c::turnBesideAngle()`
/// - Evidence: `work/ghidra/main-gb/export/80047530_FUN_80047530.c`
///
/// # Arguments
/// - `player`: actor whose `+0x348` byte selects the table entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One table read and one `0x8015F340` call that writes `+0x102`.
///
/// # Safety
/// `player + 0x348` must be readable and `+0x102` writable.
///
/// # Confidence
/// high - both offsets, the table read through [`da_pl_base_get_beside_muki_angle`] and the
/// `0x2000` step are literal.
pub unsafe fn da_pl_base_turn_beside_angle(player: usize) {
    let index = crate::game::layouts::DActor::at(player as usize).facing() as u32;
    let target = da_pl_base_get_beside_muki_angle(player, index) as i32;
    platform::call3(W72_ANGLE_STEP_8015F340, (player + 0x102) as u32, target as u32, 0x2000);
}

// 0x80047580 - "these two actors belong together" test

/// Reports whether either actor records the other as its partner.
///
/// The test is symmetric: `a[+0x1008] == b[+0x0]` or `b[+0x1008] == a[+0x0]`.
///
/// # Original
/// - Ghidra: `FUN_80047580` at `0x80047580` (48 bytes)
/// - Symbol: `daPlBase_c::checkRideActor(daPlBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80047580_FUN_80047580.c`
///
/// # Arguments
/// - `a`: first actor.
/// - `b`: second actor.
///
/// # Returns
/// `true` when the pair is linked in either direction.
///
/// # Side effects
/// None.
///
/// # Safety
/// Both actors must be readable at `+0x0` and `+0x1008`.
///
/// # Confidence
/// medium - the two comparisons are literal; the roles of `+0x0` and `+0x1008`
/// are inferred as "owner" and "partner" from this symmetric test.
pub unsafe fn da_pl_base_check_ride_actor(a: usize, b: usize) -> bool {
    crate::game::layouts::DaPlBase::at(a as usize).unk_1008() == crate::game::layouts::FBase::at(b).id()
        || DaPlBase::at(b).unk_1008() == crate::game::layouts::FBase::at(a).id()
}

// 0x800477A0 - clear event flag 0x52 unconditionally

/// Clears event flag `0x52`.
///
/// # Original
/// - Ghidra: `FUN_800477A0` at `0x800477A0` (8 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/800477a0_FUN_800477a0.c`
///
/// # Arguments
/// - `player`: actor holding the flag words at `+0x1014`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one bit of the flag block.
///
/// # Safety
/// `player` must be a live actor accepted by [`da_pl_base_off_status`].
///
/// # Confidence
/// high - the whole body is one tail call with the literal flag id.
pub unsafe fn da_pl_base_finalize_state_walk(player: usize) {
    da_pl_base_off_status(player, 0x52);
}

// 0x800477B0 - clear event flag 0x52 if it is set

/// Clears event flag `0x52`, but only when it is currently set.
///
/// # Original
/// - Ghidra: `FUN_800477B0` at `0x800477B0` (68 bytes)
/// - Symbol: `daPlBase_c::executeState_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/800477b0_FUN_800477b0.c`
///
/// # Arguments
/// - `player`: actor holding the flag words at `+0x1014`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear one bit of the flag block.
///
/// # Safety
/// `player` must be a live actor accepted by [`da_pl_base_is_status`] and
/// [`da_pl_base_off_status`].
///
/// # Confidence
/// high - the test-then-clear pair and the literal flag id are exact.
pub unsafe fn da_pl_base_execute_state_walk(player: usize) {
    if da_pl_base_is_status(player, 0x52) != 0 {
        da_pl_base_off_status(player, 0x52);
    }
}

// ---------------------------------------------------------------------------
// Cluster: the attach/hold state (`0x800479A0..0x80047D60`)
//
// The state owns the mode word at `+0x6EC`, the interface object at `+0xDEC`,
// the movement sub-object at `+0xEA4` and six event flags (`0x4D`, `0x88`,
// `0xA0`, `0xA5`, `0xAB` and `0x0A`). Entering sets `0xA0`/`0xA5`, leaving
// clears everything and resets the movement bits, and the per-frame body keeps
// `0xA5` alive while the target is close and the movement mode is right.
// ---------------------------------------------------------------------------

// 0x800479A0 - enter the attach/hold state

/// Raises `0xA0` and `0xA5`, lowers `0x88`, and raises `0x4D` when a mode word
/// is already latched.
///
/// # Original
/// - Ghidra: `FUN_800479A0` at `0x800479A0` (96 bytes)
/// - Symbol: `daPlBase_c::initializeState_Jump()`
/// - Evidence: `work/ghidra/main-gb/export/800479a0_FUN_800479a0.c`
///
/// # Arguments
/// - `player`: actor entering the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three or four flag writes at `+0x1014`, depending on `+0x6EC`.
///
/// # Safety
/// `player` must be a live actor accepted by the flag helpers.
///
/// # Confidence
/// high - the order and the `+0x6EC` guard are literal.
pub unsafe fn da_pl_base_initialize_state_jump(player: usize) {
    da_pl_base_on_status(player, 0xA0);
    da_pl_base_on_status(player, 0xA5);
    da_pl_base_off_status(player, 0x88);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_6ec() != 0 {
        da_pl_base_on_status(player, 0x4D);
    }
}

// 0x80047A00 - leave the attach/hold state

/// Clears the state's interface object, drops every flag the state raised, and
/// resets the three movement bits.
///
/// # Original
/// - Ghidra: `FUN_80047A00` at `0x80047A00` (188 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Jump()`
/// - Evidence: `work/ghidra/main-gb/export/80047a00_FUN_80047a00.c`
///
/// # Arguments
/// - `player`: actor leaving the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes the halfword at `+0x100`; when `0xA5` was set calls
/// `0x8019ABB0(player + 0xDEC)`; clears flags `0x0A`, `0x88`, `0xA5`, `0xAB`,
/// `0xA0`, `0x4D`; zeroes `+0x6EC`; clears movement bits `3`, `4` and `1` of
/// the `+0xEA4` sub-object.
///
/// # Safety
/// `player` must be a live actor with the sub-objects at `+0xDEC` and
/// `+0xEA4`.
///
/// # Confidence
/// high - every store, flag id and call argument is literal.
pub unsafe fn da_pl_base_finalize_state_jump(player: usize) {
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_x((0) as i16);
    if da_pl_base_is_status(player, 0xA5) != 0 {
        platform::call1(W72_INTERFACE_STOP_8019ABB0, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC) as u32);
    }
    da_pl_base_off_status(player, 0x0A);
    da_pl_base_off_status(player, 0x88);
    da_pl_base_off_status(player, 0xA5);
    da_pl_base_off_status(player, 0xAB);
    da_pl_base_off_status(player, 0xA0);
    da_pl_base_off_status(player, 0x4D);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_6ec(0);
    d_ac_py_key_off_status(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4, 3);
    d_ac_py_key_off_status(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4, 4);
    d_ac_py_key_off_status(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4, 1);
}

// 0x80047AC0 - per-frame upkeep of the attach/hold state

/// Keeps event flag `0xA5` alive while the state's target is close, and
/// re-raises event flag `0x0A` every frame.
///
/// `0xA5` is dropped when the mode word `+0x6EC` is clear and the movement
/// sub-object reports the wrong tri-state mode, when `+0x10D4` bit `2` is set,
/// or when the distance at `+0xEC` has reached `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80047AC0` at `0x80047AC0` (172 bytes)
/// - Symbol: `daPlBase_c::executeState_Jump()`
/// - Evidence: `work/ghidra/main-gb/export/80047ac0_FUN_80047ac0.c`
///
/// # Arguments
/// - `player`: actor running the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `0x4D`/`0xA5` and call `0x8019ABB0`; always raises `0x0A`.
///
/// # Safety
/// `player` must be a live actor with a readable `+0xEA4` sub-object.
///
/// # Confidence
/// high - the guard order, the `1.0` threshold (`0x8042B878`, `r2 - 0x780C`)
/// and every flag id are literal.
pub unsafe fn da_pl_base_execute_state_jump(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_6ec() == 0 {
        da_pl_base_off_status(player, 0x4D);
    }
    if da_pl_base_is_status(player, 0xA5) != 0 {
        let mode = d_ac_py_key_button_jump(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4);
        if mode == 0 || crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 2 != 0 {
            platform::call1(W72_INTERFACE_STOP_8019ABB0, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC) as u32);
            da_pl_base_off_status(player, 0xA5);
        }
        // observed: `[+0xEC] <= 1.0` drops the flag as well.
        if crate::game::layouts::DBaseActor::at(player as usize).speed().y() <= 1.0 {
            da_pl_base_off_status(player, 0xA5);
        }
    }
    da_pl_base_on_status(player, 0x0A);
}

// 0x80047B70 - "may attach" predicate plus effect

/// Reports whether the attach predicate in the movement sub-object is set, and
/// starts actor slot `+0x294` with the attach animation name when it is.
///
/// # Original
/// - Ghidra: `FUN_80047B70` at `0x80047B70` (100 bytes)
/// - Symbol: `daPlBase_c::setCrouchJump()`
/// - Evidence: `work/ghidra/main-gb/export/80047b70_FUN_80047b70.c`
///
/// # Arguments
/// - `player`: actor with a vtable at `+0x60`.
///
/// # Returns
/// The predicate result as a boolean.
///
/// # Side effects
/// May call virtual slot `+0x294` with `(player, 0x803542DC, 0)`.
///
/// # Safety
/// `player + 0xEA4` must be readable and `player + 0x60` must hold a valid
/// vtable whose `+0x294` entry accepts three arguments.
///
/// # Confidence
/// medium - the predicate call and the returned flag are literal; the string
/// at `0x803542DC` is identified only by sharing a slot with the documented
/// `0x8035425C` name.
pub unsafe fn da_pl_base_set_crouch_jump(player: usize) -> bool {
    let allowed = d_ac_py_key_trigger_jump(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4);
    if allowed {
        call_actor_slot3(player, 0x294, W72_ANIM_NAME_803542DC as u32, 0);
    }
    allowed
}

// 0x80047D10 - drop the state without touching the interface object

/// Clears `0xA0`, `0x88` and `0x4D` and zeroes the mode word.
///
/// # Original
/// - Ghidra: `FUN_80047D10` at `0x80047D10` (80 bytes)
/// - Symbol: `daPlBase_c::finalizeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/80047d10_FUN_80047d10.c`
///
/// # Arguments
/// - `player`: actor dropping the state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three flag clears and one store at `+0x6EC`.
///
/// # Safety
/// `player` must be a live actor with a writable `+0x6EC`.
///
/// # Confidence
/// high - the three flag ids and the store are literal.
pub unsafe fn da_pl_base_finalize_state_fall(player: usize) {
    da_pl_base_off_status(player, 0xA0);
    da_pl_base_off_status(player, 0x88);
    da_pl_base_off_status(player, 0x4D);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_6ec(0);
}

// 0x80047D60 - drop flag 0x4D when no mode is latched

/// Clears `0x4D` only when the mode word at `+0x6EC` is zero.
///
/// # Original
/// - Ghidra: `FUN_80047D60` at `0x80047D60` (20 bytes)
/// - Symbol: `daPlBase_c::executeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/80047d60_FUN_80047d60.c`
///
/// # Arguments
/// - `player`: actor to test.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear one event flag.
///
/// # Safety
/// `player + 0x6EC` must be readable and `player` must be accepted by
/// [`da_pl_base_off_status`].
///
/// # Confidence
/// high - the guard and the single flag clear are literal.
pub unsafe fn da_pl_base_execute_state_fall(player: usize) {
    if crate::game::layouts::DaPlBase::at(player as usize).unk_6ec() != 0 {
        return;
    }
    da_pl_base_off_status(player, 0x4D);
}

// ---------------------------------------------------------------------------
// 0x8005B0F0 - release the manager and optionally free it
// ---------------------------------------------------------------------------

/// Releases the manager through `0x8015F800(this, 0)` and frees it with
/// `0x802B9280` when `destroy` is positive.
///
/// Same `(object, destroy)` shape as [`state_virtual_id_destroy_800418c0`] and [`state_id_destroy_80043430`].
///
/// # Original
/// - Ghidra: `FUN_8005B0F0` at `0x8005B0F0` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daPlBase_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8005b0f0_FUN_8005b0f0.c`
///
/// # Arguments
/// - `this`: manager to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)`; may call the deallocator `0x802B9280`.
///
/// # Safety
/// `this` must be a live manager accepted by both callees.
///
/// # Confidence
/// high - the guard, the comma-expression order and the two calls are literal.
pub unsafe fn s_f_state_virtual_id_da_pl_base_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8005B230 - five-probe walk down the +0x30 chain
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` children, stopping at the first one whose virtual
/// slot `+0x0C` reports success, and recurses on the sixth node otherwise.
///
/// The export is five unrolled `if` blocks; the first four are folded into the
/// loop below. `node` is always the parent of the child that was probed, which
/// is the value the original returns.
///
/// # Original
/// - Ghidra: `FUN_8005B230` at `0x8005B230` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daPlBase_c>::superID() const`
/// - Evidence: `work/ghidra/main-gb/export/8005b230_FUN_8005b230.c`
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The node whose child probe succeeded, or the value the recursive call
/// returns one level deeper.
///
/// # Side effects
/// Calls vtable slot `+0x0C` once per probed child. No memory is written.
///
/// # Safety
/// Every reachable node must be readable at `+0x30`, and each child must hold a
/// vtable pointer in its first word whose `+0x0C` entry is callable with the
/// child as its only argument.
///
/// # Confidence
/// medium - identical to [`state_virtual_id_super_id_80041a00`]; the export prints the virtual calls
/// with no argument, so the receiver is inferred from the standard
/// `lwz r3, 0x30(rN); lwz r12, 0(r3)` sequence.
pub unsafe fn s_f_state_virtual_id_da_pl_base_super_id(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0;
    // observed: four unrolled probes, each advancing to the child it tested.
    while probe < 4 {
        let child = SFStateVirtualID::at(node as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = ActUnk8005b230VtableView::at(vtable).unk_c() as usize;
        if platform::call1(method, child as u32) != 0 {
            return node;
        }
        node = child;
        probe += 1;
    }
    // observed: the fifth probe decides between returning `node` and recursing
    // on the child it just tested.
    let child = SFStateVirtualID::at(node as usize).unk_30() as usize;
    let vtable = platform::read_u32(child) as usize;
    let method = ActUnk8005b230VtableView::at(vtable).unk_c() as usize;
    if platform::call1(method, child as u32) != 0 {
        return node;
    }
    s_f_state_virtual_id_da_pl_base_super_id(child)
}

// ---------------------------------------------------------------------------
// 0x8005B310 - compare the object's name with a path, ignoring the prefix
// ---------------------------------------------------------------------------

/// Compares the text after the last `:` of the object's own name with the text
/// after the last `:` of `path`.
///
/// Same `prefix:suffix` convention as [`state_id_is_same_name_80041ae0`]; the object's name comes
/// from virtual slot `+0x20` of its vtable at `+0x00`.
///
/// # Original
/// - Ghidra: `FUN_8005B310` at `0x8005B310` (136 bytes)
/// - Symbol: `sFStateID_c<daPlBase_c>::isSameName(const char*) const`
/// - Evidence: `work/ghidra/main-gb/export/8005b310_FUN_8005b310.c`
///
/// # Arguments
/// - `this`: object whose first word is a vtable pointer.
/// - `path`: NUL-terminated `prefix:suffix` string.
///
/// # Returns
/// `true` when both suffixes are byte-identical.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// `this` must be a live object whose slot `+0x20` returns a NUL-terminated
/// name. Both strings must contain a `:`: the original adds one to the
/// `strrchr` result without testing it.
///
/// # Confidence
/// high - the two `strrchr` calls, the conditional `+1` and the `strcmp == 0`
/// test are literal and match [`state_id_is_same_name_80041ae0`].
pub unsafe fn s_f_state_id_da_pl_base_is_same_name(this: usize, path: usize) -> bool {
    let mut other = path;
    let colon = crate::engine::main_loop::strrchr(other, 0x3A);
    if colon != 0 {
        other = colon + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let method = ActUnk8005b310VtableView::at(vtable).unk_20() as usize;
    let name = platform::call1(method, this as u32) as usize;
    let name_colon = crate::engine::main_loop::strrchr(name, 0x3A);
    crate::engine::main_loop::strcmp_802e1ab4(name_colon + 1, other) == 0
}

// ---------------------------------------------------------------------------
// 0x80046A50 - reset the move state, force mode 8 in mode 2, then notify
// ---------------------------------------------------------------------------

/// Resets the actor's `+0xEA4` move state and, when the global mode byte is
/// `2`, forces mode `8` on it; then dispatches vtable slot `+0x424`.
///
/// # Original
/// - Ghidra: `FUN_80046A50` at `0x80046A50` (96 bytes)
/// - Symbol: `daPlBase_c::create()`
/// - Evidence: `work/ghidra/main-gb/export/80046a50_FUN_80046a50.c`
///
/// # Arguments
/// - `this`: actor. `+0xEA4` is the move-state block, `+0x60` the class vtable.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8005E030(this + 0xEA4)`, may call `0x8005E3B0(this + 0xEA4, 8)`,
/// then calls virtual slot `+0x424` on the actor.
///
/// # Safety
/// `this` must be a live actor whose move-state block and vtable are valid.
///
/// # Confidence
/// medium - every call and the `== 2` test are literal; the role of the
/// `0x8042A204` word and of slot `+0x424` is inferred from position only.
pub unsafe fn da_pl_base_create(this: usize) -> u32 {
    platform::call1(W87_MOVE_RESET_8005E030, (this + ACTOR_MOVE_STATE) as u32);
    if platform::read_i32(W87_MODE_8042A204) == 2 {
        platform::call2(W87_MOVE_MODE_8005E3B0, (this + ACTOR_MOVE_STATE) as u32, 8);
    }
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let method = ActUnk80046a50VtableView::at(vtable).unk_424() as usize;
    platform::call1(method, this as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x80046AB0 - clear the state flags and prime the "ready" set
// ---------------------------------------------------------------------------

/// Runs the state test, then clears and re-raises the actor's event flags.
///
/// Order matters: flag `1` is cleared unconditionally; if the state test fails,
/// or flag `0x7D` is already up, the function returns `0` having changed
/// nothing else. Otherwise it copies the `+0x1044` triple into the `+0xB8`
/// block when the `+0x10D8` bit 1 is set, zeroes `+0x3B4`, clears flags
/// `0x84`, `0xB7`, `0x40` and `0x61`, and finally swaps `0x83` for `0x82`.
///
/// # Original
/// - Ghidra: `FUN_80046AB0` at `0x80046AB0` (252 bytes)
/// - Symbol: `daPlBase_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/80046ab0_FUN_80046ab0.c`
///
/// # Arguments
/// - `this`: actor.
///
/// # Returns
/// `1` when the flag set was rewritten, `0` when the state test or the `0x7D`
/// test stopped the function.
///
/// # Side effects
/// Up to twelve event-flag calls plus the `+0xB8`/`+0xBC`/`+0xC0` copies and the
/// `+0x3B4` store.
///
/// # Safety
/// `this` must be a live actor accepted by the flag helpers.
///
/// # Confidence
/// high - the guard, the three copies, the four clears and the `0x83`/`0x82`
/// swap are literal; the meaning of the flag ids is `// unknown:`.
pub unsafe fn da_pl_base_pre_execute(this: usize) -> u32 {
    da_pl_base_off_status(this, 1);
    if platform::call1(W87_STATE_TEST_800643F0, this as u32) == 0 {
        return 0;
    }
    if da_pl_base_is_status(this, 0x7D) != 0 {
        return 0;
    }
    da_pl_base_on_status(this, 1);
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 2 != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_x(f32::from_bits(crate::game::layouts::DaPlBase::at(this as usize).unk_1044().to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_y(f32::from_bits(crate::game::layouts::DaPlBase::at(this as usize).unk_1048().to_bits()));
        crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_z(f32::from_bits(crate::game::layouts::DaPlBase::at(this as usize).unk_104c().to_bits()));
    }
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_3b4(0);
    da_pl_base_off_status(this, 0x84);
    da_pl_base_off_status(this, 0xB7);
    da_pl_base_off_status(this, 0x40);
    da_pl_base_off_status(this, 0x61);
    if da_pl_base_is_status(this, 0x83) != 0 {
        da_pl_base_on_status(this, 0x82);
        da_pl_base_off_status(this, 0x83);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80047190 - mark the actor and notify its interface
// ---------------------------------------------------------------------------

/// Writes `1` to `+0x6F4`, raises event flag `0xB5` and calls virtual slot
/// `+0x14` on the `+0x1464` interface object.
///
/// # Original
/// - Ghidra: `FUN_80047190` at `0x80047190` (80 bytes)
/// - Symbol: `daPlBase_c::doDelete()`
/// - Evidence: `work/ghidra/main-gb/export/80047190_FUN_80047190.c`
///
/// # Arguments
/// - `this`: actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One store, one event-flag raise and one virtual call.
///
/// # Safety
/// `this` must be a live actor and `+0x1464` must hold a vtable pointer whose
/// `+0x14` entry accepts the interface object as its only argument.
///
/// # Confidence
/// high - the store, the flag id and the receiver of the virtual call are
/// literal; the slot argument is the object itself, as in [`da_pl_base_change_state`].
pub unsafe fn da_pl_base_do_delete(this: usize) -> u32 {
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_6f4(1);
    da_pl_base_on_status(this, 0xB5);
    let interface = this + W87_ACTOR_INTERFACE;
    let vtable = platform::read_u32(interface) as usize;
    let method = ActUnk80047190VtableView::at(vtable).unk_14() as usize;
    platform::call1(method, interface as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x80047390 - reset the carry state unless event flag 3 is up
// ---------------------------------------------------------------------------

/// When event flag `3` is clear, clears the `+0x14A0`/`+0x14A4`/`+0x14A8`/
/// `+0x14AC` block, drops flags `0x97` and `0x98`, stores `param_3` at `+0x14A0`
/// and hands `param_2` to the `+0x1464` interface slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80047390` at `0x80047390` (156 bytes)
/// - Symbol: `daPlBase_c::changeState(const sStateIDIf_c&, void*)`
/// - Evidence: `work/ghidra/main-gb/export/80047390_FUN_80047390.c`
///
/// # Arguments
/// - `this`: actor.
/// - `param_2`: value forwarded to the interface slot.
/// - `param_3`: stored at `+0x14A0` after the block is cleared.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One flag test, three zero stores, one argument store, two flag clears and one
/// virtual call.
///
/// # Safety
/// `this` must be a live actor; `+0x1464` must hold a callable vtable whose
/// `+0x18` entry accepts `(interface, param_2)`.
///
/// # Confidence
/// high - the flag test, the store order and the two-argument virtual call are
/// literal.
pub unsafe fn da_pl_base_change_state(this: usize, param_2: u32, param_3: u32) {
    if da_pl_base_is_status(this, 3) == 0 {
        da_pl_base_clear_combo_count(this);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a4(0);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8(0);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14ac(0);
        da_pl_base_off_status(this, 0x97);
        da_pl_base_off_status(this, 0x98);
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a0(param_3);
        let interface = this + W87_ACTOR_INTERFACE;
        let vtable = platform::read_u32(interface) as usize;
        let method = ActUnk80047390VtableView::at(vtable).unk_18() as usize;
        platform::call2(method, interface as u32, param_2);
    }
}

// ---------------------------------------------------------------------------
// 0x80047440 - age the `+0x14A8` counter and tick the interface
// ---------------------------------------------------------------------------

/// Decrements the `+0x14A8` counter when it is non-zero, then calls virtual slot
/// `+0x10` on the `+0x1464` interface object on every call.
///
/// # Original
/// - Ghidra: `FUN_80047440` at `0x80047440` (36 bytes)
/// - Symbol: `daPlBase_c::executeState()`
/// - Evidence: `work/ghidra/main-gb/export/80047440_FUN_80047440.c`
///
/// # Arguments
/// - `this`: actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x14A8`; always runs the virtual call.
///
/// # Safety
/// `this` must be a live actor and `+0x1464` must hold a vtable pointer whose
/// `+0x10` entry is callable with the interface object.
///
/// # Confidence
/// medium - the counter guard and the receiver are literal; the export prints
/// the virtual call with no argument, so the `interface` argument is inferred
/// from the same object being passed by [`da_pl_base_change_state`] and [`da_pl_base_do_delete`].
pub unsafe fn da_pl_base_execute_state(this: usize) {
    let count = crate::game::layouts::DaPlBase::at(this as usize).unk_14a8() as i32;
    if count != 0 {
        crate::game::layouts::DaPlBase::at(this as usize).set_unk_14a8((count - 1) as u32);
    }
    let interface = this + W87_ACTOR_INTERFACE;
    let vtable = platform::read_u32(interface) as usize;
    let method = ActUnk80047440VtableView::at(vtable).unk_10() as usize;
    platform::call1(method, interface as u32);
}

// ---------------------------------------------------------------------------
// 0x80047800 - scale the horizontal speed, then clamp its magnitude
// ---------------------------------------------------------------------------

/// `calcSpeedOnIceLift`: scales the horizontal speed on an ice lift.
///
/// When the actor is not in stage state `5`, the `+0x10D8` bit 1 is set, the
/// `+0x10D4` bit `0x800000` is set and the `+0x2C8` magnitude exceeds `1.0`,
/// multiplies `+0x10C` by one of two rate tables (idle or busy move state,
/// indexed by the sign of `+0x2C8`) and clamps the result to `[low, 1.5]`,
/// restoring the original sign.
///
/// # Original
/// - Ghidra: `FUN_80047800` at `0x80047800` (280 bytes)
/// - Symbol: `daPlBase_c::calcSpeedOnIceLift()`
/// - Evidence: `work/ghidra/main-gb/export/80047800_FUN_80047800.c`
///
/// # Arguments
/// - `this`: actor. `+0x1090` is the stage state, `+0xEA4` the move state,
///   `+0x10C` the horizontal speed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C` when every guard passes.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// medium - the four guards, the two table selections, the clamp and the sign
/// restore are literal; the table values at `0x8042B888`/`0x8042B890` and the
/// lower bound `0x8042B898` are not recoverable from the export, so they stay
/// `// unknown:` constants.
pub unsafe fn da_pl_base_calc_speed_on_ice_lift(this: usize) {
    if (crate::game::layouts::DaPlBase::at(this as usize).powerup() as i32) == 5 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 2 == 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x0080_0000 == 0 {
        return;
    }
    if !(W87_ONE_8042B874 < DActor::at(this).bc().unk_dc().abs()) {
        return;
    }
    // observed: the index is the *signed* `+0x2C8` compared against 0.0.
    let negative = (DActor::at(this).bc().unk_dc() < W87_ZERO_8042B878) as usize;
    let speed = crate::game::layouts::DBaseActor::at(this as usize).forward_speed();
    let scaled = if d_ac_py_key_button_walk(this + ACTOR_MOVE_STATE, 0) == 0 {
        speed * read_f32(W87_RATE_IDLE_8042B890 + negative * 4)
    } else {
        speed * read_f32(W87_RATE_BUSY_8042B888 + negative * 4)
    };
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(scaled);
    let magnitude = scaled.abs();
    // observed: `low <= |v| ? |v| : low`, then `|v| > 1.5 ? 1.5 : that`.
    let low = read_f32(W87_SPEED_CLAMP_LOW);
    let mut clamp = if low <= magnitude { magnitude } else { low };
    if low <= magnitude && W87_SPEED_CLAMP_HIGH < magnitude {
        clamp = W87_SPEED_CLAMP_HIGH;
    }
    let result = if W87_ZERO_8042B878 <= scaled {
        clamp
    } else {
        -clamp
    };
    crate::game::layouts::DBaseActor::at(this as usize).set_forward_speed(result);
}

// ---------------------------------------------------------------------------
// 0x80047920 - damp the animation rate while moving fast on the ground
// ---------------------------------------------------------------------------

/// When the `+0x10D8` bit 1 and the `+0x10D4` bit `0x800000` are both set, the
/// move state is idle and the `+0x2C8` magnitude exceeds `1.0`, multiplies the
/// animation rate `+0x11C` by `3.0`.
///
/// # Original
/// - Ghidra: `FUN_80047920` at `0x80047920` (124 bytes)
/// - Symbol: `daPlBase_c::calcAccOnIceLift()`
/// - Evidence: `work/ghidra/main-gb/export/80047920_FUN_80047920.c`
///
/// # Arguments
/// - `this`: actor. `+0x11C` is the animation rate, `+0xEA4` the move state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C` when every guard passes.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the four guards, the `1.0` lower bound and the `3.0` multiplier
/// (`0x8042B874` and `0x8042B8A0`) are literal; the rate's meaning is inferred
/// from [`ACTOR_ANIM_RATE`].
pub unsafe fn da_pl_base_calc_acc_on_ice_lift(this: usize) {
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 2 == 0 {
        return;
    }
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x0080_0000 == 0 {
        return;
    }
    if d_ac_py_key_button_walk(this + ACTOR_MOVE_STATE, 0) != 0 {
        return;
    }
    if !(W87_ONE_8042B874 < DActor::at(this).bc().unk_dc().abs()) {
        return;
    }
    let rate = crate::game::layouts::DBaseActor::at(this as usize).accel();
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(W87_THREE_8042B8A0 * rate);
}

// ---------------------------------------------------------------------------
// 0x80047EE0 - gate around the 0x80047F10 probe
// ---------------------------------------------------------------------------

/// Returns `0` when the `+0x10D4` bit 0 is set while the `+0x10D8` bit 1 is
/// clear, and otherwise returns the result of the `0x80047F10` probe.
///
/// # Original
/// - Ghidra: `FUN_80047EE0` at `0x80047EE0` (36 bytes)
/// - Symbol: `daPlBase_c::checkStandUpRoofOnLift()`
/// - Evidence: `work/ghidra/main-gb/export/80047ee0_FUN_80047ee0.c`
///
/// # Arguments
/// - `this`: actor, forwarded unchanged to the probe.
///
/// # Returns
/// `0` for the early-out case, else the probe's result.
///
/// # Side effects
/// Calls `0x80047F10` once when the guard does not fire.
///
/// # Safety
/// `this` must be a live actor accepted by `0x80047F10`.
///
/// # Confidence
/// medium - the two mask tests are literal; the export prints the probe with no
/// argument, but the probe's own export declares `int param_1`, so the actor is
/// passed through in `r3`.
pub unsafe fn da_pl_base_check_stand_up_roof_on_lift(this: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 1 != 0
        && crate::game::layouts::DaPlBase::at(this as usize).flags_10d8() & 2 == 0
    {
        return 0;
    }
    platform::call1(W87_GATE_80047F10, this as u32)
}

// ---------------------------------------------------------------------------
// 0x8004A790 - clear the `+0x1008` word
// ---------------------------------------------------------------------------

/// Writes `0` to the actor's `+0x1008` word.
///
/// # Original
/// - Ghidra: `FUN_8004A790` at `0x8004A790` (12 bytes)
/// - Symbol: `daPlBase_c::cancelCloudOn()`
/// - Evidence: `work/ghidra/main-gb/export/8004a790_FUN_8004a790.c`
///
/// # Arguments
/// - `this`: actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must point to a writable actor.
///
/// # Confidence
/// high - the whole body is one store.
pub unsafe fn da_pl_base_cancel_cloud_on(this: usize) {
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1008(0);
}

// ---------------------------------------------------------------------------
// 0x80053940 - accumulate the momentum of the platform/actor being ridden
// ---------------------------------------------------------------------------

/// Push between two players' bodies: adds this player's share of the overlap to
/// the accumulator at `+0x13F4..+0x1405`.
///
/// `source + index * 4` selects the motion entry; `+0x50` of that entry is the
/// horizontal amount and `+0x70` is the vertical amount. `owner` (the word at
/// `entry + 4`) supplies the current horizontal speed `+0x10C`.
///
/// The body has two independent halves, both gated on the ride flag:
/// * when neither the player nor the owner has event flags `0x35`/`0x36`
///   ([`da_pl_base_is_action_revision_y`]) and `|entry[+0x70]| >= 1.0`, the horizontal amount is
///   accumulated (first call seeds `+0x1400/+0x13F4/+0x13F8`, later calls
///   scale by the previous step and re-capture `+0x13F4` when the step grew);
/// * when the player *and* the owner both have the flag, the vertical amount
///   is accumulated in `+0x13FC`.
///
/// # Original
/// - Ghidra: `FUN_80053940` at `0x80053940` (348 bytes)
/// - Symbol: `daPlBase_c::setCcPlayerRev(dCc_c*, dCc_c*, float, int)`
/// - Evidence: `work/ghidra/main-gb/export/80053940_FUN_80053940.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `source`: base of the motion-entry table.
/// - `owner_host`: object whose `+4` word is the riding actor.
/// - `index`: entry index; scaled by four and added to `source`.
/// - `amount`: frame amount (`f1` in the export, printed as a `double`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x13F4`, `+0x13F8`, `+0x13FC`, `+0x1400`, `+0x1404` and
/// `+0x1405`; calls [`da_pl_base_is_action_revision_y`] up to three times.
///
/// # Safety
/// `source + index * 4` must be a readable motion entry, `owner_host + 4`
/// must be a live actor and `player` must be writable.
///
/// # Confidence
/// medium - the stores, guards and the `1.0` threshold are literal; the first
/// `FUN_800538e0()` call has no printed argument, so `player` is passed based
/// on the live `r3`, and the field roles are inferred from the sibling bodies.
pub unsafe fn da_pl_base_set_cc_player_rev(
    player: usize,
    source: usize,
    owner_host: usize,
    index: u32,
    amount: f32,
) {
    let entry = source + index as usize * 4;
    let owner = DCc::at(owner_host).owner() as usize;

    let horizontal = ActUnk80053940EntryArr::at(entry as usize).unk_50();
    let vertical = f32::from_bits(DBaseActor::at(entry as usize).actor_link_prev());
    let owner_speed = DBaseActor::at(owner).forward_speed();

    if da_pl_base_is_action_revision_y(player) == 0 {
        // observed: `1.0 <= |entry[+0x70]|`, with the 1.0 from r2-0x780C.
        if W87_ONE_8042B874 <= vertical.abs() && da_pl_base_is_action_revision_y(owner) == 0 {
            if crate::game::layouts::DaPlBase::at(player as usize).unk_1404() == 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_1400(amount);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f4(owner_speed);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f8(horizontal);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_1404(1);
            } else {
                let previous =
                    crate::game::layouts::DaPlBase::at(player as usize).unk_13f8() * crate::game::layouts::DaPlBase::at(player as usize).unk_1400();
                let step = horizontal * amount;
                if previous.abs() < step.abs() {
                    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f4(owner_speed);
                }
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_1400(W87_ONE_8042B874);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f8(previous + step);
            }
        }
    } else if da_pl_base_is_action_revision_y(owner) != 0 {
        if crate::game::layouts::DaPlBase::at(player as usize).unk_1405() == 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1405(1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_13fc(vertical * amount);
        } else {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_13fc(vertical + crate::game::layouts::DaPlBase::at(player as usize).unk_13fc());
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80053AA0 - clear the ride-momentum accumulator
// ---------------------------------------------------------------------------

/// Clears the six accumulator fields `+0x13F4..+0x1405`.
///
/// # Original
/// - Ghidra: `FUN_80053AA0` at `0x80053AA0` (36 bytes)
/// - Symbol: `daPlBase_c::clearCcPlayerRev()`
/// - Evidence: `work/ghidra/main-gb/export/80053aa0_FUN_80053aa0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four `f32` zeros (`+0x13F4`, `+0x13F8`, `+0x13FC`, `+0x1400`) and
/// two zero bytes (`+0x1404`, `+0x1405`); the zero comes from `0x8042B878`
/// (`r2 - 0x7808`).
///
/// # Safety
/// `player` must point to a writable player object.
///
/// # Confidence
/// high - the six stores and the shared `0.0f` source word are literal.
pub unsafe fn da_pl_base_clear_cc_player_rev(player: usize) {
    let zero = 0u32;
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1400(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f4(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f8(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13fc(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1404(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1405(0);
}

// ---------------------------------------------------------------------------
// 0x80053AD0 - hand the accumulated momentum back to the horizontal speed
// ---------------------------------------------------------------------------

/// Applies the accumulator's horizontal amount to `+0x10C` and reports whether
/// the speed was replaced.
///
/// The step is first cancelled when event flag `0x2C` is set, when the guard
/// word `+0x1408` is non-zero, or when the actor is in damage mode `4` with bit
/// `0` of `+0x10D4` set. The accumulated amount is then cleared and, if it was
/// non-zero *and* its sign opposes the current speed, the scaled amount is
/// clamped to `[0x8042B8DC, 3.0]`, stored through `out` and either
/// * promoted into `+0x10C` (scaled by `0x8042B9C8`) when the captured vertical
///   speed also opposes the current one and the pair exceeds `2.5`, or
/// * dropped to `0.0` when the captured vertical speed is smaller than the
///   current speed and that speed exceeds `1.5`.
///
/// # Original
/// - Ghidra: `FUN_80053AD0` at `0x80053AD0` (432 bytes)
/// - Symbol: `daPlBase_c::calcCcPlayerRev(float*)`
/// - Evidence: `work/ghidra/main-gb/export/80053ad0_FUN_80053ad0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `out`: receives the clamped carried amount when the sign test passes.
///
/// # Returns
/// `1` when `+0x10C` was replaced, `0` otherwise.
///
/// # Side effects
/// Clears `+0x13F8`, may write `+0x10C`, and writes `*out`.
///
/// # Safety
/// `player` must be writable and `out` must be a valid `f32` pointer.
///
/// # Confidence
/// medium - the guard order, the three constants and the clamp are literal;
/// the roles of `+0x1408` and the two `0x8042B9C8`/`0x8042B8DC` constants are
/// inferred, since no other translated body reads them.
pub unsafe fn da_pl_base_calc_cc_player_rev(player: usize, out: *mut f32) -> u32 {
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_is_demo_type =
        crate::platform::guest_fn!(0x8004_DB40usize, fn(usize, u32) -> u32);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_1404() == 0 {
        return 0;
    }

    let mut scale = crate::game::layouts::DaPlBase::at(player as usize).unk_1400();
    if da_pl_base_is_status(player, 0x2C) != 0
        || crate::game::layouts::DaPlBase::at(player as usize).unk_1408() != 0
    {
        scale = W87_ZERO_8042B878;
    }
    if da_pl_base_is_demo_type(player, 4) != 0
        && (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0
    {
        scale = W87_ZERO_8042B878;
    }

    let carried = crate::game::layouts::DaPlBase::at(player as usize).unk_13f8();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_13f8(W87_ZERO_8042B878);
    if carried == W87_ZERO_8042B878 {
        return 0;
    }

    let raw = carried * scale;
    let lower = platform::read_f32(W91_MOMENTUM_LOW_8042B8DC);
    // observed: `f1 <= 3.0` selects the raw value, then the lower bound wins
    // below it; above 3.0 the branch keeps the 3.0 ceiling.
    let clamped = if !(raw > W87_THREE_8042B8A0) {
        if raw < lower {
            lower
        } else {
            raw
        }
    } else {
        W87_THREE_8042B8A0
    };

    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    if !(speed * carried <= W87_ZERO_8042B878) {
        return 0;
    }

    platform::write_f32(out as usize, clamped);

    if da_pl_base_is_demo_type(player, 4) != 0 || da_pl_base_is_status(player, 0x5F) != 0 {
        return 0;
    }

    let vertical = crate::game::layouts::DaPlBase::at(player as usize).unk_13f4();
    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    if speed * vertical <= W87_ZERO_8042B878 && 2.5 < speed.abs() + vertical.abs() {
        crate::game::layouts::DBaseActor::at(player as usize)
            .set_forward_speed(platform::read_f32(W91_MOMENTUM_KICK_8042B9C8) * vertical);
        return 1;
    }

    let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    if vertical.abs() < speed.abs() && W87_SPEED_CLAMP_HIGH < speed.abs() {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W87_ZERO_8042B878);
        return 1;
    }

    0
}

// ---------------------------------------------------------------------------
// 0x80053C80 - "may this actor land on that collider" predicate
// ---------------------------------------------------------------------------

/// Tests whether the falling player may land on the collider at `area`.
///
/// Every guard must pass:
/// * bit `0` of `+0x10D4` is clear;
/// * the vertical speed `+0xEC` is negative (still falling);
/// * event flags `0x1C` and `0x1F` are clear;
/// * the collider's owner's slot `+0x3CC` returns `0` and its `+0x3A4` word is
///   zero;
/// * neither the player nor the owner is in damage mode `4`.
///
/// The result then compares the top of `area` (biased by `0x8042B87C` and
/// clamped up to its centre) with the bottom of the second area `other`: `1`
/// means `other` starts above that line.
///
/// # Original
/// - Ghidra: `FUN_80053C80` at `0x80053C80` (352 bytes)
/// - Symbol: `daPlBase_c::isEnableStampPlayerJump(dCc_c*, dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80053c80_FUN_80053c80.c`
///
/// # Arguments
/// - `player`: falling gameplay player object.
/// - `other`: the second collider/area record.
/// - `area`: the candidate landing collider; its `+4` word is the owner actor.
///
/// # Returns
/// `1` when `other`'s bottom is above the clamped top of `area`, `0` on any
/// failed guard or when it is not.
///
/// # Safety
/// Both area records must have a live owner actor at `+4` with readable
/// `+0xB0`, and the players must have a live `+0x60` vtable.
///
/// # Confidence
/// medium - every guard, call and comparison is literal; the meaning of the
/// two collider records and of `0x8042B87C` is inferred from the three
/// `0x8008C4xx` bound helpers they feed.
pub unsafe fn da_pl_base_is_enable_stamp_player_jump(player: usize, other: usize, area: usize) -> u32 {
    let owner = DCc::at(area).owner() as usize;

    if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1) != 0 {
        return 0;
    }
    if crate::game::layouts::DBaseActor::at(player as usize).speed().y() >= W87_ZERO_8042B878 {
        return 0;
    }
    if da_pl_base_is_status(player, 0x1C) != 0 {
        return 0;
    }
    if da_pl_base_is_status(player, 0x1F) != 0 {
        return 0;
    }
    if call_actor_slot1(owner, 0x3CC) != 0 {
        return 0;
    }
    if DaPlBase::at(owner).unk_3a4() != 0 {
        return 0;
    }
    if da_pl_base_is_demo_type(player, 4) != 0 {
        return 0;
    }
    if da_pl_base_is_demo_type(owner, 4) != 0 {
        return 0;
    }

    let top = w91_bound_upper(area) - platform::read_f32(W91_FALL_BIAS_8042B87C);
    let centre = w91_bound_centre(area);
    let limit = if top < centre { centre } else { top };
    let bottom = w91_bound_lower(other);

    (bottom > limit) as u32
}

// ---------------------------------------------------------------------------
// 0x80053DF0 - stop an upward launch or clamp it on the ground
// ---------------------------------------------------------------------------

/// Zeroes a positive vertical speed and refreshes the movement state, or
/// stores the landing speed when event flag `0x3A` is set.
///
/// # Original
/// - Ghidra: `FUN_80053DF0` at `0x80053DF0` (108 bytes)
/// - Symbol: `daPlBase_c::setStampReduction()`
/// - Evidence: `work/ghidra/main-gb/export/80053df0_FUN_80053df0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0xEC` and calls class slot `+0x108` on the flag-clear path.
///
/// # Safety
/// `player + 0x60` must hold a live vtable on the flag-clear path.
///
/// # Confidence
/// medium - the guard, the store and the slot are literal; the value at
/// `0x8042B8A8` and the role of `+0x108` are inferred.
pub unsafe fn da_pl_base_set_stamp_reduction(player: usize) {
    if da_pl_base_is_status(player, 0x3A) == 0 {
        if W87_ZERO_8042B878 < crate::game::layouts::DBaseActor::at(player as usize).speed().y() {
            crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(W87_ZERO_8042B878);
        }
        let _ = call_actor_slot1(player, 0x108);
    } else {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(f32::from_bits(platform::read_u32(W91_LAND_SPEED_8042B8A8)));
    }
}

// ---------------------------------------------------------------------------
// 0x80053E60 - hit-reaction effect plus an impulse on the Y position
// ---------------------------------------------------------------------------

/// Plays the actor's `+0x3FC` hit effect and adds `impulse` to `+0xB0`.
///
/// While event flag `0x3A` is set the function only stores `1.0` in `+0xEC`
/// and returns. Otherwise the effect strength is `0x8042B9CC`, replaced by
/// `0x8042B8E4` when [`da_pl_base_is_mame_action`] reports the airborne/knocked state. The
/// second argument of the slot is always the current horizontal speed
/// `+0x10C`.
///
/// A non-zero `mode` additionally sends effect id `7` through the owner table
/// and, when the movement controller at `+0xEA4` reports a brake, replaces the
/// strength with `0x8042B9D0`; the final slot flag is then `1` instead of `0`.
///
/// # Original
/// - Ghidra: `FUN_80053E60` at `0x80053E60` (292 bytes)
/// - Symbol: `daPlBase_c::setStampPlayerJump(bool, float)`
/// - Evidence: `work/ghidra/main-gb/export/80053e60_FUN_80053e60.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `mode`: `0` for the plain hit, non-zero for the owner-notifying variant.
/// - `impulse`: amount added to the Y position `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `+0x3FC`, may call `0x800D8BB0` and `0x8005E740`, and
/// writes `+0xB0` (or `+0xEC` on the flag path).
///
/// # Safety
/// `player + 0x60` must hold a live vtable, `player + 0xEA4` a movement
/// controller, and the owner index in `+0x38D` must be valid for the effect
/// table.
///
/// # Confidence
/// medium - the branch tree, all four constants and the two call shapes are
/// literal; the effect id `7` and the strength roles are inferred.
pub unsafe fn da_pl_base_set_stamp_player_jump(player: usize, mode: u32, impulse: f32) {
    if crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32)(player, 0x3A) != 0 {
        crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .set_y(W87_ONE_8042B874);
        return;
    }

    let mut strength = platform::read_f32(W91_HIT_STRENGTH_8042B9CC);
    if crate::platform::guest_fn!(0x8005_6BD0usize, fn(usize) -> u32)(player) != 0 {
        strength = platform::read_f32(W91_HIT_STRENGTH_AIR_8042B8E4);
    }

    if mode == 0 {
        let _ = w91_call_effect_3fc(
            player,
            strength,
            crate::game::layouts::DBaseActor::at(player as usize).forward_speed(),
            0,
        );
    } else {
        let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i8 as u32;
        platform::call5(
            0x800D_8BB0,
            platform::read_u32(OWNER_TABLE_8042A008),
            owner,
            7,
            0,
            0,
        );
        if platform::call1(0x8005_E740, (player + ACTOR_MOVE_STATE) as u32) != 0 {
            strength = platform::read_f32(W91_HIT_STRENGTH_BRAKE_8042B9D0);
        }
        let _ = w91_call_effect_3fc(
            player,
            strength,
            crate::game::layouts::DBaseActor::at(player as usize).forward_speed(),
            1,
        );
    }

    crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .set_y(
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
                + impulse,
        );
}

// ---------------------------------------------------------------------------
// 0x800564F0 - start a "get-up"/idle animation and clear the controller
// ---------------------------------------------------------------------------

/// Starts class animation `0xB` (or the default animation) and clears the
/// animation controller when the slot accepts the request.
///
/// # Original
/// - Ghidra: `FUN_800564F0` at `0x800564F0` (176 bytes)
/// - Symbol: `daPlBase_c::setPressBgDamage(int, int)`
/// - Evidence: `work/ghidra/main-gb/export/800564f0_FUN_800564f0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `animation`: `0xB` selects the special request, any other value asks for
///   animation `0`.
///
/// # Returns
/// `1` when the class slot accepted the animation, `0` otherwise.
///
/// # Side effects
/// Calls vtable slot `+0x450`, clears the animation controller at `+0x1EC`
/// through `0x80075070`, and on the default branch sends effect id `4` through
/// the owner table.
///
/// # Safety
/// `player + 0x60` must hold a live vtable, `+0x1EC` a live animation
/// controller and the owner index a valid effect-table slot.
///
/// # Confidence
/// high - both requests, the clear call and the effect call are literal.
pub unsafe fn da_pl_base_set_press_bg_damage(player: usize, animation: u32) -> u32 {
    let started = if animation == 0x0B {
        call_actor_slot3(player, 0x450, 0, 0x0B)
    } else {
        call_actor_slot3(player, 0x450, 0, 0)
    };

    if started == 0 {
        return 0;
    }

    platform::call1(W91_ANIM_CLEAR_80075070, (player + ACTOR_ANIM) as u32);

    if animation != 0x0B {
        let owner = crate::game::layouts::DActor::at(player as usize).owner_player() as i8 as u32;
        platform::call5(
            0x800D_8BB0,
            platform::read_u32(OWNER_TABLE_8042A008),
            owner,
            4,
            0,
            0,
        );
    }

    1
}

// ---------------------------------------------------------------------------
// 0x80056900 - "may keep falling" predicate
// ---------------------------------------------------------------------------

/// Reports whether the player is still falling or has nothing below it.
///
/// The answer is `1` when `+0xEC <= 0.0` and either event flag `0x4E` is clear,
/// the linked actor handle `+0x1008` does not resolve, or the resolved actor's
/// own `+0xEC` is `<= 0.0`. A positive (rising) vertical speed always answers
/// `0`.
///
/// # Original
/// - Ghidra: `FUN_80056900` at `0x80056900` (124 bytes)
/// - Symbol: `daPlBase_c::isRideCheckEnable()`
/// - Evidence: `work/ghidra/main-gb/export/80056900_FUN_80056900.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` or `0` as described above.
///
/// # Side effects
/// One event-flag test and one actor lookup (`0x80162D00`).
///
/// # Safety
/// `+0x1008` must be a valid lookup handle when flag `0x4E` is set.
///
/// # Confidence
/// high - the two guards, the lookup and the two `<= 0.0` tests are literal.
pub unsafe fn da_pl_base_is_ride_check_enable(player: usize) -> u32 {
    if crate::game::layouts::DBaseActor::at(player as usize).speed().y() > W87_ZERO_8042B878 {
        return 0;
    }
    if da_pl_base_is_status(player, 0x4E) == 0 {
        return 1;
    }
    let linked =
        platform::call1(W88_RESOLVE_80162D00, crate::game::layouts::DaPlBase::at(player as usize).unk_1008()) as usize;
    if linked == 0 {
        return 1;
    }
    (DBaseActor::at(linked as usize).speed().y() <= W87_ZERO_8042B878) as u32
}

// ---------------------------------------------------------------------------
// 0x80056980 - store the crouch/aim rate and raise event flag 0x5D
// ---------------------------------------------------------------------------

/// Sets event flag `0x5D` and stores `value` in `+0x10D0`.
///
/// # Original
/// - Ghidra: `FUN_80056980` at `0x80056980` (64 bytes)
/// - Symbol: `daPlBase_c::setStatus5D(float f)`
/// - Evidence: `work/ghidra/main-gb/export/80056980_FUN_80056980.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `value`: rate stored in `+0x10D0` (`f1` in the export, printed as a
///   `double`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word of the event-flag array and `+0x10D0`.
///
/// # Safety
/// `player` must be writable and flag `0x5D` must select a flag word in it.
///
/// # Confidence
/// high - the flag id, the setter call and the store are literal.
pub unsafe fn da_pl_base_set_status5_d(player: usize, value: f32) {
    da_pl_base_on_status(player, 0x5D);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_10d0(value);
}

// ---------------------------------------------------------------------------
// 0x80056BD0 - "is in stage 3 and not in the special state" predicate
// ---------------------------------------------------------------------------

/// Returns `1` when the actor's stage word is `3` and class slot `+0x3D0`
/// returns `0`.
///
/// # Original
/// - Ghidra: `FUN_80056BD0` at `0x80056BD0` (76 bytes)
/// - Symbol: `daPlBase_c::isMameAction()`
/// - Evidence: `work/ghidra/main-gb/export/80056bd0_FUN_80056bd0.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when `+0x1090 == 3` and the slot returns `0`, else `0`.
///
/// # Side effects
/// One class-slot call.
///
/// # Safety
/// `player + 0x60` must hold a live vtable.
///
/// # Confidence
/// high - the stage compare and the slot id are literal.
pub unsafe fn da_pl_base_is_mame_action(player: usize) -> u32 {
    if crate::game::layouts::DaPlBase::at(player as usize).powerup() == 3 && call_actor_slot1(player, 0x3D0) == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80056C30 - overwrite a whole event-flag word with one bit
// ---------------------------------------------------------------------------

/// Stores `1 << (flag & 31)` into the event-flag word that holds `flag`.
///
/// Unlike [`da_pl_base_on_status`], which ORs the bit into the existing word, this body
/// stores the bit alone, clearing every other flag that shares the word. The
/// export's twisted shift expression is the standard `flag & 0x1F` sequence.
///
/// # Original
/// - Ghidra: `FUN_80056C30` at `0x80056C30` (52 bytes)
/// - Symbol: `daPlBase_c::setStatus(int)`
/// - Evidence: `work/ghidra/main-gb/export/80056c30_FUN_80056c30.c`
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `flag`: event-flag id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one `u32` of the flag array at `+0x1014`.
///
/// # Safety
/// `flag` must select a word inside the actor's flag array.
///
/// # Confidence
/// medium - the store (not an OR) and the shift are literal; the intent to
/// overwrite the word is unusual enough that it is called out here.
pub unsafe fn da_pl_base_set_status(player: usize, flag: u32) {
    let word = event_flag_word(player, flag);
    let shift = (flag as i32 % 32) as u32 & 63;
    FBase::at(word as usize).set_id(1u32.checked_shl(shift).unwrap_or(0));
}

// ---------------------------------------------------------------------------
// 0x80056D50 - tick the actor's timers and rebuild the effect cadence
// ---------------------------------------------------------------------------

/// Counts down the `+0x1074` timer and the ten other timer words, then runs
/// the two history helpers.
///
/// When `+0x1074` was non-zero after the decrement, a value below `0x3C` with
/// bit `2` set (or a value of `0x3C` or more with bit `3` set) raises event
/// flag `0xBC`.
///
/// # Original
/// - Ghidra: `FUN_80056D50` at `0x80056D50` (216 bytes)
/// - Symbol: `daPlBase_c::calcTimerProc()`
/// - Evidence: `work/ghidra/main-gb/export/80056d50_FUN_80056d50.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements eleven `u32` counters and calls [`da_pl_base_update_no_hit_player`] and
/// [`da_pl_base_calc_no_hit_obj_bg_timer`]; may raise event flag `0xBC`.
///
/// # Safety
/// `player` must be writable; every listed offset must be a live counter.
///
/// # Confidence
/// high - all eleven offsets, the threshold and the two bit tests are literal.
pub unsafe fn da_pl_base_calc_timer_proc(player: usize) {
    if int_s_lib_calc_timer_int((player + 0x1074) as *mut u32) != 0 {
        let value = crate::game::layouts::DaPlBase::at(player as usize).unk_1074();
        if (value as i32) < 0x3C {
            if (value & 4) != 0 {
                da_pl_base_on_status(player, 0xBC);
            }
        } else if (value & 8) != 0 {
            da_pl_base_on_status(player, 0xBC);
        }
    }

    int_s_lib_calc_timer_int((player + 0x1078) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x107C) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x106C) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x43C) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x3A0) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x3A4) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x6EC) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x1408) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x468) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x488) as *mut u32);
    int_s_lib_calc_timer_int((player + 0x48C) as *mut u32);

    da_pl_base_update_no_hit_player(player);
    da_pl_base_calc_no_hit_obj_bg_timer(player);
}

// ---------------------------------------------------------------------------
// 0x80056E30 - interface pointer of the actor
// ---------------------------------------------------------------------------

/// Returns the interface object reached from the sub-object at `+0xDE8`.
///
/// # Original
/// - Ghidra: `FUN_80056E30` at `0x80056E30` (12 bytes)
/// - Symbol: `daPlBase_c::getModel()`
/// - Evidence: `work/ghidra/main-gb/export/80056e30_FUN_80056e30.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `*(*(player + 0xDE8) + 4)`, the same interface pointer [`da_pl_base_initialize_state_funsui`]
/// loads before its `+0x5C` effect call.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0xDE8` must point at a live sub-object with a readable `+4`.
///
/// # Confidence
/// high - the two loads are literal.
pub unsafe fn da_pl_base_get_model(player: usize) -> u32 {
    crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model()
}

// ---------------------------------------------------------------------------
// 0x80057860 - add the per-frame cursor delta to the stored cursor
// ---------------------------------------------------------------------------

/// Advances the `+0x10C4` cursor by `+0x10D0` (doubled while flag `0x5D` is
/// set) and hands the sum to [`da_pl_base_set_jump_add_speed_f`].
///
/// # Original
/// - Ghidra: `FUN_80057860` at `0x80057860` (104 bytes)
/// - Symbol: `daPlBase_c::setAddLiftSpeedF()`
/// - Evidence: `work/ghidra/main-gb/export/80057860_FUN_80057860.c`
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_pl_base_set_jump_add_speed_f`], which writes `+0x14C4` unless bit `0` of `+0x10D4`
/// is set.
///
/// # Safety
/// `player` must be writable.
///
/// # Confidence
/// medium - the flag, the multiplier source (`0x8042B9C8`) and the addition
/// are literal; the cursor role of `+0x10C4` is inferred from
/// [`da_pl_base_set_jump_add_speed_f`]'s target field.
pub unsafe fn da_pl_base_set_add_lift_speed_f(player: usize) {
    let mut delta = crate::game::layouts::DaPlBase::at(player as usize).unk_10d0();
    if da_pl_base_is_status(player, 0x5D) != 0 {
        delta = platform::read_f32(W91_MOMENTUM_KICK_8042B9C8)
            * crate::game::layouts::DaPlBase::at(player as usize).unk_10d0();
    }
    let value = crate::game::layouts::DaPlBase::at(player as usize).unk_10c4() + delta;
    da_pl_base_set_jump_add_speed_f(player, value);
}

// ---------------------------------------------------------------------------
// 0x800460D0 - construct the actor
// ---------------------------------------------------------------------------

/// `daPlBase_c`'s constructor.
///
/// Builds the whole actor: base class, class vtable, seven repeated
/// sub-records, the `+0xDEC` effect record with its periodic timer, the four
/// `+0x1164` effect records, the two interfaces at `+0x1418`/`+0x1464`, the
/// two owner bytes and the final class defaults.
///
/// The export starts with `bl 0x802DCD64`, the outlined register-save entry
/// described in the module header, and prints `FUN_800460D0(void)`; the real
/// first argument is the object under construction in `r3`, which the
/// trailing `0x802DCDB0` restores as the return value.
///
/// # Original
/// - Ghidra: `FUN_800460D0` at `0x800460D0` (828 bytes)
/// - Symbol: `daPlBase_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/800460d0_FUN_800460d0.c`
///
/// # Arguments
/// - `this`: the object being constructed.
///
/// # Returns
/// Nothing; the original's `0x802DCDB0(this)` restore is omitted.
///
/// # Side effects
/// Writes most of the object's first `0x14AC` bytes and calls the base
/// constructor, seven sub-record constructors, the effect/timer set-up and the
/// two interface builders.
///
/// # Safety
/// `this` must point at freshly allocated, writable memory of at least
/// `0x14AC` bytes, and every global table named above must be initialised.
///
/// # Confidence
/// medium - every store and call is literal, but three callees are printed
/// with no argument list (`0x80064110`, `0x80053540`, `0x802DCDB0`), so their
/// receivers are inferred from the standard constructor shape.
pub unsafe fn da_pl_base_ctor(this: usize) {
    let d_ac_py_key_ctor = crate::platform::guest_fn!(0x8005_DFD0usize, fn(usize));
    platform::call1(W92_BASE_CTOR_80064110, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, W92_ACTOR_VTABLE_803084C8);

    // observed: the member at +0x494 takes its own vtable and nothing else.
    platform::call1(W92_MEMBER_CTOR_802D7AA0, (this + 0x494) as u32);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_494(W92_MEMBER_VTABLE_80308A80);

    // observed: seven sub-records ascending, but the last one (+0xCC0) has
    // its zero block written separately just before the effect record.
    let records = [0x5B0usize, 0x6F8, 0x820, 0x948, 0xA70, 0xB98, 0xCC0];
    let mut record_index = 0;
    while record_index < records.len() {
        let record = records[record_index];
        platform::call1(W92_MEMBER_CTOR_802D7AA0, (this + record) as u32);
        platform::write_u32(this + record, W92_MEMBER_VTABLE_80329958);
        if record != 0xCC0 {
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_114(0);
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_118(0);
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_11c(0);
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_11d(0);
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_120(0);
            crate::game::layouts::PlMember80329958::at(this + record).set_unk_124(0);
        }
        record_index += 1;
    }

    // observed: the +0xDEC effect record and its timer at +0xE60.
    let effect = this + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC;
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_dd4(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_dd8(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_ddc(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_ddd(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_de0(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_de4(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_model_mng(0);
    platform::call3(
        W92_EFFECT_INIT_80197300,
        effect as u32,
        0,
        platform::read_u32(platform::read_u32(W92_EFFECT_TABLE_8042A488) as usize + 0x5BC),
    );

    // observed: the +0xE50 block is {1.0f, 0, 1.0f, 0.0f}.
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e50(ACTOR_ONE.to_bits());
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e54(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e58(ACTOR_ONE.to_bits());
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e5c(ACTOR_ZERO.to_bits());
    FBase::at(effect).set_id(W92_EFFECT_VTABLE_80308A40);

    platform::call5(
        W92_TIMER_REGISTER_802DC9A0,
        (this + 0xE60) as u32,
        // observed: `&LAB_80046470`, the timer's reload callback.
        0x8004_6470,
        W92_DEALLOC_CALLBACK_80046490,
        8,
        6,
    );
    platform::call3(W92_SUBRECORD_INIT_80275570, effect as u32, 0, 4);

    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e40(6);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e44(1);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e98(5);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_e9c(6);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_ea0(0);
    FBase::at(effect).set_id(W92_EFFECT_VTABLE_803089C0);

    d_ac_py_key_ctor(this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4);
    platform::call1(W92_EFFECT_RECORD_CTOR_8008C200, (this + 0x1164) as u32);
    platform::call1(W92_EFFECT_RECORD_CTOR_8008C200, (this + 0x1208) as u32);
    platform::call1(W92_EFFECT_RECORD_CTOR_8008C200, (this + 0x12AC) as u32);
    platform::call1(W92_EFFECT_RECORD_CTOR_8008C200, (this + 0x1350) as u32);

    // observed: interface one uses the +0x1418 group, the second build uses
    // the +0x1464 group and then +0x1418 is switched to the other vtable.
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1418(W92_INTERFACE_VTABLE_80308950);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_141c(W92_INTERFACE_DESC_802FEAF8);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1420(W92_INTERFACE_DESC_80308980);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1424(W92_INTERFACE_DESC_80308998);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1428(this as u32);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_142c(0);
    platform::call4(
        W92_INTERFACE_BUILD_8015FC90,
        (this + 0x1430) as u32,
        (this + 0x141C) as u32,
        (this + 0x1420) as u32,
        W92_DEFAULT_HANDLER_80377A04 as u32,
    );

    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1464(W92_INTERFACE_VTABLE_80308950);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1418(W92_INTERFACE_VTABLE_80308920);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1468(W92_INTERFACE_DESC_802FEAF8);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_146c(W92_INTERFACE_DESC_80308980);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1470(W92_INTERFACE_DESC_80308998);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1474(this as u32);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1478(0);
    platform::call4(
        W92_INTERFACE_BUILD_8015FC90,
        (this + 0x147C) as u32,
        (this + 0x1468) as u32,
        (this + 0x146C) as u32,
        W92_DEFAULT_HANDLER_80377A04 as u32,
    );
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1464(W92_INTERFACE_VTABLE_80308920);

    // observed: the two owner bytes come from the local-player record, and
    // `+0x284` mirrors the `+0x38D` variant byte.
    let local_player = platform::read_u32(W92_LOCAL_PLAYER_8042A1C8) as usize;
    crate::game::layouts::DActor::at(this as usize).set_unk_349(DScStage::at(local_player).unk_120f());
    crate::game::layouts::DActor::at(this as usize).set_layer(DScStage::at(local_player).unk_1210());
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_1035(1);
    DActor::at(this).bc().set_unk_98(crate::game::layouts::DActor::at(this as usize).owner_player() as u8);

    crate::platform::guest_fn!(0x8004_E290usize, fn(usize, usize, u32))(this, IFACE_8035476C, 0);
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let animate = ActUnk800460d0VtableView::at(vtable).unk_294() as usize;
    platform::call3(animate, this as u32, W92_ANIM_NAME_8035421C as u32, 0);

    crate::game::layouts::DActor::at(this as usize).set_unk_380(3);
    crate::game::layouts::DaPlBase::at(this as usize).set_unk_3ec(f32::from_bits(platform::read_u32(W92_CTOR_WORD_8042B87C)));
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(0);
}

// ---------------------------------------------------------------------------
// 0x800467C0 - destroy the actor
// ---------------------------------------------------------------------------

/// `daPlBase_c`'s destructor.
///
/// Runs the class teardown: restores the vtable, releases the two interfaces,
/// the four effect records, the `+0xEA4` record, the timer and effect record,
/// the seven sub-records and the `+0x494` member, then frees `this` when
/// `destroy` is positive.
///
/// # Original
/// - Ghidra: `FUN_800467C0` at `0x800467C0` (652 bytes)
/// - Symbol: `daPlBase_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800467c0_FUN_800467c0.c`
///
/// # Arguments
/// - `this`: object to destroy, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// The whole `0x800460D0` construction in reverse, plus the optional heap
/// free `0x80162920`.
///
/// # Safety
/// `this` must be a live, fully constructed object of this class.
///
/// # Confidence
/// high - every guard, store and call is literal; the odd
/// `this != -0x1464` / `this != -0x1418` tests are the compiler's "member
/// address is non-null" form and are kept as plain address tests.
pub unsafe fn da_pl_base_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR, W92_ACTOR_VTABLE_803084C8);
        da_pl_base_release_cc_data(this);
        DaPlBase::at(this as usize).set_model_mng(0);

        // observed: both interface members are released with the wave-72
        // member release helper; the member address can never be null.
        if this + 0x147C != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x147C) as u32, 0);
        }
        if this + 0x1430 != 0 {
            platform::call2(W72_MEMBER_RELEASE_8015F9F0, (this + 0x1430) as u32, 0);
        }

        platform::call2(W92_EFFECT_RECORD_DTOR_8008C260, (this + 0x1350) as u32, 0xFFFF_FFFF);
        platform::call2(W92_EFFECT_RECORD_DTOR_8008C260, (this + 0x12AC) as u32, 0xFFFF_FFFF);
        platform::call2(W92_EFFECT_RECORD_DTOR_8008C260, (this + 0x1208) as u32, 0xFFFF_FFFF);
        platform::call2(W92_EFFECT_RECORD_DTOR_8008C260, (this + 0x1164) as u32, 0xFFFF_FFFF);
        d_ac_py_key_dtor((this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, -1);

        if this + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC != 0 {
            platform::call4(
                W92_TIMER_REMOVE_802DCA98,
                (this + 0xE60) as u32,
                W92_DEALLOC_CALLBACK_80046490,
                8,
                6,
            );
            platform::call2(W92_EFFECT_FREE_80197380, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC) as u32, 0);
        }

        // observed: the seven sub-records are torn down from +0xCC0 down to
        // +0x5B0, each in the same three steps.
        let records = [0xCC0usize, 0xB98, 0xA70, 0x948, 0x820, 0x6F8, 0x5B0];
        let mut record_index = 0;
        while record_index < records.len() {
            let record = records[record_index];
            platform::write_u32(this + record, W92_MEMBER_VTABLE_80329958);
            platform::call1(W92_SUBRECORD_RELEASE_8016D4B0, (this + record) as u32);
            platform::call2(W87_MEMBER_RESET_802D7B20, (this + record) as u32, 0);
            record_index += 1;
        }
        if this + 0x494 != 0 {
            platform::call2(W87_MEMBER_RESET_802D7B20, (this + 0x494) as u32, 0);
        }

        platform::call2(W72_MEMBER_RESET_800642B0, this as u32, 0);
        if destroy > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80046FC0 - reset the actor when the mode changes to 2
// ---------------------------------------------------------------------------

/// On mode `2`, snapshots the position delta into `+0x1038..+0x104C`, clears
/// thirteen event flags, applies the two conditional flag pairs, and then
/// always forwards the mode to the base-class hook.
///
/// # Original
/// - Ghidra: `FUN_80046FC0` at `0x80046FC0` (452 bytes)
/// - Symbol: `daPlBase_c::postExecute(fBase_c::MAIN_STATE_e)`
/// - Evidence: `work/ghidra/main-gb/export/80046fc0_FUN_80046fc0.c`
///
/// # Arguments
/// - `player`: the actor.
/// - `mode`: new mode; only `2` triggers the reset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six float stores, up to nineteen event-flag writes, [`da_pl_base_clear_follow_mame_kuribo`],
/// [`da_pl_base_clear_cc_player_rev`], [`da_pl_base_clear_cc_data`] and the base hook `0x80064490`.
///
/// # Safety
/// `player` must be a live actor and `mode` is forwarded unchanged to the base
/// hook.
///
/// # Confidence
/// high - the nine-flag run, the two conditional pairs and the unconditional
/// tail call are literal.
pub unsafe fn da_pl_base_post_execute(player: usize, mode: u32) {
    if mode == 2 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1038(crate::game::layouts::DBaseActor::at(player as usize).prev_pos().x() - crate::game::layouts::DBaseActor::at(player as usize).pos().x());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_103c(crate::game::layouts::DBaseActor::at(player as usize).prev_pos().y() - crate::game::layouts::DBaseActor::at(player as usize).pos().y());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1040(crate::game::layouts::DBaseActor::at(player as usize).prev_pos().z() - crate::game::layouts::DBaseActor::at(player as usize).pos().z());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1044(crate::game::layouts::DBaseActor::at(player as usize).pos().x());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1048(crate::game::layouts::DBaseActor::at(player as usize).pos().y());
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_104c(crate::game::layouts::DBaseActor::at(player as usize).pos().z());

        // observed: the nine unconditional clears, in this exact order.
        let clears = [
            0x1Au32, 0x1B, 0xBE, 0x59, 0x62, 0x5B, 0x5C, 0x89, 0x8B, 0x8C, 0x41, 0x42, 0x82,
        ];
        let mut index = 0;
        while index < clears.len() {
            da_pl_base_off_status(player, clears[index]);
            index += 1;
        }

        // observed: 0x8D is lowered only when set, and lowers 0x7D as well.
        if da_pl_base_is_status(player, 0x8D) != 0 {
            da_pl_base_off_status(player, 0x8D);
            if da_pl_base_is_status(player, 0xB9) != 0 {
                da_pl_base_on_status(player, 0x7D);
            }
        }

        // observed: 0x2E is lowered first, then re-raised when 0x2D was set.
        da_pl_base_off_status(player, 0x2E);
        if da_pl_base_is_status(player, 0x2D) != 0 {
            da_pl_base_off_status(player, 0x2D);
            da_pl_base_on_status(player, 0x2E);
        }

        da_pl_base_off_status(player, 0xA4);
        da_pl_base_clear_follow_mame_kuribo(player);
        da_pl_base_clear_cc_player_rev(player);
        da_pl_base_clear_cc_data(player);
    }
    platform::call2(W92_BASE_TICK_80064490, player as u32, mode);
}

// ---------------------------------------------------------------------------
// 0x80047630 - the stopped-motion gate
// ---------------------------------------------------------------------------

/// Decides whether a stopped actor may leave its motion state, calls actor slot
/// `+0x380` with that answer, then runs the foot-effect update.
///
/// The gate is a three-way tree on `+0x10C == 0`, the `+0x10D4` bits `0x800`,
/// `0x4` and `0x2000000`, `+0x488`, `+0x14C0` and the `+0xEA4` movement record.
/// Every failing branch calls slot `+0x380` with `1` and returns immediately;
/// the surviving path stores the answer in `uVar2` and calls slot `+0x37C`.
///
/// # Original
/// - Ghidra: `FUN_80047630` at `0x80047630` (348 bytes)
/// - Symbol: `daPlBase_c::walkAction_Move()`
/// - Evidence: `work/ghidra/main-gb/export/80047630_FUN_80047630.c`
///
/// # Arguments
/// - `player`: the actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May store `+0x488 = 3`, calls actor slots `+0x380`/`+0x37C`,
/// `0x80070820`, [`d_ac_py_key_button_walk`] and [`da_pl_base_set_run_foot_effect`].
///
/// # Safety
/// `player` must be a live actor with a readable class vtable at `+0x60`.
///
/// # Confidence
/// medium - every branch is literal; the two virtual slots and the meaning of
/// the `+0x10D4` bits are inferred from their neighbours in this cluster.
pub unsafe fn da_pl_base_walk_action_move(player: usize) {
    let mut answer = 1u32;
    if crate::game::layouts::DBaseActor::at(player as usize).forward_speed() == ACTOR_ZERO {
        let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
        if (flags & 0x800) == 0
            && crate::game::layouts::DaPlBase::at(player as usize).unk_488() == 0
            && crate::game::layouts::DaPlBase::at(player as usize).unk_14c0() == ACTOR_ZERO
        {
            if (flags & 4) != 0 {
                if crate::game::layouts::DaPlBase::at(player as usize).powerup() != 3
                    || platform::call2(
                        W92_ANIM_QUERY_80070820,
                        (player + 0x1EC) as u32,
                        crate::game::layouts::DActor::at(player as usize).facing() as u32,
                    ) != 1
                {
                    call_actor_slot(player, 0x380, 1);
                    return;
                }
                answer = 0;
            }
            if (flags & 0x0200_0000) != 0 || d_ac_py_key_button_walk(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4, 0) == 0 {
                call_actor_slot(player, 0x380, 1);
                return;
            }
        } else if d_ac_py_key_button_walk(player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4, 0) == 0 {
            call_actor_slot(player, 0x380, 1);
            return;
        } else {
            answer = 0;
        }
    } else if (crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 2) != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_488(3);
    }
    call_actor_slot(player, 0x37C, answer);
    da_pl_base_set_run_foot_effect(player);
}

// ---------------------------------------------------------------------------
// 0x80047C40 - ground contact: raise the flags and decay the hop height
// ---------------------------------------------------------------------------

/// Raises the contact flags, asks the movement interface for the ground
/// transition when `+0x14A0` is clear, then decays `+0x14C8` into `+0x14CC`
/// while the `+0x10E0` bit `2` is set.
///
/// # Original
/// - Ghidra: `FUN_80047C40` at `0x80047C40` (196 bytes)
/// - Symbol: `daPlBase_c::initializeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/80047c40_FUN_80047c40.c`
///
/// # Arguments
/// - `player`: the actor. `+0x6EC` gates the second flag, `+0xDE8`+4 is the
///   movement interface, `+0x14C8`/`+0x14CC`/`+0x14D0` are the hop state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two event flags, one three-double virtual call, three float stores.
///
/// # Safety
/// The interface at `+0xDE8` must be live and its slot `+0x5C` must take
/// `(f64, f64, f64, self, selector)`.
///
/// # Confidence
/// medium - the guards and stores are literal; the `+0x5C` call shape is read
/// off the three `f1..f3` arguments the export prints.
pub unsafe fn da_pl_base_initialize_state_fall(player: usize) {
    da_pl_base_on_status(player, 0xA0);
    if crate::game::layouts::DaPlBase::at(player as usize).unk_6ec() != 0 {
        da_pl_base_on_status(player, 0x4D);
    }
    if crate::game::layouts::DaPlBase::at(player as usize).unk_14a0() == 0 {
        let interface = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
        let vtable = platform::read_u32(interface) as usize;
        let method = ActUnk80047c40VtableView::at(vtable).unk_5c() as usize;
        w92_call_f64_f64_f64(
            method,
            read_f32(W92_SLOT56_DOUBLE_80370E14) as f64,
            read_f32(W92_FRAME_STEP_8042B8A4) as f64,
            ACTOR_ZERO as f64,
            interface as u32,
            6,
        );
    }
    if (crate::game::layouts::DaPlBase::at(player as usize).unk_10e0() & 2) != 0 {
        let hop = crate::game::layouts::DaPlBase::at(player as usize).unk_14c8();
        let step = read_f32(W92_FRAME_STEP_8042B8A4);
        if ACTOR_ZERO < hop * crate::game::layouts::DBaseActor::at(player as usize).forward_speed() {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14cc(hop);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c8(ACTOR_ZERO);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14d0((hop / step).abs());
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80047DC0 - pick the brake or idle rate
// ---------------------------------------------------------------------------

/// Runs the "can move" test, then either starts the `0x15` animation on the
/// movement interface or just retimes it, selecting the rate by the `+0x10D4`
/// bit `0x4000`, and reports whether the branch was taken.
///
/// # Original
/// - Ghidra: `FUN_80047DC0` at `0x80047DC0` (288 bytes)
/// - Symbol: `daPlBase_c::setCancelCrouch()`
/// - Evidence: `work/ghidra/main-gb/export/80047dc0_FUN_80047dc0.c`
///
/// # Arguments
/// - `this`: the actor.
///
/// # Returns
/// `1` when [`da_pl_base_check_stand_up_roof_on_lift`] reported "cannot move", `0` otherwise.
///
/// # Side effects
/// Two or three interface calls, one event flag and one animation restart.
///
/// # Safety
/// `this + 0xDE8` must point at the movement interface and its slots `+0x5C`,
/// `+0x84` and `+0x8C` must accept the printed argument shapes.
///
/// # Confidence
/// medium - the control flow and the three call shapes are literal; the
/// "brake" meaning of bit `0x4000` is inferred from the negative rate it
/// selects.
pub unsafe fn da_pl_base_set_cancel_crouch(this: usize) -> u32 {
    if da_pl_base_check_stand_up_roof_on_lift(this) != 0 {
        return 0;
    }
    let interface =
        crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(this as usize).model_mng() as usize).model() as usize;
    if DPyMdlBase::at(interface as usize).unk_154() != 0x15 {
        let vtable = platform::read_u32(interface) as usize;
        let start = ActUnk80047dc0VtableView::at(vtable).unk_5c() as usize;
        w92_call_f64_f64_f64(
            start,
            read_f32(W92_SLOT5C_DOUBLE_A_80370EC8) as f64,
            read_f32(W92_SLOT5C_DOUBLE_B_80370ECC) as f64,
            ACTOR_ZERO as f64,
            interface as u32,
            0x15,
        );
        let shift = platform::read_u32(platform::read_u32(interface) as usize + 0x84) as usize;
        w92_call_f64(
            shift,
            interface as u32,
            (DPyMdlBase::at(interface as usize).unk_50() - ACTOR_ONE) as f64,
        );
    }
    // observed: the second interface load is a fresh one; the export reads
    // `+0xDE8`+4 again before the rate call.
    let interface =
        crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(this as usize).model_mng() as usize).model() as usize;
    let rate_slot =
        platform::read_u32(platform::read_u32(interface) as usize + 0x8C) as usize;
    if (crate::game::layouts::DaPlBase::at(this as usize).flags_10d4() & 0x4000) == 0 {
        w92_call_f64(rate_slot, interface as u32, read_f32(W92_IDLE_RATE_8042B8A8) as f64);
    } else {
        w92_call_f64(
            rate_slot,
            interface as u32,
            -(read_f32(W92_BRAKE_RATE_8042CA70) as f64),
        );
    }
    da_pl_base_on_status(this, 0x52);
    call_actor_slot3(this, 0x294, ANIM_NAME_8035425C as u32, 1);
    1
}

// ---------------------------------------------------------------------------
// 0x80047F10 - two-point terrain probe against the `+0xB0` sample
// ---------------------------------------------------------------------------

/// Reports whether either of two probe points lies below the actor's `+0xB0`
/// sample; the second probe runs only when the first one fails.
///
/// Class vtable slot `+0xEC` supplies a record whose `+0x04` and `+0x08` words
/// are offsets, and slot `+0xF8` supplies a double added to `+0xB0`. Each
/// offset is divided by the SDA scale at `0x8042B8B0`, added to `+0xAC` and
/// handed to the terrain probe `0x80075CA0`; the probe's `f32` output is then
/// compared with `(y + angle) - 1.0f`.
///
/// # Original
/// - Ghidra: `FUN_80047F10` at `0x80047F10` (360 bytes)
/// - Symbol: `daPlBase_c::checkStandUpRoof()`
/// - Evidence: `work/ghidra/main-gb/export/80047f10_FUN_80047f10.c`
///
/// # Arguments
/// - `this`: the actor. `+0x60` is the class vtable, `+0xAC`/`+0xB0` the two
///   position floats, `+0x38F` and `+0x1035` the two probe bytes.
///
/// # Returns
/// `1` when a probe succeeded and the sample is above the returned surface,
/// `0` otherwise.
///
/// # Side effects
/// One virtual call on slot `+0xEC`, one on slot `+0xF8`, and up to two calls
/// to the terrain probe. Nothing is written to `this`.
///
/// # Safety
/// Both vtable slots must be live and must accept `this` in `r3`; the probe
/// must use the `(in x, out surface, byte, byte)` shape shown here.
///
/// # Confidence
/// medium - the branch tree, both record offsets and both comparisons are
/// literal; the two virtual slots and the probe's float semantics are inferred
/// from the call shape, and the two dead stack words named below are omitted.
///
/// # Notes
/// The export also writes the probe's `y` (`+0xB0` plus the SDA word at
/// `0x8042B8AC`) and `z` (`+0xB4`) into two stack words that are never read, so
/// they are omitted. Its `0x43300000` sequence is the signed-int to double
/// conversion and is written here as a plain `i32` cast.
pub unsafe fn da_pl_base_check_stand_up_roof(this: usize) -> u32 {
    let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;

    // observed: slot +0xEC is called with the receiver implicit in r3.
    let record_slot = ActUnk80047f10VtableView::at(vtable).unk_ec() as usize;
    let record = platform::call1(record_slot, this as u32) as usize;
    if record == 0 {
        return 0;
    }

    let angle_slot = ActUnk80047f10VtableView::at(vtable).unk_f8() as usize;
    let angle: f64 =
        crate::platform::guest_fn!(angle_slot, fn(u32) -> f64)(this as u32);

    // observed: `(float)((double)y + angle) - 1.0f`, compared as a double.
    let above = ((crate::game::layouts::DBaseActor::at(this as usize).pos().y() as f64 + angle) as f32) - ACTOR_ONE;
    let scale = read_f32(W97_PROBE_SCALE_8042B8B0);
    let owner = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    let mode = crate::game::layouts::DaPlBase::at(this as usize).unk_1035() as u32;

    let mut x = crate::platform::GuestLocal::new( crate::game::layouts::DBaseActor::at(this as usize).pos().x() + ((FBase::at(record).params()) as i32 as f32) / scale);
    let mut surface = crate::platform::GuestLocal::<f32>::new( 0.0f32); // observed: uninitialised in the export; written by the probe.
    let first = platform::call4(
        W97_PROBE_80075CA0,
        ((x.as_mut_ptr() as *mut f32)) as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        owner,
        mode,
    );
    if first != 0 && !((above as f64) <= (*surface as f64)) {
        return 1;
    }

    *x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() + (ActUnk80047f10RecordArr::at(record).unk_8() as f32) / scale;
    *surface = 0.0;
    let second = platform::call4(
        W97_PROBE_80075CA0,
        ((x.as_mut_ptr() as *mut f32)) as u32,
        ((surface.as_mut_ptr() as *mut f32)) as u32,
        owner,
        mode,
    );
    if second != 0 && !((above as f64) <= (*surface as f64)) {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800556F0 - probe the ground 128 units above and below the actor
// ---------------------------------------------------------------------------

/// `checkSinkSand`: flags whether the player is in sinking sand.
///
/// Builds the point `(x, y + 128, z)` from the actor position, asks
/// `0x800757B0` for the surface under it, and raises three bits in `+0x10D4`
/// when the actor body, the effect height and the adjusted body are all below
/// that surface.
///
/// # Original
/// - Ghidra: `FUN_800556F0` at `0x800556F0` (228 bytes)
/// - Symbol: `daPlBase_c::checkSinkSand()`
/// - Evidence: `work/ghidra/main-gb/export/800556f0_FUN_800556f0.c`
///
/// # Arguments
/// - `player`: gameplay actor. `+0xAC..+0xB4` is the world position,
///   `+0x1030` the body height, `+0x1144` the returned surface height,
///   `+0x38F`/`+0x1035` two bytes forwarded to the probe, `+0x10D4` the flag
///   word.
///
/// # Returns
/// `1` when the probe reported a surface, `0` when it did not.
///
/// # Side effects
/// Up to three OR-writes of `+0x10D4` (bits `0x08000000`, `0x10000000`,
/// `0x20000000`) and one call to `0x8006CED0` that fills a three-float stack
/// block.
///
/// # Safety
/// `player` must be a live actor with a readable position and `+0x1144`;
/// `0x800757B0` must accept a five-argument `(point, out, byte, byte, 3)`
/// shape.
///
/// # Confidence
/// medium - the point, the flags and the three comparisons are literal; the
/// probe `0x800757B0` and the effect-height helper `0x8006CED0` are known only
/// by address, and the two bytes are forwarded without a recovered meaning.
pub unsafe fn da_pl_base_check_sink_sand(player: usize) -> u32 {
    // observed: the probe point lifts the actor Y by 128.0f.
    let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
    let probe_addr = probe.as_mut_ptr() as usize;
    platform::write_u32(probe_addr, crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits());
    ActUnk800556f0ProbeAddrArr::at(probe_addr).set_unk_4(crate::game::layouts::DBaseActor::at(player as usize).pos().y() + W98_PROBE_LIFT_8042B9E4);
    ActUnk800556f0ProbeAddrArr::at(probe_addr).set_unk_8(crate::game::layouts::DBaseActor::at(player as usize).pos().z().to_bits());

    let hit = platform::call5(
        0x8007_57B0,
        probe_addr as u32,
        (player + 0x1144) as u32,
        u32::from(crate::game::layouts::DActor::at(player as usize).layer()),
        u32::from(crate::game::layouts::DaPlBase::at(player as usize).unk_1035()),
        3,
    );
    if hit == 0 {
        return 0;
    }

    let surface = crate::game::layouts::DaPlBase::at(player as usize).unk_1144();
    if crate::game::layouts::DBaseActor::at(player as usize).pos().y() < surface {
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() | 0x0800_0000);
    }

    // unknown: 0x8006CED0 fills a three-float block; only its Y is read.
    let mut effect_point = crate::platform::GuestLocal::new( [0u32; 3]);
    platform::call2(
        0x8006_CED0,
        effect_point.as_mut_ptr() as usize as u32,
        player as u32,
    );
    if read_f32(effect_point.as_mut_ptr() as usize + 4) < surface {
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() | 0x1000_0000);
    }

    if crate::game::layouts::DBaseActor::at(player as usize).pos().y() + crate::game::layouts::DaPlBase::at(player as usize).unk_1030() < surface {
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() | 0x2000_0000);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80055810 - edge push when the actor is idle and close to a bound
// ---------------------------------------------------------------------------

/// `checkSideViewLemit`: keeps the player inside the side edges of the view.
///
/// Leaves the automatic edge test when the carry manager is holding someone,
/// the actor is in one of four gate states, or the edge-mode word is set;
/// otherwise compares the actor X with the two bounds derived from the world
/// object and calls [`da_pl_base_calc_side_limit_mult_l`] / [`da_pl_base_calc_side_limit_mult_r`] at the matching side,
/// then runs [`da_pl_base_check_disp_side_lemit`] unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80055810` at `0x80055810` (236 bytes)
/// - Symbol: `daPlBase_c::checkSideViewLemit()`
/// - Evidence: `work/ghidra/main-gb/export/80055810_FUN_80055810.c`
///
/// # Arguments
/// - `player`: gameplay actor; `+0xAC` is X, `+0x3EC` the body half-width,
///   `+0x348` the facing byte read by the two clamps.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two bound queries (`0x80078A70` / `0x80078C10`), at most two clamp calls
/// and one [`da_pl_base_check_disp_side_lemit`] call.
///
/// # Safety
/// `player` must be live, the carry-manager pointer at
/// [`W98_CARRY_MANAGER_80429C94`] must be valid, and the world object at
/// [`W98_WORLD_80429DD0`] readable.
///
/// # Confidence
/// medium - the guard chain and both comparisons are literal; the `f64`
/// argument of each clamp call is not printed by the export and is supplied as
/// the bound the sibling [`da_pl_base_check_disp_side_lemit`] passes at the same call sites.
pub unsafe fn da_pl_base_check_side_view_lemit(player: usize) {
    let manager = platform::read_u32(W98_CARRY_MANAGER_80429C94) as usize;
    // observed: `+0x94` is tested before the gate flags are read.
    let carrying = DaPyDemoMng::at(manager).unk_94() != 0;
    let first = carrying || da_pl_base_is_demo_type(player, 4) == 0;

    if !first {
        return;
    }
    if da_pl_base_is_status(player, 0x53) != 0
        || da_pl_base_is_status(player, 0x6F) != 0
        || da_pl_base_is_status(player, 0x8D) != 0
    {
        return;
    }

    if platform::read_i32(W98_EDGE_MODE_8042A208) == 0 {
        let world = platform::read_u32(W98_WORLD_80429DD0);
        let x = crate::game::layouts::DBaseActor::at(player as usize).pos().x();
        let own = crate::game::layouts::DaPlBase::at(player as usize).unk_3ec();

        let left = own + w98_call_owner_f64(0x8007_8A70, world) as f32;
        if x <= left {
            da_pl_base_calc_side_limit_mult_l(left as f64, player);
        }
        let right = w98_call_owner_f64(0x8007_8C10, world) as f32 - own;
        if right <= x {
            da_pl_base_calc_side_limit_mult_r(right as f64, player);
        }
    }
    da_pl_base_check_disp_side_lemit(player);
}

// ---------------------------------------------------------------------------
// 0x80055A00 - clamp a negative ground speed to the left-facing minimum
// ---------------------------------------------------------------------------

/// Raises bit `0x80000` of `+0x10D4`, installs `target` through `0x80055900`,
/// and, when the resulting ground speed is negative, clamps it to `-0.01f`
/// while facing left (`+0x348 == 1`) or to `0.0f` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80055A00` at `0x80055A00` (112 bytes)
/// - Symbol: `daPlBase_c::calcSideLimitMultL(float)`
/// - Evidence: `work/ghidra/main-gb/export/80055a00_FUN_80055a00.c`
///
/// # Arguments
/// - `target`: X target installed by `0x80055900`. The export loses this
///   register pair (`double param_1` in the callee); the sibling
///   [`da_pl_base_check_disp_side_lemit`] passes its left bound.
/// - `this`: gameplay actor. `+0x10C` is the ground speed and `+0x348` the
///   facing byte.
///
/// # Returns
/// `1` when the speed was clamped, `0` when it was already at or above zero.
///
/// # Side effects
/// One `+0x10D4` OR-write, one `0x80055900` call and one `+0x10C` write.
///
/// # Safety
/// `this` must be live and writable through `+0x10D4`/`+0x10C`.
///
/// # Confidence
/// medium - the bit, the guard and both clamp values are literal
/// (`-0.01f` at `0x8042B9F0`, `0.0f` at `0x8042B878`); the `f64` target comes
/// from the call site, and `0x80055900` is untranslated.
pub unsafe fn da_pl_base_calc_side_limit_mult_l(target: f64, this: usize) -> u32 {
    let flags = DaPlBase::at(this as usize).flags_10d4() | 0x0008_0000;
    DaPlBase::at(this as usize).set_flags_10d4(flags);
    // unknown: 0x80055900 turns a target X into heading and lateral speed.
    w98_call_f64_void(0x8005_5900, target, this as u32);

    if DBaseActor::at(this as usize).forward_speed() < ACTOR_ZERO {
        if DActor::at(this as usize).facing() == 1 {
            DBaseActor::at(this as usize).set_forward_speed(W98_MIN_STEP_8042B9F0);
        } else {
            DBaseActor::at(this as usize).set_forward_speed(ACTOR_ZERO);
        }
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80055A70 - clamp a positive ground speed to the right-facing minimum
// ---------------------------------------------------------------------------

/// Mirror of [`da_pl_base_calc_side_limit_mult_l`]: raises bit `0x100000` of `+0x10D4` and clamps a
/// positive ground speed to `+0.01f` while facing right (`+0x348 == 0`) or to
/// `0.0f` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80055A70` at `0x80055A70` (112 bytes)
/// - Symbol: `daPlBase_c::calcSideLimitMultR(float)`
/// - Evidence: `work/ghidra/main-gb/export/80055a70_FUN_80055a70.c`
///
/// # Arguments
/// - `target`: X target installed by `0x80055900`, lost from the export for the
///   same reason as in [`da_pl_base_calc_side_limit_mult_l`].
/// - `this`: gameplay actor. `+0x10C` is the ground speed and `+0x348` the
///   facing byte.
///
/// # Returns
/// `1` when the speed was clamped, `0` when it was already at or below zero.
///
/// # Side effects
/// One `+0x10D4` OR-write, one `0x80055900` call and one `+0x10C` write.
///
/// # Safety
/// `this` must be live and writable through `+0x10D4`/`+0x10C`.
///
/// # Confidence
/// medium - same shape as [`da_pl_base_calc_side_limit_mult_l`] with the polarity and the facing test
/// inverted; the `f64` target is supplied by the call site.
pub unsafe fn da_pl_base_calc_side_limit_mult_r(target: f64, this: usize) -> u32 {
    let flags = DaPlBase::at(this as usize).flags_10d4() | 0x0010_0000;
    DaPlBase::at(this as usize).set_flags_10d4(flags);
    w98_call_f64_void(0x8005_5900, target, this as u32);

    if ACTOR_ZERO < DBaseActor::at(this as usize).forward_speed() {
        if DActor::at(this as usize).facing() == 0 {
            DBaseActor::at(this as usize).set_forward_speed(W98_MAX_STEP_8042B9E0);
        } else {
            DBaseActor::at(this as usize).set_forward_speed(ACTOR_ZERO);
        }
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80055AE0 - per-frame edge push with hysteresis
// ---------------------------------------------------------------------------

/// `checkDispSideLemit`: pushes the player back inside the screen's side edges.
///
/// Computes the left and right walkable bounds from the scene object and the
/// actor's `+0x3EC` half-width, then pushes the actor back inside the band.
/// Each side keeps a one-byte engaged flag (`+0x140D` left, `+0x140C` right)
/// and a float overshoot (`+0x1414`, `+0x1410`) so the push only fires once the
/// accumulated gap is real.
///
/// # Original
/// - Ghidra: `FUN_80055AE0` at `0x80055AE0` (532 bytes)
/// - Symbol: `daPlBase_c::checkDispSideLemit()`
/// - Evidence: `work/ghidra/main-gb/export/80055ae0_FUN_80055ae0.c`
///
/// # Arguments
/// - `player`: gameplay actor. `+0xAC` is X, `+0xB8` the body right edge,
///   `+0x3EC` the half-width, `+0x10DC` the two bit pairs `0x400`/`0x40` (left)
///   and `0x200`/`0x20` (right) that force the hard or soft push.
///
/// # Returns
/// `1` when a push was issued, `0` when the actor was inside the band or a
/// gate skipped the test.
///
/// # Side effects
/// Up to four `+0x14xx` writes and one [`da_pl_base_calc_side_limit_mult_l`] / [`da_pl_base_calc_side_limit_mult_r`] call.
///
/// # Safety
/// The scene at [`W22_SCENE_80429E00`] must be readable through `+0x40` and
/// `player` live through `+0x1414`.
///
/// # Confidence
/// medium - every branch is literal; the two `f64` arguments of the clamp
/// calls are not printed by the export and are supplied as the computed bound
/// of the branch that calls them.
pub unsafe fn da_pl_base_check_disp_side_lemit(player: usize) -> u32 {
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_calc_side_limit_mult_l =
        crate::platform::guest_fn!(0x8005_5A00usize, fn(f64, usize) -> u32);
    let da_pl_base_calc_side_limit_mult_r =
        crate::platform::guest_fn!(0x8005_5A70usize, fn(f64, usize) -> u32);
    if da_pl_base_is_status(player, 0xB8) != 0 || da_pl_base_is_status(player, 0x81) != 0 {
        return 0;
    }
    if platform::read_i32(W98_EDGE_MODE_8042A208) == 1 {
        return 0;
    }

    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let x = crate::game::layouts::DBaseActor::at(player as usize).pos().x();
    let own = crate::game::layouts::DaPlBase::at(player as usize).unk_3ec() as f64;
    let base = w98_call_f64_owner(0x8008_2240, x as f64, scene as u32);
    let left = (base + own) as f32;
    // observed: the right bound re-adds the scene `+0x40` float and then one
    // full unit before subtracting the half-width again.
    let inner = ((base + DBgParameter::at(scene).width() as f64) as f32 as f64 - own) as f32;
    let right = ACTOR_ONE + inner;

    if crate::game::layouts::DaPlBase::at(player as usize).unk_140d() == 0 {
        if x < left {
            let bits = crate::game::layouts::DaPlBase::at(player as usize).unk_10dc();
            if bits & 0x400 != 0 || bits & 0x40 == 0 {
                da_pl_base_calc_side_limit_mult_l(left as f64, player);
                return 1;
            }
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_140d(1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1414(x - left);
        }
    } else if crate::game::layouts::DaPlBase::at(player as usize).unk_140d() == 1 {
        if left < x {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_140d(0);
        }
        let gap = x - left;
        if crate::game::layouts::DaPlBase::at(player as usize).unk_1414() < gap || crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 0x40 != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1414(gap);
        }
        if x < left + crate::game::layouts::DaPlBase::at(player as usize).unk_1414() {
            da_pl_base_calc_side_limit_mult_l(left as f64, player);
            return 1;
        }
    }

    if crate::game::layouts::DaPlBase::at(player as usize).unk_140c() == 0 {
        if right < x {
            let bits = crate::game::layouts::DaPlBase::at(player as usize).unk_10dc();
            if bits & 0x200 != 0 || bits & 0x20 == 0 {
                da_pl_base_calc_side_limit_mult_r(right as f64, player);
                return 1;
            }
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_140c(1);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1410(crate::game::layouts::DBaseActor::at(player as usize).prev_pos().x() - right);
        }
    } else if crate::game::layouts::DaPlBase::at(player as usize).unk_140c() == 1 {
        if x < right {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_140c(0);
        }
        let gap = x - right;
        if gap < crate::game::layouts::DaPlBase::at(player as usize).unk_1410() || crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 0x20 != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1410(gap);
        }
        if right + crate::game::layouts::DaPlBase::at(player as usize).unk_1410() < x {
            da_pl_base_calc_side_limit_mult_r(right as f64, player);
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80055DB0 - drop the actor when the frame depth is too small
// ---------------------------------------------------------------------------

/// `underOverCheck`: handles the player leaving the level above or below.
///
/// Compares the actor's stacked height (`+0xB0 + +0x324 + +0x31C`) against the
/// usable scene depth (`+0x3C - +0x44 - 24.0f`) and calls vtable slot `+0x278`
/// when the actor is below it. A second, tighter limit from the world object
/// (`+0x8FE70`) applies only while vtable slot `+0xE0` reports true or the
/// camera-lock mode allows it.
///
/// # Original
/// - Ghidra: `FUN_80055DB0` at `0x80055DB0` (296 bytes)
/// - Symbol: `daPlBase_c::underOverCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80055db0_FUN_80055db0.c`
///
/// # Arguments
/// - `player`: gameplay actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two vtable calls: `+0xE0` (predicate) and `+0x278` (the reaction).
///
/// # Safety
/// The actor's class vtable at `+0x60` must contain both slots; the world at
/// [`W98_WORLD_80429DD0`] and the scene at [`W22_SCENE_80429E00`] must be
/// readable.
///
/// # Confidence
/// medium - the arithmetic and the branch tree are literal; both vtable slots
/// and the `+0x90079` mode test are inferred from the shared fields.
pub unsafe fn da_pl_base_under_over_check(player: usize) {
    let world = platform::read_u32(W98_WORLD_80429DD0) as usize;
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let limit = (DBgParameter::at(scene).y() - DBgParameter::at(scene).height()) - W98_DEPTH_MARGIN_8042B9BC;
    let height = crate::game::layouts::DBaseActor::at(player as usize).pos().y() + crate::game::layouts::DActor::at(player as usize).visible_offset().y() + crate::game::layouts::DActor::at(player as usize).visible_size().y();

    let mut armed = call_actor_slot1(player, 0xE0) != 0;
    if DBg::at(world).auto_scroll_active() == 0 {
        let mode = DBg::at(world).unk_90079();
        if mode == 1 || mode == 3 || platform::read_i32(W91_SLOT_COUNT_80429CA0) > 1 {
            armed = true;
        }
    }

    if armed {
        if height < limit && height < DBg::at(world).area_bottom() {
            call_actor_slot1(player, 0x278);
        }
    } else if height < limit {
        call_actor_slot1(player, 0x278);
    }
}

// ---------------------------------------------------------------------------
// 0x80055EF0 - clamp the actor under the ceiling and refresh the edge state
// ---------------------------------------------------------------------------

/// `checkDispOver`: keeps the player below the top of the screen.
///
/// Clears three flags, and when the actor is not in one of three gate states
/// clamps `+0xB0` under the scene ceiling and refreshes the depth, effect and
/// edge state. The trailing `0x80055FF0` call sits inside the first two gates
/// but outside the `0x7E` test.
///
/// # Original
/// - Ghidra: `FUN_80055EF0` at `0x80055EF0` (256 bytes)
/// - Symbol: `daPlBase_c::checkDispOver()`
/// - Evidence: `work/ghidra/main-gb/export/80055ef0_FUN_80055ef0.c`
///
/// # Arguments
/// - `player`: gameplay actor. `+0xB0` is the height, `+0x3B0` a state word;
///   `+0x120C..+0x120E` of the player record select the 96 or 192 ceiling.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three event-flag clears (`0xB9`, `0xBA`, `0xB6`), one height write, and
/// calls to [`da_pl_base_under_over_check`], [`da_pl_base_set_bg_damage`], `0x80056620` and `0x80055FF0`.
///
/// # Safety
/// The player array at [`PLAYER_ARRAY_8042A1C8`] and the scene at
/// [`W22_SCENE_80429E00`] must be readable.
///
/// # Confidence
/// medium - the three ceilings are literal image floats; the two gate calls are
/// the module's shared event flags, but the `0x120C..0x120E` triple is
/// inferred to be an area/stage triple.
pub unsafe fn da_pl_base_check_disp_over(player: usize) {
    da_pl_base_off_status(player, 0xB9);
    da_pl_base_off_status(player, 0xBA);
    da_pl_base_off_status(player, 0xB6);

    if da_pl_base_is_status(player, 4) != 0 || da_pl_base_is_status(player, 0x53) != 0 {
        return;
    }
    // observed `0x80055F60`: status `0x7E` skips to `0x80055FD4`, past the
    // clamp and the checks below but not past the closing `0x80055FF0` call.
    if da_pl_base_is_status(player, 0x7E) == 0 {
        let stage = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
        let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
        let floor = DBgParameter::at(scene).y();
        let mut ceiling = W98_CEILING_96_8042B9F4 + floor;
        // inferred: area 0, id 0x17, slot 0 is the low-ceiling area.
        if DScStage::at(stage).unk_120c() == 0
            && DScStage::at(stage).unk_120d() == 0x17
            && DScStage::at(stage).unk_120e() == 0
        {
            ceiling = W98_CEILING_192_8042B9F8 + floor;
        }
        if ceiling < crate::game::layouts::DBaseActor::at(player as usize).pos().y() {
            crate::game::layouts::DBaseActor::at(player as usize).pos().set_y(ceiling);
        }
        // The direct Rust callees run one original frame lower, as the `bl`s did:
        // a sound helper under them keeps a stack local's address in `0x8042AF7C`.
        platform::in_frame(0x8005_5DB0, || da_pl_base_under_over_check(player));
        // unknown: 0x80056620 refreshes the model effect state; 0x80055FF0
        // closes the frame's edge update. Both are untranslated.
        platform::call1(0x8005_6620, player as u32);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b0(0);
        platform::in_frame(0x8005_5620, || da_pl_base_set_bg_damage(player));
    }
    platform::call1(0x8005_5FF0, player as u32);
}

// ---------------------------------------------------------------------------
// 0x80058280 - forward the owner index to the shared sound callback
// ---------------------------------------------------------------------------

/// Forwards the actor's owning-player byte (`+0x38D`, sign-extended) and one
/// caller word to `0x800D8BB0`, together with the live owner table.
///
/// # Original
/// - Ghidra: `FUN_80058280` at `0x80058280` (32 bytes)
/// - Symbol: `daPlBase_c::startQuakeShock(dQuake_c::TYPE_SHOCK_e)`
/// - Evidence: `work/ghidra/main-gb/export/80058280_FUN_80058280.c`
///
/// # Arguments
/// - `this`: actor whose `+0x38D` byte selects the owner.
/// - `value`: word forwarded as the third argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x800D8BB0`; nothing is written here.
///
/// # Safety
/// [`OWNER_TABLE_8042A008`] must hold a valid object and `this + 0x38D` must be
/// readable.
///
/// # Confidence
/// high - the table load, the sign-extended byte and the five-argument call are
/// literal in the export.
pub unsafe fn da_pl_base_start_quake_shock(this: usize, value: u32) {
    platform::call5(
        0x800D_8BB0,
        platform::read_u32(OWNER_TABLE_8042A008),
        crate::game::layouts::DActor::at(this as usize).owner_player() as i32 as u32,
        value,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800582A0 - play a per-owner sound through the 0x80377C88 objects
// ---------------------------------------------------------------------------

/// Rumbles this player's remote: looks up the connect object of player `+0x38D`
/// and, when its rumble switch (`+0x55`) is on, starts a rumble pattern on that
/// controller (tail call to `0x802BC980`).
///
/// # Original
/// - Ghidra: `FUN_800582A0` at `0x800582A0` (68 bytes)
/// - Symbol: `daPlBase_c::startPatternRumble(const char*)`
/// - Evidence: `work/ghidra/main-gb/export/800582a0_FUN_800582a0.c`
///
/// # Arguments
/// - `this`: actor whose `+0x38D` byte selects the record.
/// - `value`: word forwarded to `0x802BC980` as its second argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one `0x802BC980` call.
///
/// # Safety
/// [`W98_OWNER_ARRAY_8042A028`] must hold the array, the record must be live and
/// its `+0x04` word must index `0x80377C88` in range.
///
/// # Confidence
/// medium - the two guards and the call are literal; the record's `+0x55` gate
/// and `+0x04` selector are inferred from this single use.
pub unsafe fn da_pl_base_start_pattern_rumble(this: usize, value: u32) {
    let array = platform::read_u32(W98_OWNER_ARRAY_8042A028) as usize;
    let owner = (array as isize + 4 + crate::game::layouts::DActor::at(this as usize).owner_player() as isize * 4) as usize;
    let record = FBase::at(owner).id() as usize;
    if crate::game::layouts::PlUnk8042a028::at(record).unk_55() == 0 {
        return;
    }
    let selector = crate::game::layouts::PlUnk8042a028::at(record).unk_4() as usize;
    let object = platform::read_u32(0x8037_7C88 + selector * 4);
    platform::call4(0x802B_C980, object, value, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x800582F0 - midpoint of two object positions, scaled by 0.5
// ---------------------------------------------------------------------------

/// Queries two points from the object mounted at `+0xDE8` (selectors `4` and
/// `7`) and writes their midpoint, scaled by `0.5f`, to a three-float output.
///
/// # Original
/// - Ghidra: `FUN_800582F0` at `0x800582F0` (168 bytes)
/// - Symbol: `daPlBase_c::getAnkleCenterPos()`
/// - Evidence: `work/ghidra/main-gb/export/800582f0_FUN_800582f0.c`
///
/// # Arguments
/// - `out`: destination for three floats. The export stores Z, Y, X in that
///   order, which is the usual reversed write order for a Vec.
/// - `this`: actor whose `+0xDE8` pointer leads to the queried object; the
///   object's `+0x04` word is the query source.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `0x800D5790` queries and three writes to `out`.
///
/// # Safety
/// `this + 0xDE8` must hold a live object, `out` must be three writable floats
/// and `0x800D5790` must keep the `(source, out, selector)` shape.
///
/// # Confidence
/// medium - the arithmetic and the `0.5f` scale are literal; the two selectors
/// and the meaning of the two queried points are inferred.
pub unsafe fn da_pl_base_get_ankle_center_pos(out: usize, this: usize) {
    let mounted = DaPlBase::at(this as usize).model_mng() as usize;
    let source = DPyMdlMng::at(mounted).model();

    let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0u32; 3]);
    let first_addr = first.as_mut_ptr() as usize;
    let second_addr = second.as_mut_ptr() as usize;
    platform::call3(0x800D_5790, source, first_addr as u32, 4);
    platform::call3(0x800D_5790, source, second_addr as u32, 7);

    let scale = 0.5f32; // observed: 0x8042B8C4 (`r2 - 0x77BC`)
    write_f32(out + 8, (ActUnk800582f0FirstAddrArr::at(first_addr).unk_8() + ActUnk800582f0SecondAddrArr::at(second_addr).unk_8()) * scale);
    write_f32(out + 4, (ActUnk800582f0FirstAddrArr::at(first_addr).unk_4() + ActUnk800582f0SecondAddrArr::at(second_addr).unk_4()) * scale);
    write_f32(out, (read_f32(first_addr) + read_f32(second_addr)) * scale);
}

// ---------------------------------------------------------------------------
// 0x80054F80 - per-frame vertical-velocity and landing selection
// ---------------------------------------------------------------------------

/// Chooses the vertical velocity `+0xEC` and the per-frame motion `+0x10C4`
/// for one player frame.
///
/// In the airborne flag path (`+0x10D4 & 2`) the routine picks the jump
/// animation cue `0x272`, `0x273` or `0x281` from the `+0x10D8` bits and zeroes
/// the upward speed on the first frame above ground. In the grounded path
/// (`+0x10D4 & 1`) it copies the `+0x20C` velocity into `+0x10C4`, applies the
/// idle and slope rules, and finally builds the `+0x14C8` step from the value
/// at `+0x310`.
///
/// # Original
/// - Ghidra: `FUN_80054F80` at `0x80054F80` (820 bytes)
/// - Symbol: `daPlBase_c::postBgCross()`
/// - Evidence: `work/ghidra/main-gb/export/80054f80_FUN_80054f80.c`
///
/// # Arguments
/// - `player`: gameplay actor; position at `+0xAC`, vertical velocity at
///   `+0xEC`, state flags at `+0x10D4`/`+0x10D8`/`+0x10DC`/`+0x10E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xEC`, `+0x10C`, `+0xAC`, `+0x10C4..+0x10CC`, `+0x14C8` and
/// `+0x106C`; calls the cue player `0x80057EE0`, the event setter
/// [`da_pl_base_on_status`] and three actor/animation predicates.
///
/// # Safety
/// `player` must be a live actor with the class vtable at `+0x60` and the
/// animation controller at `+0x1EC`.
///
/// # Confidence
/// medium - every branch, mask and store is literal; the `+0x310`/`+0x1090`
/// field roles are inferred from this single use, and `0x80070760` /
/// `0x80070820` are called by address because their return types are not
/// declared in the export.
pub unsafe fn da_pl_base_post_bg_cross(player: usize) {
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_start_sound_player =
        crate::platform::guest_fn!(0x8005_7EE0usize, fn(usize, u32, u32, u32));
    let da_pl_base_on_status = crate::platform::guest_fn!(0x8005_6C70usize, fn(usize, u32));
    let da_pl_base_is_saka = crate::platform::guest_fn!(0x8004_B1A0usize, fn(usize) -> u32);
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();

    if flags & 2 != 0 {
        let moving = crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .y()
            > W87_ZERO_8042B878
            || da_pl_base_is_status(player, 0x4E) != 0;
        if moving && crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 2 == 0 {
            let state = crate::game::layouts::DaPlBase::at(player as usize).flags_10d8();
            if state & 0x0200_0000 == 0 && state & 0x8000_0000 == 0 && state & 4 == 0 {
                // inferred: the `+0x1090 == 3` flavour selects the longer cue.
                let alternate = if (crate::game::layouts::DaPlBase::at(player as usize).powerup()
                    as i32)
                    == 3
                {
                    1
                } else {
                    0
                };
                if state & 0x0020_0000 == 0 {
                    if state & 0x0100_0000 == 0 {
                        da_pl_base_start_sound_player(player, 0x272, alternate, 0);
                    } else if state & 0x0400_0000 == 0 {
                        da_pl_base_start_sound_player(player, 0x281, alternate, 0);
                    } else {
                        da_pl_base_start_sound_player(player, 0x272, alternate, 0);
                    }
                } else {
                    da_pl_base_start_sound_player(player, 0x273, alternate, 0);
                }
            }
        }
        if crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .y()
            > W87_ZERO_8042B878
        {
            crate::game::layouts::DBaseActor::at(player as usize)
                .speed()
                .set_y(W87_ZERO_8042B878);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_106c(0);
            da_pl_base_on_status(player, 0xBF);
        }
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0 {
        let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
        if flags & 0xC000_0000 != 0 {
            let x = crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_20()
                .to_bits();
            let y = crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_24()
                .to_bits();
            let z = crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_28()
                .to_bits();
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c4(f32::from_bits(x));
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c8(f32::from_bits(y));
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_10cc(f32::from_bits(z));
        }
        if flags & 0x4000 == 0
            && crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 4 == 0
        {
            if flags & 0x0800_0000 == 0 {
                // observed: `0x8004B1A0` and event `0x30` both fail -> -2.0.
                if da_pl_base_is_saka(player) == 0 && da_pl_base_is_status(player, 0x30) == 0 {
                    crate::game::layouts::DBaseActor::at(player as usize)
                        .speed()
                        .set_y(W103_NEG_TWO_8042B8D8);
                } else {
                    crate::game::layouts::DBaseActor::at(player as usize)
                        .speed()
                        .set_y(W87_ZERO_8042B878);
                }
            } else {
                crate::game::layouts::DBaseActor::at(player as usize)
                    .speed()
                    .set_y(W87_ZERO_8042B878);
                let rate = call_actor_slot_f32_ret(player, 0x104);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c4(W87_ZERO_8042B878);
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_10c8(
                    crate::game::layouts::DActor::at(player as usize)
                        .bc()
                        .unk_24()
                        * rate,
                );
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_10cc(W87_ZERO_8042B878);
            }
        } else {
            crate::game::layouts::DBaseActor::at(player as usize)
                .speed()
                .set_y(W87_ZERO_8042B878);
        }
        if da_pl_base_is_status(player, 0x5F) != 0 {
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed(W87_ZERO_8042B878);
        }
        if flags & 0x8000 != 0 && flags & 0x4000 == 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_state((5) as u32);
        }
        if crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 2 == 0
            && flags & 2 != 0
            && platform::call1(0x8007_0760, (player + 0x1EC) as u32) != 0
            && platform::call2(
                0x8007_0820,
                (player + 0x1EC) as u32,
                u32::from(crate::game::layouts::DActor::at(player as usize).facing()),
            ) == 1
        {
            // observed: facing byte picks the left/right land cue.
            if crate::game::layouts::DActor::at(player as usize).facing() == 0 {
                da_pl_base_on_status(player, 0x1B);
            } else {
                da_pl_base_on_status(player, 0x1A);
            }
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed(W87_ZERO_8042B878);
            let x = crate::game::layouts::DBaseActor::at(player as usize)
                .prev_pos()
                .x()
                .to_bits();
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .set_x(f32::from_bits(x));
        }
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0
        && crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 2 == 0
        && crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 1 != 0
        && crate::game::layouts::DaPlBase::at(player as usize).unk_10e0() & 2 != 0
    {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c8(W87_ZERO_8042B878);
        let slope = crate::game::layouts::DActor::at(player as usize)
            .unk_310()
            .x();
        if W103_CENTI_8042B9E0
            <= crate::game::layouts::DBaseActor::at(player as usize)
                .forward_speed()
                .abs()
            && W87_ZERO_8042B878
                < slope * crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
        {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c8(slope);
            // observed: a value inside the unit interval steps backwards.
            let step = if W103_CENTI_8042B9E0 < slope.abs() && slope.abs() < W87_ONE_8042B874 {
                W103_NEG_ONE_8042B8A8
            } else {
                slope
            };
            let x = crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .x()
                + step;
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .set_x(x);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80055330 - ground/water classification for one player frame
// ---------------------------------------------------------------------------

/// Classifies the ground under the player and stores the resulting state bits.
///
/// The scene's water level advances one frame into `+0x113C`, the current level
/// is written to `+0x1138`, and `0x80075270` classifies the point
/// `(+0xAC, +0xB0)`. Codes `0`/`2` are refined with the player's own height
/// from [`da_pl_base_get_water_check_pos_y`]; codes `3`/`4` arm `+0x114A` unless event `0x7E` is
/// set; code `2` records the water entry point; code `1` checks the surface
/// depth and stores the `0x80076530` result at `+0x1140`.
///
/// # Original
/// - Ghidra: `FUN_80055330` at `0x80055330` (512 bytes)
/// - Symbol: `daPlBase_c::checkWater()`
/// - Evidence: `work/ghidra/main-gb/export/80055330_FUN_80055330.c`
///
/// # Arguments
/// - `player`: gameplay actor; water state lives at `+0x1138..+0x1158`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1138`, `+0x113C`, `+0x1140`, `+0x114A`, `+0x114C..+0x1158` and
/// ORs bits into the `+0x10D4` flag word.
///
/// # Safety
/// `player` must be a live actor with the class vtable at `+0x60` and a readable
/// `+0x1EC` animation controller; the scene word at [`W22_SCENE_80429E00`] must
/// be live.
///
/// # Confidence
/// high - the classifier call, every mask and every store are literal; only the
/// `CONCAT44(0x43300000, v ^ 0x80000000)` conversion is reduced to `as f32`.
pub unsafe fn da_pl_base_check_water(player: usize) {
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_114a(0);
    let previous = crate::game::layouts::DaPlBase::at(player as usize).unk_1138().to_bits();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_113c(previous);

    let scene = platform::read_u32(0x8042_9DD0) as usize;
    let water = DBg::at(scene).area_bottom().to_bits();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1138(f32::from_bits(water));

    let x = crate::game::layouts::DBaseActor::at(player as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(player as usize).pos().y();
    let terrain = u32::from(crate::game::layouts::DActor::at(player as usize).layer());
    let query_water = crate::platform::guest_fn!(
        W103_GROUND_80075270,
        fn(f64, f64, u32, u32) -> u32
    );
    let mut kind = query_water(x as f64, y as f64, terrain, (player + 0x1138) as u32) & 0xFF;

    if kind != 0 && crate::game::layouts::DBaseActor::at(player as usize).pos().y() <= crate::game::layouts::DaPlBase::at(player as usize).unk_1138() {
        let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x8000);
        if kind == 2 {
            crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x4_8000);
        }
    }

    if kind == 0 || kind == 2 {
        let height = da_pl_base_get_water_check_pos_y(player);
        let code = query_water(x as f64, height as f64, terrain, (player + 0x1138) as u32) as u8;
        if code != 2 {
            return;
        }
        let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x1_4000);
        kind = 2;
    }

    if kind.wrapping_sub(3) < 2 {
        if da_pl_base_is_status(player, 0x7E) == 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_114a(kind as u8);
        }
    } else if kind == 2 {
        let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
        crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x4_0000);
        // observed: the export passes the address of a two-word local, the third
        // component is the actor's own `+0xB4`, and `0x80075780` yields a u16.
        let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
        platform::call1(W103_GROUND_POINT_80075750, point.as_mut_ptr() as u32);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_114c(point[0]);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1150(point[1]);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1154(crate::game::layouts::DBaseActor::at(player as usize).pos().z().to_bits());
        let mut code = crate::platform::GuestLocal::new( [0u16; 2]);
        platform::call1(W103_GROUND_CODE_80075780, code.as_mut_ptr() as u32);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1158(code[0]);
    } else if kind == 1 {
        let height = da_pl_base_get_water_check_pos_y(player) as f64;
        if height <= crate::game::layouts::DaPlBase::at(player as usize).unk_1138() as f64 {
            let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
            crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x4000);
        }
        let object = call_actor_slot1(player, 0xEC) as usize;
        // observed: signed `+0xC` word scaled by 4096.0.
        let depth = ActUnk80055330ObjectArr::at(object).unk_c() as f32 / W103_FIXED_4096_8042B8B0;
        if crate::game::layouts::DBaseActor::at(player as usize).pos().y() + depth <= crate::game::layouts::DaPlBase::at(player as usize).unk_1138() {
            let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
            crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 0x1_0000);
        }
        let result = w103_call_f64_f64_u32_u32_u32(
            W103_WATER_80076530,
            crate::game::layouts::DBaseActor::at(player as usize).pos().x() as f64,
            crate::game::layouts::DaPlBase::at(player as usize).unk_1138() as f64,
            terrain,
            u32::from(crate::game::layouts::DaPlBase::at(player as usize).unk_1035()),
            0,
        );
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1140(result);
    }
}

// ---------------------------------------------------------------------------
// 0x80055900 - install a target horizontal position through a slope step
// ---------------------------------------------------------------------------

/// Moves `+0xB0` toward the target slope height when the horizontal target
/// `+0xAC` changes.
///
/// The new target is compared with the stored `+0xAC`; when it differs, event
/// `0x7E` is clear and the 16-bit slope `0x80070920(this + 0x1EC, rising)`
/// returns a non-zero low half, the routine adds
/// `(target - old) * (sin / cos)` of that slope to `+0xB0`, then latches the
/// target into `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80055900` at `0x80055900` (252 bytes)
/// - Symbol: `daPlBase_c::revSideLimitCommon(float)`
/// - Evidence: `work/ghidra/main-gb/export/80055900_FUN_80055900.c`
///
/// # Arguments
/// - `target`: requested horizontal position (the `f64` the export keeps in
///   `f1`).
/// - `this`: gameplay actor; `+0xAC` is the current horizontal target, `+0xB0`
///   the height and `+0x1EC` the animation controller.
///
/// # Returns
/// `1` when the target was latched, `0` when it was already current.
///
/// # Side effects
/// At most one `+0xB0` add and one `+0xAC` store.
///
/// # Safety
/// `this` must be a live actor and `+0x1EC` a valid animation controller.
///
/// # Confidence
/// medium - the equality test, the one-shot store and the `sin/cos` ratio are
/// literal; the GQR-scaled `psq_l` halfword conversion is reduced to
/// `angle * 1/256`, the scale the sibling bodies read from `0x8042B8C0`.
pub unsafe fn da_pl_base_rev_side_limit_common(target: f64, this: usize) -> u32 {
    let current = DBaseActor::at(this as usize).pos().x() as f64;
    if current == target {
        return 0;
    }
    let rising = current <= target;
    if da_pl_base_is_status(this, 0x7E) == 0 {
        let angle = platform::call2(
            W103_SLOPE_80070920,
            (this + 0x1EC) as u32,
            rising as u32,
        );
        if angle & 0xFFFF != 0 {
            let scaled = W103_ANGLE_SCALE_8042B8C0 * angle as u16 as f32;
            let sin = w103_sin_cos(W103_SIN_80237BD0, scaled);
            let cos = w103_sin_cos(W103_COS_80237C40, scaled);
            let delta = (target - current) as f32;
            let height = DBaseActor::at(this as usize).pos().y() + delta * (sin / cos);
            DBaseActor::at(this as usize).pos().set_y(height);
        }
    }
    DBaseActor::at(this as usize).pos().set_x(target as f32);
    1
}

// ---------------------------------------------------------------------------
// 0x80055FF0 - depth and edge band enforcement
// ---------------------------------------------------------------------------

/// Keeps the player inside the walkable depth band and the scene's horizontal
/// edges.
///
/// The depth band is `+0x3C - 20.0` (or `- 64.0` in the two special stage modes)
/// measured from the scene's `+0x3C` surface and the clearance constants
/// `16.0` / `128.0`; the horizontal band is the `0x80082240` edge query widened
/// by a per-frame margin. Every violation clears the blocked-direction event
/// flags `0xB9`/`0xBA` (and `0xB6` when the actor's `+0xE0` predicate holds) and
/// asks the state machine slot `+0x11C` for the matching push (`3` up, `2`
/// left, `0` right).
///
/// # Original
/// - Ghidra: `FUN_80055FF0` at `0x80055FF0` (880 bytes)
/// - Symbol: `daPlBase_c::checkDisplayOutDead()`
/// - Evidence: `work/ghidra/main-gb/export/80055ff0_FUN_80055ff0.c`
///
/// # Arguments
/// - `player`: gameplay actor; `+0xAC/+0xB0/+0xB4` is the position,
///   `+0x31C..+0x324` the collision extents and `+0x10C0` a 12-bit fixed-point
///   margin word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears events through [`da_pl_base_on_status`] and calls the actor vtable slots
/// `+0xE0` and `+0x11C`. No memory is written directly.
///
/// # Safety
/// `player` must be a live actor, the world object at [`W98_WORLD_80429DD0`] and
/// the scene at [`W22_SCENE_80429E00`] must be live.
///
/// # Confidence
/// medium - the comparisons, the constants (re-read from `work/dol/main.elf`)
/// and the call order are literal; the `+0x31C`/`+0x324` pair is inferred as
/// the collision extents because only their signs are used here.
pub unsafe fn da_pl_base_check_display_out_dead(player: usize) {
    let da_pl_base_on_status = crate::platform::guest_fn!(0x8005_6C70usize, fn(usize, u32));
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let limit = if platform::read_u32(W18_MODE_80429CA0) as i32 > 1
        || matches!(
            DBg::at(platform::read_u32(W98_WORLD_80429DD0) as usize).unk_90079(),
            1 | 3
        ) {
        W103_SIXTY_FOUR_8042B9FC
    } else {
        W103_TWENTY_8042B958
    };
    let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
    let surface = DBgParameter::at(scene).y();
    let inner = surface - DBgParameter::at(scene).height();
    let top = crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .y()
        + crate::game::layouts::DActor::at(player as usize)
            .visible_offset()
            .y()
        + crate::game::layouts::DActor::at(player as usize)
            .visible_size()
            .y();

    if top < inner - W103_SIXTEEN_8042B87C {
        da_pl_base_on_status(player, 0xB9);
        da_pl_base_on_status(player, 0xBA);
        if call_actor_slot1(player, 0xE0) != 0 {
            da_pl_base_on_status(player, 0xB6);
        }
    }
    if top < inner - limit {
        call_actor_slot(player, 0x11C, 3);
    }

    let surface = DBgParameter::at(platform::read_u32(W22_SCENE_80429E00) as usize).y();
    let split = crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .y()
        + crate::game::layouts::DActor::at(player as usize)
            .visible_offset()
            .y()
        - crate::game::layouts::DActor::at(player as usize)
            .visible_size()
            .y();
    if W103_SIXTEEN_8042B87C + surface < split {
        da_pl_base_on_status(player, 0xB9);
    }
    if call_actor_slot1(player, 0xE0) != 0
        && W103_HUNDRED_TWENTY_EIGHT_8042B9E4
            + DBgParameter::at(platform::read_u32(W22_SCENE_80429E00) as usize).y()
            < split
    {
        da_pl_base_on_status(player, 0xB6);
    }

    if da_pl_base_is_status(player, 0x81) == 0 {
        let mut margin = W87_ZERO_8042B878;
        if da_pl_base_is_status(player, 0xB8) == 0 {
            let world = platform::read_u32(W98_WORLD_80429DD0) as usize;
            let flag = DBg::at(world).auto_scroll_active();
            if flag == 0 || DBg::at(world).scroll_mode() == 4 {
                if platform::read_u32(W18_MODE_80429CA0) as i32 > 1 {
                    margin = W103_SIXTEEN_8042B87C;
                }
            } else {
                // observed: `(fixed12 / 4096.0 - 1.0) + +0x318`, negated.
                let fixed = crate::game::layouts::DaPlBase::at(player as usize).unk_10c0() as i32
                    as f32
                    / W103_FIXED_4096_8042B8B0
                    - W87_ONE_8042B874;
                margin = -(fixed
                    + crate::game::layouts::DActor::at(player as usize)
                        .visible_size()
                        .x());
            }
        }

        let base = w98_call_f64_owner(
            0x8008_2240,
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .x() as f64,
            platform::read_u32(W22_SCENE_80429E00),
        );
        let left = (base - margin as f64) as f32;
        let x_high = crate::game::layouts::DBaseActor::at(player as usize)
            .pos()
            .x()
            + crate::game::layouts::DActor::at(player as usize)
                .visible_offset()
                .x()
            + crate::game::layouts::DActor::at(player as usize)
                .visible_size()
                .x();
        if x_high < (base - W103_SIXTEEN_8042B87C as f64) as f32 {
            da_pl_base_on_status(player, 0xB9);
            da_pl_base_on_status(player, 0xBA);
            if call_actor_slot1(player, 0xE0) != 0 {
                da_pl_base_on_status(player, 0xB6);
            }
        }
        if x_high < left {
            call_actor_slot(player, 0x11C, 2);
        }

        let right_edge = (base
            + DBgParameter::at(platform::read_u32(W22_SCENE_80429E00) as usize).width() as f64)
            as f32;
        let x_low = (crate::game::layouts::DBaseActor::at(player as usize)
            .pos()
            .x()
            + crate::game::layouts::DActor::at(player as usize)
                .visible_offset()
                .x())
            - crate::game::layouts::DActor::at(player as usize)
                .visible_size()
                .x();
        let right = (margin as f64 + right_edge as f64) as f32;
        if W103_SIXTEEN_8042B87C + right_edge < x_low {
            da_pl_base_on_status(player, 0xB9);
            da_pl_base_on_status(player, 0xBA);
            if call_actor_slot1(player, 0xE0) != 0 {
                da_pl_base_on_status(player, 0xB6);
            }
        }
        if right < x_low {
            call_actor_slot(player, 0x11C, 0);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80056620 - multi-hit acceptance predicate
// ---------------------------------------------------------------------------

/// Decides whether the current hit request may start another hit chain.
///
/// Four independent gates set bits in the accepted-mask word at `+0x3B4`:
/// the two "already in the corner" flag pairs, the area/level triple
/// `+0x120C..+0x120E` on the world object, the two sub-object comparators
/// [`da_pl_base_is_enable_press_ud`] / [`da_pl_base_is_enable_press_lr`], and the actor's `+0x118` probe. Event
/// `0x3C` blocks the last two gates.
///
/// # Original
/// - Ghidra: `FUN_80056620` at `0x80056620` (720 bytes)
/// - Symbol: `daPlBase_c::checkPressBg()`
/// - Evidence: `work/ghidra/main-gb/export/80056620_FUN_80056620.c`
///
/// # Arguments
/// - `player`: gameplay actor; `+0x3B0` is the requested-hit bits and `+0x3B4`
///   the accepted-hit bits, `+0x10D4` the state flags.
///
/// # Returns
/// `1` when the hit is accepted (and `+0x3B4` has been updated), `0` otherwise.
///
/// # Side effects
/// ORs bits into `+0x3B4` and calls the actor vtable slot `+0x118` up to four
/// times.
///
/// # Safety
/// `player` must be a live actor with the class vtable at `+0x60`, and the
/// world object at [`PLAYER_ARRAY_8042A1C8`] must be live.
///
/// # Confidence
/// medium - every mask, comparison and bit store is literal; the `+0x3B0` /
/// `+0x3B4` pair is read as "requested / accepted" from the only two uses in
/// this file, and the `0x800565A0`/`0x800565E0` roles follow their wave-49
/// docs.
pub unsafe fn da_pl_base_check_press_bg(player: usize) -> u32 {
    let state = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if (state & 0x0008_0000 != 0 && state & 0x40 != 0)
        || (state & 0x0010_0000 != 0 && state & 0x20 != 0)
    {
        return 1;
    }

    let world = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    if DScStage::at(world).unk_120c() == 5
        && DScStage::at(world).unk_120d() == 0x17
        && DScStage::at(world).unk_120e() == 1
        && W103_NEG_1420_8042BA00 <= crate::game::layouts::DBaseActor::at(player as usize).pos().y()
        && call_actor_slot3(player, 0x118, 0xB, 1) != 0
    {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 8);
        return 1;
    }

    let request = crate::game::layouts::DaPlBase::at(player as usize).unk_3b0();
    if request & 0x20A != 0 && request & 0x414 != 0 && da_pl_base_is_enable_press_ud(player) != 0 {
        if request & 0x18 != 0 && call_actor_slot3(player, 0x118, 0xB, 1) != 0 {
            if request & 8 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 8);
            }
            if request & 0x10 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 0x10);
            }
            return 1;
        }
        if request & 6 != 0 && call_actor_slot3(player, 0x118, 1, 1) != 0 {
            if request & 2 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 2);
            }
            if request & 4 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 4);
            }
            return 1;
        }
    }

    if da_pl_base_is_status(player, 0x3C) != 0 {
        return 0;
    }

    let request = crate::game::layouts::DaPlBase::at(player as usize).unk_3b0();
    if request & 0x1140 != 0 && request & 0x8A0 != 0 && da_pl_base_is_enable_press_lr(player) != 0 {
        if request & 0x60 != 0 && call_actor_slot3(player, 0x118, 0xB, 0) != 0 {
            if request & 0x20 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 0x20);
            }
            if request & 0x40 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 0x40);
            }
            return 1;
        }
        if request & 0x180 != 0 && call_actor_slot3(player, 0x118, 1, 0) != 0 {
            if request & 0x80 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 0x80);
            }
            if request & 0x100 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_3b4(crate::game::layouts::DaPlBase::at(player as usize).unk_3b4() | 0x100);
            }
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80056E40 - horizontal speed integration
// ---------------------------------------------------------------------------

/// Advances the player's horizontal velocity and position for one frame.
///
/// [`da_pl_base_calc_cc_player_rev`] reports whether the actor touched ground this frame; when it
/// did, the `+0x110` animation rate is clamped to `[-0.5, 0.5]` and the `+0x10C`
/// velocity is stepped through `0x8015F480` with the `1.8` / `1.0` multiplier
/// selected by the current speed. The routine then clamps `+0x10C` (already
/// including the `+0x14C0` impulse) to `+/-5.0`, probes the two-point ground
/// segment at `(x + step, y + height*0.5, z)`, folds the `+0x14C4`/`+0x14CC`
/// impulses into the motion accumulator, applies the `+0x10C4..+0x10CC` delta to
/// the position, and finally hands the resulting offset vector to
/// [`da_pl_base_pos_move_angle_player`].
///
/// # Original
/// - Ghidra: `FUN_80056E40` at `0x80056E40` (888 bytes)
/// - Symbol: `daPlBase_c::calcPlayerSpeedXY()`
/// - Evidence: `work/ghidra/main-gb/export/80056e40_FUN_80056e40.c`
///
/// # Arguments
/// - `player`: gameplay actor; position at `+0xAC`, vertical velocity at
///   `+0xEC`, horizontal velocity at `+0x10C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the velocity, position and animation-rate fields listed above and
/// calls `0x8015F480`, [`da_pl_base_calc_wind_speed`], [`da_pl_base_set_sand_effect`], `0x80075FD0` and
/// [`da_pl_base_pos_move_angle_player`].
///
/// # Safety
/// `player` must be a live actor with the animation controller at `+0x1EC` and
/// the class vtable at `+0x60`.
///
/// # Confidence
/// medium - the clamps, the call order and every store are literal; the
/// two-point probe's role is inferred from its `y + half*0.5` height, and the
/// `+0x14C4`/`+0x14CC` pair is read as "pending impulse" from how it is
/// consumed here.
pub unsafe fn da_pl_base_calc_player_speed_xy(player: usize) {
    let da_pl_base_calc_cc_player_rev =
        crate::platform::guest_fn!(0x8005_3AD0usize, fn(usize, *mut f32) -> u32);
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_get_follow_mame_kuribo =
        crate::platform::guest_fn!(0x8005_7CC0usize, fn(usize) -> u32);
    let da_pl_base_pos_move_angle_player =
        crate::platform::guest_fn!(0x8005_73F0usize, fn(usize, usize));
    let mut amount = crate::platform::GuestLocal::at_frame(0xc, W87_ZERO_8042B878);
    let anchored = da_pl_base_calc_cc_player_rev(player, amount.as_mut_ptr()) != 0;

    let mut speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed_target();
    if da_pl_base_is_status(player, 0xAC) != 0 {
        let mut index = da_pl_base_get_follow_mame_kuribo(player).wrapping_sub(1) as i32;
        if index < 0 {
            index = 0;
        }
        if index > 4 {
            index = 4;
        }
        speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed_target()
            * read_f32(W103_RATE_TABLE_802EEB8C + index as usize * 4);
    }

    let mut step = W87_ONE_8042B874;
    if anchored {
        if speed < W103_NEG_HALF_8042BA04 {
            speed = W103_NEG_HALF_8042BA04;
        }
        if W103_HALF_8042B8C4 < speed {
            speed = W103_HALF_8042B8C4;
        }
        // observed: a current velocity inside the speed limit gets the longer
        // step, otherwise the unit step.
        if crate::game::layouts::DBaseActor::at(player as usize)
            .forward_speed()
            .abs()
            <= speed.abs()
        {
            step = W103_ONE_POINT_EIGHT_8042BA08;
        }
    }

    let target = (crate::game::layouts::DBaseActor::at(player as usize).accel() as f64
        * step as f64) as f32 as f64;
    call_f64_u32(0x8015_F470, speed as f64, target, (player + 0x10C) as u32);
    crate::platform::guest_fn!(0x8004_C780usize, fn(usize))(player);

    let mut limit = W103_FIVE_8042B900;
    if da_pl_base_is_status(player, 0x88) != 0 && W103_FIVE_8042B900 < speed.abs() {
        limit = speed.abs();
    }
    let sum = crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
        + crate::game::layouts::DaPlBase::at(player as usize).unk_14c0();
    let clamped = if sum < -limit {
        -limit
    } else if limit < sum {
        limit
    } else {
        sum
    };
    crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .set_x(clamped);

    if W87_ZERO_8042B878 <= clamped * *amount {
        let height = crate::game::layouts::DBaseActor::at(player as usize)
            .pos()
            .y()
            + crate::game::layouts::DaPlBase::at(player as usize).unk_1030() * W103_HALF_8042B8C4;
        let near = crate::platform::GuestLocal::at_frame(
            0x40,
            [
                *amount
                    + (crate::game::layouts::DBaseActor::at(player as usize)
                        .pos()
                        .x()
                        + clamped),
                height,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .z(),
            ],
        );
        let far = crate::platform::GuestLocal::at_frame(
            0x34,
            [*amount + (near[0] + clamped), height, near[2]],
        );
        let mut out = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 1]);
        let hit = w103_call_probe(
            W103_PROBE_80075FD0,
            near.as_ptr() as usize,
            far.as_ptr() as usize,
            out.as_mut_ptr() as usize,
            u32::from(crate::game::layouts::DActor::at(player as usize).layer()),
            u32::from(crate::game::layouts::DaPlBase::at(player as usize).unk_1035()),
        );
        if hit != 0 {
            *amount = W87_ZERO_8042B878;
        }
    }

    let mut accum = amount;
    let impulse = crate::game::layouts::DaPlBase::at(player as usize).unk_14c4();
    if impulse != W87_ZERO_8042B878 {
        if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0 {
            *accum += impulse;
        } else {
            if impulse * crate::game::layouts::DBaseActor::at(player as usize).forward_speed()
                < W87_ZERO_8042B878
            {
                let v =
                    crate::game::layouts::DBaseActor::at(player as usize).forward_speed() + impulse;
                crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(v);
            }
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14c4(W87_ZERO_8042B878);
        }
    }

    let drag = crate::game::layouts::DaPlBase::at(player as usize).unk_14cc();
    if drag != W87_ZERO_8042B878 {
        if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0 {
            *accum += drag;
            call_f64_u32(
                0x8015_F470,
                W87_ZERO_8042B878 as f64,
                crate::game::layouts::DaPlBase::at(player as usize).unk_14d0() as f64,
                (player + 0x14CC) as u32,
            );
        } else {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14cc(W87_ZERO_8042B878);
        }
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0
        && da_pl_base_is_status(player, 0x5F) != 0
    {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(W87_ZERO_8042B878);
    }
    let horizontal = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1050(horizontal);

    let mut floor = crate::game::layouts::DBaseActor::at(player as usize).fall_speed_limit();
    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x1800_0000 != 0 {
        floor = W87_ZERO_8042B878;
    }
    crate::platform::guest_fn!(0x8004_D350usize, fn(usize))(player);

    let dx = crate::game::layouts::DaPlBase::at(player as usize).unk_10c4();
    let dy = crate::game::layouts::DaPlBase::at(player as usize).unk_10c8();
    let dz = crate::game::layouts::DaPlBase::at(player as usize).unk_10cc();
    crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .set_x(
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .x()
                + dx,
        );
    crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .set_y(
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
                + dy,
        );
    crate::game::layouts::DBaseActor::at(player as usize)
        .pos()
        .set_z(
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .z()
                + dz,
        );
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1054(
        crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .y(),
    );

    let mut vertical = crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .y()
        + crate::game::layouts::DBaseActor::at(player as usize).gravity();
    if vertical < floor {
        vertical = floor;
    }
    crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .set_y(vertical);

    let offset = crate::platform::GuestLocal::at_frame(
        0x10,
        [
            crate::game::layouts::DBaseActor::at(player as usize)
                .speed()
                .x()
                + *accum,
            vertical,
            crate::game::layouts::DBaseActor::at(player as usize)
                .speed()
                .z(),
        ],
    );
    da_pl_base_pos_move_angle_player(player, offset.as_ptr() as usize);
}

// ---------------------------------------------------------------------------
// 0x800571C0 - rotated offset from a slope and a facing scale
// ---------------------------------------------------------------------------

/// Builds the rotated horizontal offset of a speed vector and hands it to
/// `0x8006CD00`.
///
/// When the state has the "rising" bit (`+0x10D4 & 2`) and the incoming
/// `v[1]` is positive, the 16-bit slope `0x80070980` is read; the side offset
/// becomes `face_scale * |v[1] * sin|` and the forward offset `v[1] * |cos|`.
/// The mirrored case uses `+0x10D4 & 1`, a negative `v[1]` and `0x80070920`.
/// Finally the `|v[0]|` magnitude is rotated by the incoming `angle` around
/// that offset.
///
/// # Original
/// - Ghidra: `FUN_800571C0` at `0x800571C0` (552 bytes)
/// - Symbol: `daPlBase_c::posMoveAnglePenguin(mVec3_c, unsigned short)`
/// - Evidence: `work/ghidra/main-gb/export/800571c0_FUN_800571c0.c`
///
/// # Arguments
/// - `player`: gameplay actor; `+0x348` is the facing byte and `+0x10D4` the
///   state flags.
/// - `v`: address of three `f32` words `(side, forward, height)`.
/// - `angle`: 16-bit turn angle, already selected by the caller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD00` with the three-word result; `v` is not modified.
///
/// # Safety
/// `v` must be readable for three words and `player` must be a live actor with
/// the animation controller at `+0x1EC`.
///
/// # Confidence
/// medium - the branches, the clamps and the two helper identities are literal;
/// the GQR `psq_l` halfword conversions are reduced to `angle * 1/256`, the same
/// scale the sibling bodies read from `0x8042B8C0`.
pub unsafe fn da_pl_base_pos_move_angle_penguin(player: usize, v: usize, angle: i16) {
    let facing = crate::game::layouts::DActor::at(player as usize).facing() as usize;
    let state = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let v0 = MVec3::at(v).x();
    let v1 = MVec3::at(v).y();
    let v2 = MVec3::at(v).z();

    let mut side = W87_ZERO_8042B878;
    let mut forward = v1;

    if state & 2 != 0 && W87_ZERO_8042B878 < v1 {
        let slope = platform::call2(
            W103_SLOPE_ALT_80070980,
            (player + 0x1EC) as u32,
            u32::from(crate::game::layouts::DActor::at(player as usize).facing()),
        ) as u16 as i16;
        if slope > 0 {
            let scaled = W103_ANGLE_SCALE_8042B8C0 * slope as u16 as f32;
            let sin = w103_sin_cos(W103_SIN_80237BD0, scaled);
            side = read_f32(W103_FACE_SCALE_8042B840 + facing * 4) * (v1 * sin).abs();
        }
        let scaled = W103_ANGLE_SCALE_8042B8C0 * slope as u16 as f32;
        let cos = w103_sin_cos(W103_COS_80237C40, scaled);
        forward = v1 * cos.abs();
    }

    if state & 1 != 0 && v1 < W87_ZERO_8042B878 {
        let slope = platform::call2(
            W103_SLOPE_80070920,
            (player + 0x1EC) as u32,
            u32::from(crate::game::layouts::DActor::at(player as usize).facing()),
        ) as u16 as i16;
        if slope < 0 {
            let scaled = W103_ANGLE_SCALE_8042B8C0 * slope as u16 as f32;
            let sin = w103_sin_cos(W103_SIN_80237BD0, scaled);
            side = read_f32(W103_FACE_SCALE_8042B840 + facing * 4) * (v1 * sin).abs();
        }
        let scaled = W103_ANGLE_SCALE_8042B8C0 * slope as u16 as f32;
        let cos = w103_sin_cos(W103_COS_80237C40, scaled);
        forward = v1 * cos.abs();
    }

    let magnitude = v0.abs();
    let scaled = W103_ANGLE_SCALE_8042B8C0 * angle as u16 as f32;
    let cos = w103_sin_cos(W103_COS_80237C40, scaled);
    let sin = w103_sin_cos(W103_SIN_80237BD0, scaled);
    let out = crate::platform::GuestLocal::new( [side + magnitude * cos, forward + magnitude * sin, v2]);
    platform::call2(
        W103_SET_VELOCITY_8006CD00,
        player as u32,
        out.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800573F0 - signed speed cap and slope rotation
// ---------------------------------------------------------------------------

/// Caps the signed speed magnitude at `2.5`, then rotates it by the terrain
/// slope and the extra heading at `+0x1130`.
///
/// The rising/falling direction picks between `0x80070920` and `0x80070980`;
/// event `0x3B` selects the "on a slope" form, which forwards to
/// [`da_pl_base_pos_move_angle_penguin`] with the extra heading, otherwise the vector is rotated by
/// the slope plus the `+0x1130` correction and published through `0x8006CD00`.
///
/// # Original
/// - Ghidra: `FUN_800573F0` at `0x800573F0` (600 bytes)
/// - Symbol: `daPlBase_c::posMoveAnglePlayer(mVec3_c)`
/// - Evidence: `work/ghidra/main-gb/export/800573f0_FUN_800573f0.c`
///
/// # Arguments
/// - `player`: gameplay actor; `+0x1130` is the extra heading halfword.
/// - `v`: address of three `f32` words; `v[0]` is clamped in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May rewrite `v[0]` and calls `0x8006CD00` or [`da_pl_base_pos_move_angle_penguin`].
///
/// # Safety
/// `v` must be readable and writable for three words and `player` must be a live
/// actor with the animation controller at `+0x1EC`.
///
/// # Confidence
/// medium - the cap, the event selection and the four rotations are literal;
/// the `+0x1130` field is inferred as an extra heading from how it is added to
/// the slope, and the GQR conversions are reduced to `angle * 1/256`.
pub unsafe fn da_pl_base_pos_move_angle_player(player: usize, v: usize) {
    let da_pl_base_is_status = crate::platform::guest_fn!(0x8005_6CF0usize, fn(usize, u32) -> u32);
    let da_pl_base_pos_move_angle_penguin =
        crate::platform::guest_fn!(0x8005_71C0usize, fn(usize, usize, u32));
    let state = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let speed = MVec3::at(v).x();
    if (speed > W87_ZERO_8042B878 && state & 0x40 != 0)
        || (speed < W87_ZERO_8042B878 && state & 0x20 != 0)
    {
        if W103_TWO_POINT_FIVE_8042B8CC < speed.abs() {
            // observed: the cap keeps the sign of the incoming value.
            let capped = if speed <= W87_ZERO_8042B878 {
                W103_NEG_TWO_POINT_FIVE_8042BA0C
            } else {
                W103_TWO_POINT_FIVE_8042B8CC
            };
            MVec3::at(v).set_x(capped);
        }
    }

    let falling = MVec3::at(v).x() < W87_ZERO_8042B878;
    let mut angle = platform::call2(W103_SLOPE_80070920, (player + 0x1EC) as u32, falling as u32);
    if crate::game::layouts::DaPlBase::at(player).flags_10d4() & 2 != 0 {
        angle = platform::call2(
            W103_SLOPE_ALT_80070980,
            (player + 0x1EC) as u32,
            falling as u32,
        );
    }

    if da_pl_base_is_status(player, 0x3B) == 0 {
        let mut extra = 0i16;
        if da_pl_base_is_status(player, 0x13) != 0 {
            extra = crate::game::layouts::DaPlBase::at(player as usize).unk_1130() as i16;
        }
        let slope_angle = angle as u16 as i16;
        // observed: each angle reaches SinFIdx/CosFIdx through `psq_l ...,1,3`; GQR3 is 0x00050005
        // (u16), so a negative angle is read as 65536 - |a| (same in da_pl_base_pos_move_angle_penguin and da_pl_base_rev_side_limit_common).
        let magnitude = MVec3::at(v).x().abs();
        let forward = MVec3::at(v).y();

        let cos_slope = w103_sin_cos(
            W103_COS_80237C40,
            W103_ANGLE_SCALE_8042B8C0 * slope_angle as u16 as f32,
        );
        let sin_extra = w103_sin_cos(
            W103_SIN_80237BD0,
            W103_ANGLE_SCALE_8042B8C0 * extra as u16 as f32,
        );
        let sin_slope = w103_sin_cos(
            W103_SIN_80237BD0,
            W103_ANGLE_SCALE_8042B8C0 * slope_angle as u16 as f32,
        );
        let cos_extra = w103_sin_cos(
            W103_COS_80237C40,
            W103_ANGLE_SCALE_8042B8C0 * extra as u16 as f32,
        );

        let out = crate::platform::GuestLocal::at_frame(
            0x1c,
            [
                magnitude * cos_slope - forward * sin_extra,
                magnitude * sin_slope + forward * cos_extra.abs(),
                MVec3::at(v).z(),
            ],
        );
        platform::call2(
            W103_SET_VELOCITY_8006CD00,
            player as u32,
            out.as_ptr() as u32,
        );
    } else {
        let copy = crate::platform::GuestLocal::at_frame(
            0x10,
            [MVec3::at(v).x(), MVec3::at(v).y(), MVec3::at(v).z()],
        );
        da_pl_base_pos_move_angle_penguin(player, copy.as_ptr() as usize, angle as u16 as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x80059260 / 0x80059290 - argument-swapping forwarders
// ---------------------------------------------------------------------------

/// Forwards to `0x802DCBFC` with the second argument duplicated.
///
/// # Original
/// - Ghidra: `FUN_80059260` at `0x80059260` (48 bytes)
/// - Symbol: `sFStateID_c<daPlBase_c>::executeState(daPlBase_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80059260_FUN_80059260.c`
///
/// # Arguments
/// - `first`: the state/object word, passed third.
/// - `second`: the object word, passed first and second.
///
/// # Returns
/// Nothing; the export declares the callee `void`.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target; the hidden `r12`
/// this-adjust pointer is not modelled.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn s_f_state_id_da_pl_base_execute_state(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(first as usize, second, 0x18);
}

/// Second copy of the `0x802DCBFC` forwarder at `0x80059260`.
///
/// # Original
/// - Ghidra: `FUN_80059290` at `0x80059290` (48 bytes)
/// - Symbol: `sFStateID_c<daPlBase_c>::initializeState(daPlBase_c&) const`
/// - Evidence: `work/ghidra/main-gb/export/80059290_FUN_80059290.c`
///
/// # Arguments
/// Same as [`s_f_state_id_da_pl_base_execute_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same as [`s_f_state_id_da_pl_base_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0xc` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn s_f_state_id_da_pl_base_initialize_state(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0xc`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(first as usize, second, 0xc);
}

// ---------------------------------------------------------------------------
// 0x80048630 - per-frame ground-speed damper and landing dispatch
// ---------------------------------------------------------------------------

/// Dampens the horizontal speed of a grounded player by the ground angle and
/// dispatches the landing/stop attack.
///
/// The body first sets event flag `0x30` and refreshes the ground contact
/// ([`da_pl_base_set_cc_at_penguin_slip`] in stage mode `5`, [`da_pl_base_set_cc_at_slip`] otherwise) whenever the
/// speed is non-zero. A pending ground-angle record (`+0x10DC & 1`, positive
/// `+0x112A`, and a non-positive `+0x112C * +0x112E`) clears `+0x10D4` bit 0: the
/// current speed is copied to `+0x110`, scaled by the cosine of `+0x112A` into
/// `+0x10C`, and `fabs(speed)` scaled by the sine lands in the vertical speed
/// `+0xEC`.
///
/// With the flag clear the body only reports the stop state through event flag
/// `0x98`. With the flag set it either starts one of the two attack poses
/// ([`da_pl_base_set_slip_action_to_end`] / [`da_pl_base_set_slip_action_to_stoop`] when `|speed|` is under `1.1` and no
/// `+0x48C` pose is active), enters the `+0x48C = 3` / `+0x14A8 = 8` landing
/// pose when `+0x10D8 & 0x80` is set, or falls through to [`da_pl_base_set_slip_action_view_limit_end`] when
/// the speed is zero or negative and `+0x10D4 & 0x80000` is set.
///
/// # Original
/// - Ghidra: `FUN_80048630` at `0x80048630` (704 bytes)
/// - Symbol: `daPlBase_c::slipActionMove(int)`
/// - Evidence: `work/ghidra/main-gb/export/80048630_FUN_80048630.c`
/// - observed: the two `psq_l f1,0(r3),1,3` loads read the halfword just stored
///   from `+0x112A`, so their `GQR3` conversion is the s16 dequantisation the
///   sibling bodies spell `angle * 0.00390625`.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `flag`: the caller's `r3` word; only the `== 0` test at the `+0x11C`
///   halving uses it, so it reads as an "already damping" flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets/clears event flags `0x30` and `0x98`, rewrites `+0x10C`, `+0x110`,
/// `+0x114`, `+0x11C`, `+0xEC`, `+0x10D4`, `+0x48C` and `+0x14A8`, and may call
/// [`da_pl_base_set_slip_action_to_end`], [`da_pl_base_set_slip_action_to_stoop`], [`da_pl_base_set_slip_action_end`], [`da_pl_base_set_slip_action_view_limit_end`],
/// [`da_pl_base_set_cc_at_slip`], [`da_pl_base_set_cc_at_penguin_slip`], [`da_pl_base_check_saka_reverse`], [`da_pl_base_get_slip_max_speed_f`],
/// [`da_pl_base_check_bg_cross_wall`] and the guest `0x80070820`.
///
/// # Safety
/// `player` must be a live player actor with an animation controller at
/// `+0x1EC`, a valid movement state at `+0xEA4` and a `+0x348` facing byte.
///
/// # Confidence
/// medium - every branch, offset and constant is literal; the GQR3 halfword
/// conversion is reduced to `angle * 1/256` as in the sibling bodies, and the
/// `flag` argument and the `+0x198` word are only inferred.
pub unsafe fn da_pl_base_slip_action_move(player: usize, flag: u32) {
    da_pl_base_on_status(player, 0x30);
    if crate::game::layouts::DBaseActor::at(player as usize).forward_speed() != ACTOR_ZERO {
        if crate::game::layouts::DaPlBase::at(player as usize).powerup() == 5 {
            da_pl_base_set_cc_at_penguin_slip(player);
        } else {
            da_pl_base_set_cc_at_slip(player);
        }
    }

    // observed: `lwz r0,0x10DC(r30)` bit 0 gates the angle record (not
    // `+0x10D4`, which is only cleared inside).
    if crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 1 != 0 {
        // observed: `lha` of the three halfwords, `mullw.` plus `bgt`.
        let angle = crate::game::layouts::DaPlBase::at(player as usize).unk_112a() as i16;
        let left = crate::game::layouts::DaPlBase::at(player as usize).unk_112c() as i16 as i32;
        let right = crate::game::layouts::DaPlBase::at(player as usize).unk_112e() as i16 as i32;
        if angle > 0 && left * right < 1 {
            let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
            let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
            crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags & !1);

            // observed: `sth` + `psq_l ...,1,3`: GQR3 = 0x00050005 reads the
            // halfword back unsigned; the cosine stays double in f1 and
            // `fmuls f0,f31,f1` rounds the product once.
            let argument = angle as u16 as f32 * W103_ANGLE_SCALE_8042B8C0;
            let cosine = w103_sin_cos_f1(W103_COS_80237C40, argument);
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(speed);
            crate::game::layouts::DBaseActor::at(player as usize)
                .set_forward_speed(platform::fmuls(f64::from(speed), cosine));

            // observed: the halfword is reloaded for the sine pass.
            let angle = crate::game::layouts::DaPlBase::at(player as usize).unk_112a();
            let argument = angle as f32 * W103_ANGLE_SCALE_8042B8C0;
            let sine = w103_sin_cos_f1(W103_SIN_80237BD0, argument);
            crate::game::layouts::DBaseActor::at(player as usize)
                .speed()
                .set_y(platform::fmuls(f64::from(speed.abs()), sine));
        }
    }

    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if flags & 1 == 0 {
        if crate::game::layouts::DaPlBase::at(player as usize).unk_14a8() == 0 {
            da_pl_base_off_status(player, 0x98);
        } else {
            crate::game::layouts::DBaseActor::at(player as usize).set_gravity(ACTOR_ZERO);
            da_pl_base_on_status(player, 0x98);
        }
    } else if !(crate::game::layouts::DBaseActor::at(player as usize).forward_speed() <= ACTOR_ZERO)
        || (flags & 0x0008_0000) == 0
    {
        // observed: `fcmpo` + `cror eq,lt,eq` + `bne`: NaN takes this path.
        if da_pl_base_check_saka_reverse(player) != 0 {
            da_pl_base_set_slip_action_end(player);
        } else if crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x80 != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_48c(3);
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(8);
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(da_pl_base_get_slip_max_speed_f(player));
            let direction = crate::game::layouts::DActor::at(player as usize).facing() as u32;
            // observed: `bl 0x80070820` with r3 = this + 0x1EC, r4 = the facing byte.
            if platform::call2(0x8007_0820, (player + ACTOR_ANIM) as u32, direction) == 0 {
                if flag == 0 {
                    let rate = crate::game::layouts::DBaseActor::at(player as usize).accel();
                    crate::game::layouts::DBaseActor::at(player as usize).set_accel(W106_HALF_8042B8C4 * rate);
                }
                // observed: `+0x10C` is re-read at 0x800487B8, after the calls
                // above (`0x8004B160`, `0x8004B460`, `0x80070820`).
                let speed = crate::game::layouts::DBaseActor::at(player as usize).forward_speed();
                if speed.abs() < W106_ONE_8042B874 {
                    // `+0x198` is only compared against zero: it is a remembered
                    // // unknown: signed speed, not a position.
                    let crossed = (DActor::at(player).cc().unk_50() < ACTOR_ZERO && speed >= ACTOR_ZERO)
                        || (ACTOR_ZERO < DActor::at(player).cc().unk_50()
                            && crate::game::layouts::DBaseActor::at(player as usize).forward_speed() <= ACTOR_ZERO);
                    if crossed {
                        da_pl_base_set_slip_action_end(player);
                    }
                }
                // observed: re-read at 0x80048814, after the possible 0x80048550.
                if crate::game::layouts::DBaseActor::at(player as usize).forward_speed() == ACTOR_ZERO
                    && da_pl_base_check_bg_cross_wall(player, crate::game::layouts::DActor::at(player as usize).facing() as u32) != 0
                {
                    da_pl_base_set_slip_action_end(player);
                }
            }
        } else {
            let pose = crate::game::layouts::DaPlBase::at(player as usize).unk_48c();
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(0);
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(ACTOR_ZERO);
            // observed: re-read at 0x80048860, after `0x8004B160`.
            if pose == 0
                && crate::game::layouts::DBaseActor::at(player as usize).forward_speed().abs()
                    < W106_ONE_POINT_ONE_8042B8C8
            {
                let state = (player + ACTOR_MOVE_STATE) as u32;
                if platform::call1(0x8005_E830, state) == 0 {
                    da_pl_base_set_slip_action_to_end(player);
                } else {
                    da_pl_base_set_slip_action_to_stoop(player);
                }
            }
        }
    } else {
        da_pl_base_set_slip_action_view_limit_end(player);
    }
}

// ---------------------------------------------------------------------------
// 0x8004DB00 - pointer-to-member forwarder with a fixed descriptor word
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder into the `0x80308300` descriptor bank.
///
/// # Original
/// - Ghidra: `FUN_8004DB00` at `0x8004DB00` (52 bytes)
/// - Symbol: `daPlBase_c::setCreateAction(int)`
/// - Evidence: `work/ghidra/main-gb/export/8004db00_FUN_8004db00.c`
/// - observed: `mulli r0,r4,12` / `lis r4,0x8031` / `addi r4,r4,-32000` /
///   `add r12,r4,r0` / `bl 0x802DCBFC` at `0x8004DB0C..0x8004DB1C`. The
///   descriptor is the record at `0x80308300 + selector * 12`; `r3` is the
///   receiver. The only caller `0x80140E10` passes both words.
///
/// # Arguments
/// - `object`: the receiver forwarded in `r3`.
/// - `selector`: record index; the descriptor is `0x80308300 + selector * 12`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `interface_call_desc` dispatch.
///
/// # Safety
/// `object` must be a live object for the selected member function, and the
/// descriptor record must be a valid 12-byte member pointer.
///
/// # Confidence
/// high - all six instructions are literal; [`interface_call_desc`] now
/// supplies the `r12` descriptor and [`crate::runtime::cpp::ptmf_scall`]
/// takes `(this, pmf)`.
pub unsafe fn da_pl_base_set_create_action(object: u32, selector: u32) {
    interface_call_desc(Descriptor::new(0x8030_8300 + selector as usize * 12), object);
}

// ---------------------------------------------------------------------------
// 0x800544F0 - turn the frame's contact/input mask into actor flags
// ---------------------------------------------------------------------------

/// Converts the mask returned by `0x80071210` into the two actor flag words.
///
/// # Original
/// - Ghidra: `FUN_800544F0` at `0x800544F0` (2540 bytes)
/// - Symbol: `daPlBase_c::checkBgCross()`
/// - Evidence: `work/ghidra/main-gb/export/800544f0_FUN_800544f0.c`
/// - observed: the two `ldexpf` prologue blocks are the dead `psq_st` saves of
///   `f31`; `r3` is the actor (`param_1`) straight from the caller.
///
/// # Arguments
/// - `player`: gameplay actor. `+0xAC..+0xC0` is the world position and body
///   box, `+0xEC` the vertical speed, `+0x348` the facing byte, `+0x10D4` and
///   `+0x10D8` the two flag words, `+0x111C` the state id, and `+0x1EC` the
///   action state object that supplies the mask.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May pull `+0xAC` back to a wall, writes `+0x1128..+0x1130`, `+0x110C`,
/// `+0x111C`, `+0x115C`, `+0x1058`/`+0x105C` and many bits of
/// `+0x10D4`/`+0x10D8`; calls `0x80071210`, the scene probes `0x800757E0`,
/// `0x800757B0` and `0x80075800`, the animation queries `0x80070720`/
/// `0x80070730`, `0x80070900`, `0x800708C0`, `0x80054EF0`, `0x800556F0` and
/// `0x80056370`.
///
/// # Safety
/// `player` must be live through `+0x10DC` and writable through `+0x1160`;
/// its `+0x60` vtable and the scene object behind `+0x1EC` must be valid.
///
/// # Confidence
/// medium - every mask bit, flag bit, offset and call is literal; the meaning
/// of the mask groups (direction nibble `0x2A`/`0x15`, the `0x1FE000` block)
/// and of the two flag words is inferred from the bits they raise.
pub unsafe fn da_pl_base_check_bg_cross(player: usize) {
    // observed: the guard tests `+0x10DC`, not `+0x10D4`.
    if (crate::game::layouts::DaPlBase::at(player as usize).powerup() as i32) == 3
        && crate::game::layouts::DaPlBase::at(player as usize).unk_10dc() & 0x60 == 0
    {
        let mut side = W106_ONE_8042B874;
        if crate::game::layouts::DBaseActor::at(player as usize)
            .pos()
            .x()
            < crate::game::layouts::DBaseActor::at(player as usize)
                .prev_pos()
                .x()
        {
            side = W109_NEG_ONE_8042B8A8;
        }
        // observed: vtable slot `+0xF0` returns the body box; the probe uses
        // the sum of its two fixed-point words, halved.
        let box_ptr = call_actor_slot1(player, 0xF0) as usize;
        let fixed = FBase::at(box_ptr)
            .params()
            .wrapping_add(ActUnk800544f0BoxPtrArr::at(box_ptr).unk_8());
        let lift = (fixed as i32 as f64 / W103_FIXED_4096_8042B8B0 as f64 * 0.5) as f32;
        let step = W109_THREE_8042B8A0 * side;
        let from = crate::platform::GuestLocal::at_frame(
            0x40,
            [
                crate::game::layouts::DBaseActor::at(player as usize)
                    .prev_pos()
                    .x()
                    - step,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .prev_pos()
                    .y()
                    + lift,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .prev_pos()
                    .z(),
            ],
        );
        let to = crate::platform::GuestLocal::at_frame(
            0x34,
            [
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .x()
                    + step,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .y()
                    + lift,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .z(),
            ],
        );
        let blocked = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0f32; 1]);
        let hit = platform::call4(
            0x8007_2440,
            (player + ACTOR_ANIM) as u32,
            from.as_ptr() as u32,
            to.as_ptr() as u32,
            blocked.as_mut_ptr() as u32,
        );
        if hit != 0 && blocked[0] != from[0] {
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .set_x(blocked[0] - step);
        }
    }

    platform::call2(0x8005_6C70, player as u32, 0x80);
    let mask = platform::call2(0x8007_1210, (player + ACTOR_ANIM) as u32, player as u32);
    platform::call2(0x8005_6CB0, player as u32, 0x80);

    if platform::call2(0x8005_6CF0, player as u32, 0x7F) != 0 {
        return;
    }

    // observed: the halfword pair is rotated before the frame's own values are
    // cleared, and `+0x27C` is latched into `+0x110C`.
    crate::game::layouts::DaPlBase::at(player as usize)
        .set_unk_112a(crate::game::layouts::DaPlBase::at(player as usize).unk_1128());
    crate::game::layouts::DaPlBase::at(player as usize)
        .set_unk_112e(crate::game::layouts::DaPlBase::at(player as usize).unk_112c());
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_112c(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_1128(0);
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_110c(
        crate::game::layouts::DActor::at(player as usize)
            .bc()
            .unk_90(),
    );

    if mask & 0x3C00_0000 != 0 {
        w109_or32(player, ACTOR_FLAGS, 2);
        if mask & 0x0400_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x0080_0000);
        }
        if mask & 0x4000_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x8000_0000);
        }
        if mask & 0x8000_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x0020_0000);
        }
        let tag = platform::call1(0x8007_0730, (player + ACTOR_ANIM) as u32) as u16;
        if tag == 6 {
            w109_or32(player, ACTOR_FLAGS2, 4);
        }
        if mask & 0x2000_0000 != 0 {
            // observed: the two state writes reuse the pre-OR snapshot, so the
            // 0x01000000 bit is not preserved by them.
            let snapshot = crate::game::layouts::DaPlBase::at(player as usize).flags_10d8();
            crate::game::layouts::DaPlBase::at(player as usize)
                .set_flags_10d8(snapshot | 0x0100_0000);
            let mode = crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_c4() as i32;
            if mode == 1 {
                crate::game::layouts::DaPlBase::at(player as usize)
                    .set_flags_10d8(snapshot | 0x0500_0000);
            } else if mode == 2 {
                crate::game::layouts::DaPlBase::at(player as usize)
                    .set_flags_10d8(snapshot | 0x0300_0000);
            }
            let node = crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_5c() as usize;
            if node != 0 {
                let first = FBase::at(node).id() as usize;
                if first != 0 {
                    let kind = FBase::at(first).profile_name() as i16;
                    if kind == 0x0205 || kind == 0x0206 {
                        w109_or32(player, ACTOR_FLAGS2, 0x0800_0000);
                    }
                }
            }
        }
    }

    if mask & 0x001F_E000 == 0 {
        if platform::call2(0x8005_6CF0, player as u32, 0x58) != 0 {
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .set_y(f32::from_bits(
                    crate::game::layouts::DaPlBase::at(player as usize)
                        .unk_1160()
                        .to_bits(),
                ));
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1128(0);
            w109_or32(player, ACTOR_FLAGS, 1);
        }
        // observed: the probe sits eight units above the body top and only
        // reports a surface inside that eight-unit band.
        let floor = crate::game::layouts::DBaseActor::at(player as usize)
            .pos()
            .y()
            + crate::game::layouts::DaPlBase::at(player as usize).unk_1030();
        let ceiling = floor + W109_EIGHT_8042B938;
        let point = crate::platform::GuestLocal::at_frame(
            0x1c,
            [
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .x(),
                ceiling,
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .z(),
            ],
        );
        let surface = crate::platform::GuestLocal::<f32>::at_frame_unwritten(0x10, 0f32);
        let kind = crate::platform::GuestLocal::<i32>::at_frame_unwritten(0xc, 0i32);
        let hit = platform::call6(
            W109_PROBE_800757E0,
            point.as_ptr() as u32,
            (surface.as_mut_ptr() as *mut f32) as u32,
            (kind.as_mut_ptr() as *mut i32) as u32,
            crate::game::layouts::DActor::at(player as usize).layer() as u32,
            crate::game::layouts::DaPlBase::at(player as usize).unk_1035() as u32,
            8,
        );
        if hit != 0 && (*surface as f64) <= (ceiling as f64) && (floor as f64) <= (*surface as f64)
        {
            if *kind == 2 {
                w109_or32(player, ACTOR_FLAGS2, 0x400);
            } else {
                w109_or32(player, ACTOR_FLAGS2, 0x200);
            }
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_115c(*surface);
        }
    } else {
        // observed: `0x80070900` prints `void`, but its `r3` holds the height
        // `0x800708C0` returned, and the call site stores that halfword.
        let height = w109_call_f64_u32(
            W109_HEIGHT_80070900,
            crate::game::layouts::DBaseActor::at(player as usize).forward_speed() as f64,
            (player + ACTOR_ANIM) as u32,
        );
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1128(height as u16);
        let inverted = platform::call2(0x8007_08C0, (player + ACTOR_ANIM) as u32, 0);
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_112c(inverted as u16);
        if mask & 0x4000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x80);
        }
        if mask & 0x0040_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x4000_0000);
        }
        if mask & 0x0080_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x0040_0000);
        }
        if mask & 0x0100_0000 != 0 {
            w109_or32(player, ACTOR_FLAGS2, 0x10);
        }
        if crate::game::layouts::DaPlBase::at(player as usize).unk_1128() as i16 > 0
            && crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 2 != 0
        {
            w109_or32(player, ACTOR_FLAGS, 0x0200_0000);
            crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(ACTOR_ZERO);
        }
        let tag = platform::call1(0x8007_0720, (player + ACTOR_ANIM) as u32) as u16;
        if tag == 3 {
            w109_or32(player, ACTOR_FLAGS, 0x0800_0000);
        } else if tag == 7 {
            w109_or32(player, ACTOR_FLAGS2, 8);
        } else if tag == 4 {
            w109_or32(player, ACTOR_FLAGS, 0x8000_0000);
        } else if tag == 5 {
            w109_or32(player, ACTOR_FLAGS, 0x4000_0000);
        }
        if crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .y()
            <= ACTOR_ZERO
        {
            w109_or32(player, ACTOR_FLAGS, 1);
            if mask & 0x0020_0000 != 0 {
                w109_or32(player, ACTOR_FLAGS2, 1);
            }
            if mask & 0x0001_8000 != 0 {
                w109_or32(player, ACTOR_FLAGS2, 2);
            }
            if crate::game::layouts::DBaseActor::at(player as usize)
                .prev_pos()
                .y()
                < crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .y()
                && crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 0x80 == 0
            {
                w109_or32(player, ACTOR_FLAGS2, 0x20);
            }
            match tag {
                1 => {
                    DaPlBase::at(player).set_state(3);
                    if mask & 0x0200_0000 == 0 {
                        w109_or32(player, ACTOR_FLAGS, 0x0080_0000);
                    } else {
                        w109_or32(player, ACTOR_FLAGS, 0x0100_0000);
                    }
                }
                2 => {
                    DaPlBase::at(player).set_state(1);
                    w109_or32(player, ACTOR_FLAGS, 0x0040_0000);
                }
                3 | 0xC => {
                    w109_or32(player, ACTOR_FLAGS, 0x0400_0000);
                    let next = if crate::game::layouts::DaPlBase::at(player as usize).flags_10d8()
                        & 2
                        == 0
                    {
                        2
                    } else {
                        7
                    };
                    DaPlBase::at(player).set_state(next);
                }
                8 => {
                    if platform::call2(0x8005_6CF0, player as u32, 0x3C) == 0 {
                        w109_or32(player, ACTOR_FLAGS2, 0x100);
                    } else {
                        let point = crate::platform::GuestLocal::at_frame(
                            0x28,
                            [
                                crate::game::layouts::DBaseActor::at(player as usize)
                                    .pos()
                                    .x(),
                                crate::game::layouts::DBaseActor::at(player as usize)
                                    .pos()
                                    .y()
                                    + W109_FOUR_8042B8AC,
                                crate::game::layouts::DBaseActor::at(player as usize)
                                    .pos()
                                    .z(),
                            ],
                        );
                        let surface =
                            crate::platform::GuestLocal::<f32>::at_frame_unwritten(0x14, 0f32);
                        let hit = platform::call5(
                            W109_PROBE_800757B0,
                            point.as_ptr() as u32,
                            (surface.as_mut_ptr() as *mut f32) as u32,
                            crate::game::layouts::DActor::at(player as usize).layer() as u32,
                            crate::game::layouts::DaPlBase::at(player as usize).unk_1035() as u32,
                            8,
                        );
                        if hit != 0
                            && (*surface
                                - crate::game::layouts::DBaseActor::at(player as usize)
                                    .pos()
                                    .y())
                            .abs()
                                < W109_TWO_8042B968
                        {
                            w109_or32(player, ACTOR_FLAGS2, 0x100);
                        }
                    }
                }
                0xB => DaPlBase::at(player).set_state(10),
                0xD => DaPlBase::at(player).set_state(4),
                0xE => DaPlBase::at(player).set_state(6),
                0xF => {
                    DaPlBase::at(player).set_state(9);
                    w109_or32(player, ACTOR_FLAGS, 0x0400_0000);
                }
                _ => {}
            }
            if crate::game::layouts::DaPlBase::at(player as usize).flags_10d8() & 2 != 0 {
                if mask & 0x0004_0000 != 0 {
                    DaPlBase::at(player).set_state(8);
                }
                if mask & 0x0008_0000 != 0 {
                    DaPlBase::at(player).set_state(0xB);
                }
                if mask & 0x0010_0000 != 0 {
                    DaPlBase::at(player).set_state(0xC);
                }
            }
        }
    }

    if crate::game::layouts::DBaseActor::at(player as usize)
        .speed()
        .y()
        < ACTOR_ZERO
        && (platform::call2(0x8005_6CF0, player as u32, 0x14) != 0
            || platform::call2(0x8005_6CF0, player as u32, 0x4E) != 0)
    {
        w109_or32(player, ACTOR_FLAGS2, 0x42);
        w109_or32(player, ACTOR_FLAGS, 1);
    }

    if mask & 0x001F_E000 == 0 {
        let surface = crate::platform::GuestLocal::<f32>::at_frame_unwritten(8, 0f32);
        let hit = platform::call4(
            W109_PROBE_80075800,
            (player + ACTOR_POS) as u32,
            (surface.as_mut_ptr() as *mut f32) as u32,
            crate::game::layouts::DActor::at(player as usize).layer() as u32,
            crate::game::layouts::DaPlBase::at(player as usize).unk_1035() as u32,
        );
        if hit != 0
            && crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
                - W109_SIXTEEN_8042B87C
                < *surface
        {
            w109_or32(player, ACTOR_FLAGS2, 0x40);
        }
    } else {
        w109_or32(player, ACTOR_FLAGS2, 0x40);
    }

    if mask & 0x100 != 0 {
        w109_or32(player, ACTOR_FLAGS2, 0x2000_0000);
    }
    if mask & 8 != 0 || platform::call2(0x8005_6CF0, player as u32, 0x1A) != 0 {
        w109_or32(player, ACTOR_FLAGS, 0x20);
    }
    if mask & 4 != 0 || platform::call2(0x8005_6CF0, player as u32, 0x1B) != 0 {
        w109_or32(player, ACTOR_FLAGS, 0x40);
    }

    // observed: `+0x1130` takes the `+0x2B4` halfword, and the `4` bit is
    // raised only when the vertical speed sign selects the matching bit.
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if flags & 0x60 != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1130(
            crate::game::layouts::DActor::at(player as usize)
                .bc()
                .unk_c8(),
        );
        let vertical = crate::game::layouts::DBaseActor::at(player as usize)
            .speed()
            .x();
        if !(vertical < ACTOR_ZERO) {
            if !(vertical > ACTOR_ZERO) {
                let facing = crate::game::layouts::DActor::at(player as usize).facing() as usize;
                let bit = platform::read_u32(W109_FACING_MASK_8042B9D8 + facing * 4);
                if mask & bit != 0 {
                    crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 4);
                }
            } else if flags & 0x40 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 4);
            }
        } else if flags & 0x20 != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_flags_10d4(flags | 4);
        }
    }

    if mask & 0xC0 != 0 {
        let link = DActor::at(player).bc().unk_60() as usize;
        if link != 0 {
            if DBgCtr::at(link).flags() & 0x0080_0000 != 0 {
                w109_or32(player, ACTOR_FLAGS, 0x800);
            }
            if DBgCtr::at(link).shape() == 0
                && platform::read_u16(DBgCtr::at(link).angle_ptr() as usize) != 0
            {
                w109_or32(player, ACTOR_FLAGS, 0x800);
            }
        }
        if mask & 0x80 != 0 {
            w109_or32(player, ACTOR_FLAGS, 0x80);
            if platform::call2(0x8005_4EF0, player as u32, 1) != 0 {
                w109_or32(player, ACTOR_FLAGS, 0x200);
            }
        }
        if mask & 0x40 != 0 {
            w109_or32(player, ACTOR_FLAGS, 0x100);
            if platform::call2(0x8005_4EF0, player as u32, 0) != 0 {
                w109_or32(player, ACTOR_FLAGS, 0x400);
            }
        }
    }
    if mask & 0x2A != 0 {
        w109_or32(player, ACTOR_FLAGS, 8);
    }
    if mask & 0x15 != 0 {
        w109_or32(player, ACTOR_FLAGS, 0x10);
    }
    if mask & 0x800 != 0 {
        w109_or32(player, ACTOR_FLAGS, 0x1000);
    }
    if mask & 0x1000 != 0 {
        w109_or32(player, ACTOR_FLAGS, 0x2000);
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x0800_0000 != 0 {
        platform::call1(0x8005_56F0, player as u32);
    }

    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0 {
        if crate::game::layouts::DaPlBase::at(player as usize).unk_1058()
            < crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
        {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_1058(
                crate::game::layouts::DBaseActor::at(player as usize)
                    .pos()
                    .y(),
            );
        }
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_105c(f32::from_bits(
            crate::game::layouts::DaPlBase::at(player as usize)
                .unk_1058()
                .to_bits(),
        ));
    } else {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_1058(f32::from_bits(
            crate::game::layouts::DBaseActor::at(player as usize)
                .pos()
                .y()
                .to_bits(),
        ));
    }

    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let flags2 = crate::game::layouts::DaPlBase::at(player as usize).flags_10d8();
    if flags & 2 != 0 && flags2 & 0x0080_0000 != 0 && flags2 & 0x8000_0000 == 0 {
        platform::call3(0x8005_6370, player as u32, 0, 10);
    }
    let actor = crate::game::layouts::DaPlBase::at(player);
    if actor.flags_10d4() & 1 != 0 && actor.flags_10d8() & 2 == 0 {
        platform::call3(0x8005_6370, player as u32, 0, 9);
    }
    let flags = actor.flags_10d4();
    if flags & 0x20 != 0 && flags & 0x80 == 0 {
        platform::call3(0x8005_6370, player as u32, 0, 0xC);
    }
    let flags = actor.flags_10d4();
    if flags & 0x40 != 0 && flags & 0x100 == 0 {
        platform::call3(0x8005_6370, player as u32, 0, 0xB);
    }
}

// ---------------------------------------------------------------------------
// 0x800569C0 - probe four short segments around the actor
// ---------------------------------------------------------------------------

/// Walks four short horizontal segments around the actor and reports the first
/// one that the scene blocks.
///
/// The target's vtable slots `+0xF0` and `+0xF4` return two fixed-point
/// anchors; their `+4` and `+8` words are divided by `4096.0` (`2^52`
/// conversion). The first anchor supplies the two y offsets, the second the two
/// x offsets `+reach` and `-reach`. For each y offset the body walks from the
/// actor's own x to each x offset through `0x80072440` and stops on the first
/// blocked cell.
///
/// # Original
/// - Ghidra: `FUN_800569C0` at `0x800569C0` (496 bytes)
/// - Symbol: `daPlBase_c::checkInsideCrossBg(float)`
/// - Evidence: `work/ghidra/main-gb/export/800569c0_FUN_800569c0.c`
/// - observed: both `ldexpf` prologue blocks are dead `psq_st` saves; the two
///   `0x43300000` pairs are the signed `2^52 + 2^31` integer-to-double magic,
///   and `r2 - 0x77D0` is `4096.0`.
///
/// # Arguments
/// - `_owner`: the first register argument; the export never reads it, so it
///   stays unnamed.
/// - `target`: actor supplying the vtable (`+0x60`), the scene handle
///   (`+0x1EC`) and the walk origin (`+0xAC`, `+0xB0`, `+0xB4`).
/// - `reach`: the symmetric expansion applied to the second anchor.
///
/// # Returns
/// `1` when any of the four segment walks reported a blocking cell, `0` when
/// all four were clear or either anchor slot returned null.
///
/// # Side effects
/// Two `+0xF0`/`+0xF4` vtable calls and up to four `0x80072440` walks.
///
/// # Safety
/// `target` must be a live actor with a valid vtable and scene handle.
///
/// # Confidence
/// medium - the two anchor loads, the `4096.0` scale, the four walks and the
/// short-circuit are literal; which anchor word is x and which is y is
/// inferred from the way each is used.
pub unsafe fn da_pl_base_check_inside_cross_bg(target: usize, _unused: usize, reach: f32) -> u32 {
    #[cfg(feature = "guest-memory")]
    let method = |slot: usize| {
        crate::platform::read_u32(crate::platform::read_u32(target + 0x60) as usize + slot) as usize
    };
    #[cfg(feature = "guest-memory")]
    let ret = crate::platform::call_registers(method(0xf0), &[target as u32], &[])
        .expect("first probe failed");
    #[cfg(feature = "guest-memory")]
    let first = ret.r3 as usize;
    #[cfg(not(feature = "guest-memory"))]
    let first = call_actor_slot1(target, 0xf0) as usize;
    if first == 0 {
        return 0;
    }
    #[cfg(feature = "guest-memory")]
    let second = crate::platform::call2(method(0xf4), target as u32, ret.r4) as usize;
    #[cfg(not(feature = "guest-memory"))]
    let second = call_actor_slot1(target, 0xf4) as usize;
    if second == 0 {
        return 0;
    }

    let scale = W103_FIXED_4096_8042B8B0;
    let y_offset = [
        (FBase::at(first).params() as i32) as f32 / scale,
        (ActUnk800569c0FirstArr::at(first).unk_8() as i32) as f32 / scale,
    ];
    let x_offset = [
        (FBase::at(second).params() as i32) as f32 / scale + reach,
        (ActUnk800569c0SecondArr::at(second).unk_8() as i32) as f32 / scale - reach,
    ];

    // observed: the two probes inside one iteration share the same `from`
    // vector; `local_4c`/`local_48`/`local_44` are only overwritten before the
    // first call.
    for offset in y_offset {
        let y = DBaseActor::at(target).pos().y() + offset;
        let from = crate::platform::GuestLocal::at_frame(
            0x24,
            [
                DBaseActor::at(target).pos().x(),
                y,
                DBaseActor::at(target).pos().z(),
            ],
        );
        for dx in x_offset {
            let to = crate::platform::GuestLocal::at_frame(0x18, [from[0] + dx, from[1], from[2]]);
            if crate::platform::guest_fn!(0x8007_2440usize, fn(usize, usize, usize, usize) -> u32)(
                target + ACTOR_ANIM,
                from.as_ptr() as usize,
                to.as_ptr() as usize,
                0,
            ) != 0
            {
                return 1;
            }
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800583A0 - ease the two body angles toward a scene target
// ---------------------------------------------------------------------------

/// Steers the actor's two body angles (`+0x1FE` and `+0x200`) toward a target
/// found by the scene query, and records the blend mode at `+0x204`.
///
/// When the actor does not carry event flag `2` and neither the `+0x3CC`
/// vtable slot nor event flags `0x94`/`0x2E` suppress the pass, the body reads
/// the three words at `+0x1FC..+0x204` of the motion sub-object and the
/// `+0x160` flags. The `0x80`/`0x100` flag pair selects one of the two
/// `0x80069270`/`0x800693E0` target queries; the target's `+0x70` vtable slot
/// returns its position, from which the bearing is derived through
/// `0x801611C0` and clamped to `0xC00`/`0x2000` (or `0x2000`/`0x5000` when the
/// target's `+0x380` state is `3`). The tilt is then eased with `0x8015F200`.
///
/// Without a target, or without either flag, all three words and `+0x204` are
/// cleared.
///
/// # Original
/// - Ghidra: `FUN_800583A0` at `0x800583A0` (1200 bytes)
/// - Symbol: `daPlBase_c::calcHeadAttentionAngle()`
/// - Evidence: `work/ghidra/main-gb/export/800583a0_FUN_800583a0.c`
/// - observed: the `unaff_GQR3` block is the `psq_l` conversion of the clamped
///   turn step; `GQR3` is never written in `main.elf`, so the conversion is the
///   plain signed-halfword read.
///
/// # Arguments
/// - `player`: gameplay actor. `+0xDE8` points at the motion sub-object,
///   `+0x102` is the facing angle and `+0x60` the vtable whose `+0x3CC` slot
///   can veto the pass.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the sub-object's `+0x1FC`, `+0x1FE`, `+0x200` and `+0x204`, and may
/// call `0x80069270`, `0x800693E0`, `0x8015F200` and the target's `+0x70`
/// vtable slot twice.
///
/// # Safety
/// `player` must be live with a valid `+0xDE8` sub-object and vtable; any
/// target returned by the two queries must have a valid `+0x60` vtable.
///
/// # Confidence
/// low - every branch, offset and clamp is literal, but the roles of the three
/// sub-object words, of the `0x100` selector and of the GQR3 halfword are
/// inferred from this single call site.
pub unsafe fn da_pl_base_calc_head_attention_angle(player: usize) {
    if da_pl_base_is_status(player, 2) != 0 {
        return;
    }

    let body = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::DaPlBase::at(player as usize).model_mng() as usize).model() as usize;
    let mut pitch = DPyMdlBase::at(body).unk_1fe() as i16;
    let mut roll = DPyMdlBase::at(body).unk_200() as i16;
    let facing = (crate::game::layouts::DBaseActor::at(player as usize).angle().y() as u16) as i16;

    if call_actor_slot1(player, 0x3CC) == 0
        && da_pl_base_is_status(player, 0x94) == 0
        && da_pl_base_is_status(player, 0x2E) == 0
    {
        let flags = DPyMdlBase::at(body).unk_160();
        if flags & 0x180 != 0 {
            let mut heading = facing;
            let mut found = false;
            let mut target = 0usize;
            let probe = platform::read_u32(GROUND_PROBE_80429D50);
            if flags & 0x100 == 0 {
                target = platform::call2(
                    W109_TARGET_80069270,
                    probe,
                    (body + 0xCC) as u32,
                ) as usize;
            } else if da_pl_base_is_status(player, 0x95) != 0 {
                target = platform::call3(
                    W109_TARGET_800693E0,
                    probe,
                    player as u32,
                    (body + 0xCC) as u32,
                ) as usize;
            }

            let mut tilt = 0i16;
            if target != 0 {
                let position = [
                    DPyMdlBase::at(body).unk_cc(),
                    DPyMdlBase::at(body).unk_d0(),
                    DPyMdlBase::at(body).unk_d4(),
                ];
                // observed: slot `+0x70` writes a two-float position through
                // its first argument and is called twice with the same target.
                let method = platform::read_u32(
                    platform::read_u32(target as usize + DaPlBase::OFFSET_VPTR) as usize + 0x70,
                ) as usize;
                let mut point = crate::platform::GuestLocal::new( [0f32; 2]);
                platform::call2(method, point.as_mut_ptr() as u32, target as u32);
                let mut discarded = crate::platform::GuestLocal::new( [0f32; 2]);
                platform::call2(method, discarded.as_mut_ptr() as u32, target as u32);

                let dx = point[0] - position[0];
                let dy = point[1] - position[1];
                let horizontal = crate::resource::archive::egg_math_float_sqrt(
                    (dx * dx + W109_EIGHT_8042B938 * W109_EIGHT_8042B938) as f64,
                );
                let bearing = w109_bearing(dy as f64, horizontal);

                let limit = if DActor::at(target as usize).unk_384() & 2 != 0 {
                    0xC00
                } else {
                    0x2000
                };
                let mut clamped = -(bearing as i32);
                if limit < clamped {
                    clamped = limit;
                }
                let mut stepped = clamped as i16;
                if (stepped as i32) < -limit {
                    stepped = (-limit) as i16;
                }

                let mut wanted = w109_bearing(dx as f64, W109_EIGHT_8042B938 as f64);
                let delta = wanted.wrapping_sub(facing) as i32;

                if (DActor::at(target as usize).unk_380()) as i32 == 3 {
                    let mut turn = 0x5000i32;
                    DPyMdlBase::at(body).set_unk_204(2);
                    let selector = DPyMdlBase::at(body).unk_160() & 0x100;
                    if selector != 0 {
                        turn = 0x2000;
                    }
                    let magnitude = crate::runtime::cpp::abs(delta as u32);
                    if turn < magnitude {
                        if delta < 1 {
                            wanted = facing.wrapping_sub(turn as i16);
                        } else {
                            wanted = (turn as i16).wrapping_add(facing);
                        }
                    }
                    if selector == 0 {
                        // observed: `psq_l` of the halfword, then the cosine
                        // table with the `1/256` angle scale.
                        let angle = (magnitude as f32) * W103_ANGLE_SCALE_8042B8C0;
                        let factor = w103_sin_cos(W103_COS_80237C40, angle).abs();
                        stepped = ((stepped as i32 as f32) * factor) as i32 as i16;
                    }
                    found = true;
                    heading = wanted;
                    tilt = stepped;
                } else if crate::runtime::cpp::abs(delta as u32) < 0x4000 {
                    found = true;
                    DPyMdlBase::at(body).set_unk_204(1);
                    tilt = stepped;
                }
            }

            w109_step_angle(&mut pitch, heading, 0x400, 0x40);
            if target == 0 || DActor::at(target as usize).unk_384() & 1 == 0 {
                w109_step_angle(&mut roll, tilt, 0x400, 0x40);
            } else {
                w109_step_angle(&mut roll, tilt, 0x180, 0x40);
            }
            DPyMdlBase::at(body).set_unk_1fc(0);
            DPyMdlBase::at(body).set_unk_1fe(pitch as u16);
            DPyMdlBase::at(body).set_unk_200(roll as u16);
            if !found
                && roll == 0
                && crate::runtime::cpp::abs(pitch.wrapping_sub(facing) as i32 as u32) < 0x100
            {
                DPyMdlBase::at(body).set_unk_204(0);
            }
            return;
        }
    }

    DPyMdlBase::at(body).set_unk_1fc(0);
    DPyMdlBase::at(body).set_unk_1fe(0);
    DPyMdlBase::at(body).set_unk_200(0);
    DPyMdlBase::at(body).set_unk_204(0);
}

// ===========================================================================
// daPlBase_c / daPyDemoMng_c bodies transcribed from `main.dol` (USA rev 1).
//
// Every constant is read from guest memory at the address the original loads
// it from (`r2 = 0x80433080`, `r13 = 0x8042F680`; offsets are signed), so the
// values in the comments are for the reader only. `0x80370DA0` is a block in
// .bss (filled at run time), so it must be read, never folded.
// ===========================================================================

/// Calls slot `+0x5C` of the object `*(*(this + 0xDE8) + 4)` (vtable at its
/// first word) with `r4 = id`, `f1..f3`, and `r5 = 0x80370DA0`, the parameter
/// block base the original leaves in `r5` at every one of these calls.
///
/// # Original
/// Host-side helper for a sequence repeated in the bodies below; no address.
///
/// # Confidence
/// high - the same `lwz 0xDE8`/`lwz 4`/`lwz 0`/`lwz 0x5C`/`bctrl` sequence.
unsafe fn plbase_model_slot_5c(this: usize, id: u32, f1: f32, f2: f32, f3: f32) {
    let holder = DaPlBase::at(this as usize).model_mng() as usize;
    let model = DPyMdlMng::at(holder).model() as usize;
    let vtable = crate::platform::read_u32(model) as usize;
    let method = ActUnkPlbaseModelSlot5cVtableView::at(vtable).unk_5c() as usize;
    let function = crate::platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32));
    function(model as u32, id, 0x8037_0DA0, f1, f2, f3);
}

/// Starts the hip-attack action unless `+0x14A8` is non-zero.
///
/// # Original
/// - Address: `0x80049250`, 20 B (`bclr 4,2`, then the tail `b 0x80048FA0`)
/// - daPlBase_c::HipAction_AttackStart
///
/// # Confidence
/// high - three instructions and a tail call taking only `this`.
///
/// Symbol: `daPlBase_c::HipAction_AttackStart()`
pub unsafe fn da_pl_base_hip_action_attack_start(this: usize) {
    if DaPlBase::at(this as usize).unk_14a8() != 0 {
        return;
    }
    let _ = crate::platform::call1(0x8004_8FA0, this as u32);
}

/// The falling phase of the hip attack.
///
/// # Original
/// - Address: `0x80049270`, 600 B (`blr` at `0x800494C4`)
/// - daPlBase_c::HipAction_AttackFall
///
/// # Confidence
/// high - every branch follows the listing; the `r1+8` word handed to
/// `0x8005E7A0` is the original's own frame slot.
///
/// Symbol: `daPlBase_c::HipAction_AttackFall()`
pub unsafe fn da_pl_base_hip_action_attack_fall(this: usize) {
    let t = this as u32;
    let _ = crate::platform::call1(0x8004_8D70, t);
    if DaPlBase::at(this as usize).unk_14a8() == 0
        || DaPlBase::at(this as usize).flags_10d4() & 1 != 0
    {
        let _ = crate::platform::call2(0x8005_6CB0, t, 0x7F);
        let _ = crate::platform::call2(0x8005_6CB0, t, 0x7A);
    }

    let flags = DaPlBase::at(this as usize).flags_10d4();
    if flags & 1 == 0 {
        if flags & 0x4000 != 0 {
            // r2-0x77A4 = -3.0
            DBaseActor::at(this as usize).set_fall_speed_limit(crate::platform::read_f32(0x8042_B8DC));
        } else {
            // r2-0x77AC = -6.0
            DBaseActor::at(this as usize).set_fall_speed_limit(crate::platform::read_f32(0x8042_B8D4));
        }

        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let ptr = crate::platform::call1(ActUnkDaPlBaseHipActionAttackFallVtableView::at(vtable).unk_3c4() as usize, t) as usize;
        DBaseActor::at(this as usize).set_gravity(ActUnkDaPlBaseHipActionAttackFallPtr::at(ptr).unk_0());

        let side = crate::platform::GuestLocal::at_frame_unwritten(8, 0u32);
        if crate::platform::call2(0x8005_E7A0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, side.as_mut_ptr() as usize as u32) != 0 {
            let index = *side;
            // r2-0x7840: f32 table {1.0, -1.0}, indexed by the word (<< 2).
            let entry = 0x8042_B840u32.wrapping_add(index << 2) as usize;
            let sign = ActUnkDaPlBaseHipActionAttackFallEntry::at(entry).unk_0();
            // fmuls f0,f1,f0 with f1 = r2-0x77E8 (0.3)
            let speed = crate::platform::fmuls(
                f64::from(crate::platform::read_f32(0x8042_B898)),
                f64::from(sign),
            );
            DBaseActor::at(this as usize).set_forward_speed_target(speed);
        }

        if crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
            // fcmpo +0xEC, r2-0x7808 (0.0); `bge` skips
            if DBaseActor::at(this as usize).speed().y() < crate::platform::read_f32(0x8042_B878) {
                let _ = crate::platform::call1(0x8004_8E10, t);
            }
        }

        if crate::platform::call2(0x8005_6CF0, t, 0x22) != 0 {
            return;
        }
        if crate::platform::call1(0x8005_E4F0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            return;
        }
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call3(
            ActUnkDaPlBaseHipActionAttackFallVtableView::at(vtable).unk_294() as usize,
            t,
            0x8035_431C,
            0,
        );
        return;
    }

    if crate::platform::call1(0x8005_E500, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        let _ = crate::platform::call2(0x8005_6CB0, t, 0xC4);
    }
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let _ = crate::platform::call1(ActUnkDaPlBaseHipActionAttackFallVtableView::at(vtable).unk_420() as usize, t);

    let kind = if DaPlBase::at(this as usize).powerup() == 3 { 2 } else { 0 };
    let _ = crate::platform::call2(0x8006_0C10, kind, u32::from((DActor::at(this as usize).owner_player() as u8)));
    let _ = crate::platform::call2(0x8005_6C70, t, 0x1D);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x91);

    if DaPlBase::at(this as usize).flags_10d8() & 0x100 != 0 {
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call3(
            ActUnkDaPlBaseHipActionAttackFallVtableView::at(vtable).unk_294() as usize,
            t,
            0x8035_459C,
            2,
        );
        return;
    }

    if crate::platform::call1(0x8004_B1C0, t) == 0 {
        // r2-0x7808 = 0.0
        let zero = crate::platform::read_f32(0x8042_B878);
        DBaseActor::at(this as usize).set_forward_speed_target(zero);
        DBaseActor::at(this as usize).set_forward_speed(zero);
        DBaseActor::at(this as usize).speed().set_y(zero);
        DBaseActor::at(this as usize).set_gravity(zero);
        DaPlBase::at(this as usize).set_unk_14a4(3);
        return;
    }

    if DaPlBase::at(this as usize).flags_10d4() & 0x8000 == 0 {
        let rate = crate::platform::guest_fn!(0x8004_B460usize, fn(u32) -> f64);
        if (crate::platform::call1(0x8007_0760, (this + 0x1EC) as u32) as i32) < 2 {
            let value = rate(t);
            // fmuls f0,f0,f1 with f0 = r2-0x77BC (0.5)
            let half = crate::platform::fmuls(f64::from(crate::platform::read_f32(0x8042_B8C4)), value);
            DBaseActor::at(this as usize).set_forward_speed(half);
        } else {
            let value = rate(t);
            DBaseActor::at(this as usize).set_forward_speed(value as f32);
        }
    }
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let _ = crate::platform::call1(ActUnkDaPlBaseHipActionAttackFallVtableView::at(vtable).unk_398() as usize, t);
}

/// Enters the fountain (`Funsui`) state unless `0x8004DD00` refuses; `1` when
/// it did not refuse.
///
/// # Original
/// - Address: `0x8004A210`, 152 B (`blr` at `0x8004A2A4`)
/// - daPlBase_c::setFunsui
///
/// # Confidence
/// high - the state object at `+0x1464` is embedded (vtable at `this + 0x1464`).
///
/// Symbol: `daPlBase_c::setFunsui()`
pub unsafe fn da_pl_base_set_funsui(this: usize) -> u32 {
    let t = this as u32;
    if crate::platform::call1(0x8004_DD00, t) != 0 {
        return 0;
    }
    let machine = this + 0x1464;
    let machine_vtable = ActUnkDaPlBaseSetFunsuiMachine::at(machine).unk_0() as usize;
    let state = crate::platform::call1(
        ActUnkDaPlBaseSetFunsuiMachineVtable::at(machine_vtable).unk_28() as usize,
        machine as u32,
    ) as usize;
    let state_vtable = ActUnkDaPlBaseSetFunsuiState::at(state).unk_0() as usize;
    let same = crate::platform::call2(
        ActUnkDaPlBaseSetFunsuiStateVtable::at(state_vtable).unk_10() as usize,
        state as u32,
        0x8035_455C,
    );
    if same == 0 {
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call3(
            ActUnkDaPlBaseSetFunsuiVtableView::at(vtable).unk_294() as usize,
            t,
            0x8035_455C,
            0,
        );
    }
    1
}

/// Leaves the fountain state with the vertical speed in `f1`; always `1`.
///
/// # Original
/// - Address: `0x8004A350`, 144 B (`blr` at `0x8004A3DC`)
/// - daPlBase_c::releaseFunsui
///
/// # Confidence
/// high - straight-line code; `f1` is kept in `f31` and stored as is.
///
/// Symbol: `daPlBase_c::releaseFunsui(float)`
pub unsafe fn da_pl_base_release_funsui(this: usize, speed: f32) -> u32 {
    let t = this as u32;
    let machine = this + 0x1464;
    let machine_vtable = ActUnkDaPlBaseReleaseFunsuiMachine::at(machine).unk_0() as usize;
    let state = crate::platform::call1(
        ActUnkDaPlBaseReleaseFunsuiMachineVtable::at(machine_vtable).unk_28() as usize,
        machine as u32,
    ) as usize;
    let state_vtable = ActUnkDaPlBaseReleaseFunsuiState::at(state).unk_0() as usize;
    let same = crate::platform::call2(
        ActUnkDaPlBaseReleaseFunsuiStateVtable::at(state_vtable).unk_10() as usize,
        state as u32,
        0x8035_455C,
    );
    if same != 0 {
        DBaseActor::at(this as usize).speed().set_y(speed);
        DaPlBase::at(this as usize).set_unk_14a4(1);
        let _ = crate::platform::call2(0x8005_E3B0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 4);
        let _ = crate::platform::call2(0x8005_6CB0, t, 0x7F);
    }
    1
}

/// Lands the player on a cloud (`r4`) when falling onto its top; `1` if so.
///
/// # Original
/// - Address: `0x8004A6A0`, 232 B (`blr` at `0x8004A784`)
/// - daPlBase_c::setCloudOn
///
/// # Confidence
/// high - the `fcmpo`/`cror 2,1,2` test is `top >= +0xB0` (false on NaN); the
/// slot `+0x3AC` result is taken as the full `f1` double before `fadds`.
///
/// Symbol: `daPlBase_c::setCloudOn(dActor_c*)`
pub unsafe fn da_pl_base_set_cloud_on(this: usize, cloud: usize) -> u32 {
    let t = this as u32;
    if DaPlBase::at(this as usize).flags_10d4() & 1 != 0 {
        return 0;
    }
    if crate::platform::call2(0x8005_6CF0, t, 0x7E) != 0 {
        return 0;
    }
    if crate::platform::call2(0x8005_6CF0, t, 0x33) != 0 {
        return 0;
    }
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let method = ActUnkDaPlBaseSetCloudOnVtableView::at(vtable).unk_3ac() as usize;
    let offset = crate::platform::guest_fn!(method, fn(u32) -> f64);
    let value = offset(t);
    // fadds f1,f2,f1 with f2 = cloud +0xB0
    let top = crate::platform::fadds(f64::from(DBaseActor::at(cloud).pos().y()), value);
    if !(top >= DBaseActor::at(this as usize).pos().y()) {
        return 0;
    }
    // r2-0x7808 = 0.0; `bge` returns 0
    if !(DBaseActor::at(this as usize).speed().y() < crate::platform::read_f32(0x8042_B878)) {
        return 0;
    }
    if DaPlBase::at(this as usize).unk_1008() != 0 {
        return 0;
    }
    DaPlBase::at(this as usize).set_unk_1008(crate::game::layouts::FBase::at(cloud).id());
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let _ = crate::platform::call3(
        ActUnkDaPlBaseSetCloudOnVtableView::at(vtable).unk_294() as usize,
        t,
        0x8035_45DC,
        0,
    );
    1
}

/// The plain demo animation step.
///
/// # Original
/// - Address: `0x8004AB90`, 128 B (`blr` at `0x8004AC0C`)
/// - daPlBase_c::DemoAnmNormal
///
/// # Confidence
/// high - straight-line code with two branches.
///
/// Symbol: `daPlBase_c::DemoAnmNormal()`
pub unsafe fn da_pl_base_demo_anm_normal(this: usize) {
    let t = this as u32;
    if crate::platform::call2(0x8005_6CF0, t, 0x24) != 0 {
        let _ = crate::platform::call3(0x8004_74E0, t, 0, 10);
    } else {
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call1(ActUnkDaPlBaseDemoAnmNormalVtableView::at(vtable).unk_448() as usize, t);
    }
    let holder = DaPlBase::at(this as usize).model_mng() as usize;
    let model = DPyMdlMng::at(holder).model() as usize;
    if crate::platform::call1(0x8016_9020, (model + 0x28) as u32) != 0 {
        let _ = crate::platform::call1(0x8005_1FD0, t);
    }
}

/// The boss-defeated celebration demo animation, stepped by `+0x14A4`.
///
/// # Original
/// - Address: `0x8004AC90`, 256 B (`blr` at `0x8004AD8C`)
/// - daPlBase_c::DemoAnmBossGlad
///
/// # Confidence
/// high - case 0 falls into case 1 as in the listing (and then returns, since
/// it just set `+0x14A8 = 15`).
///
/// Symbol: `daPlBase_c::DemoAnmBossGlad()`
pub unsafe fn da_pl_base_demo_anm_boss_glad(this: usize) {
    let t = this as u32;
    let _ = crate::platform::call3(0x8004_74E0, t, 0, 10);
    let step = DaPlBase::at(this as usize).unk_14a4();
    if step == 0 || step == 1 {
        if step == 0 {
            DaPlBase::at(this as usize).set_unk_14a8(15);
            DaPlBase::at(this as usize).set_unk_14a4(step.wrapping_add(1));
        }
        if DaPlBase::at(this as usize).unk_14a8() != 0 {
            return;
        }
        let _ = crate::platform::call1(0x8005_1CB0, t);
        let step = DaPlBase::at(this as usize).unk_14a4();
        DaPlBase::at(this as usize).set_unk_14a4(step.wrapping_add(1));
    } else if step == 2 {
        let kind = if DaPlBase::at(this as usize).unk_6f0() == 5 { 2 } else { 1 };
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        if crate::platform::call2(ActUnkDaPlBaseDemoAnmBossGladVtableView::at(vtable).unk_284() as usize, t, kind) == 0 {
            return;
        }
        // f1 = [0x80370DCC], f2 = r2-0x7780 (5.0), f3 = r2-0x7808 (0.0)
        plbase_model_slot_5c(
            this,
            0,
            crate::platform::read_f32(0x8037_0DCC),
            crate::platform::read_f32(0x8042_B900),
            crate::platform::read_f32(0x8042_B878),
        );
        let step = DaPlBase::at(this as usize).unk_14a4();
        DaPlBase::at(this as usize).set_unk_14a4(step.wrapping_add(1));
        let _ = crate::platform::call2(0x8005_6CB0, t, 3);
    }
}

/// The boss key pickup demo animation, stepped by `+0x14A4`.
///
/// # Original
/// - Address: `0x8004AF20`, 188 B (`blr` at `0x8004AFD8`)
/// - daPlBase_c::DemoAnmBossKeyGet
///
/// # Confidence
/// high - same shape as `DemoAnmBossGlad`'s first two cases.
///
/// Symbol: `daPlBase_c::DemoAnmBossKeyGet()`
pub unsafe fn da_pl_base_demo_anm_boss_key_get(this: usize) {
    let t = this as u32;
    let _ = crate::platform::call3(0x8004_74E0, t, 0, 10);
    let step = DaPlBase::at(this as usize).unk_14a4();
    if step != 0 && step != 1 {
        return;
    }
    if step == 0 {
        DaPlBase::at(this as usize).set_unk_14a8(15);
        DaPlBase::at(this as usize).set_unk_14a4(step.wrapping_add(1));
    }
    if DaPlBase::at(this as usize).unk_14a8() != 0 {
        return;
    }
    // f1 = [0x803714BC], f2 = [0x803714C0], f3 = r2-0x7808 (0.0)
    plbase_model_slot_5c(
        this,
        0x94,
        crate::platform::read_f32(0x8037_14BC),
        crate::platform::read_f32(0x8037_14C0),
        crate::platform::read_f32(0x8042_B878),
    );
    let _ = crate::platform::call2(0x8005_1D00, t, 1);
    let step = DaPlBase::at(this as usize).unk_14a4();
    DaPlBase::at(this as usize).set_unk_14a4(step.wrapping_add(1));
    let _ = crate::platform::call2(0x8005_6CB0, t, 3);
}

/// Steps the "enter a pipe" demo (`+0x1458` is the phase); `dir` is `r4`.
///
/// # Original
/// - Address: `0x8004EA80`, 852 B (`blr` at `0x8004EDD0`)
/// - daPlBase_c::executeDemoInDokan
///
/// # Confidence
/// high - phase 1 falls into phase 2 as in the listing; the `fctiwz` of
/// r2-0x7730 (2048.0) is truncated and `extsh`ed like the original; the
/// direction test is `((dir + 254) & 0xFF) <= 1` (unsigned).
///
/// Symbol: `daPlBase_c::executeDemoInDokan(unsigned char)`
pub unsafe fn da_pl_base_execute_demo_in_dokan(this: usize, dir: u32) {
    let t = this as u32;
    let phase = DaPlBase::at(this as usize).unk_1458();
    if phase == 0 {
        // r13-0x5240 -> 0x8042A440
        let object = crate::platform::read_u32(0x8042_A440) as usize;
        let object_vtable = ActUnkDaPlBaseExecuteDemoInDokanObject::at(object).unk_0() as usize;
        let answer = crate::platform::call1(
            ActUnkDaPlBaseExecuteDemoInDokanObjectVtable::at(object_vtable).unk_10() as usize,
            object as u32,
        );
        if answer != 1 {
            return;
        }
        // r13-0x59EC -> 0x80429C94; the player number is `extsb`ed.
        let index = (DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32;
        if crate::platform::call2(0x8005_D090, crate::platform::read_u32(0x8042_9C94), index) == 0 {
            return;
        }
        let _ = crate::platform::call2(0x8005_6CB0, t, 0xBB);
        DaPlBase::at(this as usize).set_unk_1458(1);
        DaPlBase::at(this as usize).set_unk_145c(40);
        let probe = crate::platform::guest_fn!(0x8007_5270usize, fn(u32, u32, f32, f32) -> u32);
        let found = probe(
            u32::from(DActor::at(this as usize).layer()),
            0,
            DaPlBase::at(this as usize).unk_3fc(),
            DaPlBase::at(this as usize).unk_400(),
        );
        if found != 0 {
            let flags = DaPlBase::at(this as usize).flags_10d4();
            DaPlBase::at(this as usize).set_flags_10d4(flags | 0x4000);
        }
        if DaPlBase::at(this as usize).flags_10d4() & 0x4000 == 0 {
            let _ = crate::platform::call3(0x8005_7E70, t, 0xC4, 0);
            return;
        }

        let machine = this + 0x1418;
        let machine_vtable = ActUnkDaPlBaseExecuteDemoInDokanMachine::at(machine).unk_0() as usize;
        let state = crate::platform::call1(
            ActUnkDaPlBaseExecuteDemoInDokanMachineVtable::at(machine_vtable).unk_28() as usize,
            machine as u32,
        ) as usize;
        let state_vtable = ActUnkDaPlBaseExecuteDemoInDokanState::at(state).unk_0() as usize;
        let mut matched = crate::platform::call2(
            ActUnkDaPlBaseExecuteDemoInDokanStateVtable::at(state_vtable).unk_10() as usize,
            state as u32,
            0x8035_48EC,
        ) != 0;
        if !matched {
            let machine_vtable = ActUnkDaPlBaseExecuteDemoInDokanMachine::at(machine).unk_0() as usize;
            let state = crate::platform::call1(
                ActUnkDaPlBaseExecuteDemoInDokanMachineVtable::at(machine_vtable).unk_28() as usize,
                machine as u32,
            ) as usize;
            let state_vtable = ActUnkDaPlBaseExecuteDemoInDokanState::at(state).unk_0() as usize;
            matched = crate::platform::call2(
                ActUnkDaPlBaseExecuteDemoInDokanStateVtable::at(state_vtable).unk_10() as usize,
                state as u32,
                0x8035_48AC,
            ) != 0;
        }
        if matched {
            // f1 = [0x803713FC], f2 = [0x80371400], f3 = r2-0x7808 (0.0)
            plbase_model_slot_5c(
                this,
                0x84,
                crate::platform::read_f32(0x8037_13FC),
                crate::platform::read_f32(0x8037_1400),
                crate::platform::read_f32(0x8042_B878),
            );
            if DaPlBase::at(this as usize).unk_1454() != 1 {
                let lift = crate::platform::guest_fn!(0x8004_E920usize, fn(u32, f32) -> f64);
                let y = lift(t, DBaseActor::at(this as usize).pos().y()) as f32;
                DBaseActor::at(this as usize).pos().set_y(y);
                DaPlBase::at(this as usize).set_unk_400(y);
            }
        }
        let _ = crate::platform::call3(0x8005_7E70, t, 0x141, 0);
    } else if phase == 1 || phase == 2 {
        if phase == 1 && DaPlBase::at(this as usize).unk_145c() == 0 {
            let _ = crate::platform::call1(0x8005_D0D0, crate::platform::read_u32(0x8042_9C94));
            DaPlBase::at(this as usize).set_unk_1458(2);
        }
        let _ = crate::platform::call2(0x8005_6C70, t, 0x79);
        if crate::platform::call2(0x8005_6CF0, t, 0x2A) != 0 && (dir.wrapping_add(254) & 0xFF) <= 1 {
            let d = crate::platform::fsubs(
                f64::from(DBaseActor::at(this as usize).pos().x()),
                f64::from(DaPlBase::at(this as usize).unk_3fc()),
            );
            let d = f32::from_bits(d.to_bits() & 0x7FFF_FFFF);
            // r2-0x7728 = 20.0; `cror 2,0,2` = less or equal
            if d <= crate::platform::read_f32(0x8042_B958) {
                let _ = crate::platform::call2(0x8005_6CB0, t, 0x2A);
            }
        }
        if crate::platform::call2(0x8005_6CF0, t, 0x5E) != 0 {
            let d = crate::platform::fsubs(
                f64::from(DBaseActor::at(this as usize).pos().x()),
                f64::from(DaPlBase::at(this as usize).unk_3fc()),
            );
            let d = f32::from_bits(d.to_bits() & 0x7FFF_FFFF);
            if d <= crate::platform::read_f32(0x8042_B958) {
                let _ = crate::platform::call2(0x8005_6CB0, t, 0x5E);
            }
        }
        // f1 = r2-0x7774 (0.75), f2 = r2-0x7808 (0.0)
        let move_x = crate::platform::guest_fn!(0x8004_F1C0usize, fn(u32, f32, f32) -> u32);
        if move_x(t, crate::platform::read_f32(0x8042_B90C), crate::platform::read_f32(0x8042_B878)) == 0 {
            return;
        }
        let move_y = crate::platform::guest_fn!(0x8004_F240usize, fn(u32, f32, f32) -> u32);
        if move_y(t, crate::platform::read_f32(0x8042_B90C), crate::platform::read_f32(0x8042_B878)) == 0 {
            return;
        }
        if DaPlBase::at(this as usize).unk_1458() == 1 {
            let _ = crate::platform::call1(0x8005_D0D0, crate::platform::read_u32(0x8042_9C94));
        }
        DaPlBase::at(this as usize).set_unk_1458(3);
    } else if phase == 3 {
        // r4 = 0: no out-parameter.
        if crate::platform::call2(0x8005_E7A0, (this + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 0) == 0 {
            let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
            let angle = crate::platform::call2(
                ActUnkDaPlBaseExecuteDemoInDokanVtableView::at(vtable).unk_444() as usize,
                t,
                u32::from(DActor::at(this as usize).facing()),
            );
            let target = angle as i16 as i32 as u32;
            // fctiwz of r2-0x7730 (2048.0), then `extsh`
            let step = (crate::platform::read_f32(0x8042_B950) as i32) as i16 as i32 as u32;
            if crate::platform::call3(0x8015_F340, (this + 0x102) as u32, target, step) == 0 {
                return;
            }
        }
        let _ = crate::platform::call1(0x8004_E1A0, t);
        if DaPlBase::at(this as usize).flags_10d4() & 0x4000 != 0 {
            let flags = DaPlBase::at(this as usize).unk_10dc();
            DaPlBase::at(this as usize).set_unk_10dc(flags | 0x4000);
        }
    }
}

/// Sets up entering a vertical pipe; `kind` (`r4`) is `1` for one direction.
///
/// # Original
/// - Address: `0x8004EDE0`, 492 B (`blr` at `0x8004EFC8`)
/// - daPlBase_c::initDemoInDokanUD
///
/// # Confidence
/// high - the slot `+0x5C` call also gets `r5 = 0x80370DA0` and
/// `r6 = *(this + 0xDE8)` as the original leaves them; the Yoshi tables are
/// `0x802EEB20`/`0x802EEB30` indexed by the rider's `+0x14D4` word.
///
/// Symbol: `daPlBase_c::initDemoInDokanUD(unsigned char)`
pub unsafe fn da_pl_base_init_demo_in_dokan_ud(this: usize, kind: u32) {
    let t = this as u32;
    let holder = DaPlBase::at(this as usize).model_mng() as usize;
    let model = DPyMdlMng::at(holder).model() as usize;
    let model_vtable = ActUnkDaPlBaseInitDemoInDokanUdModel::at(model).unk_0() as usize;
    let method = ActUnkDaPlBaseInitDemoInDokanUdModelVtable::at(model_vtable).unk_5c() as usize;
    let anm = crate::platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32));
    // f1 = [0x80370DCC], f2 = [0x80370DD0], f3 = r2-0x7808 (0.0)
    anm(
        model as u32,
        0,
        0x8037_0DA0,
        holder as u32,
        crate::platform::read_f32(0x8037_0DCC),
        crate::platform::read_f32(0x8037_0DD0),
        crate::platform::read_f32(0x8042_B878),
    );

    let x = DBaseActor::at(this as usize).pos().x();
    let y = DBaseActor::at(this as usize).pos().y();
    let z = DBaseActor::at(this as usize).pos().z();
    DaPlBase::at(this as usize).set_unk_3fc(x);
    DaPlBase::at(this as usize).set_unk_400(y);
    DaPlBase::at(this as usize).set_unk_404(z);

    if kind == 1 {
        // r2-0x7804 = 16.0, r2-0x7724 = 32.0
        let lift = if DaPlBase::at(this as usize).unk_1454() == 2 {
            crate::platform::read_f32(0x8042_B87C)
        } else {
            crate::platform::read_f32(0x8042_B95C)
        };
        let target = crate::platform::fadds(
            f64::from(lift),
            f64::from(DBaseActor::at(this as usize).pos().y()),
        );
        DaPlBase::at(this as usize).set_unk_400(target);
        // r2-0x7804 = 16.0, r2-0x7748 = 8.0
        let drop = if DActor::at(this as usize).kind() == 2 {
            crate::platform::read_f32(0x8042_B87C)
        } else {
            crate::platform::read_f32(0x8042_B938)
        };
        let y = crate::platform::fsubs(
            f64::from(DBaseActor::at(this as usize).pos().y()),
            f64::from(drop),
        );
        DBaseActor::at(this as usize).pos().set_y(y);
    } else {
        let _ = crate::platform::call2(0x8005_6C70, t, 0x2A);
        let depth;
        if DActor::at(this as usize).kind() == 2 {
            // r2-0x7720 = 30.0
            let mut value = crate::platform::read_f32(0x8042_B960);
            let rider = crate::platform::call1(0x8014_E9B0, t) as usize;
            if rider != 0 {
                let mode = DaPlBase::at(rider).powerup();
                let index = DaPlBase::at(rider).unk_14d4();
                if mode == 0 {
                    value = crate::platform::read_f32(0x802E_EB20u32.wrapping_add(index << 2) as usize);
                } else if mode == 3 {
                    value = crate::platform::read_f32(0x8042_B960);
                } else {
                    value = crate::platform::read_f32(0x802E_EB30u32.wrapping_add(index << 2) as usize);
                }
            }
            depth = value;
        } else {
            let mode = DaPlBase::at(this as usize).powerup();
            depth = if mode == 0 {
                // r2-0x7728 = 20.0
                crate::platform::read_f32(0x8042_B958)
            } else if mode == 3 {
                // r2-0x771C = 12.0
                crate::platform::read_f32(0x8042_B964)
            } else if mode == 4 {
                // fadds f31,f0,f1 with f0 = r2-0x7748 (8.0)
                crate::platform::fadds(
                    f64::from(crate::platform::read_f32(0x8042_B938)),
                    f64::from(DaPlBase::at(this as usize).unk_1030()),
                )
            } else {
                DaPlBase::at(this as usize).unk_1030()
            };
        }
        let y = DBaseActor::at(this as usize).pos().y();
        let target = crate::platform::fadds(f64::from(-depth), f64::from(y));
        // r2-0x7718 = 2.0
        let raised = crate::platform::fadds(f64::from(y), f64::from(crate::platform::read_f32(0x8042_B968)));
        DaPlBase::at(this as usize).set_unk_400(target);
        DBaseActor::at(this as usize).pos().set_y(raised);
    }

    if DActor::at(this as usize).kind() == 2 {
        DBaseActor::at(this as usize).angle().set_y((0) as i16);
    }
    let _ = crate::platform::call1(0x8004_E980, t);
}

/// Sets up entering a horizontal pipe; `dir` (`r4`) is `3` for one side.
///
/// # Original
/// - Address: `0x8004EFD0`, 300 B (`blr` at `0x8004F0F8`)
/// - daPlBase_c::initDemoInDokanLR
///
/// # Confidence
/// high - the slot `+0x5C` call also gets `r5 = 0x80370DA0` and
/// `r6 = *(this + 0xDE8)`; `0x802EEB40` is indexed by the `+0x1454` word.
///
/// Symbol: `daPlBase_c::initDemoInDokanLR(unsigned char)`
pub unsafe fn da_pl_base_init_demo_in_dokan_lr(this: usize, dir: u32) {
    let t = this as u32;
    let holder = DaPlBase::at(this as usize).model_mng() as usize;
    let model = DPyMdlMng::at(holder).model() as usize;
    let model_vtable = ActUnkDaPlBaseInitDemoInDokanLrModel::at(model).unk_0() as usize;
    let method = ActUnkDaPlBaseInitDemoInDokanLrModelVtable::at(model_vtable).unk_5c() as usize;
    let anm = crate::platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32));
    // f1 = [0x803713F0], f2 = [0x803713F4], f3 = r2-0x7808 (0.0)
    anm(
        model as u32,
        0x83,
        0x8037_0DA0,
        holder as u32,
        crate::platform::read_f32(0x8037_13F0),
        crate::platform::read_f32(0x8037_13F4),
        crate::platform::read_f32(0x8042_B878),
    );
    let _ = crate::platform::call2(0x8005_6C70, t, 0x2A);

    // r2-0x7748 = 8.0
    let x = if dir == 3 {
        crate::platform::fadds(
            f64::from(DBaseActor::at(this as usize).pos().x()),
            f64::from(crate::platform::read_f32(0x8042_B938)),
        )
    } else {
        crate::platform::fsubs(
            f64::from(DBaseActor::at(this as usize).pos().x()),
            f64::from(crate::platform::read_f32(0x8042_B938)),
        )
    };
    DBaseActor::at(this as usize).pos().set_x(x);

    let mut depth = if DActor::at(this as usize).kind() == 2 {
        // r2-0x7724 = 32.0
        crate::platform::read_f32(0x8042_B95C)
    } else {
        let index = DaPlBase::at(this as usize).unk_1454();
        crate::platform::read_f32(0x802E_EB40u32.wrapping_add(index << 2) as usize)
    };
    if dir == 3 {
        depth = -depth;
    }
    let target = crate::platform::fadds(f64::from(DBaseActor::at(this as usize).pos().x()), f64::from(depth));
    let z = DBaseActor::at(this as usize).pos().z();
    let y = DBaseActor::at(this as usize).pos().y();
    DaPlBase::at(this as usize).set_unk_400(y);
    DaPlBase::at(this as usize).set_unk_3fc(target);
    DaPlBase::at(this as usize).set_unk_404(z);

    DActor::at(this as usize).set_facing(if dir == 3 { 1 } else { 0 });
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let angle = crate::platform::call2(
        ActUnkDaPlBaseInitDemoInDokanLrVtableView::at(vtable).unk_444() as usize,
        t,
        u32::from(DActor::at(this as usize).facing()),
    );
    DBaseActor::at(this as usize).angle().set_y((angle as u16) as i16);
    let _ = crate::platform::call1(0x8004_E980, t);
}

/// Steps the "leave a vertical pipe" demo (`+0x1458` is the phase).
///
/// # Original
/// - Address: `0x8004F860`, 516 B (`blr` at `0x8004FA60`)
/// - daPlBase_c::executeDemoOutDokanUD
///
/// # Confidence
/// high - state ids are `0x80354210 + 0x4C`, `+0x85C`, `+0x8DC` as the
/// listing builds them from `r31`.
///
/// Symbol: `daPlBase_c::executeDemoOutDokanUD()`
pub unsafe fn da_pl_base_execute_demo_out_dokan_ud(this: usize) {
    let t = this as u32;
    let phase = DaPlBase::at(this as usize).unk_1458();
    if phase == 0 {
        let mut turned = 0u32;
        if DActor::at(this as usize).kind() == 2 {
            // fctiwz of r2-0x7730 (2048.0), then `extsh`
            let step = (crate::platform::read_f32(0x8042_B950) as i32) as i16 as i32 as u32;
            if crate::platform::call3(0x8015_F340, (this + 0x102) as u32, 0, step) != 0 {
                turned = 1;
            }
        } else {
            let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
            let angle = crate::platform::call2(
                ActUnkDaPlBaseExecuteDemoOutDokanUdVtableView::at(vtable).unk_444() as usize,
                t,
                u32::from(DActor::at(this as usize).facing()),
            );
            let target = angle as i16 as i32 as u32;
            if crate::platform::call3(0x8015_F340, (this + 0x102) as u32, target, 0x2000) != 0 {
                turned = 1;
            }
        }
        // f1 = r2-0x780C (1.0), f2 = +0x428
        let move_x = crate::platform::guest_fn!(0x8004_F1C0usize, fn(u32, f32, f32) -> u32);
        if move_x(t, crate::platform::read_f32(0x8042_B874), DaPlBase::at(this as usize).unk_428()) == 0 {
            return;
        }
        if turned as i32 != 1 {
            return;
        }
        DaPlBase::at(this as usize).set_unk_1458(1);
        DaPlBase::at(this as usize).set_unk_145c(10);
    } else if phase == 1 {
        // f1 = r2-0x7774 (0.75), f2 = +0x424
        let move_y = crate::platform::guest_fn!(0x8004_F240usize, fn(u32, f32, f32) -> u32);
        if move_y(t, crate::platform::read_f32(0x8042_B90C), DaPlBase::at(this as usize).unk_424()) == 0 {
            return;
        }
        let _ = crate::platform::call2(0x8005_6C70, t, 0x5E);
        let next = DaPlBase::at(this as usize).unk_414();
        if next == 2 {
            let _ = crate::platform::call3(0x8004_E290, t, 0x8035_4AEC, 0);
        } else if next == 3 {
            let _ = crate::platform::call2(0x8005_6C70, t, 0xBB);
            let side = DaPlBase::at(this as usize).unk_418();
            DActor::at(this as usize).set_layer(0);
            // r2-0x7704 = 80.0
            let target = if side == 0 {
                crate::platform::fadds(
                    f64::from(crate::platform::read_f32(0x8042_B97C)),
                    f64::from(DBaseActor::at(this as usize).pos().y()),
                )
            } else {
                crate::platform::fsubs(
                    f64::from(DBaseActor::at(this as usize).pos().y()),
                    f64::from(crate::platform::read_f32(0x8042_B97C)),
                )
            };
            DaPlBase::at(this as usize).set_unk_400(target);
            DaPlBase::at(this as usize).set_unk_1458(2);
        } else {
            let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
            let _ = crate::platform::call2(ActUnkDaPlBaseExecuteDemoOutDokanUdVtableView::at(vtable).unk_124() as usize, t, 1);
            DaPlBase::at(this as usize).set_unk_1458(3);
        }
    } else if phase == 2 {
        // f1 = +0x400, f2 = r2-0x780C (1.0)
        let chase = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
        if chase(
            (this + 0xB0) as u32,
            DaPlBase::at(this as usize).unk_400(),
            crate::platform::read_f32(0x8042_B874),
        ) == 0
        {
            return;
        }
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call3(
            ActUnkDaPlBaseExecuteDemoOutDokanUdVtableView::at(vtable).unk_294() as usize,
            t,
            0x8035_425C,
            0,
        );
        let _ = crate::platform::call3(0x8004_E290, t, 0x8035_4A6C, 1);
    }
}

/// Sets up leaving a horizontal pipe; `dir` (`r4`, its low byte stored at
/// `+0x418`) is `3` for one side.
///
/// # Original
/// - Address: `0x8004FA70`, 312 B (`blr` at `0x8004FBA4`)
/// - daPlBase_c::initDemoOutDokanLR
///
/// # Confidence
/// high - the `dir == 3` test is the full `r4` word (`cmplwi r31,3`); `r6` is
/// not set before these slot `+0x5C` calls, so only `r5` is passed on.
///
/// Symbol: `daPlBase_c::initDemoOutDokanLR(unsigned char)`
pub unsafe fn da_pl_base_init_demo_out_dokan_lr(this: usize, dir: u32) {
    let t = this as u32;
    DaPlBase::at(this as usize).set_unk_418(dir as u8);
    if crate::platform::call2(0x8005_6CF0, t, 0x3A) != 0 {
        // f1 = [0x803713FC], f2 = [0x80371400], f3 = r2-0x7808 (0.0)
        plbase_model_slot_5c(
            this,
            0x84,
            crate::platform::read_f32(0x8037_13FC),
            crate::platform::read_f32(0x8037_1400),
            crate::platform::read_f32(0x8042_B878),
        );
    } else {
        // f1 = [0x803713E4], f2 = [0x803713E8], f3 = r2-0x7808 (0.0)
        plbase_model_slot_5c(
            this,
            0x82,
            crate::platform::read_f32(0x8037_13E4),
            crate::platform::read_f32(0x8037_13E8),
            crate::platform::read_f32(0x8042_B878),
        );
    }
    let _ = crate::platform::call2(0x8005_6C70, t, 0x2A);
    // r13-0x59E0 -> 0x80429CA0
    if DaPlBase::at(this as usize).unk_414() == 1 && crate::platform::read_u32(0x8042_9CA0) == 1 {
        let _ = crate::platform::call1(0x8004_E050, t);
    }
    if crate::platform::call2(0x8005_6CF0, t, 0x3A) != 0 || DActor::at(this as usize).kind() == 2 {
        // r2-0x7748 = 8.0
        let x = if dir == 3 {
            crate::platform::fadds(
                f64::from(DaPlBase::at(this as usize).unk_3fc()),
                f64::from(crate::platform::read_f32(0x8042_B938)),
            )
        } else {
            crate::platform::fsubs(
                f64::from(DaPlBase::at(this as usize).unk_3fc()),
                f64::from(crate::platform::read_f32(0x8042_B938)),
            )
        };
        DaPlBase::at(this as usize).set_unk_3fc(x);
    }
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let _ = crate::platform::call1(ActUnkDaPlBaseInitDemoOutDokanLrVtableView::at(vtable).unk_280() as usize, t);
}

/// Steps the "leave a horizontal pipe" demo (`+0x1458` is the phase).
///
/// # Original
/// - Address: `0x8004FBB0`, 696 B (`blr` at `0x8004FE64`)
/// - daPlBase_c::executeDemoOutDokanLR
///
/// # Confidence
/// high - the `0x8004E920` result is taken as the full `f1` before `fsubs`;
/// the `r2-0x7840` sign table is indexed by the `+0x348` byte.
///
/// Symbol: `daPlBase_c::executeDemoOutDokanLR()`
pub unsafe fn da_pl_base_execute_demo_out_dokan_lr(this: usize) {
    let t = this as u32;
    let holder = DaPlBase::at(this as usize).model_mng() as usize;
    let model = DPyMdlMng::at(holder).model() as usize;
    if crate::platform::call1(0x8016_9020, (model + 0x28) as u32) != 0 {
        // f1 = [0x803713F0], f2 = [0x803713F4], f3 = r2-0x7808 (0.0)
        plbase_model_slot_5c(
            this,
            0x83,
            crate::platform::read_f32(0x8037_13F0),
            crate::platform::read_f32(0x8037_13F4),
            crate::platform::read_f32(0x8042_B878),
        );
    }

    let phase = DaPlBase::at(this as usize).unk_1458();
    let chase = crate::platform::guest_fn!(0x8015_F470usize, fn(u32, f32, f32) -> u32);
    if phase == 0 {
        let mut moved = 0u32;
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let angle = crate::platform::call2(
            ActUnkDaPlBaseExecuteDemoOutDokanLrVtableView::at(vtable).unk_444() as usize,
            t,
            u32::from(DActor::at(this as usize).facing()),
        );
        if crate::platform::call3(0x8004_74E0, t, angle as i16 as i32 as u32, 10) == 0 {
            // r2-0x7808 = 0.0
            let mut step = crate::platform::read_f32(0x8042_B878);
            if crate::platform::call2(0x8005_6CF0, t, 0x3A) != 0 {
                let lift = crate::platform::guest_fn!(0x8004_E920usize, fn(u32, f32) -> f64);
                let top = lift(t, DaPlBase::at(this as usize).unk_400());
                step = crate::platform::fsubs(top, f64::from(DaPlBase::at(this as usize).unk_400()));
            }
            // f1 = r2-0x7774 (0.75), f2 = step
            let move_y = crate::platform::guest_fn!(0x8004_F240usize, fn(u32, f32, f32) -> u32);
            if move_y(t, crate::platform::read_f32(0x8042_B90C), step) != 0 {
                moved = 1;
            }
        }
        if moved == 0 {
            return;
        }
        // f1 = r2-0x7774 (0.75), f2 = r2-0x7808 (0.0)
        let move_x = crate::platform::guest_fn!(0x8004_F1C0usize, fn(u32, f32, f32) -> u32);
        if move_x(t, crate::platform::read_f32(0x8042_B90C), crate::platform::read_f32(0x8042_B878)) == 0 {
            return;
        }
        let _ = crate::platform::call2(0x8005_6C70, t, 0x5E);
        let next = DaPlBase::at(this as usize).unk_414();
        if next == 2 {
            let _ = crate::platform::call3(0x8004_E290, t, 0x8035_4AEC, 0);
        } else if next == 3 {
            let _ = crate::platform::call2(0x8005_6C70, t, 0xBB);
            let side = u32::from(DActor::at(this as usize).facing());
            // r2-0x7840 sign table; fmuls f1,f2,f1 with f2 = r2-0x7700 (48.0)
            let sign = crate::platform::read_f32(0x8042_B840u32.wrapping_add(side << 2) as usize);
            let x = DBaseActor::at(this as usize).pos().x();
            let offset = crate::platform::fmuls(f64::from(crate::platform::read_f32(0x8042_B980)), f64::from(sign));
            DActor::at(this as usize).set_layer(0);
            DaPlBase::at(this as usize).set_unk_1458(1);
            DaPlBase::at(this as usize).set_unk_3fc(crate::platform::fadds(f64::from(x), f64::from(offset)));
        } else {
            let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
            let _ = crate::platform::call2(ActUnkDaPlBaseExecuteDemoOutDokanLrVtableView::at(vtable).unk_124() as usize, t, 1);
        }
    } else if phase == 1 {
        // f1 = +0x3FC, f2 = r2-0x780C (1.0)
        if chase(
            (this + 0xAC) as u32,
            DaPlBase::at(this as usize).unk_3fc(),
            crate::platform::read_f32(0x8042_B874),
        ) == 0
        {
            return;
        }
        let y = DaPlBase::at(this as usize).unk_400();
        DaPlBase::at(this as usize).set_unk_1458(2);
        // r2-0x7804 = 16.0
        let target = crate::platform::fsubs(f64::from(y), f64::from(crate::platform::read_f32(0x8042_B87C)));
        DaPlBase::at(this as usize).set_unk_400(target);
    } else if phase == 2 {
        // f1 = +0x400, f2 = r2-0x780C (1.0)
        if chase(
            (this + 0xB0) as u32,
            DaPlBase::at(this as usize).unk_400(),
            crate::platform::read_f32(0x8042_B874),
        ) == 0
        {
            return;
        }
        let side = u32::from(DActor::at(this as usize).facing());
        DaPlBase::at(this as usize).set_unk_1458(3);
        // r2-0x7840 sign table; fmuls f1,f2,f1 with f2 = r2-0x7724 (32.0)
        let sign = crate::platform::read_f32(0x8042_B840u32.wrapping_add(side << 2) as usize);
        let x = DBaseActor::at(this as usize).pos().x();
        let offset = crate::platform::fmuls(f64::from(crate::platform::read_f32(0x8042_B95C)), f64::from(sign));
        DaPlBase::at(this as usize).set_unk_3fc(crate::platform::fadds(f64::from(x), f64::from(offset)));
    } else if phase == 3 {
        // f1 = +0x3FC, f2 = r2-0x780C (1.0)
        if chase(
            (this + 0xAC) as u32,
            DaPlBase::at(this as usize).unk_3fc(),
            crate::platform::read_f32(0x8042_B874),
        ) == 0
        {
            return;
        }
        let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
        let _ = crate::platform::call3(
            ActUnkDaPlBaseExecuteDemoOutDokanLrVtableView::at(vtable).unk_294() as usize,
            t,
            0x8035_425C,
            0,
        );
        let _ = crate::platform::call3(0x8004_E290, t, 0x8035_4A6C, 1);
    }
}

/// Starts leaving through an object's pipe: stores the object (`r4`) and the
/// position (`r5`), then tail-calls `setDemoOutDokanAction(r6, 4)`.
///
/// # Original
/// - Address: `0x80050D40`, 56 B (tail `b 0x8004F480` at `0x80050D74`)
/// - daPlBase_c::setObjDokanIn
///
/// # Confidence
/// high - the tail call gets every register the original leaves: `r3 = this`,
/// `r4 = r6`, `r5 = 4`, `r6 = *(obj + 0xBC)`, `r7 = obj`, `f1 = pos[1]`,
/// `f2 = +0xB4`; its `r3` is returned.
///
/// Symbol: `daPlBase_c::setObjDokanIn(dBg_ctr_c*, mVec3_c&, int)`
pub unsafe fn da_pl_base_set_obj_dokan_in(this: usize, obj: usize, pos: usize, arg: u32) -> u32 {
    DaPlBase::at(this).set_unk_41c(obj as u32);
    let z = DBaseActor::at(this as usize).pos().z();
    let y = MVec3::at(pos).y();
    let x = MVec3::at(pos).x();
    DaPlBase::at(this as usize).set_unk_3fc(x);
    DaPlBase::at(this as usize).set_unk_400(y);
    DaPlBase::at(this as usize).set_unk_404(z);
    let angle_ptr = DBgCtr::at(obj).angle_ptr();
    // lha / sth: the halfword is copied as is
    let angle = ActUnkDaPlBaseSetObjDokanInAnglePtr::at(angle_ptr as usize).unk_0();
    DaPlBase::at(this).set_unk_410(angle);
    let action = crate::platform::guest_fn!(0x8004_F480usize, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    action(this as u32, arg, 4, angle_ptr, obj as u32, y, z)
}

/// Clears the goal demo's status flags.
///
/// # Original
/// - Address: `0x80051370`, 144 B (`blr` at `0x800513FC`)
/// - daPlBase_c::finalizeDemoGoalBase
///
/// # Confidence
/// high - nine `offStatus` calls in this order.
///
/// Symbol: `daPlBase_c::finalizeDemoGoalBase()`
pub unsafe fn da_pl_base_finalize_demo_goal_base(this: usize) {
    let t = this as u32;
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x65);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x66);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x68);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x69);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x6A);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x6C);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x6D);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x6E);
    let _ = crate::platform::call2(0x8005_6CB0, t, 0x7E);
}

/// Looks up the player that hip-attacked this one: `searchBaseByID(+0x1010)`.
///
/// # Original
/// - Address: `0x80054220`, 8 B (tail `b 0x80162D00`)
/// - daPlBase_c::getHipAttackDamagePlayer
///
/// # Confidence
/// high - two instructions; the callee is static and reads only `r3`.
///
/// Symbol: `daPlBase_c::getHipAttackDamagePlayer()`
pub unsafe fn da_pl_base_get_hip_attack_damage_player(this: usize) -> u32 {
    crate::platform::call1(0x8016_2D00, DaPlBase::at(this as usize).unk_1010())
}

/// Stores `r4` at `+0x240` and `r5` at `+0x1124`.
///
/// # Original
/// - Address: `0x800542C0`, 12 B (`blr` at `0x800542C8`)
/// - daPlBase_c::setNoHitObjBg
///
/// # Confidence
/// high - two stores.
///
/// Symbol: `daPlBase_c::setNoHitObjBg(dActor_c*, int)`
pub unsafe fn da_pl_base_set_no_hit_obj_bg(this: usize, a: u32, b: u32) {
    DActor::at(this as usize).bc().set_unk_54(a);
    DaPlBase::at(this as usize).set_unk_1124((b) as i32);
}

/// `1` when one of the press slots enabled in the `+0x3B4` mask (bits 1..12)
/// holds the word at `*r4`.
///
/// # Original
/// - Address: `0x800563C0`, 296 B (`blr` at `0x800564E4`)
/// - daPlBase_c::isBgPress
///
/// # Confidence
/// high - the loop is unrolled six times and runs twice (`ctr = 2`): bit `i`
/// selects the word at `this + 0x3B8 + 4 * i`, and `*r4` is re-read each time.
///
/// Symbol: `daPlBase_c::isBgPress(dActor_c*)`
pub unsafe fn da_pl_base_is_bg_press(this: usize, other: usize) -> u32 {
    let mask = DaPlBase::at(this as usize).unk_3b4();
    if mask == 0 {
        return 0;
    }
    let mut bit = 1u32;
    while bit <= 12 {
        if mask & (1u32 << bit) != 0 {
            let slot = ActUnkDaPlBaseIsBgPressThisArr::at(this).arr_3b8_x4(bit as usize);
            if slot == crate::game::layouts::FBase::at(other).id() {
                return 1;
            }
        }
        bit += 1;
    }
    0
}

/// Plays the "item complete" voice: tail call of slot `+0x434` with `(0x38, 0)`.
///
/// # Original
/// - Address: `0x80058170`, 24 B (`bctr` at `0x80058184`)
/// - daPlBase_c::setItemCompleteVoice
///
/// # Confidence
/// high - a single virtual tail call through the actor vtable at `+0x60`.
///
/// Symbol: `daPlBase_c::setItemCompleteVoice()`
pub unsafe fn da_pl_base_set_item_complete_voice(this: usize) {
    let vtable = crate::platform::read_u32(this + crate::game::layouts::DaPlBase::OFFSET_VPTR) as usize;
    let _ = crate::platform::call3(ActUnkDaPlBaseSetItemCompleteVoiceVtableView::at(vtable).unk_434() as usize, this as u32, 0x38, 0);
}

/// Sets status `0x60` on every active player and starts the enemy stage-clear
/// demo on player `r4`.
///
/// # Original
/// - Address: `0x8005D6B0`, 148 B (`blr` at `0x8005D740`)
/// - daPyDemoMng_c::setEnemyStageClearDemo
///
/// # Confidence
/// high - `this` is never read; the active mask is the byte at
/// `r13-0x59D8` (`0x80429CA8`) and `r4 == index` is a word compare.
///
/// Symbol: `daPyDemoMng_c::setEnemyStageClearDemo(int)`
pub unsafe fn da_py_demo_mng_set_enemy_stage_clear_demo(this: usize, player: u32) {
    let _ = this;
    let mut index = 0u32;
    loop {
        let mask = u32::from(crate::platform::read_u8(0x8042_9CA8));
        if mask & (1u32 << (index & 0xFF)) != 0 {
            let actor = crate::platform::call1(0x8005_FB90, index);
            if actor != 0 {
                let _ = crate::platform::call2(0x8005_6C70, actor, 0x60);
                if player == index {
                    let _ = crate::platform::call1(0x8005_33E0, actor);
                }
            }
        }
        index += 1;
        if (index as i32) >= 4 {
            break;
        }
    }
}
