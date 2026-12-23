//! `dEnFumiProc_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800A2B20
// ---------------------------------------------------------------------------

/// Gates [`d_en_fumi_check_operate`] on one `+0x1524` word of the actor's owner record.
///
/// The owner is reached as `*(*(actor + 8) + 4)`; its `+0x1524` word must be
/// non-zero before the predicate is asked. The three incoming registers are
/// forwarded unchanged: `r3` (the `context` of [`d_en_fumi_check_operate`]), `r4` (the
/// actor) and `r5` (the mode), which Ghidra dropped from its prototype.
///
/// # Original
/// - Ghidra: `FUN_800a2b20` at `0x800A2B20` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a2b20_FUN_800a2b20.c`
/// - observed: `*(int *)(*(int *)(*(int *)(param_2 + 8) + 4) + 0x1524) != 0`
///   and the `FUN_800a2870()` call made with `r3`/`r4`/`r5` still live.
/// - extent: the `blr` sits at `0x800A2B6C` (76 bytes) with four bytes of
///   padding before `0x800A2B70`.
///
/// # Arguments
/// - `context`: forwarded to [`d_en_fumi_check_operate`].
/// - `actor`: actor whose owner record is tested; also forwarded.
/// - `mode`: forwarded to [`d_en_fumi_check_operate`].
///
/// # Returns
/// `1` when the owner word is set and the predicate answers non-zero, else `0`.
///
/// # Side effects
/// Whatever [`d_en_fumi_check_operate`] does.
///
/// # Safety
/// `actor`, `*(actor + 8)` and `*(*(actor + 8) + 4)` must be readable, and
/// whatever [`d_en_fumi_check_operate`] needs must be live.
///
/// # Confidence
/// medium - the word test and the call are literal; the three forwarded
/// arguments are read off the register file because the export prints none.
pub unsafe fn d_en_fumi_proc_vs_yoshi_check(context: u32, actor: usize, mode: u32) -> u32 {
    let owner = read_u32(read_u32(actor + 8) as usize + 4) as usize;
    if read_u32(owner + 0x1524) != 0 && platform::in_frame(0x800A_2870u32, || d_en_fumi_check_operate(context as usize, actor, mode)) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800A29C0
// ---------------------------------------------------------------------------

/// State query: read the candidate's `+0x38C` kind and delegate to the matching
/// evaluator.
///
/// The query block is the same three-word shape used by [`d_en_enfumi_check`]:
/// `[desc + 8]` is the object pointer, `[object + 4]` the candidate whose
/// `+0x38C` byte selects the evaluator. `1` runs [`d_en_fumi_proc_vs_player_check`], `2` runs
/// `0x800A2B20`, anything else answers `0` without a call. `this`, `desc` and
/// `flag` are forwarded unchanged: the original reaches both `bl` sites with
/// `r3`/`r4`/`r5` untouched, which is why the Ghidra export of this function
/// prints `FUN_800a2a20()` with no arguments.
///
/// # Original
/// - Ghidra: `FUN_800a29c0` at `0x800A29C0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a29c0_FUN_800a29c0.c`
/// - observed: `cVar1 = *(char *)(*(int *)(*(int *)(param_2 + 8) + 4) + 0x38c);`,
///   `if (cVar1 == '\x01') uVar2 = FUN_800a2a20();`,
///   `else if (cVar1 == '\x02') uVar2 = FUN_800a2b20();`, `return uVar2;`.
/// - extent: `stwu r1,-0x10` at `0x800A29C0` through `bclr` at `0x800A2A10` =
///   84 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: query object, forwarded as `r3`.
/// - `desc`: the three-word descriptor block (`+8` = object pointer).
/// - `flag`: forwarded as `r5`; `1` at the [`d_en_enfumi_check`] call site.
///
/// # Returns
/// The evaluator's answer, or `0` when the candidate kind is neither `1` nor
/// `2`.
///
/// # Safety
/// `desc` must point at a three-word block whose third word points at a record
/// readable through `+0x04` and `+0x38C`.
///
/// # Confidence
/// high - the two-way dispatch, the two-byte kind field and the pass-through
/// arguments are all literal.
pub unsafe fn d_en_fumi_proc_operate(this: usize, desc: usize, flag: u32) -> u32 {
    let record = read_u32(desc + 8) as usize;
    let candidate = read_u32(record + 4) as usize;
    match read_u8(candidate + 0x38C) {
        1 => platform::call3(FN_800A2A20_F, this as u32, desc as u32, flag),
        2 => platform::call3(FN_800A2B20_F, this as u32, desc as u32, flag),
        _ => 0,
    }
}

// ---------------------------------------------------------------------------
// 0x800A2A20
// ---------------------------------------------------------------------------

/// State-**1** evaluator: gate on three actor flags, then on the shared state-1
/// probe, and answer `0..=3`.
///
/// `0x45` set on the candidate blocks everything (`0`). Otherwise the actor's
/// `+0x1090` mode picks the shape:
///
/// * mode `3`: `0x1C` set answers `1` immediately; else the probe
///   [`FN_800A2870_F`] must accept (otherwise `0`), and the answer is `1` when
///   `0x80056BD0` is clear, `2` when it is set.
/// * any other mode: the probe must accept (otherwise `0`), and the answer is
///   `3` when `0x2B` is set, else `1`.
///
/// # Original
/// - Ghidra: `FUN_800a2a20` at `0x800A2A20` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a2a20_FUN_800a2a20.c`
/// - observed: `iVar5 = *(int *)(*(int *)(iVar4 + 8) + 4);`,
///   `iVar2 = FUN_80056cf0(iVar5,0x45);`, `if (*(int *)(iVar5 + 0x1090) == 3)`,
///   `FUN_80056cf0(iVar5,0x1c)`, `FUN_800a2870(uVar1,iVar4,param_3)`,
///   `FUN_80056bd0(iVar5)`, `FUN_80056cf0(iVar5,0x2b)` and
///   `FUN_802dcdc0(uVar3);` (the answer is `r3` at the `bclr`).
/// - extent: `stwu r1,-0x20` at `0x800A2A20` through `bclr` at `0x800A2B14` =
///   248 bytes, exactly the `functions.tsv` size.
/// - correction: the export's `uVar6 = FUN_802dcd74();` / `(ulonglong)uVar6 >> 0x20`
///   pair is not a 64-bit return. `0x802DCD74` is the `_savegpr` helper (the
///   mirror `0x802DCDC0` is the `_restgpr` call at `0x800A2B04`); it preserves
///   `r3`/`r4`/`r5`, which is why the entry arguments are still intact at the
///   `mr r27,r3` / `mr r28,r4` / `mr r29,r5` after the call.
///
/// # Arguments
/// - `_this`: query object, forwarded to the state-1 probe as `r3`.
/// - `desc`: three-word descriptor block; `[desc + 8] + 4` is the candidate.
/// - `flag`: forwarded to the probe as `r5`.
///
/// # Returns
/// `0` (rejected), `1`, `2` or `3`.
///
/// # Safety
/// `desc` must be a live query block and the candidate a live actor with the
/// `+0x60` vtable used by `0x80056BD0`.
///
/// # Confidence
/// high - the flag literals `0x45`/`0x1C`/`0x2B`, the mode compare with `3` and
/// the `1`/`2`/`3` answers are all literal; the prologue helper was identified
/// from its `_restgpr` counterpart.
pub unsafe fn d_en_fumi_proc_vs_player_check(_this: usize, desc: usize, flag: u32) -> u32 {
    let record = read_u32(desc + 8) as usize;
    let candidate = read_u32(record + 4) as usize;
    if platform::call2(FN_80056CF0_F, candidate as u32, 0x45) != 0 {
        return 0;
    }
    let mut answer = 0u32;
    if read_i32(candidate + 0x1090) == 3 {
        if platform::call2(FN_80056CF0_F, candidate as u32, 0x1C) != 0 {
            answer = 1;
        } else if platform::call3(FN_800A2870_F, _this as u32, desc as u32, flag) != 0 {
            answer = if platform::call1(FN_80056BD0_F, candidate as u32) == 0 {
                1
            } else {
                2
            };
        }
    } else if platform::call3(FN_800A2870_F, _this as u32, desc as u32, flag) != 0 {
        answer = if platform::call2(FN_80056CF0_F, candidate as u32, 0x2B) != 0 {
            3
        } else {
            1
        };
    }
    answer
}
