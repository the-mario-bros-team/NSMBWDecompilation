//! `daYoshi_c`: 80 functions.
//!
//! Moved from `src/game/worldmap.rs`, `src/game/interaction.rs`, `src/game/yoshi.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::layouts::{ActUnk8014cdd0ReferenceArr, ActUnk8014e130SourceArr};
    use crate::game::layouts::{RecWmVectorTable};
    use crate::game::layouts::{ActUnk8014ba20VtableView, ActUnk8014c020VtableView, ActUnk8014c330VtableView};
    use crate::game::layouts::{ActUnk80154550Child};
    use crate::game::layouts::{DPyMdlBase, FBase};
    use crate::game::layouts::{DaYoshi};
    use crate::game::layouts::{DAcPy, DActor, DBaseActor, DaPlBase};
    use crate::game::worldmap::*;


/// Clears the target-state word at `+0x151C`.
///
/// # Original
/// - Ghidra: `FUN_8014F3D0` at `0x8014F3D0` (12 bytes)
/// - Symbol: `daYoshi_c::setEatAction_StartTurnWait()`
/// - Evidence: `work/ghidra/main-gb/export/8014f3d0_FUN_8014f3d0.c`
///
/// # Arguments
/// * `actor` - Wm player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one zero word.
///
/// # Safety
/// `actor` must be writable at `+0x151C`.
///
/// # Confidence
/// high - single store.
pub unsafe fn wm_clear_target_state(actor: usize) {
    crate::game::layouts::DaYoshi::at(actor as usize).set_unk_151c(0);
}

/// Advances the target state and selects the next action.
///
/// Calls `0x80151AC0(actor)` first (Ghidra omits the argument), then tests
/// `0x80169020(*(actor + 0x14D8) + 0x60)`. When that returns non-zero it calls
/// `0x8014FC50(actor)`.
///
/// # Original
/// - Ghidra: `FUN_8014F540` at `0x8014F540` (72 bytes)
/// - Symbol: `daYoshi_c::EatAction_Start()`
/// - Evidence: `work/ghidra/main-gb/export/8014f540_FUN_8014f540.c`
///
/// # Arguments
/// * `actor` - Wm player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls two helpers and may call `0x8014FC50`.
///
/// # Safety
/// `actor + 0x14D8` must point at a live target object.
///
/// # Confidence
/// medium - the first call's argument is dropped by Ghidra and reconstructed
/// from the surrounding function.
pub unsafe fn wm_update_target_state(actor: usize) {
    platform::call1(FUN_80151AC0, actor as u32);
    let target = crate::game::layouts::DaYoshi::at(actor as usize).unk_14d8() as usize;
    if platform::call1(FUN_80169020, (target + 0x60) as u32) != 0 {
        platform::call1(FUN_8014FC50, actor as u32);
    }
}

/// Resets the facing byte when idle and notifies the scene manager.
///
/// When `+0x1524` is zero it copies the byte at `+0x348` into `+0x1540`.
/// Then it calls `0x802DCBFC(actor, 0x80326738)`.
///
/// # Original
/// - Ghidra: `FUN_8014FD60` at `0x8014FD60` (76 bytes)
/// - Symbol: `daYoshi_c::executeState_Eat()`
/// - Evidence: `work/ghidra/main-gb/export/8014fd60_FUN_8014fd60.c`
///
/// # Arguments
/// * `actor` - Wm player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x1540`; calls the scene-manager helper.
///
/// # Safety
/// `actor` must be live and `0x80326738` must be a valid manager argument.
///
/// # Confidence
/// high - the guard and call constant are explicit.
pub unsafe fn wm_reset_facing_and_notify(actor: usize) {
    if crate::game::layouts::DaYoshi::at(actor as usize).unk_1524() == 0 {
        let facing = crate::game::layouts::DActor::at(actor as usize).facing();
        crate::game::layouts::DaYoshi::at(actor as usize).set_unk_1540(facing);
    }
    // observed 0x8014FD80..0x8014FD94: index +0x151C, table 0x80326738 in
    // r4 and r12 = table + 12 * index.
    let _ = interface_call2::<u32>(
        0x8032_6738,
        actor as u32,
        crate::game::layouts::DaYoshi::at(actor as usize).unk_151c().wrapping_mul(12),
        0x8032_6738,
    );
}

/// Constructs the WorldMap player actor's C++ base state.
///
/// The incoming `r3` is the object to construct (the Ghidra prologue saves it
/// in `r27`). The function runs the common actor constructor
/// `0x800460D0(this)`, installs vtable `0x80326794` at `+0x60`, creates the
/// `+0x14D4` list through `0x800D6CC0(+0x14D4, 5)`, and fills the callback
/// block at `+0x14E0..+0x14F4`. The task list at `+0x14F8` is initialised by
/// `0x8015FC90(+0x14F8, +0x14E4, +0x14E8, 0x80377A04)`, after which `+0x14E0`
/// is overwritten with `0x80326BE8` (both vtable stores are kept).
///
/// Two sub-objects are constructed at `+0x156C` and `+0x1694` with vtable
/// `0x80329958`; their trailing fields are cleared. The object then gets mode
/// byte `+0x38E = 4`, sub-kind `+0x36D = 0`, the back-pointer
/// `+0xDE8 = this + 0x14D4`, and the target object's `+0x20` owner word is set
/// to `this`. The function returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8014B2F0` at `0x8014B2F0` (312 bytes)
/// - Symbol: `daYoshi_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8014b2f0_FUN_8014b2f0.c`
///
/// # Arguments
/// * `this` - freshly allocated actor storage (incoming `r3`).
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls the base constructor and seven helpers, and fills the vtable, list
/// and sub-object fields listed above.
///
/// # Safety
/// `this` must be writable through `+0x17B8`; the callees must accept the
/// pointer arguments shown.
///
/// # Confidence
/// high - every store and call is explicit; the Ghidra save/restore helpers
/// `0x802DCD74` / `0x802DCDC0` are compiler prologue/epilogue, not game calls.
pub unsafe fn wm_player_init(this: usize) -> usize {
    platform::call1(FUN_800460D0, this as u32);
    platform::write_u32(this + crate::game::layouts::DActor::OFFSET_VPTR, WM_PLAYER_VTABLE as u32);
    platform::call2(FUN_800D6CC0, (this + 0x14D4) as u32, 5);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14e0(WM_TABLE_80326C18 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14e4(WM_TABLE_802F_EAF8 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14e8(WM_TABLE_80326C48 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14ec(WM_TABLE_80326C60 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14f0(this as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14f4(0);
    platform::call4(
        FUN_8015FC90,
        (this + 0x14F8) as u32,
        (this + 0x14E4) as u32,
        (this + 0x14E8) as u32,
        WM_TASK_DATA_80377A04 as u32,
    );
    // observed: the second store overwrites the 0x80326C18 word above.
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_14e0(WM_TABLE_80326BE8 as u32);
    let sub_a = this + 0x156C;
    platform::call1(FUN_802D7AA0, sub_a as u32);
    FBase::at(sub_a).set_id(VTABLE_80329958 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1680(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1684(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1688(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1689(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_168c(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1690(0);
    let sub_b = this + 0x1694;
    platform::call1(FUN_802D7AA0, sub_b as u32);
    FBase::at(sub_b).set_id(VTABLE_80329958 as u32);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17a8(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17ac(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17b0(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17b1(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17b4(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_17b8(0);
    platform::call2(FUN_800646E0, this as u32, 2);
    crate::game::layouts::DActor::at(this as usize).set_exec_stop_mask(4);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(0);
    crate::game::layouts::DaPlBase::at(this as usize).set_model_mng((this + 0x14D4) as u32);
    let target = crate::game::layouts::DaYoshi::at(this as usize).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_20(this as u32);
    platform::call1(FUN_80060F20, this as u32);
    this
}

/// Frees the actor when both the pointer and the delete flag are non-zero.
///
/// `0x8014B470` is a deleting-destructor tail: it compares `r3` with zero and
/// `r4` with zero, then calls `0x802B9280` with `r3` still equal to the object
/// pointer (confirmed at `0x8014B484..0x8014B494`), and finally reloads the
/// object pointer as the return value.
///
/// # Original
/// - Ghidra: `FUN_8014B470` at `0x8014B470` (64 bytes)
/// - Symbol: `sFStateFct_c<daYoshi_c>::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8014b470_FUN_8014b470.c`
///
/// # Arguments
/// * `object` - object to release, or 0.
/// * `free_flag` - only a strictly positive value performs the release.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// May call `0x802B9280(object)`.
///
/// # Safety
/// When `object != 0` and `free_flag > 0`, `0x802B9280` must accept it.
///
/// # Confidence
/// high - the branch conditions, the `r3` argument and the return value were
/// checked in the raw instructions.
pub unsafe fn wm_player_free(object: usize, free_flag: i32) -> usize {
    if object != 0 && free_flag > 0 {
        platform::call1(FUN_802B9280, object as u32);
    }
    object
}

/// Releases the secondary target and runs the two movement helpers.
///
/// When `+0x1524` is non-zero the function returns `0` immediately. Otherwise
/// it resolves `0x80162D00(+0x1520)` to a target object. If that object is
/// non-zero and its `+0x38C` byte is not `1`, the target is released through
/// `0x80162510(target)`; the argument is not shown by Ghidra but is the live
/// `r3` value at `0x8014B894` in the raw instructions. The function then calls
/// `0x80047190(this)` and `0x8005FA00(this)` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8014B850` at `0x8014B850` (112 bytes)
/// - Symbol: `daYoshi_c::doDelete()`
/// - Evidence: `work/ghidra/main-gb/export/8014b850_FUN_8014b850.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// `1` when the secondary target slot is empty and the helpers ran, else `0`.
///
/// # Side effects
/// May release the target's layout tree and always runs two actor helpers.
///
/// # Safety
/// `+0x1520` must be a valid target handle and the released object live.
///
/// # Confidence
/// high for the branch and calls; medium for the target/helper roles.
pub unsafe fn wm_player_release_secondary_target(player: usize) -> u32 {
    if crate::game::layouts::DaYoshi::at(player as usize).unk_1524() != 0 {
        return 0;
    }
    let target = platform::call1(FUN_80162D00, crate::game::layouts::DaYoshi::at(player as usize).unk_1520());
    if target != 0 && DActor::at(target as usize).kind() != 1 {
        // observed: raw `0x8014B894` calls 0x80162510 with the result of
        // 0x80162D00 still in r3.
        platform::call1(FUN_80162510, target);
    }
    platform::call1(FUN_80047190, player as u32);
    platform::call1(FUN_8005FA00, player as u32);
    1
}

/// One-shot / countdown wait gate.
///
/// Calls `0x80046AB0(this)`. A zero result returns `0`. Otherwise the signed
/// word at `+0x1548` is tested: zero returns `1` (ready once), and a non-zero
/// value is decremented and returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8014B8C0` at `0x8014B8C0` (92 bytes)
/// - Symbol: `daYoshi_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/8014b8c0_FUN_8014b8c0.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// `1` exactly when `0x80046AB0(this)` is non-zero and `+0x1548` is zero.
///
/// # Side effects
/// Decrements `+0x1548` when it is non-zero.
///
/// # Safety
/// `player` must be live.
///
/// # Confidence
/// high - the three-way branch and the decrement are explicit.
pub unsafe fn wm_player_wait_counter(player: usize) -> u32 {
    if platform::call1(FUN_80046AB0, player as u32) == 0 {
        return 0;
    }
    let counter = crate::game::layouts::DaYoshi::at(player as usize).unk_1548() as i32;
    if counter == 0 {
        1
    } else {
        crate::game::layouts::DaYoshi::at(player as usize).set_unk_1548(counter.wrapping_sub(1) as u32);
        0
    }
}

/// Eases the facing halfword at `+0x102` toward the requested angle.
///
/// Status bit `0xB0` selects the alternate facing byte at `+0x1540`; without
/// it the function reads `+0x348`. The actor's virtual slot `+0x444` maps the
/// facing byte to a signed halfword, which `0x8015F340(+0x102, angle, 3072)`
/// moves toward in steps of 3072.
///
/// # Original
/// - Ghidra: `FUN_8014BA20` at `0x8014BA20` (180 bytes)
/// - Symbol: `daYoshi_c::turnAngle()`
/// - Evidence: `work/ghidra/main-gb/export/8014ba20_FUN_8014ba20.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x102`.
///
/// # Safety
/// `player` must be live and virtual slot `+0x444` callable.
///
/// # Confidence
/// high - both branches and the constant `3072.0` are resolved; the
/// "facing angle" role is inferred from the field use.
pub unsafe fn wm_player_update_facing_angle(player: usize) {
    let use_alternate = platform::call2(FUN_80056CF0, player as u32, 0xB0) != 0;
    let facing = if use_alternate {
        crate::game::layouts::DaYoshi::at(player as usize).unk_1540()
    } else {
        crate::game::layouts::DActor::at(player as usize).facing()
    };
    let vtable = platform::read_u32(player + crate::game::layouts::DaYoshi::OFFSET_VPTR) as usize;
    let entry = ActUnk8014ba20VtableView::at(vtable).unk_444() as usize;
    let angle = platform::call2(entry, player as u32, facing as u32) as i16;
    platform::call3(
        FUN_8015F340,
        (player + 0x102) as u32,
        angle as i32 as u32,
        read_f32(R2_5648_3072) as i16 as u32,
    );
}

/// Enters state `0` or `1` and seeds the target position.
///
/// Clears status bit `0xCB`. When bit 0 of `+0x10D4` is clear the function
/// writes state `1` and asks the target object (`+0x14D8`) to use vector entry
/// 6 (`0x80370E14`, `0.0`, `0.0`) via virtual slot `+0x5C`. Otherwise it writes
/// state `0` and selects vector entry 0 (`0x80370DCC`, `0x80370DD0`, `0.0`).
/// A zero `0x80162D00(+0x1520)` clears the target's `+0x294` word. Finally the
/// actor's velocity is seeded from the vector returned by virtual slot
/// `+0x3C4`, with `y = -4.0` and `z = 0.0`, and `+0x1528` copies `+0xEC`.
///
/// # Original
/// - Ghidra: `FUN_8014BAE0` at `0x8014BAE0` (248 bytes)
/// - Symbol: `daYoshi_c::initializeState_AloneWait()`
/// - Evidence: `work/ghidra/main-gb/export/8014bae0_FUN_8014bae0.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state word, three velocity words, `+0x1528` and the target's
/// `+0x294` word; calls two actor virtual methods.
///
/// # Safety
/// `player + 0x14D8` must be a live target object and both virtual slots must
/// accept the arguments shown.
///
/// # Confidence
/// medium - every branch/store is explicit; the state and target roles are
/// inferred from the surrounding interaction code.
pub unsafe fn wm_player_state_ready(player: usize) {
    platform::call2(FUN_80056C70, player as u32, 0xCB);
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if flags & 1 == 0 {
        vcall_f64_f64_f64_u32(
            target,
            0x5C,
            RecWmVectorTable::at(WM_VECTOR_TABLE).unk_48() as f64,
            0.0,
            0.0,
            6,
        );
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
    } else {
        vcall_f64_f64_f64_u32(
            target,
            0x5C,
            read_f32(WM_VECTOR_TABLE) as f64,
            RecWmVectorTable::at(WM_VECTOR_TABLE).unk_4() as f64,
            0.0,
            0,
        );
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
    }
    if platform::call1(FUN_80162D00, crate::game::layouts::DaYoshi::at(player as usize).unk_1520()) == 0 {
        DPyMdlBase::at(target).set_unk_294(0);
    }
    let velocity = vcall60_0(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(FBase::at(velocity).id()));
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DBaseActor::at(player as usize).set_accel(f32::from_bits(platform::read_u32(R2_5668_ZERO)));
    crate::game::layouts::DaYoshi::at(player as usize).set_unk_1528(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).speed().y().to_bits()));
}

/// Main movement state: seeds velocity, advances speed and hands off the
/// target position.
///
/// The state word `+0x14A4` selects one of three paths:
/// * state `2`: when `0x80169020(target + 0x28)` is non-zero, state returns to
///   `0` and vector entry 0 is applied to the target;
/// * state `1`: `+0x1528` is refreshed, the `0x8015F470` thunk to `0x8015F480`
///   eases `+0x10C` toward `0.0` with rate `0.01`, and when status bit 0 is
///   set the function enters state `2`, applies vector entry 7 and calls actor
///   virtual slot `+0x414`;
/// * any other non-zero state jumps directly to the shared tail.
///
/// States `0` and the fall-through from `2` clamp `+0xEC` to `2.0` when
/// `+0x1528 < -3.0`, ease `+0x10C` toward zero with rate `0.3`, and test the
/// global `0x8006A1F0()`. When that byte is non-zero the function enters state
/// `2`, applies the per-facing vector from `0x80370DCC`, and calls the
/// target's virtual slot `+0x84` with `0.0`. Otherwise, when status bit 0 is
/// clear, it enters state `1` and applies vector entry 6.
///
/// The shared tail flips `+0x348` when `+0x10C` is non-zero and
/// `0x800557E0(this, facing)` reports that a turn is allowed.
///
/// # Original
/// - Ghidra: `FUN_8014BBF0` at `0x8014BBF0` (596 bytes)
/// - Symbol: `daYoshi_c::executeState_AloneWait()`
/// - Evidence: `work/ghidra/main-gb/export/8014bbf0_FUN_8014bbf0.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x114..+0x1528`, `+0x14A4`, `+0xEC`, `+0x10C` and `+0x348`; calls
/// up to six virtual methods and five absolute-address helpers.
///
/// # Safety
/// The `+0x14D8` target, the `+0x60` vtable and the `+0x1520` handle must be
/// valid; vector entry indices come from `0x8042DA40` and must stay in range.
///
/// # Confidence
/// medium - the branch structure is explicit; some dropped virtual-call
/// operands were recovered from the raw instructions, and the field roles are
/// inferred.
pub unsafe fn wm_player_state_move(player: usize) {
    let velocity = vcall60_0(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(FBase::at(velocity).id()));
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DBaseActor::at(player as usize).set_accel(f32::from_bits(platform::read_u32(R2_5668_ZERO)));
    crate::game::layouts::DaYoshi::at(player as usize).set_unk_1528(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).speed().y().to_bits()));
    let _ = vcall60_0(player, 0x448);
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    let state = crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32;
    if state == 2 {
        if platform::call1(FUN_80169020, (target + 0x28) as u32) != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
            // observed: the Ghidra call omits the trailing object/id operands;
            // raw `0x8014BC94..0x8014BCAC` passes target in r3 and 0 in r4.
            vcall_f64_f64_f64_u32(
                target,
                0x5C,
                read_f32(WM_VECTOR_TABLE) as f64,
                RecWmVectorTable::at(WM_VECTOR_TABLE).unk_4() as f64,
                0.0,
                0,
            );
        }
    } else if state != 0 {
        if state == 1 {
            crate::game::layouts::DaYoshi::at(player as usize).set_unk_1528(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).speed().y().to_bits()));
            call_f64_f64_u32(
                FUN_8015F470,
                0.0,
                read_f32(R2_5628_0_01) as f64,
                (player + 0x10C) as u32,
            );
            if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 != 0 {
                crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
                // observed: raw `0x8014BDC0..0x8014BDE8` passes target and 7.
                vcall_f64_f64_f64_u32(
                    target,
                    0x5C,
                    RecWmVectorTable::at(WM_VECTOR_TABLE).unk_54() as f64,
                    RecWmVectorTable::at(WM_VECTOR_TABLE).unk_58() as f64,
                    0.0,
                    7,
                );
                let _ = vcall60_0(player, 0x414);
            }
        }
        wm_player_state_move_tail(player);
        return;
    }
    if crate::game::layouts::DaYoshi::at(player as usize).unk_1528() < read_f32(R2_5638_NEG3) {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_5634_TWO)));
    }
    call_f64_f64_u32(
        FUN_8015F470,
        0.0,
        read_f32(R2_5630_0_3) as f64,
        (player + 0x10C) as u32,
    );
    if call0_u32(FUN_8006A1F0) as u8 != 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
        let facing = crate::game::layouts::DActor::at(player as usize).facing() as usize;
        let index_word = platform::read_u32(WM_FACING_INDEX_TABLE + facing * 4);
        let index = (index_word & 0xFF) as usize;
        // observed: raw `0x8014BCE8..0x8014BD30` uses the unmasked table word
        // as r4 and the masked word as the 0x0C-stride entry index.
        vcall_f64_f64_f64_u32(
            target,
            0x5C,
            read_f32(WM_VECTOR_TABLE + index * 0x0C) as f64,
            read_f32(WM_VECTOR_TABLE + index * 0x0C + 4) as f64,
            0.0,
            index_word,
        );
        let _ = vcall_f64(target, 0x84, 0.0);
        return;
    }
    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 1 == 0 {
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
        vcall_f64_f64_f64_u32(
            target,
            0x5C,
            RecWmVectorTable::at(WM_VECTOR_TABLE).unk_48() as f64,
            read_f32(R2_562C_TEN) as f64,
            0.0,
            6,
        );
    }
    wm_player_state_move_tail(player);
}

/// Clears movement flags, resets the speed fields and notifies the target.
///
/// Clears status bits `0x7E`, `0x7A`, `0xAA`, `0x97` and `0xA8`, sets facing
/// `+0x348 = 0`, and zeroes `+0x11C`, `+0xEC`, `+0x10C`. It writes `5` to
/// `+0x14A8`, copies the position `+0xAC..+0xB4` to `+0xB8..+0xC0`, and clears
/// the target's `+0x294`. When bit `0x4000` of `+0x10D4` is clear it sets
/// `+0x114 = 0`, `+0x118 = -4.0`, state `1` and applies vector entry 115 to
/// the target with id `0x73`. Otherwise it sets `+0xEC = 4.5`,
/// `+0x114 = -0.5`, `+0x118 = -4.0`, state `0` and applies vector entry 36
/// with id `0x24`. It ends with sound `0xC1` and clears `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_8014BE50` at `0x8014BE50` (340 bytes)
/// - Symbol: `daYoshi_c::initializeState_BlockOut()`
/// - Evidence: `work/ghidra/main-gb/export/8014be50_FUN_8014be50.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Many field writes, one target virtual call and one sound call.
///
/// # Safety
/// `player + 0x14D8` must be a live target object.
///
/// # Confidence
/// high for the branch and constants; medium for the state/landing role.
pub unsafe fn wm_player_state_land(player: usize) {
    crate::game::layouts::DActor::at(player as usize).set_facing(0);
    for bit in [0x7Eu32, 0x7A, 0xAA, 0x97, 0xA8] {
        platform::call2(FUN_80056C70, player as u32, bit);
    }
    let zero = platform::read_u32(R2_5668_ZERO);
    crate::game::layouts::DBaseActor::at(player as usize).set_accel(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(f32::from_bits(zero));
    crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a8(5);
    crate::game::layouts::DBaseActor::at(player as usize).prev_pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).pos().x().to_bits()));
    crate::game::layouts::DBaseActor::at(player as usize).prev_pos().set_y(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).pos().y().to_bits()));
    crate::game::layouts::DBaseActor::at(player as usize).prev_pos().set_z(f32::from_bits(crate::game::layouts::DBaseActor::at(player as usize).pos().z().to_bits()));
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_294(0);
    if crate::game::layouts::DaPlBase::at(player as usize).flags_10d4() & 0x4000 == 0 {
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(zero));
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(1);
        crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
        vcall_f64_f64_u32(
            target,
            0x5C,
            RecWmVectorTable::at(WM_VECTOR_TABLE).unk_564() as f64,
            0.0,
            0x73,
        );
    } else {
        let neg_half = platform::read_u32(R2_5620_NEG_HALF);
        let neg_four = platform::read_u32(R2_781C_NEG4);
        crate::game::layouts::DBaseActor::at(player as usize).speed().set_y(f32::from_bits(platform::read_u32(R2_5624_4_5)));
        crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(0);
        crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(neg_half));
        crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(neg_four));
        vcall_f64_f64_u32(
            target,
            0x5C,
            RecWmVectorTable::at(WM_VECTOR_TABLE).unk_1b0() as f64,
            read_f32(R2_562C_TEN) as f64,
            0x24,
        );
    }
    platform::call3(FUN_80057E70, player as u32, 0xC1, 0);
    crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((0) as i16);
}

/// Clears six movement/action status bits.
///
/// # Original
/// - Ghidra: `FUN_8014BFB0` at `0x8014BFB0` (108 bytes)
/// - Symbol: `daYoshi_c::finalizeState_BlockOut()`
/// - Evidence: `work/ghidra/main-gb/export/8014bfb0_FUN_8014bfb0.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bits `0xA8`, `0x97`, `0x7E`, `0x7A`, `0xAA` and `0xBB`.
///
/// # Safety
/// `player` must be live.
///
/// # Confidence
/// high - six identical helper calls; the bit meanings are unknown.
pub unsafe fn wm_player_clear_move_flags(player: usize) {
    for bit in [0xA8u32, 0x97, 0x7E, 0x7A, 0xAA, 0xBB] {
        platform::call2(FUN_80056CB0, player as u32, bit);
    }
}

/// Approaches a target over states `0`, `1` and `2`.
///
/// State `0` only acts when `+0x14A8` is zero: it maps `+0x348` through actor
/// virtual slot `+0x444`, stores the halfword at `+0x102`, and posts event
/// data `0x80376AC8` with argument `0`. State `1` first tests
/// `0x801690E0(20.0, target + 0x28)` and clears status `0x7A` when it is
/// non-zero, then tests `0x80169020(target + 0x28)`; a non-zero result enters
/// state `2` and applies vector entry 116 with id `0x74`. State `2` repeats
/// the `0x80169020` test and, when non-zero, repeats the angle/event update
/// from state `0`.
///
/// # Original
/// - Ghidra: `FUN_8014C020` at `0x8014C020` (336 bytes)
/// - Symbol: `daYoshi_c::executeState_BlockOut()`
/// - Evidence: `work/ghidra/main-gb/export/8014c020_FUN_8014c020.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write `+0x102`, call a target virtual method and post an event.
///
/// # Safety
/// `+0x14D8` must be a live target object.
///
/// # Confidence
/// high - the state dispatch and calls are explicit; the approach role is
/// inferred from the target distance checks.
pub unsafe fn wm_player_state_approach(player: usize) {
    let state = crate::game::layouts::DaPlBase::at(player as usize).unk_14a4() as i32;
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    if state == 0 {
        if crate::game::layouts::DaPlBase::at(player as usize).unk_14a8() == 0 {
            let facing = crate::game::layouts::DActor::at(player as usize).facing();
            let vtable = platform::read_u32(player + crate::game::layouts::DaYoshi::OFFSET_VPTR) as usize;
            let entry = ActUnk8014c020VtableView::at(vtable).unk_444() as usize;
            let angle = platform::call2(entry, player as u32, facing as u32) as u16;
            crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((angle) as i16);
            vcall60_2(player, 0x294, WM_EVENT_DATA_A as u32, 0);
        }
    } else if state == 1 {
        if call_f64_u32(
            FUN_801690E0,
            read_f32(R2_5664_TWENTY) as f64,
            (target + 0x28) as u32,
        ) != 0
        {
            platform::call2(FUN_80056CB0, player as u32, 0x7A);
        }
        if platform::call1(FUN_80169020, (target + 0x28) as u32) != 0 {
            crate::game::layouts::DaPlBase::at(player as usize).set_unk_14a4(2);
            vcall_f64_f64_f64_u32(
                target,
                0x5C,
                RecWmVectorTable::at(WM_VECTOR_TABLE).unk_570() as f64,
                0.0,
                0.0,
                0x74,
            );
        }
    } else if state == 2 && platform::call1(FUN_80169020, (target + 0x28) as u32) != 0 {
        let facing = crate::game::layouts::DActor::at(player as usize).facing();
        let vtable = platform::read_u32(player + crate::game::layouts::DaYoshi::OFFSET_VPTR) as usize;
        let entry = ActUnk8014c020VtableView::at(vtable).unk_444() as usize;
        let angle = platform::call2(entry, player as u32, facing as u32) as u16;
        crate::game::layouts::DBaseActor::at(player as usize).angle().set_y((angle) as i16);
        vcall60_2(player, 0x294, WM_EVENT_DATA_A as u32, 0);
    }
}

/// Starts a riderless Yoshi's run-away after a hit.
///
/// A zero `0x80162D00(+0x1520)` clears the target's `+0x294`. The function
/// then applies vector entry 142 (`0x80371474`, `0x80371478`, `0.0`) to the
/// target with id `0x8E`, and plays sound `0xBE`.
///
/// # Original
/// - Ghidra: `FUN_8014C170` at `0x8014C170` (136 bytes)
/// - Symbol: `daYoshi_c::initializeState_DamageRun()`
/// - Evidence: `work/ghidra/main-gb/export/8014c170_FUN_8014c170.c`
///
/// # Arguments
/// * `player` - the player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear the target's `+0x294`, calls one target virtual method and one
/// sound helper.
///
/// # Safety
/// `+0x14D8` must be a live target object.
///
/// # Confidence
/// high - the calls and constants are explicit; `+0x1520` is what
/// Yoshi holds in his mouth.
pub unsafe fn wm_player_state_attached(player: usize) {
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    if platform::call1(FUN_80162D00, crate::game::layouts::DaYoshi::at(player as usize).unk_1520()) == 0 {
        DPyMdlBase::at(target).set_unk_294(0);
    }
    vcall_f64_f64_f64_u32(
        target,
        0x5C,
        RecWmVectorTable::at(WM_VECTOR_TABLE).unk_6a8() as f64,
        RecWmVectorTable::at(WM_VECTOR_TABLE).unk_6ac() as f64,
        0.0,
        0x8E,
    );
    platform::call3(FUN_80057E70, player as u32, 0xBE, 0);
}

/// End of Yoshi's run-away: clears status `0x84` and the speed.
///
/// # Original
/// - Ghidra: `FUN_8014C200` at `0x8014C200` (56 bytes)
/// - Symbol: `daYoshi_c::finalizeState_DamageRun()`
/// - Evidence: `work/ghidra/main-gb/export/8014c200_FUN_8014c200.c`
///
/// # Arguments
/// * `player` - the player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears bit `0x84` and writes `0.0` to `+0x10C`.
///
/// # Safety
/// `player` must be live.
///
/// # Confidence
/// high - one helper call and one constant store.
pub unsafe fn wm_player_clear_flag_84(player: usize) {
    platform::call2(FUN_80056CB0, player as u32, 0x84);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(f32::from_bits(platform::read_u32(R2_5668_ZERO)));
}

/// One frame of Yoshi's run-away: speed, turning and the sweat effect.
///
/// Seeds the velocity from virtual slot `+0x3C4` with `y = -4.0`, calls slot
/// `+0x448`, emits the sweat effect, clears status `0x84`, and writes
/// `2.0 * 0x8042B840[facing]` to `+0x10C`. Status bits `0x18000000` halve that
/// speed. Facing flips when the actor is facing `1` with bit 5 or bit `0x13`
/// set, or facing `0` with bit 6 or bit `0x14` set.
///
/// # Original
/// - Ghidra: `FUN_8014C240` at `0x8014C240` (240 bytes)
/// - Symbol: `daYoshi_c::executeState_DamageRun()`
/// - Evidence: `work/ghidra/main-gb/export/8014c240_FUN_8014c240.c`
///
/// # Arguments
/// * `player` - the player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes velocity, speed and possibly the facing byte; calls two virtual
/// methods and the sweat-effect helper.
///
/// # Safety
/// `player` must be live and `+0x348` must be 0 or 1.
///
/// # Confidence
/// high - the flag masks and table lookup are explicit; the turn role is
/// inferred from the facing flip.
pub unsafe fn wm_player_turn(player: usize) {
    let velocity = vcall60_0(player, 0x3C4) as usize;
    crate::game::layouts::DBaseActor::at(player as usize).set_gravity(f32::from_bits(FBase::at(velocity).id()));
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    let _ = vcall60_0(player, 0x448);
    wm_player_sweat_effect(player);
    platform::call2(FUN_80056C70, player as u32, 0x84);
    let facing = crate::game::layouts::DActor::at(player as usize).facing();
    let speed = read_f32(R2_5634_TWO)
        * read_f32(WM_FACING_SCALE_TABLE + facing as usize * 4);
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(speed);
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    if flags & 0x1800_0000 != 0 {
        crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed(speed * read_f32(R2_5658_HALF));
    }
    let flags = crate::game::layouts::DaPlBase::at(player as usize).flags_10d4();
    let allowed = if facing == 1 {
        (flags >> 5) & 1 != 0 || (flags >> 0x13) & 1 != 0
    } else if facing == 0 {
        (flags >> 6) & 1 != 0 || (flags >> 0x14) & 1 != 0
    } else {
        false
    };
    if allowed {
        crate::game::layouts::DActor::at(player as usize).set_facing(facing ^ 1);
    }
}

/// Emits the `Wm_mr_yssweatrun` effect from the `+0x156C` sub-object.
///
/// `0x800D5790(target, buffer, 0xF)` fills a 20-byte transform buffer, which is
/// passed to the sub-object's virtual slot `+0xA0` together with the effect
/// name, a zero, the buffer and two zeroes.
///
/// # Original
/// - Ghidra: `FUN_8014C330` at `0x8014C330` (100 bytes)
/// - Symbol: `daYoshi_c::setDamageRunEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8014c330_FUN_8014c330.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a stack buffer and calls one virtual method.
///
/// # Safety
/// `+0x14D8` must be a live target and `+0x156C` a live sub-object.
///
/// # Confidence
/// high - the string address, buffer size and six arguments are explicit.
pub unsafe fn wm_player_sweat_effect(player: usize) {
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8();
    let mut buffer = crate::platform::GuestLocal::new( [0u8; 0x14]);
    platform::call3(
        FUN_800D5790,
        target,
        buffer.as_mut_ptr() as u32,
        0xF,
    );
    let sub = player + 0x156C;
    let vtable = platform::read_u32(sub) as usize;
    let entry = ActUnk8014c330VtableView::at(vtable).unk_a0() as usize;
    platform::call6(
        entry,
        sub as u32,
        WM_STRING_YSSWEATRUN as u32,
        0,
        buffer.as_ptr() as u32,
        0,
        0,
    );
}

/// Yoshi's `StartRideOn` state, entry: a player has just got on.
///
/// Applies vector entry 113 (`0x80371318`, `0.0`, `0.0`) to the target with
/// id `0x71`.
///
/// # Original
/// - Ghidra: `FUN_8014C3A0` at `0x8014C3A0` (92 bytes)
/// - Symbol: `daYoshi_c::initializeState_StartRideOn()`
/// - Evidence: `work/ghidra/main-gb/export/8014c3a0_FUN_8014c3a0.c`
///
/// # Arguments
/// * `player` - the player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one status bit and calls one target virtual method.
///
/// # Safety
/// `+0x14D8` must be a live target object.
///
/// # Confidence
/// high - the constant and call are explicit; the idle role is inferred.
pub unsafe fn wm_player_idle_sound(player: usize) {
    platform::call2(FUN_80056C70, player as u32, 0x7A);
    let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
    vcall_f64_f64_f64_u32(
        target,
        0x5C,
        RecWmVectorTable::at(WM_VECTOR_TABLE).unk_54c() as f64,
        0.0,
        0.0,
        0x71,
    );
}

/// Yoshi's `StartRideOn` state, one frame.
///
/// Calls `0x8004C480(this)`, sets `+0x118 = -4.0` and `+0x110 = 0.0`, calls
/// `0x8004BA50(this)`, then actor virtual slot `+0x448`. When slot `+0x390`
/// returns zero it checks `0x8005E6F0(+0xEA4)`: a zero result tests
/// `0x80169020(target + 0x28)` and posts event data `0x80376BC4` with argument
/// `1`; a non-zero result calls actor slot `+0x3FC` with the two doubles
/// `3.628` and `+0x10C` plus `(1, 0, 1)`.
///
/// # Original
/// - Ghidra: `FUN_8014C410` at `0x8014C410` (228 bytes)
/// - Symbol: `daYoshi_c::executeState_StartRideOn()`
/// - Evidence: `work/ghidra/main-gb/export/8014c410_FUN_8014c410.c`
///
/// # Arguments
/// * `player` - the player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two field writes, three helper calls and up to two virtual calls.
///
/// # Safety
/// `+0x14D8` must be a live target when the voice branch is taken.
///
/// # Confidence
/// high for the control flow and constants; the per-frame role is inferred
/// from the call names.
pub unsafe fn wm_player_update(player: usize) {
    // observed: these calls set only r3, so each one sees the r4 the previous
    // call left (the first sees the caller's).
    let call = |addr: usize, r3: u32, r4: Option<u32>| {
        match r4 {
            Some(r4) => platform::call_registers(addr, &[r3, r4], &[]),
            None => platform::call_registers(addr, &[r3], &[]),
        }
        .expect("wm_player_update call")
    };
    let slot = |offset: usize| {
        let vtable = platform::read_u32((player as u32).wrapping_add(0x60) as usize);
        platform::read_u32(vtable.wrapping_add(offset as u32) as usize) as usize
    };
    let r = call(FUN_8004C480, player as u32, None);
    crate::game::layouts::DBaseActor::at(player as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(R2_781C_NEG4)));
    crate::game::layouts::DBaseActor::at(player as usize).set_forward_speed_target(f32::from_bits(platform::read_u32(R2_5668_ZERO)));
    let r = call(FUN_8004BA50, player as u32, Some(r.r4));
    let r = call(slot(0x448), player as u32, Some(r.r4));
    let r = call(slot(0x390), player as u32, Some(r.r4));
    if r.r3 == 0 {
        let r = call(FUN_8005E6F0, (player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, Some(r.r4));
        if r.r3 == 0 {
            let target = crate::game::layouts::DaYoshi::at(player as usize).unk_14d8() as usize;
            if call(FUN_80169020, (target + 0x28) as u32, Some(r.r4)).r3 != 0 {
                vcall60_2(player, 0x294, WM_EVENT_DATA_B as u32, 1);
            }
        } else {
            vcall60_f64_f64_u32_u32_u32(
                player,
                0x3FC,
                read_f32(R2_7838_3_628) as f64,
                crate::game::layouts::DBaseActor::at(player as usize).forward_speed() as f64,
                1,
                0,
                1,
            );
        }
    }
}

/// Starts the dismount event when the speed test passes.
///
/// The event `0x80376BC4` is posted with argument `0` when
/// `0.0 <= +0x10C * +0x110`, or when `0x80048A60(this)` returns zero.
///
/// # Original
/// - Ghidra: `FUN_8014C500` at `0x8014C500` (108 bytes)
/// - Symbol: `daYoshi_c::changeWalkAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014c500_FUN_8014c500.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May post one actor event.
///
/// # Safety
/// `player` must be live.
///
/// # Confidence
/// high - the float comparison and fallback call are explicit; the event role
/// is inferred.
pub unsafe fn wm_player_maybe_dismount(player: usize) {
    let product = crate::game::layouts::DBaseActor::at(player as usize).forward_speed() * crate::game::layouts::DBaseActor::at(player as usize).forward_speed_target();
    if !(product < 0.0) || platform::call1(FUN_80048A60, player as u32) == 0 {
        vcall60_2(player, 0x294, WM_EVENT_DATA_B as u32, 0);
    }
}

/// Dispatches the exit slot and clears two status bits.
///
/// Saves `+0x14A0` in `r31`, calls `0x80047800(this)`, then calls virtual slot
/// `+0x380` with the saved word when `+0x10C == 0.0`, otherwise slot `+0x388`.
/// Finally clears status bits `0xA0` and `0xB2`.
///
/// # Original
/// - Ghidra: `FUN_8014C690` at `0x8014C690` (148 bytes)
/// - Symbol: `daYoshi_c::initializeState_Walk()`
/// - Evidence: `work/ghidra/main-gb/export/8014c690_FUN_8014c690.c`
///
/// # Arguments
/// * `player` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One helper call, one virtual call and two status-bit clears.
///
/// # Safety
/// `player` must be live; the selected virtual slot must accept the saved
/// `+0x14A0` word.
///
/// # Confidence
/// high - the branch and both virtual slots are explicit.
pub unsafe fn wm_player_state_exit(player: usize) {
    let argument = crate::game::layouts::DaPlBase::at(player as usize).unk_14a0();
    platform::call1(FUN_80047800, player as u32);
    if crate::game::layouts::DBaseActor::at(player as usize).forward_speed() == read_f32(R2_5668_ZERO) {
        let _ = vcall60_1(player, 0x380, argument);
    } else {
        let _ = vcall60_1(player, 0x388, argument);
    }
    platform::call2(FUN_80056C70, player as u32, 0xA0);
    platform::call2(FUN_80056C70, player as u32, 0xB2);
}

/// Gates the attach event on state `0xA7`, two flag words and the world-map
/// manager's availability.
///
/// Returns `0` when status `0xA7` is already set, when `+0x10D4` bit 0 or
/// `+0x10D8` bit 6 is set, or when `0x8005E300(+0xEA4)` returns zero. Only the
/// final path posts event data `0x80376DC4` through virtual slot `+0x294`.
///
/// # Original
/// - Ghidra: `FUN_8014E4E0` at `0x8014E4E0` (140 bytes)
/// - Symbol: `daYoshi_c::setHipAttackAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014e4e0_FUN_8014e4e0.c`
///
/// # Arguments
/// * `object` - WorldMap attach controller.
///
/// # Returns
/// `1` when the event was posted, otherwise `0`.
///
/// # Side effects
/// Reads four status words and may post one actor event.
///
/// # Safety
/// `object` must be live.
///
/// # Confidence
/// high - every test and the final event store are explicit.
pub unsafe fn wm_attach_event_gate(object: usize) -> u32 {
    if platform::call2(FUN_80056CF0, object as u32, 0xA7) != 0 {
        return 0;
    }
    if (DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
        return 0;
    }
    if (DaPlBase::at(object as usize).flags_10d8() & 0x40) != 0 {
        return 0;
    }
    if platform::call1(FUN_8005E300, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    vcall60_2(object, 0x294, WM_EVENT_80376DC4 as u32, 0);
    1
}

/// Puts a player on Yoshi: fails when the player already rides something,
/// otherwise stores the rider at `+0x1524`, sets the player number and state.
///
/// `source+0x1008` must be zero. The source's name byte selects the attach
/// variant, its `+0x24` word is copied into the target, and `*source` becomes
/// the new `+0x1524` secondary slot. The `flag` argument chooses between the
/// sound cue and the actor's `+0x444` angle slot.
///
/// # Original
/// - Ghidra: `FUN_8014EA30` at `0x8014EA30` (324 bytes)
/// - Symbol: `daYoshi_c::fn_8014eb70( dAcPy_c*, int )`
/// - Evidence: `work/ghidra/main-gb/export/8014ea30_FUN_8014ea30.c`
///
/// # Arguments
/// * `object` - attach controller.
/// * `source` - candidate actor providing the name, flags and first word.
/// * `flag` - `0` plays the sound cue; non-zero reads the actor angle slot.
///
/// # Returns
/// `1` when the attach completed, `0` when `source+0x1008` was non-zero.
///
/// # Side effects
/// Writes the variant, target word, secondary slot and facing; may post an
/// event and play a sound.
///
/// # Safety
/// Both objects must be live and the target at `+0x14D8` must be readable.
///
/// # Confidence
/// high - all branches and stores are explicit; only the semantic names
/// ("candidate", "variant") are inferred from the attach call shape.
pub unsafe fn wm_attach_complete(object: usize, source: usize, flag: u32) -> u32 {
    if DaPlBase::at(source).unk_1008() != 0 {
        return 0;
    }
    platform::call1(FUN_8012E5A0, source as u32);
    let name = vcall60_0(source, 0x6C) as usize;
    platform::call2(FUN_8014EC40, object as u32, platform::read_u8(name) as u32);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_24(platform::call1(FUN_80056E30, source as u32));
    DaYoshi::at(object).set_unk_1524(FBase::at(source).id());
    platform::call2(FUN_80056C70, object as u32, 0x4C);
    vcall60_2(object, 0x294, WM_EVENT_80376B88 as u32, 0);
    DActor::at(object as usize).set_facing(DActor::at(source as usize).facing());
    if flag == 0 {
        platform::call3(FUN_80057E70, object as u32, 0xC1, 0);
        let name = vcall60_0(source, 0x6C) as usize;
        platform::call5(
            FUN_800D8BB0,
            platform::read_u32(SDA_5678_WORD),
            platform::read_u8(name) as i8 as i32 as u32,
            7,
            0,
            0,
        );
    } else {
        let angle = vcall60_0(object, 0x444);
        DBaseActor::at(object as usize).angle().set_y((angle as u16) as i16);
    }
    platform::call2(FUN_801399A0, source as u32, object as u32);
    1
}

/// Takes the rider off Yoshi and clears `+0x1524`.
///
/// Clears the target's `+0x24`, optionally confirms the attach through
/// `0x8014EFB0`, posts either the attach-failed event or `0x80376AC8`,
/// resets the variant to `0xFF`, calls `0x80060FE0` and clears status `0x4C`.
///
/// # Original
/// - Ghidra: `FUN_8014EB80` at `0x8014EB80` (188 bytes)
/// - Symbol: `daYoshi_c::setRideOffPlayer()`
/// - Evidence: `work/ghidra/main-gb/export/8014eb80_FUN_8014eb80.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears target fields, may post an event, resets the variant and the
/// secondary slot.
///
/// # Safety
/// `object` and its `+0x14D8` target must be live.
///
/// # Confidence
/// high - every call and store is explicit.
pub unsafe fn wm_attach_cancel(object: usize) {
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_24(0);
    if crate::platform::call1(FUN_8004DD00, object as u32) == 0 {
        let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
        if handle != 0 && platform::call2(FUN_8014EFB0, object as u32, 0) != 0 {
            platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376F08 as u32);
        }
        vcall60_2(object, 0x294, WM_EVENT_80376AC8 as u32, 0);
    }
    platform::call2(FUN_8014EC40, object as u32, 0xFF);
    platform::call1(FUN_80060FE0, object as u32);
    platform::call2(FUN_80056CB0, object as u32, 0x4C);
    DaYoshi::at(object).set_unk_1524(0);
}

/// Sets Yoshi's player number (`+0x38D`), also for his model and sounds.
///
/// `0xFF` selects the neutral branch: clears the mode word, zeroes `+0x284`,
/// requests sound id `0` and sets `+0x38E = 4` only when status `0x65` is
/// clear. Any other value copies the signed variant into `+0xEA4`/`+0x284`,
/// requests the matching sound id and sets `+0x38E = 2`.
///
/// # Original
/// - Ghidra: `FUN_8014EC40` at `0x8014EC40` (160 bytes)
/// - Symbol: `daYoshi_c::changePlrNo(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8014ec40_FUN_8014ec40.c`
///
/// # Arguments
/// * `object` - attach controller.
/// * `variant` - variant byte; `0xFF` means "none".
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38D`, the target's `+0x150`, `+0xEA4`, `+0x284`, `+0xE44` and
/// `+0x38E`.
///
/// # Safety
/// `object` and its `+0x14D8` target must be live.
///
/// # Confidence
/// high - both arms and the signed comparison are explicit.
pub unsafe fn wm_set_attach_variant(object: usize, variant: u8) {
    DActor::at(object as usize).set_owner_player((variant) as i8);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_150(variant);
    let current = (DActor::at(object as usize).owner_player() as u8) as i8;
    if current == -1 {
        DaPlBase::at(object).set_unk_ea4(0xFFFF_FFFF);
        DActor::at(object).bc().set_unk_98(0);
        DaPlBase::at(object as usize).set_unk_e44(platform::call1(FUN_80069530, 0));
        if platform::call2(FUN_80056CF0, object as u32, 0x65) == 0 {
            DActor::at(object as usize).set_exec_stop_mask(4);
        }
    } else {
        DaPlBase::at(object).set_unk_ea4(current as i32 as u32);
        DActor::at(object).bc().set_unk_98(current as u8);
        DaPlBase::at(object as usize).set_unk_e44(platform::call1(FUN_80069530, current as i32 as u32));
        DActor::at(object as usize).set_exec_stop_mask(2);
    }
}

/// The button for Yoshi's tongue: when allowed, starts the tongue.
///
/// The body only runs when `0x8005E630(+0xEA4)` is non-zero and status bits
/// `0xB1`/`0xAE` allow it. A live `0x8014E9B0` result is given `+0xEA4` action
/// `6`; a live `+0x1520` handle posts `0x80376F08`, and a zero `+0x1538`
/// posts `0x80376EC8`.
///
/// # Original
/// - Ghidra: `FUN_8014EE10` at `0x8014EE10` (212 bytes)
/// - Symbol: `daYoshi_c::setEatAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014ee10_FUN_8014ee10.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// `1` when an event was posted, otherwise `0`.
///
/// # Side effects
/// May set another actor's action, post one event, and read four fields.
///
/// # Safety
/// `object` must be live; the result of `0x8014E9B0` must be null or a live
/// actor.
///
/// # Confidence
/// high - the guard order and both events are explicit.
pub unsafe fn wm_attach_confirm(object: usize) -> u32 {
    if platform::call1(FUN_8005E630, (object + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xB1) == 0 {
        return 0;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0xAE) != 0 {
        return 0;
    }
    let other = platform::call1(FUN_8014E9B0, object as u32);
    if other != 0 {
        platform::call2(FUN_8005E3B0, other.wrapping_add(0xEA4), 6);
    }
    if platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520()) != 0 {
        platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376F08 as u32);
        return 1;
    }
    if crate::game::layouts::DaYoshi::at(object as usize).unk_1538() == 0 {
        platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376EC8 as u32);
        return 1;
    }
    0
}

/// Chooses the attach outcome by comparing two angle conversions.
///
/// Copies `+0x38D` to `+0x1541` and `+0x348` to `+0x1540`, clears status
/// `0xB0`, converts the saved `+0x102` angle and the actor's `+0x444` result
/// with `0x802DE514`, then calls `0x8014F3D0` when the first is smaller and
/// `0x8014F470` otherwise. Finally seeds `+0x1530 = 10` and `+0x17BC = 0`.
///
/// # Original
/// - Ghidra: `FUN_8014F0C0` at `0x8014F0C0` (160 bytes)
/// - Symbol: `daYoshi_c::initializeState_Eat()`
/// - Evidence: `work/ghidra/main-gb/export/8014f0c0_FUN_8014f0c0.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two variant copies, one status clear, one virtual call and two field writes.
///
/// # Safety
/// `object` must be live and its target's `+0x444` slot must accept the
/// `+0x1540` byte.
///
/// # Confidence
/// high - the comparison and both branches are explicit.
pub unsafe fn wm_attach_choose_result(object: usize) {
    DaYoshi::at(object).set_unk_1541((DActor::at(object as usize).owner_player() as u8));
    platform::call2(FUN_80056C70, object as u32, 0xB0);
    DaYoshi::at(object).set_unk_1540(DActor::at(object as usize).facing());
    let saved = platform::call1(
        FUN_802DE514,
        DBaseActor::at(object as usize).angle().y() as i32 as u32,
    ) as i32;
    let current = vcall60_1(object, 0x444, DaYoshi::at(object).unk_1540() as u32) as u16 as i16;
    let converted = platform::call1(FUN_802DE514, current as i32 as u32) as i32;
    if saved < converted {
        platform::call1(FUN_8014F3D0, object as u32);
    } else {
        platform::call1(FUN_8014F470, object as u32);
    }
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_1530(10);
    DaYoshi::at(object).set_unk_17bc(0);
}

/// Clears four attach action bits and releases the target's lift flag.
///
/// # Original
/// - Ghidra: `FUN_8014F200` at `0x8014F200` (132 bytes)
/// - Symbol: `daYoshi_c::finalizeState_Eat()`
/// - Evidence: `work/ghidra/main-gb/export/8014f200_FUN_8014f200.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears status bits `0xAF`, `0xB0`, `0xB3` and `3`, clears target bit `3`
/// of `+0x17C`, calls target slot `+0x68` with `0.0`, then calls
/// `0x8014F160`.
///
/// # Safety
/// `object` and its `+0x14D8` target must be live.
///
/// # Confidence
/// high - all five clears and the virtual call are explicit.
pub unsafe fn wm_attach_clear_flags(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0xAF);
    platform::call2(FUN_80056CB0, object as u32, 0xB0);
    platform::call2(FUN_80056CB0, object as u32, 0xB3);
    platform::call2(FUN_80056CB0, object as u32, 3);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_17c(DPyMdlBase::at(target).unk_17c() & 0xFFFF_FFF7);
    vcall_f64(target, 0x68, platform::read_f32(R2_5668_ZERO) as f64);
    platform::call1(FUN_8014F160, object as u32);
}

/// Raises the attached target, waits nine units, then restores its height.
///
/// State `+0x1550` is a two-step lift: state `1` verifies the target is within
/// nine units, stores the target height in `+0x1554` and calls the target's
/// `+0x8C` or `+0x90` slot with `0.0`; state `2` counts `+0x154C` down and
/// restores the saved height through the same slot pair.
///
/// # Original
/// - Ghidra: `FUN_8014F290` at `0x8014F290` (308 bytes)
/// - Symbol: `daYoshi_c::calcOpenMouth()`
/// - Evidence: `work/ghidra/main-gb/export/8014f290_FUN_8014f290.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// `1` when `+0x1550` is non-zero, otherwise `0`.
///
/// # Side effects
/// Advances the lift state, writes `+0x1554` and calls one target virtual slot.
///
/// # Safety
/// `object` and its `+0x14D8` target must be live; the target's `+0x60`
/// interface must be readable.
///
/// # Confidence
/// high - both states, the timer and the return expression are explicit.
pub unsafe fn wm_attach_target_lift(object: usize) -> u32 {
    let target = DaYoshi::at(object).unk_14d8() as usize;
    let state = crate::game::layouts::DaYoshi::at(object as usize).unk_1550();
    if state == 1 {
        if call_f64_u32(
            FUN_801690E0,
            read_f32(R2_55D4_NINE) as f64,
            (target + 0x60) as u32,
        ) != 0
        {
            crate::game::layouts::DaYoshi::at(object as usize).set_unk_1550(2);
            let height = call_u32_f32(FUN_801680C0, (target + 0x60) as u32);
            DaYoshi::at(object).set_unk_1554(height);
            if platform::call1(FUN_800D5BE0, target as u32) == 0 {
                vcall_f64(target, 0x8C, 0.0);
            } else {
                vcall_f64(target, 0x90, 0.0);
            }
        }
    } else if state == 2 {
        if crate::game::layouts::DaYoshi::at(object as usize).unk_154c() != 0 {
            crate::game::layouts::DaYoshi::at(object as usize).set_unk_154c(crate::game::layouts::DaYoshi::at(object as usize).unk_154c().wrapping_sub(1));
        }
        if crate::game::layouts::DaYoshi::at(object as usize).unk_154c() == 0 {
            crate::game::layouts::DaYoshi::at(object as usize).set_unk_1550(0);
            let height = DaYoshi::at(object).unk_1554() as f64;
            if platform::call1(FUN_800D5BE0, target as u32) == 0 {
                vcall_f64(target, 0x8C, height);
            } else {
                vcall_f64(target, 0x90, height);
            }
        }
    }
    let state = crate::game::layouts::DaYoshi::at(object as usize).unk_1550();
    (state.wrapping_neg() | state) >> 31
}

/// Marks the attach as committed, seeds the target and plays the cue.
///
/// Sets status `0xAF`, sets target bit `3` of `+0x17C`, calls target slot
/// `+0x64` with three zero/constant floats and id `0x60`, stores `1`/`70.0f`
/// into the target's `+0x294`/`+0x298`, sets `+0x151C = 1` and posts cue
/// `0x15A`.
///
/// # Original
/// - Ghidra: `FUN_8014F470` at `0x8014F470` (208 bytes)
/// - Symbol: `daYoshi_c::setEatAction_Start()`
/// - Evidence: `work/ghidra/main-gb/export/8014f470_FUN_8014f470.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three target writes, one status set, one cue and one virtual call.
///
/// # Safety
/// `object` and its target must be live; the target's `+0x64` slot must accept
/// three doubles and an id.
///
/// # Confidence
/// high - both float arms, the target stores and the cue are explicit.
pub unsafe fn wm_attach_committed(object: usize) {
    platform::call2(FUN_80056C70, object as u32, 0xAF);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_17c(DPyMdlBase::at(target).unk_17c() | 8);
    if (DaPlBase::at(object as usize).flags_10d4() & 1) == 0 {
        vcall_f64_f64_f64_u32(
            target,
            0x64,
            read_f32(G_803716E4) as f64,
            read_f32(G_803716E8) as f64,
            read_f32(G_803716EC) as f64,
            0x60,
        );
    } else {
        vcall_f64_f64_f64_u32(
            target,
            0x64,
            read_f32(G_8037124C) as f64,
            0.0,
            0.0,
            0x60,
        );
    }
    DPyMdlBase::at(target).set_unk_294(1);
    DPyMdlBase::at(target).set_unk_298(platform::read_u32(R2_6028_70));
    DaYoshi::at(object).set_unk_151c(1);
    platform::call3(FUN_80057E70, object as u32, 0x15A, 0);
}

/// What was caught is now in Yoshi's mouth.
///
/// Clears status `0xB0`, marks the live `+0x1520` handle as kind `2` through
/// `+0x36C` and `0x80150760`, stores `2` in the target's `+0x294`, clears
/// `0xAF`, and when `0x80150650` reports exhaustion sets `0xB3`, `3` and
/// `0xC6`.
///
/// # Original
/// - Ghidra: `FUN_8014F590` at `0x8014F590` (160 bytes)
/// - Symbol: `daYoshi_c::setEatActorMouthIn()`
/// - Evidence: `work/ghidra/main-gb/export/8014f590_FUN_8014f590.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Status clears/sets, one target kind write and one target state write.
///
/// # Safety
/// `object` and its `+0x14D8` target must be live.
///
/// # Confidence
/// high - every test, call and store is explicit.
pub unsafe fn wm_attach_settle(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0xB0);
    let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
    if handle != 0 {
        DActor::at(handle as usize).set_unk_36c(2);
        platform::call2(FUN_80150760, object as u32, handle);
    }
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_294(2);
    platform::call2(FUN_80056CB0, object as u32, 0xAF);
    if platform::call1(FUN_80150650, object as u32) != 0 {
        platform::call2(FUN_80056C70, object as u32, 0xB3);
        platform::call2(FUN_80056C70, object as u32, 3);
        platform::call2(FUN_80056C70, object as u32, 0xC6);
    }
}

/// Follows the attached target and swaps in the next handle.
///
/// A zero `+0x1520` handle is cleared and reports `0x80376E88`. Otherwise the
/// target height is subtracted from nine, the result (when below ten) is
/// stored in `+0x1548`, and `0x8014F590` runs when the distance test succeeds.
/// A target kind of `4` or `5` releases the handle and asks `0x80064610` for
/// the next one (`0x13`, `variant << 4`, or `<< 4 | 1`).
///
/// # Original
/// - Ghidra: `FUN_8014F840` at `0x8014F840` (356 bytes)
/// - Symbol: `daYoshi_c::EatAction_SuccessEat()`
/// - Evidence: `work/ghidra/main-gb/export/8014f840_FUN_8014f840.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0x1520`, set `+0x1530`, release the handle, allocate a new
/// handle and post `0x80376E88`.
///
/// # Safety
/// `object` and its target must be live; the `0x80064610` result must be a
/// readable pointer when a new handle is requested.
///
/// # Confidence
/// medium - all branches and handle swaps are explicit; `0x80064610` is
/// printed as `void`, but every caller uses its result as a pointer, so the
/// Rust keeps the `r3` return through `platform::call5`.
pub unsafe fn wm_attach_follow(object: usize) {
    let target = DaYoshi::at(object).unk_14d8() as usize;
    let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
    if handle == 0 {
        DaYoshi::at(object).set_unk_1520(0);
        platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376E88 as u32);
        return;
    }
    let height = call_u32_f32(FUN_80168080, (target + 0x60) as u32) as f64;
    let remaining = (read_f32(R2_55D4_NINE) as f64 - height) as i32;
    if remaining < 10 {
        crate::game::layouts::DaYoshi::at(object as usize).set_unk_1530((remaining) as u32);
    }
    if call_f64_u32(
        FUN_801690E0,
        read_f32(R2_55D4_NINE) as f64,
        (target + 0x60) as u32,
    ) != 0
    {
        crate::game::layouts::DaYoshi::at(object as usize).set_unk_1530(0);
        wm_attach_settle(object);
    }
    if platform::call1(FUN_80169020, (target + 0x60) as u32) == 0 {
        return;
    }
    let kind = DActor::at(handle as usize).unk_36d() as i8;
    if kind == 4 {
        platform::call1(FUN_80162510, handle);
        DaYoshi::at(object).set_unk_1520(0);
        let next = platform::call5(
            FUN_80064610,
            0x13,
            ((DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32) << 4,
            0,
            0,
            0,
        ) as usize;
        DaYoshi::at(object).set_unk_1520(FBase::at(next).id());
    } else if kind == 5 {
        platform::call1(FUN_80162510, handle);
        DaYoshi::at(object).set_unk_1520(0);
        let next = platform::call5(
            FUN_80064610,
            0x13,
            (((DActor::at(object as usize).owner_player() as u8) as i8 as i32 as u32) << 4) | 1,
            0,
            0,
            0,
        ) as usize;
        DaYoshi::at(object).set_unk_1520(FBase::at(next).id());
    }
    platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376E88 as u32);
}

/// Finishes the attach when the target is within range, or selects the next
/// candidate.
///
/// The `44.0` distance test selects the direct path: `0x8014ED00` when the
/// target is at least `45.0` away and no retry is pending, otherwise
/// `0x801504D0` when the target is ready. The near path calls
/// `0x80150830`/`0x80150150`, posts cue `0xBD` and clears the target state.
///
/// # Original
/// - Ghidra: `FUN_8014FAD0` at `0x8014FAD0` (228 bytes)
/// - Symbol: `daYoshi_c::eatDrinkBigCommonAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014fad0_FUN_8014fad0.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May post an event, release the target, play cue `0xBD`, or select the next
/// candidate.
///
/// # Safety
/// `object` and its target must be live; the `+0x1520` handle may be zero.
///
/// # Confidence
/// high - both range branches and all call orders are explicit.
pub unsafe fn wm_attach_range_check(object: usize) {
    let target = DaYoshi::at(object).unk_14d8() as usize;
    let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
    if call_f64_u32(
        FUN_801690E0,
        read_f32(R2_55C4_44) as f64,
        (target + 0x60) as u32,
    ) == 0
    {
        if platform::call1(FUN_80150650, object as u32) == 0 {
            let distance = call_u32_f32(FUN_80168080, (target + 0x60) as u32) as f64;
            if read_f32(R2_55C0_45) as f64 <= distance {
                platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376E88 as u32);
            }
        } else if platform::call1(FUN_80169020, (target + 0x60) as u32) != 0 {
            platform::call1(FUN_801504D0, object as u32);
        }
    } else {
        platform::call2(FUN_80150830, object as u32, handle);
        platform::call1(FUN_80150150, object as u32);
        platform::call3(FUN_80057E70, object as u32, 0xBD, 0);
        DPyMdlBase::at(target).set_unk_294(0);
    }
}

/// Begins a new attach phase and seeds the target's owner word.
///
/// Copies the variant to `+0x1541`, the facing to `+0x1540`, clears
/// `+0x1530`, writes `*object` into a live target's `+0x368`, notifies it
/// through `0x801506A0`, calls [`wm_attach_settle`], sets target bit `3` of
/// `+0x17C`, runs `0x8014F630(object, 1)` and seeds `+0x1548 = 5` when no
/// retry is pending.
///
/// # Original
/// - Ghidra: `FUN_8014FDB0` at `0x8014FDB0` (168 bytes)
/// - Symbol: `daYoshi_c::initializeState_EatMouth()`
/// - Evidence: `work/ghidra/main-gb/export/8014fdb0_FUN_8014fdb0.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Several field writes and four calls, including one target notification.
///
/// # Safety
/// `object` and its target must be live.
///
/// # Confidence
/// high - the pointer-typed `param_1` offsets decode to the same `+0x15xx`
/// fields used by the other attach helpers; every store is explicit.
pub unsafe fn wm_attach_begin(object: usize) {
    platform::call2(FUN_80056C70, object as u32, 0xB4);
    DaYoshi::at(object).set_unk_1541((DActor::at(object as usize).owner_player() as u8));
    DaYoshi::at(object).set_unk_1540(DActor::at(object as usize).facing());
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_1530(0);
    let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
    if handle != 0 {
        DActor::at(handle as usize).set_unk_368(FBase::at(object).id());
        platform::call2(FUN_801506A0, object as u32, handle);
    }
    wm_attach_settle(object);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_17c(DPyMdlBase::at(target).unk_17c() | 8);
    platform::call2(FUN_8014F630, object as u32, 1);
    if platform::call1(FUN_80150650, object as u32) == 0 {
        crate::game::layouts::DaYoshi::at(object as usize).set_unk_1548(5);
    }
}

/// Clears the target's lift bit and releases the handle.
///
/// Clears target bit `4` of `+0x17C`, calls target slot `+0x68` with `0.0`,
/// confirms the attach through `0x8014EFB0` when `+0x1534` is zero and the
/// handle is live, and clears the target's `+0x294` when no handle remains.
///
/// # Original
/// - Ghidra: `FUN_8014FF80` at `0x8014FF80` (148 bytes)
/// - Symbol: `daYoshi_c::finalizeState_EatOut()`
/// - Evidence: `work/ghidra/main-gb/export/8014ff80_FUN_8014ff80.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two target clears and one confirmation call.
///
/// # Safety
/// `object` and its target must be live.
///
/// # Confidence
/// high - the two handle lookups and the bit clear are explicit.
pub unsafe fn wm_attach_release(object: usize) {
    let target = DaYoshi::at(object).unk_14d8() as usize;
    DPyMdlBase::at(target).set_unk_17c(DPyMdlBase::at(target).unk_17c() & 0xFFFF_FFEF);
    vcall_f64(target, 0x68, platform::read_f32(R2_5668_ZERO) as f64);
    if DaYoshi::at(object).unk_1534() == 0
        && platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520()) != 0
    {
        platform::call2(FUN_8014EFB0, object as u32, 0);
    }
    if platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520()) == 0 {
        DPyMdlBase::at(target).set_unk_294(0);
    }
}

/// Part of Yoshi spitting out: at the right animation frame, releases what is in
/// his mouth.
///
/// Calls actor slot `+0x448`, tests the target against `8.0`, sets
/// `+0x1534 = 1`, marks the handle kind `4`, and on a positive
/// `0x801507C0` result calls `0x80150020` and `0x80150150`. It finally posts
/// `0x80376E88` when the target's `+0x60` interface reports ready.
///
/// # Original
/// - Ghidra: `FUN_80150090` at `0x80150090` (184 bytes)
/// - Symbol: `daYoshi_c::executeState_EatOut()`
/// - Evidence: `work/ghidra/main-gb/export/80150090_FUN_80150090.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May mark the handle, release the target and post one event.
///
/// # Safety
/// `object` and its target must be live.
///
/// # Confidence
/// high - the distance test, handle write and call order are explicit.
pub unsafe fn wm_attach_finish(object: usize) {
    vcall60_0(object, 0x448);
    let target = DaYoshi::at(object).unk_14d8() as usize;
    if call_f64_u32(
        FUN_801690E0,
        read_f32(R2_560C_EIGHT) as f64,
        (target + 0x60) as u32,
    ) != 0
    {
        DaYoshi::at(object).set_unk_1534(1);
        let handle = platform::call1(FUN_80162D00, DaYoshi::at(object).unk_1520());
        if handle != 0 {
            DActor::at(handle as usize).set_unk_36c(4);
            if platform::call2(FUN_801507C0, object as u32, handle) != 0 {
                platform::call1(FUN_80150020, object as u32);
                platform::call1(FUN_80150150, object as u32);
            }
        }
    }
    if platform::call1(FUN_80169020, (target + 0x60) as u32) != 0 {
        platform::call2(FUN_8014ED00, object as u32, WM_EVENT_80376E88 as u32);
    }
}

/// Runs the secondary-target confirm/retry branch.
///
/// The body is gated on a non-zero `+0x1524`. Status `0x8B` takes the retry
/// branch: clear `0x8B` and call actor slot `+0x3F4` with `(0, 4)`. Otherwise
/// status `0x8C` selects either the confirm call or a clear plus target slot
/// `+0x404` with `4.0`.
///
/// # Original
/// - Ghidra: `FUN_80150AB0` at `0x80150AB0` (196 bytes)
/// - Symbol: `daYoshi_c::selectAction()`
/// - Evidence: `work/ghidra/main-gb/export/80150ab0_FUN_80150ab0.c`
///
/// # Arguments
/// * `object` - attach controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One status clear, one confirm call or one virtual call.
///
/// # Safety
/// `object` must be live and the selected virtual slot must accept its
/// arguments.
///
/// # Confidence
/// high - the nested status tests and both virtual calls are explicit.
pub unsafe fn wm_attach_secondary_update(object: usize) {
    if DaYoshi::at(object).unk_1524() == 0 {
        return;
    }
    if platform::call2(FUN_80056CF0, object as u32, 0x8B) == 0 {
        if platform::call2(FUN_80056CF0, object as u32, 0x8C) == 0 {
            platform::call1(FUN_8014EE10, object as u32);
        } else {
            platform::call2(FUN_80056CB0, object as u32, 0x8C);
            if (DaPlBase::at(object as usize).flags_10d4() & 1) != 0 {
                vcall60_f64(object, 0x404, read_f32(R2_5610_FOUR) as f64);
            }
        }
    } else {
        platform::call2(FUN_80056CB0, object as u32, 0x8B);
        vcall60_2(object, 0x3F4, 0, 4);
    }
}

/// Clears action bit `0` and restarts the actor's fall/landing step.
///
/// Clears bit `0` of `+0x10D4`, runs `0x80057860`, `0x8004C480` and the
/// actor's `+0x44C` slot.
///
/// # Original
/// - Ghidra: `FUN_8014CD70` at `0x8014CD70` (84 bytes)
/// - Symbol: `daYoshi_c::setJumpCommonBase()`
/// - Evidence: `work/ghidra/main-gb/export/8014cd70_FUN_8014cd70.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one action bit and calls three helpers/slots.
///
/// # Safety
/// `param_1` must be live with a readable `+0x60` vtable.
///
/// # Confidence
/// high - the mask and the three calls are literal.
pub unsafe fn da_yoshi_set_jump_common_base(param_1: usize) {
    crate::game::layouts::DaPlBase::at(param_1 as usize).set_flags_10d4(crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0xFFFF_FFFE);
    platform::call1(FUN_80057860, param_1 as u32);
    platform::call1(FUN_8004C480, param_1 as u32);
    vcall60_0(param_1, 0x44C);
}

/// Selects the slide/skid sound parameter set from the current action.
///
/// Tests actions `0xC`, `0xD` and `0xF` and calls the `+0x14D8` controller's
/// `+0x5C` slot with the matching `0x8037xxxx` float pair, the zero float and a
/// sound id (`0x75`, `0x43`, `0x76` or `5`).
///
/// # Original
/// - Ghidra: `FUN_8014CEB0` at `0x8014CEB0` (284 bytes)
/// - Symbol: `daYoshi_c::setJumpAnm()`
/// - Evidence: `work/ghidra/main-gb/export/8014ceb0_FUN_8014ceb0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80056CF0` up to three times and one controller slot.
///
/// # Safety
/// `+0x14D8` must hold a live controller with a readable vtable.
///
/// # Confidence
/// medium - the four-way ladder and ids are literal; the float data symbols are
/// read as floats because the export casts them to `double`.
pub unsafe fn da_yoshi_set_jump_anm(param_1: usize) {
    let controller = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8() as usize;
    let zero = read_f32(R2_5668_ZERO);
    if platform::call2(FUN_80056CF0, param_1 as u32, 0xC) == 0 {
        if platform::call2(FUN_80056CF0, param_1 as u32, 0xD) == 0 {
            if platform::call2(FUN_80056CF0, param_1 as u32, 0xF) == 0 {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(G_80370E08) as f64,
                    zero as f64,
                    zero as f64,
                    5,
                );
            } else {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W95_DATA_80371354) as f64,
                    read_f32(W95_DATA_80371358) as f64,
                    zero as f64,
                    0x76,
                );
            }
        } else {
            vcall_f64_f64_f64_u32(
                controller,
                0x5C,
                read_f32(W95_DATA_803710F0) as f64,
                zero as f64,
                zero as f64,
                0x43,
            );
        }
    } else {
        vcall_f64_f64_f64_u32(
            controller,
            0x5C,
            read_f32(G_80371348) as f64,
            read_f32(G_8037134C) as f64,
            zero as f64,
            0x75,
        );
    }
}

/// Posts the `Wm_mr_yssweat` effect at the actor's current transform.
///
/// Runs `0x80057F60` with `0x15C`, fills a seven-float matrix through
/// `0x800D5790`, seeds the rotation record from `+0x348` (`0x8000` on the
/// second halfword when the byte is `1`) and posts `Wm_mr_yssweat` on the
/// `+0x1694` effect record.
///
/// # Original
/// - Ghidra: `FUN_8014CFD0` at `0x8014CFD0` (148 bytes)
/// - Symbol: `daYoshi_c::setFunbariJumpEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8014cfd0_FUN_8014cfd0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80057F60`, `0x800D5790` and one `+0xA0` slot.
///
/// # Safety
/// `+0x1694` must hold a live effect record and `+0x14D8` a live controller.
///
/// # Confidence
/// medium - the matrix size and the rotation store are literal; the buffer is
/// modelled as raw bytes because `0x800D5790` has no recovered prototype.
pub unsafe fn da_yoshi_set_funbari_jump_effect(param_1: usize) {
    platform::call3(FUN_80057F60, param_1 as u32, 0x15C, 0);
    let mut matrix = crate::platform::GuestLocal::new( [0u8; 28]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8(),
        matrix.as_mut_ptr() as u32,
        0xF,
    );
    let mut rotation = crate::platform::GuestLocal::new( [0u16; 3]);
    if crate::game::layouts::DActor::at(param_1 as usize).facing() == 1 {
        rotation[1] = 0x8000;
    }
    vcall6(
        param_1 + 0x1694,
        0xA0,
        W95_NAME_80326728 as u32,
        0,
        matrix.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        0,
    );
}

/// Runs Yoshi's three-state flutter jump machine (`calcYoshiJump`).
///
/// State `0` either forces state `4` (when `+0x152D` is clear) or, below the
/// zero height, posts the ground sound and moves to state `1`. State `1` waits
/// for the `+0xEA4` sub-controller and the `r2 - 0x55F8` height before posting
/// a sound and moving to state `2`. State `2` spawns the sweat effect,
/// scales the vertical speed, clamps the side speed `+0x110` to
/// `+/- r2 - 0x5614`, stores `+0x11C`/`+0x114`, and either keeps the state or
/// ends it depending on action bit `2`.
///
/// # Original
/// - Ghidra: `FUN_8014D070` at `0x8014D070` (596 bytes)
/// - Symbol: `daYoshi_c::calcYoshiJump()`
/// - Evidence: `work/ghidra/main-gb/export/8014d070_FUN_8014d070.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts up to three controller slots, calls `0x8004C480`, `0x80056CF0`,
/// `0x8005E580` and [`da_yoshi_set_funbari_jump_effect`]; writes `+0x152C`, `+0x152D`, `+0x110`,
/// `+0x114`, `+0x11C` and the controller's `+0x3C` slot.
///
/// # Safety
/// `param_1` and its `+0x14D8` controller must be live.
///
/// # Confidence
/// medium - every branch, store and constant is literal; the two state bytes
/// and the `+0x3C` slot role are inferred from their use.
pub unsafe fn da_yoshi_calc_yoshi_jump(param_1: usize) {
    platform::call1(FUN_8004C480, param_1 as u32);
    let controller = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8() as usize;
    let zero = read_f32(R2_5668_ZERO);
    let state = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_152c() as i8;
    if state == 0 {
        if crate::game::layouts::DaYoshi::at(param_1 as usize).unk_152d() == 0 {
            crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152c(4);
        } else if crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y() < zero {
            if platform::call2(FUN_80056CF0, param_1 as u32, 0xF) == 0 {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W93_DATA_80370E14) as f64,
                    read_f32(R2_562C_TEN) as f64,
                    zero as f64,
                    6,
                );
            } else {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W95_DATA_80371360) as f64,
                    read_f32(W95_DATA_80371364) as f64,
                    zero as f64,
                    0x77,
                );
            }
            crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152c(1);
        }
    } else if state == 1 {
        if crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y() < read_f32(W95_R2_55F8)
            && platform::call1(W95_FUN_8005E580, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) != 0
        {
            crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152d(0);
            crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152c(2);
            vcall_f64_f64_f64_u32(
                controller,
                0x5C,
                read_f32(W95_DATA_80371324) as f64,
                read_f32(W95_DATA_80371328) as f64,
                zero as f64,
                0x72,
            );
        }
    } else if state == 2 {
        da_yoshi_set_funbari_jump_effect(param_1);
        let mut height = crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y();
        if crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y() < zero {
            height = zero;
        }
        let _ = vcall_f64(
            controller,
            0x3C,
            (height * read_f32(R2_5658_HALF)) as f64,
        );
        let limit = read_f32(W95_R2_5614);
        if limit < crate::game::layouts::DBaseActor::at(param_1 as usize).forward_speed_target().abs() {
            if crate::game::layouts::DBaseActor::at(param_1 as usize).forward_speed_target() <= zero {
                crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(-limit);
            } else {
                crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(limit);
            }
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_accel(f32::from_bits(platform::read_u32(W95_R2_55F4)));
        }
        if crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y() <= read_f32(W95_R2_55F0) {
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_gravity(f32::from_bits(platform::read_u32(W95_R2_55E8)));
        } else {
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_gravity(f32::from_bits(platform::read_u32(W95_R2_55EC)));
        }
        if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 2) == 0 {
            if platform::call1(W95_FUN_8005E580, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
                || read_f32(W95_R2_55E4) < crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y()
            {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W93_DATA_80370E14) as f64,
                    read_f32(R2_562C_TEN) as f64,
                    zero as f64,
                    6,
                );
                crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152c(4);
            }
        } else {
            crate::game::layouts::DaYoshi::at(param_1 as usize).set_unk_152c(4);
        }
    }
}

/// Runs the slide/skid action and its two sub-steps.
///
/// Calls the actor's `+0x448` slot and `0x8014E4E0`; when that returns zero it
/// issues sub-controller event `1` for action bits `0x60`, runs
/// [`da_yoshi_calc_yoshi_jump`], and for action bit `0` calls `0x8004CE00`, then either the
/// `+0x374` slot or the `0x80376C84`/`0x80376CC4` event ladder. The `0xF`
/// action posts event `0x80376CC4` with argument `2`; a zero `+0x10C` with
/// action `0xD` clear posts the `0x80370E20` pair and event `0x80376C84`.
///
/// # Original
/// - Ghidra: `FUN_8014D2D0` at `0x8014D2D0` (460 bytes)
/// - Symbol: `daYoshi_c::updateJumpAction()`
/// - Evidence: `work/ghidra/main-gb/export/8014d2d0_FUN_8014d2d0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8014E4E0`, `0x8005E460`, `0x8004CE00`, `0x80056CF0`,
/// `0x8014C500` and `0x8005E580`; posts controller slots and `+0x294` events.
///
/// # Safety
/// `param_1`, its `+0x14D8` controller and its `+0x60` vtable must be live.
///
/// # Confidence
/// medium - the ladder is literal; `0x8014C500` is only identified by address.
pub unsafe fn da_yoshi_update_jump_action(param_1: usize) {
    wm_actor_vcall0(param_1, 0x448);
    if platform::call1(W95_FUN_8014E4E0, param_1 as u32) != 0 {
        return;
    }
    if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x60) != 0 {
        platform::call2(FUN_8005E460, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32, 1);
    }
    da_yoshi_calc_yoshi_jump(param_1);
    if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 1) == 0 {
        return;
    }
    platform::call2(W95_FUN_8004CE00, param_1 as u32, 1);
    if platform::call2(FUN_80056CF0, param_1 as u32, 0xF) != 0 {
        wm_actor_vcall2(param_1, 0x294, W95_DATA_80376CC4 as u32, 2);
        return;
    }
    if vcall60_0(param_1, 0x374) != 0 {
        return;
    }
    crate::game::layouts::DBaseActor::at(param_1 as usize).angle().set_x((0) as i16);
    let controller = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8() as usize;
    let zero = read_f32(R2_5668_ZERO);
    if platform::call2(FUN_80056CF0, param_1 as u32, 0xA) == 0
        || (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d8() & 0x20) == 0
    {
        if crate::game::layouts::DBaseActor::at(param_1 as usize).forward_speed() == zero {
            if platform::call2(FUN_80056CF0, param_1 as u32, 0xD) == 0 {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W95_DATA_80370E20) as f64,
                    read_f32(W95_DATA_80370E24) as f64,
                    zero as f64,
                    7,
                );
            } else {
                vcall_f64_f64_f64_u32(
                    controller,
                    0x5C,
                    read_f32(W95_DATA_80371108) as f64,
                    zero as f64,
                    zero as f64,
                    0x45,
                );
            }
            wm_actor_vcall2(param_1, 0x294, W95_DATA_80376C84 as u32, 0);
        } else {
            platform::call1(W95_FUN_8014C500, param_1 as u32);
        }
    } else {
        wm_actor_vcall2(param_1, 0x294, W95_DATA_80376C84 as u32, 1);
    }
}

/// Resets the slide/skid action and posts action `0xB2`.
///
/// # Original
/// - Ghidra: `FUN_8014D720` at `0x8014D720` (56 bytes)
/// - Symbol: `daYoshi_c::finalizeState_Fall()`
/// - Evidence: `work/ghidra/main-gb/export/8014d720_FUN_8014d720.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80047D10` and `0x80056CB0`.
///
/// # Safety
/// `param_1` must be live.
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn da_yoshi_finalize_state_fall(param_1: usize) {
    platform::call1(W95_FUN_80047D10, param_1 as u32);
    platform::call2(FUN_80056CB0, param_1 as u32, 0xB2);
}

/// Drives the airborne slide pose and the water-splash event.
///
/// Clears action `0xF` when the controller's `+0x160` bit `0` is clear, then,
/// below the zero height, posts action `0xAA` and, when the sub-controller and
/// `0x80047F10` are both idle, sends the `{0x803089B0, height, 0, 1}` record to
/// event `0x80376C04`.
///
/// # Original
/// - Ghidra: `FUN_8014DAB0` at `0x8014DAB0` (244 bytes)
/// - Symbol: `daYoshi_c::executeState_SitJump()`
/// - Evidence: `work/ghidra/main-gb/export/8014dab0_FUN_8014dab0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x44C` slot, `0x8004C480`, `0x8004B730`, `0x8004C310`,
/// [`da_yoshi_update_jump_action`], `0x80056CB0`, `0x8005E580` and `0x80047F10`.
///
/// # Safety
/// `param_1`, its controller and its sub-controller must be live.
///
/// # Confidence
/// medium - the ladder is literal; the four-word event record is rebuilt from
/// the stack stores.
pub unsafe fn da_yoshi_execute_state_sit_jump(param_1: usize) {
    platform::call0(FUN_8004C480);
    vcall60_0(param_1, 0x44C);
    platform::call1(FUN_8004B730, param_1 as u32);
    platform::call1(FUN_8004C310, param_1 as u32);
    da_yoshi_update_jump_action(param_1);
    let controller = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8() as usize;
    if (DPyMdlBase::at(controller).unk_160() & 1) == 0 {
        platform::call2(FUN_80056CB0, param_1 as u32, 0xF);
    }
    if crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y() < read_f32(R2_5668_ZERO) {
        platform::call2(FUN_80056CB0, param_1 as u32, 0xAA);
        if platform::call1(FUN_8005E830, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0
            && platform::call1(W95_FUN_80047F10, param_1 as u32) == 0
        {
            let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
            record[0] = G_803089B0 as u32;
            record[1] = crate::game::layouts::DBaseActor::at(param_1 as usize).speed().y().to_bits();
            record[2] = 0;
            record[3] = 1;
            wm_actor_vcall2(param_1, 0x294, W95_DATA_80376C04 as u32, record.as_ptr() as u32);
        }
    }
}

/// Captures the current transform into the slide record.
///
/// When `+0x10C` is non-zero and action bit `0x4000` is clear, fills a
/// five-float record through `0x800D5790`, hands it to `0x8004CFD0` and runs
/// `0x8004CA60`.
///
/// # Original
/// - Ghidra: `FUN_8014DEF0` at `0x8014DEF0` (104 bytes)
/// - Symbol: `daYoshi_c::setCrouchSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8014def0_FUN_8014def0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D5790`, `0x8004CFD0` and `0x8004CA60`.
///
/// # Safety
/// `+0x14D8` must hold a live controller.
///
/// # Confidence
/// high - the guard, buffer and three calls are literal.
pub unsafe fn da_yoshi_set_crouch_smoke_effect(param_1: usize) {
    if crate::game::layouts::DBaseActor::at(param_1 as usize).forward_speed() != read_f32(R2_5668_ZERO)
        && (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x4000) == 0
    {
        let mut record = crate::platform::GuestLocal::new( [0u8; 20]);
        platform::call3(
            FUN_800D5790,
            crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8(),
            record.as_mut_ptr() as u32,
            1,
        );
        platform::call2(FUN_8004CFD0, param_1 as u32, record.as_ptr() as u32);
        platform::call1(W95_FUN_8004CA60, param_1 as u32);
    }
}

/// Finishes the slide and falls back to the ground pose.
///
/// Posts action `0xA0`, then, unless the actor is in the `0x18000000` action
/// bits with a taken `+0x394` slot or `0x80047B70` is active, and
/// `0x8004B2F0` reports idle, either posts event `0x80376D04` with argument `1`
/// (bit `0` clear) or captures the transform with [`da_yoshi_set_crouch_smoke_effect`] and retries
/// the `+0x394` slot when the sub-controller is idle.
///
/// # Original
/// - Ghidra: `FUN_8014DF60` at `0x8014DF60` (216 bytes)
/// - Symbol: `daYoshi_c::CrouchAction_Ground()`
/// - Evidence: `work/ghidra/main-gb/export/8014df60_FUN_8014df60.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80056CB0`, the `+0x394` slot, `0x80047B70`, `0x8004B2F0`,
/// `0x8005E580` and posts one `+0x294` event.
///
/// # Safety
/// `param_1`, its `+0x60` vtable and its `+0xEA4` sub-controller must be live.
///
/// # Confidence
/// medium - the boolean ladder is literal; the two slot calls are inferred from
/// the export's dropped arguments.
pub unsafe fn da_yoshi_crouch_action_ground(param_1: usize) {
    #[cfg(feature = "guest-memory")]
    let crouching = {
        let ret = platform::call_registers(FUN_80056CB0, &[param_1 as u32, 0xa0], &[])
            .expect("status update failed");
        move || {
            let vt = platform::read_u32(param_1 + 0x60) as usize;
            platform::call2(
                platform::read_u32(vt + 0x394) as usize,
                param_1 as u32,
                ret.r4,
            )
        }
    };
    #[cfg(not(feature = "guest-memory"))]
    let crouching = {
        platform::call2(FUN_80056CB0, param_1 as u32, 0xa0);
        || vcall60_0(param_1, 0x394)
    };
    if ((crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 0x1800_0000) == 0
        || crouching() == 0)
        && platform::call1(W95_FUN_80047B70, param_1 as u32) == 0
        && platform::call1(W95_FUN_8004B2F0, param_1 as u32) == 0
    {
        if (crate::game::layouts::DaPlBase::at(param_1 as usize).flags_10d4() & 1) == 0 {
            wm_actor_vcall2(param_1, 0x294, W95_DATA_80376D04 as u32, 1);
        } else {
            crate::platform::call1(0x8014_DEF0, param_1 as u32);
            if platform::call1(
                FUN_8005E830,
                (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            ) == 0
            {
                let _ = vcall60_0(param_1, 0x394);
            }
        }
    }
}

/// Captures the landing transform and applies the landing step.
///
/// Fills a five-float record through `0x800D5790` with kind `7`, hands it to
/// `0x8004CFD0` and runs `0x8004D040`.
///
/// # Original
/// - Ghidra: `FUN_8014E0E0` at `0x8014E0E0` (76 bytes)
/// - Symbol: `daYoshi_c::setTurnSmokeEffect()`
/// - Evidence: `work/ghidra/main-gb/export/8014e0e0_FUN_8014e0e0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D5790`, `0x8004CFD0` and `0x8004D040`.
///
/// # Safety
/// `+0x14D8` must hold a live controller.
///
/// # Confidence
/// high - the three calls and the kind word are literal.
pub unsafe fn da_yoshi_set_turn_smoke_effect(param_1: usize) {
    let mut record = crate::platform::GuestLocal::new( [0u8; 20]);
    platform::call3(
        FUN_800D5790,
        crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8(),
        record.as_mut_ptr() as u32,
        7,
    );
    platform::call2(FUN_8004CFD0, param_1 as u32, record.as_ptr() as u32);
    platform::call1(FUN_8004D040, param_1 as u32);
}

/// Chooses the horizontal speed and the facing record for the current state.
///
/// Calls `0x8004C0D0` for a four-float state record. In state `2` it asks the
/// `+0xEA4` sub-controller for a lane, scales `G_SIDE_TABLE_8042B840` by either
/// the first or third component of `0x80057650` and stores `+0x110`; the
/// fourth state word goes to `+0x11C`. Other states zero `+0x110`, and either
/// copy the first state word to `+0x11C` (`0x8004B1A0` idle) or query
/// `0x80070820` with the sign of `+0x10C` and store the second or third word.
///
/// # Original
/// - Ghidra: `FUN_8014E130` at `0x8014E130` (312 bytes)
/// - Symbol: `daYoshi_c::setTurnMoveSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/8014e130_FUN_8014e130.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8004C0D0`, `0x8005E7A0`, `0x8005E610`, `0x80057650`,
/// `0x8004B1A0` and `0x80070820`; writes `+0x110` and `+0x11C`.
///
/// # Safety
/// `param_1`, its `+0xEA4` sub-controller and the `G_SIDE_TABLE_8042B840`
/// table must be readable.
///
/// # Confidence
/// medium - the branches and stores are literal; the stack record layout is
/// reconstructed from the four named words.
pub unsafe fn da_yoshi_set_turn_move_speed(param_1: usize) {
    let mut state = crate::platform::GuestLocal::at_frame(0x10, [0f32; 4]);
    platform::call2(
        W95_FUN_8004C0D0,
        param_1 as u32,
        state.as_mut_ptr() as u32,
    );
    if crate::game::layouts::DaPlBase::at(param_1 as usize).unk_14a4() == 2 {
        let mut lane = crate::platform::GuestLocal::at_frame(8, [0i32; 2]);
        if platform::call2(
            FUN_8005E7A0,
            (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
            lane.as_mut_ptr() as u32,
        ) == 0
        {
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(read_f32(R2_5668_ZERO));
        } else if platform::call1(FUN_8005E610, (param_1 + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32) == 0 {
            let source = platform::call1(FUN_80057650, param_1 as u32) as usize;
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(read_f32(G_SIDE_TABLE_8042B840 + lane[0] as usize * 4)
                    * f32::from_bits(FBase::at(source).id()));
        } else {
            let source = platform::call1(FUN_80057650, param_1 as u32) as usize;
            crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(read_f32(G_SIDE_TABLE_8042B840 + lane[0] as usize * 4)
                    * ActUnk8014e130SourceArr::at(source).unk_8());
        }
        crate::game::layouts::DBaseActor::at(param_1 as usize).set_accel(f32::from_bits(state[3].to_bits()));
        return;
    }
    crate::game::layouts::DBaseActor::at(param_1 as usize).set_forward_speed_target(read_f32(R2_5668_ZERO));
    if platform::call1(W95_FUN_8004B1A0, param_1 as u32) == 0 {
        crate::game::layouts::DBaseActor::at(param_1 as usize).set_accel(f32::from_bits(state[0].to_bits()));
        return;
    }
    let mut direction = crate::game::layouts::DActor::at(param_1 as usize).facing();
    let speed = DBaseActor::at(param_1).forward_speed();
    if speed < read_f32(R2_5668_ZERO) {
        direction = 1;
    } else if speed > read_f32(R2_5668_ZERO) {
        direction = 0;
    }
    if platform::call2(
        W95_FUN_80070820,
        (param_1 + 0x1EC) as u32,
        direction as u32,
    ) == 1
    {
        crate::game::layouts::DBaseActor::at(param_1 as usize).set_accel(f32::from_bits(state[1].to_bits()));
    } else {
        crate::game::layouts::DBaseActor::at(param_1 as usize).set_accel(f32::from_bits(state[2].to_bits()));
    }
}

/// Posts the skid-start sound and enters state `2`.
///
/// Posts action `0x51`, sends the `0x80370EC8`/`0x80370ECC` float pair with id
/// `0x15` to the `+0x14D8` controller and stores state `2` at `+0x14A4`.
///
/// # Original
/// - Ghidra: `FUN_8014E7B0` at `0x8014E7B0` (100 bytes)
/// - Symbol: `daYoshi_c::setCloudStateCrouch()`
/// - Evidence: `work/ghidra/main-gb/export/8014e7b0_FUN_8014e7b0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80056C70` and one controller slot; writes `+0x14A4`.
///
/// # Safety
/// `+0x14D8` must hold a live controller.
///
/// # Confidence
/// high - the two calls and the state store are literal.
pub unsafe fn da_yoshi_set_cloud_state_crouch(param_1: usize) {
    platform::call2(FUN_80056C70, param_1 as u32, 0x51);
    let controller = crate::game::layouts::DaYoshi::at(param_1 as usize).unk_14d8() as usize;
    vcall_f64_f64_f64_u32(
        controller,
        0x5C,
        read_f32(W95_DATA_80370EC8) as f64,
        read_f32(W95_DATA_80370ECC) as f64,
        read_f32(R2_5668_ZERO) as f64,
        0x15,
    );
    crate::game::layouts::DaPlBase::at(param_1 as usize).set_unk_14a4(2);
}

/// Resets the slide action and posts action `0x91`.
///
/// # Original
/// - Ghidra: `FUN_8014E910` at `0x8014E910` (56 bytes)
/// - Symbol: `daYoshi_c::initializeState_Funsui()`
/// - Evidence: `work/ghidra/main-gb/export/8014e910_FUN_8014e910.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8004A400` and `0x80056C70`.
///
/// # Safety
/// `param_1` must be live.
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn da_yoshi_initialize_state_funsui(param_1: usize) {
    platform::call1(W95_FUN_8004A400, param_1 as u32);
    platform::call2(FUN_80056C70, param_1 as u32, 0x91);
}

/// Forwards a slide-record tick to the `+0x14E0` sub-object.
///
/// The export reports an unrecovered jump table at `0x8014ECEC` and models the
/// tail jump as an indirect call through `+0x10` of the `+0x14E0` object.
///
/// # Original
/// - Ghidra: `FUN_8014ECE0` at `0x8014ECE0` (16 bytes)
/// - Symbol: `daYoshi_c::executeEatState()`
/// - Evidence: `work/ghidra/main-gb/export/8014ece0_FUN_8014ece0.c`
///
/// # Arguments
/// * `param_1` - WorldMap player actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one virtual slot.
///
/// # Safety
/// `+0x14E0` must hold a live object with a readable vtable.
///
/// # Confidence
/// low - only the indirect dispatch is certain; the original jump table was
/// not recovered, so the branch target is represented as a slot call.
pub unsafe fn da_yoshi_execute_eat_state(param_1: usize) {
    let _ = vcall0(param_1 + 0x14E0, 0x10);
}

/// Switches the `+0x14D8` child to the `0x99` "waiting" state.
///
/// # Original
/// - Ghidra: `FUN_8014FC50` at `0x8014FC50` (108 bytes)
/// - Symbol: `daYoshi_c::setEatAction_Fail()`
/// - Evidence: `work/ghidra/main-gb/export/8014fc50_FUN_8014fc50.c`
///
/// # Arguments
/// * `object` - WorldMap player actor; `+0x14D8` is its child object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the child's `+0x64` vtable slot with the `0x80371270` double and `99`
/// when its `+0x158` word is not already `99`, then stores `5` at `+0x151C`.
///
/// # Safety
/// `object` and its `+0x14D8` child must be live with a readable vtable.
///
/// # Confidence
/// medium - the guard, the vcall and the store are literal; the
/// `0x80371270` double's role is unknown beyond the load.
pub unsafe fn da_yoshi_set_eat_action_fail(object: usize) {
    let child = crate::game::layouts::DaYoshi::at(object as usize).unk_14d8() as usize;
    if DPyMdlBase::at(child).unk_158() != 99 {
        vcall_f64_f64_f64_u32(
            child,
            0x64,
            read_f32(W101_DATA_80371270) as f64,
            read_f32(R2_5668_ZERO) as f64,
            read_f32(R2_5668_ZERO) as f64,
            99,
        );
    }
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_151c(5);
}

/// Clears the child's `+0x17C` bit `3` and re-enters the default state.
///
/// # Original
/// - Ghidra: `FUN_8014FE60` at `0x8014FE60` (116 bytes)
/// - Symbol: `daYoshi_c::finalizeState_EatMouth()`
/// - Evidence: `work/ghidra/main-gb/export/8014fe60_FUN_8014fe60.c`
///
/// # Arguments
/// * `object` - WorldMap player actor; `+0x14D8` is its child object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears status bit `0xB4`, clears bit `3` of the child's `+0x17C` flags,
/// calls the child's `+0x68` slot with `0.0`, runs `0x8014F160(object)`, stores
/// `0x1E` at `+0x153C` and clears status bit `0xB3`.
///
/// # Safety
/// `object` and its `+0x14D8` child must be live.
///
/// # Confidence
/// high - the flag word, the vcall and both status-bit calls are literal.
pub unsafe fn da_yoshi_finalize_state_eat_mouth(object: usize) {
    platform::call2(FUN_80056CB0, object as u32, 0xB4);
    let child = crate::game::layouts::DaYoshi::at(object as usize).unk_14d8() as usize;
    let zero = read_f32(R2_5668_ZERO) as f64;
    DPyMdlBase::at(child).set_unk_17c(DPyMdlBase::at(child).unk_17c() & !8);
    vcall_f64(child, 0x68, zero);
    platform::call1(FUN_8014F160, object as u32);
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_153c(0x1E);
    platform::call2(FUN_80056CB0, object as u32, 0xB3);
}

/// Sets the child's `+0x17C` bit `4` and starts its `0x61` state.
///
/// # Original
/// - Ghidra: `FUN_8014FF00` at `0x8014FF00` (116 bytes)
/// - Symbol: `daYoshi_c::initializeState_EatOut()`
/// - Evidence: `work/ghidra/main-gb/export/8014ff00_FUN_8014ff00.c`
///
/// # Arguments
/// * `object` - WorldMap player actor; `+0x14D8` is its child object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bit `4` of the child's `+0x17C` flags, calls the child's `+0x64` slot
/// with the `0x80371258` double and state `0x61`, then clears `+0x1534` and
/// stores `0x1E` at `+0x1538`.
///
/// # Safety
/// `object` and its `+0x14D8` child must be live with a readable vtable.
///
/// # Confidence
/// medium - the flag update, the vcall and both stores are literal; the
/// `0x80371258` double's role is unknown beyond the load.
pub unsafe fn da_yoshi_initialize_state_eat_out(object: usize) {
    let child = crate::game::layouts::DaYoshi::at(object as usize).unk_14d8() as usize;
    let zero = read_f32(R2_5668_ZERO) as f64;
    DPyMdlBase::at(child).set_unk_17c(DPyMdlBase::at(child).unk_17c() | 0x10);
    vcall_f64_f64_f64_u32(child, 0x64, read_f32(W101_DATA_80371258) as f64, zero, zero, 0x61);
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_1534(0);
    crate::game::layouts::DaYoshi::at(object as usize).set_unk_1538(0x1E);
}

/// Scales the actor's `+0xEC` field from the magnitude of `+0x10C`.
///
/// `+0x10C` is compared against the reference height returned by `0x80057650`
/// plus three `r2` thresholds (`2.8`, `1.5`, `0.7`), selecting `0.3`, `0.24`,
/// `0.18` or leaving `0.0`. The status word `+0x10D4` then picks one of the
/// `3.628`, `3.5` and `2.3` bases, and `3.628` is added to the selected value.
///
/// # Original
/// - Ghidra: `FUN_8014CDD0` at `0x8014CDD0` (216 bytes)
/// - Symbol: `daYoshi_c::setJumpSpeed()`
/// - Evidence: `work/ghidra/main-gb/export/8014cdd0_FUN_8014cdd0.c`
///
/// # Arguments
/// - `this`: WorldMap actor with `+0xEC`, `+0x10C` and the `+0x10D4` status
///   word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one float to `+0xEC`.
///
/// # Safety
/// `this` must be live and `0x80057650` must return a readable record.
///
/// # Confidence
/// high - the threshold ladder, both status-bit tests and the store are
/// literal.
pub unsafe fn da_yoshi_set_jump_speed(this: usize) {
    let magnitude = crate::game::layouts::DBaseActor::at(this as usize).forward_speed().abs() as f64;
    let reference = crate::platform::call1(FUN_80057650_REFERENCE, this as u32) as usize;
    let mut scale = 0.0f64;
    if ActUnk8014cdd0ReferenceArr::at(reference).unk_8() as f64 <= magnitude
        || read_f32(W107_R2_5604_2_8) as f64 <= magnitude
    {
        scale = read_f32(R2_5630_0_3) as f64;
    } else if !(magnitude > read_f32(W107_R2_5614_1_5) as f64) {
        if (read_f32(W107_R2_5608_0_7) as f64) < magnitude {
            scale = read_f32(W107_R2_55FC_0_18) as f64;
        }
    } else {
        scale = read_f32(W107_R2_5600_0_24) as f64;
    }
    let flags = crate::game::layouts::DaPlBase::at(this as usize).flags_10d4();
    let value = if flags & 0x1800_0000 == 0 {
        read_f32(R2_7838_3_628) + scale as f32
    } else if flags & 0x1000_0000 == 0 {
        read_f32(W107_R2_7834_3_5)
    } else {
        read_f32(W107_R2_7830_2_3)
    };
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(value);
}

/// Switches the target's `+0x151C` state and posts the matching effect.
///
/// The `+0x154C`/`+0x1550` timers are cleared first. Mode `0` inherits the
/// height returned by `0x80168080(target + 0x60)` when the target's `+0x154`
/// word is `99`; mode `1` uses `15.0`. The `0x80162D00` state record then picks
/// the branch: `+0x36D == 3` (or mode `1`) posts effect `0x64` and, depending on
/// `0x80150650`, either the plain cue or the `+0x5C`/`+0x68` pair; `+0x36D == 2`
/// posts `0x64` and state `3`; anything else posts `0x62` and state `2`. Every
/// branch ends with the height through slot `+0x84`, and the function finishes
/// with `0x80057E70(this, 0xBF, 0)`.
///
/// # Original
/// - Ghidra: `FUN_8014F630` at `0x8014F630` (528 bytes)
/// - Symbol: `daYoshi_c::setEatAction_Success(int)`
/// - Evidence: `work/ghidra/main-gb/export/8014f630_FUN_8014f630.c`
///
/// # Arguments
/// - `this`: WorldMap actor with `+0x14D8` target, `+0x1520` state handle,
///   `+0x151C` state word and the two timers.
/// - `mode`: `0` inherits the target height, `1` forces `15.0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x154C`, `+0x1550`, `+0x17C`, `+0x151C` and posts up to four
/// virtual effects.
///
/// # Safety
/// The target's and state record's vtables must be live.
///
/// # Confidence
/// medium - the branch ladder, the timers and the slot numbers are literal;
/// the vtable slots are printed without a receiver, and the four coordinate
/// words are BSS floats whose type is inferred.
pub unsafe fn da_yoshi_set_eat_action_success(this: usize, mode: u32) {
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_154c(0);
    crate::game::layouts::DaYoshi::at(this as usize).set_unk_1550(0);

    let mut height = read_f32(R2_5668_ZERO) as f64;
    if mode == 0 {
        let target = crate::game::layouts::DaYoshi::at(this as usize).unk_14d8() as usize;
        if DPyMdlBase::at(target).unk_154() == 99 {
            height = call_u32_f64(FUN_80168080, (target + 0x60) as u32);
        }
    } else {
        height = read_f32(W107_R2_55D0_15) as f64;
    }

    let state = platform::call1(FUN_80162D00, crate::game::layouts::DaYoshi::at(this as usize).unk_1520()) as usize;
    if state != 0 {
        let target = crate::game::layouts::DaYoshi::at(this as usize).unk_14d8() as usize;
        let kind = DActor::at(state).unk_36d() as i8;
        if kind == 3 || mode == 1 {
            if platform::call1(FUN_80150650, this as u32) == 0 {
                w107_vcall_f64x3_ptr_u32(
                    target,
                    0x64,
                    read_f32(W107_BSS_8037127C) as f64,
                    0.0,
                    0.0,
                    target as u32,
                    100,
                );
            } else {
                DPyMdlBase::at(target).set_unk_17c(DPyMdlBase::at(target).unk_17c() & !8);
                w107_vcall_f64(target, 0x68, read_f32(R2_5668_ZERO) as f64);
                w107_vcall_f64x3_ptr_u32(
                    target,
                    0x5C,
                    read_f32(W107_BSS_80371288) as f64,
                    read_f32(W107_BSS_8037128C) as f64,
                    read_f32(R2_5668_ZERO) as f64,
                    target as u32,
                    0x65,
                );
            }
            w107_vcall_f64(target, 0x84, height);
            crate::game::layouts::DaYoshi::at(this as usize).set_unk_151c(4);
        } else if kind == 2 {
            w107_vcall_f64x3_ptr_u32(
                target,
                0x64,
                read_f32(W107_BSS_8037127C) as f64,
                0.0,
                0.0,
                target as u32,
                100,
            );
            w107_vcall_f64(target, 0x84, height);
            crate::game::layouts::DaYoshi::at(this as usize).set_unk_151c(3);
        } else {
            w107_vcall_f64x3_ptr_u32(
                target,
                0x64,
                read_f32(W107_BSS_80371264) as f64,
                0.0,
                0.0,
                target as u32,
                0x62,
            );
            w107_vcall_f64(target, 0x84, height);
            crate::game::layouts::DaYoshi::at(this as usize).set_unk_151c(2);
        }
    }
    platform::call3(FUN_80057E70, this as u32, 0xBF, 0);
}
}

pub use from_interaction::*;

/// The functions that came from `src/game/interaction.rs`.
mod from_interaction {
    use crate::game::layouts::{DPyMdlBase, PlUnkEatTarget};
    use crate::game::layouts::{DActor, DBaseActor, DCc, DaPlBase, DaYoshi, FBase};
    use crate::game::interaction::*;


// ===========================================================================
// Attachment state machine
// ===========================================================================

/// Changes what Yoshi's mouth is doing: clears `+0x151C` and changes the state of
/// the object at `+0x14E0`.
///
/// # Original
/// - Ghidra: `FUN_8014ed00` at `0x8014ed00` (24 bytes)
/// - Symbol: `daYoshi_c::changeEatState(const sStateIDIf_c&)`
/// - Evidence: `work/ghidra/main-gb/export/8014ed00_FUN_8014ed00.c`
///
/// # Arguments
/// * `wm` - base address of the world-map interaction object.
/// * `event` - operand forwarded to the state interface. Call sites pass
///   [`EVENT_COMMIT`] or [`EVENT_SELECT`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `wm+0x151C` and performs an indirect call through
/// `wm+0x14E0`'s vtable slot `+0x18`.
///
/// # Safety
/// `wm` must be a live object whose `+0x14E0` word is a valid vtable pointer.
///
/// # Confidence
/// medium - the callee body is exact, but Ghidra prints the indirect call with
/// no arguments; `event` is inferred from both call sites.
pub unsafe fn wm_reset_attachment_phase(wm: usize, event: u32) {
    // observed: `*(undefined4 *)(param_1 + 0x151c) = 0;`
    DaYoshi::at(wm).set_unk_151c(0);
    // unknown: Ghidra renders `(**(code **)(...+0x18))()`; r3 (this) and r4
    // (event) are implied by the ABI and by the two callers.
    let _ = vcall1(wm + STATE_IFACE, 0x18, event);
}

/// Hands Yoshi what his tongue has caught: stores it at `+0x1520`, after releasing
/// what was there, and tells both.
///
/// # Original
/// - Ghidra: `FUN_8014ed90` at `0x8014ed90` (128 bytes)
/// - Symbol: `daYoshi_c::setHitTongueActor(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8014ed90_FUN_8014ed90.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `target` - actor to attach; the object's first word is used as the handle
///   stored at `wm+0x1520`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * Previous target (if any): `+0x36C = 0`, `+0x368 = 0`.
/// * `wm+0x1520` becomes `target[0]`.
/// * Refreshes the phase animation through `0x8014F630(wm, 0)`.
/// * New target: `+0x36C = 1`, `+0x368 = wm[0]` (owner back-pointer).
/// * Calls [`wm_notify_attached`].
///
/// # Safety
/// `wm` must be live and `target` must be a live actor with a valid vtable.
///
/// # Confidence
/// high - every store and call is explicit; only the exact meaning of state
/// byte `1` is inferred.
pub unsafe fn wm_attach_target(wm: usize, target: usize) {
    let previous = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) as usize;
    if previous != 0 {
        DActor::at(previous).set_unk_36c(0);
        DActor::at(previous).set_unk_368(0);
    }
    DaYoshi::at(wm).set_unk_1520(FBase::at(target).id());
    platform::call2(ATTACH_PHASE_REFRESH, wm as u32, 0);
    // observed: `param_2[0xdb] = 1` (byte +0x36C) and `param_2[0xda] = *param_1`
    // (word +0x368 = the owner's vtable/identity word).
    DActor::at(target).set_unk_36c(1);
    DActor::at(target).set_unk_368(FBase::at(wm).id());
    wm_notify_attached(wm, target as u32);
}

/// Confirms the attachment only when the given actor is the current target.
///
/// # Original
/// - Ghidra: `FUN_8014eef0` at `0x8014eef0` (172 bytes)
/// - Symbol: `daYoshi_c::fn_8014f030( dAcPy_c* )`
/// - Evidence: `work/ghidra/main-gb/export/8014eef0_FUN_8014eef0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `actor` - actor object that is asking to be confirmed.
///
/// # Returns
/// `1` when `actor` is the attached target and the interface name check passed;
/// `0` otherwise.
///
/// # Side effects
/// On success, calls [`wm_reset_attachment_phase`] with [`EVENT_COMMIT`].
///
/// # Safety
/// `wm` and `actor` must be live objects with valid vtables.
///
/// # Confidence
/// high - every branch and field is explicit in the evidence.
pub unsafe fn wm_confirm_if_target(wm: usize, actor: u32) -> u32 {
    // observed: slot +0x28 returns an interface object; slot +0x10 compares a
    // name against &DAT_80376e88 (non-zero = match).
    let iface = vcall0(wm + STATE_IFACE, 0x28) as usize;
    if vcall1(iface, 0x10, IFACE_NAME_PLAYER) == 0 {
        return 0;
    }
    // observed: the original performs this lookup twice (first for the null
    // test, then for the comparison). Both calls are kept.
    let first = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520());
    if first == 0 {
        return 0;
    }
    let second = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520());
    if second != actor {
        return 0;
    }
    wm_reset_attachment_phase(wm, EVENT_COMMIT);
    1
}

/// Commits the current target: validates it, marks it consumed, then detaches
/// it.
///
/// # Original
/// - Ghidra: `FUN_8014efb0` at `0x8014efb0` (264 bytes)
/// - Symbol: `daYoshi_c::setDamageSpitOut(bool)`
/// - Evidence: `work/ghidra/main-gb/export/8014efb0_FUN_8014efb0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `force` - `0` = normal check, non-zero = accept regardless of the
///   target's `+0x38C` state. A successful interface-name match also forces.
///
/// # Returns
/// `1` when a target was consumed, `0` when no target exists or the checks
/// failed.
///
/// # Side effects
/// * `+0x43C` of a state-1 target is armed to `10` frames when forced.
/// * `+0x36C` of the target becomes `3` (consumed).
/// * Calls `0x801507C0` (accept), `0x80150020` (sound) and [`wm_detach_target`].
///
/// # Safety
/// `wm` must be live; the target handle must either be `0` or resolve to a live
/// actor with a valid `+0x60` vtable.
///
/// # Confidence
/// high - the flow is explicit; only the meaning of `+0x38C`/`+0x43C` is
/// inferred (target's "ready" state and a delay counter).
pub unsafe fn wm_commit_target(wm: usize, force: u32) -> u32 {
    let iface = vcall0(wm + STATE_IFACE, 0x28) as usize;
    let mut force = force;
    if vcall1(iface, 0x10, EVENT_COMMIT) != 0 {
        // observed: a name match overrides the caller's `force` argument.
        force = 1;
    }
    let target = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520());
    if target == 0 {
        return 0;
    }
    let target = target as usize;
    if force == 0 {
        // inferred: +0x38C == 1 means "ready to be consumed"; slot +0xE0 is a
        // per-actor veto that returns non-zero when the actor refuses.
        if DActor::at(target).kind() != 1 {
            return 0;
        }
        if member_vcall0(target, 0x60, 0xE0) != 0 {
            return 0;
        }
    } else if DActor::at(target).kind() == 1 {
        // inferred: arm a 10-frame hold before the target disappears.
        PlUnkEatTarget::at(target).set_unk_43c(10);
    }
    // observed: state 3 = consumed.
    DActor::at(target).set_unk_36c(3);
    platform::call2(TARGET_ACCEPT, wm as u32, target as u32);
    platform::call1(PLAY_SELECT_SOUND, wm as u32);
    wm_detach_target(wm);
    1
}

/// Settles the object after an attachment attempt.
///
/// # Original
/// - Ghidra: `FUN_8014f160` at `0x8014f160` (152 bytes)
/// - Symbol: `daYoshi_c::finalizeEatCommon()`
/// - Evidence: `work/ghidra/main-gb/export/8014f160_FUN_8014f160.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// * Sets the colour/variant byte `+0x1541` to `0xFF` ("none").
/// * If the target is in state `1`, notifies it through `0x80150700` and
///   detaches it.
/// * If no target remains, clears owner field `+0x294`.
/// * Clamps the retry counter `+0x1564` to `4`.
///
/// # Safety
/// `wm` must be live; `+0x14D8` must point at the owner object.
///
/// # Confidence
/// high - all writes and calls are explicit; only the `0x1541` meaning is
/// inferred.
pub unsafe fn wm_settle_after_attach(wm: usize) {
    // inferred: 0xFF clears the per-player colour/variant tint.
    DaYoshi::at(wm).set_unk_1541(0xFF);
    let owner = DaYoshi::at(wm).unk_14d8() as usize;
    // observed: lookup is performed twice, once before and once after the
    // possible detach.
    let target = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) as usize;
    if target != 0 && DActor::at(target).unk_36c() == 1 {
        platform::call2(TARGET_RELEASE, wm as u32, target as u32);
        wm_detach_target(wm);
    }
    let remaining = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520());
    if remaining == 0 {
        DPyMdlBase::at(owner).set_unk_294(0);
    }
    if (DaYoshi::at(wm).unk_1564() as i32) > 4 {
        DaYoshi::at(wm).set_unk_1564(4);
    }
}

/// Releases the attached actor and clears the owner's status word.
///
/// # Original
/// - Ghidra: `FUN_80150150` at `0x80150150` (92 bytes)
/// - Symbol: `daYoshi_c::releaseEatActor()`
/// - Evidence: `work/ghidra/main-gb/export/80150150_FUN_80150150.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// `true` when an attached actor existed and was released.
///
/// # Side effects
/// Clears the actor's `+0x36C` state and `+0x368` back-pointer, clears the
/// object's `+0x1520` handle, and clears owner field `+0x294`.
///
/// # Safety
/// `wm` must be live; a non-null `+0x1520` must resolve to a live actor.
///
/// # Confidence
/// high - direct field writes with no ambiguity.
pub unsafe fn wm_detach_target(wm: usize) -> bool {
    let target = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) as usize;
    if target != 0 {
        // observed: state 0 = idle, back-pointer 0 = no owner.
        DActor::at(target).set_unk_36c(0);
        DActor::at(target).set_unk_368(0);
        DaYoshi::at(wm).set_unk_1520(0);
        let owner = DaYoshi::at(wm).unk_14d8() as usize;
        DPyMdlBase::at(owner).set_unk_294(0);
    }
    target != 0
}

/// One hit of Yoshi's tongue during the collision step; the nearest one wins.
///
/// # Original
/// - Ghidra: `FUN_801501d0` at `0x801501d0` (272 bytes)
/// - Symbol: `daYoshi_c::checkHitTongueReserve(dCc_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801501d0_FUN_801501d0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `candidate` - wrapper object; `+0x4` points at the candidate actor.
///
/// # Returns
/// `1` when the candidate became the new best; `0` when it was rejected.
///
/// # Side effects
/// On success stores the wrapper at `+0x1558`, the absolute X distance at
/// `+0x155C`, and the candidate's `+0x36D` tag at `+0x1560`.
///
/// # Safety
/// `wm` must be live and `candidate` either `0` or a live wrapper.
///
/// # Confidence
/// high - the distance test and all stores are explicit. The X source
/// `0x8008C570` is identified only by its use here.
pub unsafe fn wm_consider_candidate(wm: usize, candidate: usize) -> u32 {
    if platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) != 0 {
        return 0;
    }
    let iface = vcall0(wm + STATE_IFACE, 0x28) as usize;
    if vcall1(iface, 0x10, IFACE_NAME_PLAYER) != 0 {
        return 0;
    }
    let actor = DCc::at(candidate).owner() as usize;
    if actor == 0 {
        return 0;
    }
    // inferred: +0x36C must be 0 (idle) for a candidate to be attachable.
    if DActor::at(actor).unk_36c() != 0 {
        return 0;
    }
    // observed: `0x8008C570(candidate)` is a one-line getter,
    // `(float)(*(float *)(candidate + 0x1C) + *(float *)(actor + 0xAC))`.
    // It is inlined here because Ghidra's declared `double` return disagrees
    // with every call site's `(double)` promotion; inlining keeps the float
    // arithmetic exact either way.
    let actor_x = DCc::at(candidate).unk_1c() + DBaseActor::at(actor).pos().x();
    // +0xAC of `wm` is its world X; +0x155C caches the best distance so far.
    let distance = (DBaseActor::at(wm).pos().x() - actor_x).abs();
    if DaYoshi::at(wm).unk_155c() <= distance {
        return 0;
    }
    DaYoshi::at(wm).set_unk_1558(candidate as u32);
    DaYoshi::at(wm).set_unk_155c(distance);
    // inferred: +0x36D tags which sub-kind of candidate this is; 0/1 is all
    // the consumer needs.
    DaYoshi::at(wm).set_unk_1560(if DActor::at(actor).unk_36d() == 0 { 0 } else { 1 });
    1
}

/// Selects an explicit candidate when the object is idle.
///
/// # Original
/// - Ghidra: `FUN_801503e0` at `0x801503e0` (240 bytes)
/// - Symbol: `daYoshi_c::checkHitMouth(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801503e0_FUN_801503e0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `candidate` - wrapper object, or `0`.
///
/// # Returns
/// `1` when the candidate was selected; `0` otherwise.
///
/// # Side effects
/// Stores the candidate's handle (the wrapper's first word) at `+0x1520` and
/// calls [`wm_reset_attachment_phase`] with [`EVENT_SELECT`].
///
/// # Safety
/// `wm` must be live; `candidate` must be `0` or a live wrapper.
///
/// # Confidence
/// high - all guards are explicit. `+0x36D` is again the candidate sub-kind.
pub unsafe fn wm_select_candidate(wm: usize, candidate: usize) -> u32 {
    // inferred: +0x153C is a mode/state byte; selection is only legal at 0.
    if DaYoshi::at(wm).unk_153c() != 0 {
        return 0;
    }
    if platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) != 0 {
        return 0;
    }
    let iface = vcall0(wm + STATE_IFACE, 0x28) as usize;
    if vcall1(iface, 0x10, IFACE_NAME_PLAYER) == 0 {
        return 0;
    }
    if candidate == 0 {
        return 0;
    }
    // observed: `*(char *)(param_2 + 0xdb)` is byte +0x36C; the candidate must
    // be idle and its +0x36D tag must be non-zero.
    if DActor::at(candidate).unk_36c() != 0 {
        return 0;
    }
    if DActor::at(candidate).unk_36d() == 0 {
        return 0;
    }
    DaYoshi::at(wm).set_unk_1520(FBase::at(candidate).id());
    wm_reset_attachment_phase(wm, EVENT_SELECT);
    1
}

/// Second half of the question whether the rider may get off Yoshi.
///
/// # Original
/// - Ghidra: `FUN_80150650` at `0x80150650` (40 bytes)
/// - Symbol: `daYoshi_c::isEnableCreateEgg()`
/// - Evidence: `work/ghidra/main-gb/export/80150650_FUN_80150650.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// `1` when the retry counter `+0x1564` is greater than `4`, or when the
/// signed word `+0x1568` is positive; `0` otherwise.
///
/// # Side effects
/// None. This is a pure query.
///
/// # Safety
/// `wm` must be a readable object.
///
/// # Confidence
/// high - the sign-bit idiom is reproduced literally.
pub unsafe fn wm_retry_exhausted(wm: usize) -> u32 {
    if (DaYoshi::at(wm).unk_1564() as i32) > 4 {
        return 1;
    }
    // observed: `(-x & ~x) >> 31` extracts "x is positive and non-zero".
    let x = DaYoshi::at(wm).unk_1568();
    let negated = (!x).wrapping_add(1);
    (negated & !x) >> 31
}

/// Tells the actor in Yoshi's mouth about him (part of eating).
///
/// # Original
/// - Ghidra: `FUN_801506a0` at `0x801506a0` (88 bytes)
/// - Symbol: `daYoshi_c::setEatTongueCall(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801506a0_FUN_801506a0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `target` - actor object to notify, or `0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x1544` to `1`, calls the target's vtable slot `+0x80` with `wm`,
/// then restores `+0x1544` to `0`.
///
/// # Safety
/// `target` must be `0` or a live actor with a valid vtable.
///
/// # Confidence
/// high - the guard and call are explicit.
pub unsafe fn wm_notify_attached(wm: usize, target: u32) {
    if target != 0 {
        DaYoshi::at(wm).set_unk_1544(1);
        // observed: `*(int *)(param_2 + 0x60) + 0x80`, i.e. the actor virtual
        // base is a member at +0x60, not the object's first word.
        let _ = member_vcall1(target as usize, 0x60, 0x80, wm as u32);
        DaYoshi::at(wm).set_unk_1544(0);
    }
}

// ===========================================================================
// Secondary-target and per-frame helpers
//
// These bodies complete the interaction object around the attach flow above:
// the secondary target slot `+0x1524`, the readiness predicate used before a
// selection, the select sound, and the virtual accept callback that the main
// commit path already calls through `TARGET_ACCEPT`.
// ===========================================================================

/// Resets the interaction substate before a release, then releases the
/// secondary target's animation.
///
/// The body clears status bit `0xB2`, looks up the secondary target handle at
/// `+0x1524`, and asks the target to enter animation mode `0` through
/// `0x80147250` (which writes the target's `+0x153C` byte).
///
/// # Original
/// - Ghidra: `FUN_8014E700` at `0x8014E700` (80 bytes)
/// - Symbol: `daYoshi_c::finalizeState_Cloud()`
/// - Evidence: `work/ghidra/main-gb/export/8014e700_FUN_8014e700.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8004A8C0(wm)`, clears status bit `0xB2`, and calls
/// `0x80147250(secondary, 0)` when a secondary target exists.
///
/// # Safety
/// `wm` must be a live actor and `+0x1524` either `0` or a live handle.
///
/// # Confidence
/// high - the calls and the bit number are explicit; Ghidra dropped the
/// argument of `0x8004A8C0`, whose own body reads `r3`.
pub unsafe fn da_yoshi_finalize_state_cloud(wm: usize) {
    // observed: `FUN_8004a8c0()` with r3 still holding `wm`.
    let _ = platform::call1(FN_8004A8C0, wm as u32);
    let _ = platform::call2(FN_80056CB0, wm as u32, 0xB2);

    let secondary = wm_secondary_target(wm);
    if secondary != 0 {
        let _ = platform::call2(FN_80147250, secondary, 0);
    }
}

/// Enters interaction mode 1 and asks the actor's virtual interface to stop its
/// current action.
///
/// # Original
/// - Ghidra: `FUN_8014E760` at `0x8014E760` (68 bytes)
/// - Symbol: `daYoshi_c::setCloudStateMove()`
/// - Evidence: `work/ghidra/main-gb/export/8014e760_FUN_8014e760.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x378` of the actor base at `+0x60` with `(wm, 0)`,
/// then writes `1` to the mode word `+0x14A4`.
///
/// # Safety
/// `wm+0x60` must hold a vtable with a function at `+0x378`.
///
/// # Confidence
/// high - both effects are explicit; only the meaning of mode `1` is inferred.
pub unsafe fn da_yoshi_set_cloud_state_move(wm: usize) {
    // observed: `(**(code **)(*(int *)(wm + 0x60) + 0x378))(wm, 0)`.
    let _ = member_vcall1(wm, 0x60, 0x378, 0);
    DaPlBase::at(wm).set_unk_14a4(1);
}

/// Returns Yoshi's rider: looks up the actor whose id is at `+0x1524`.
///
/// This is the exact counterpart of the primary [`TARGET_KEY`] lookup, using
/// the registry function `0x80162D00`.
///
/// # Original
/// - Ghidra: `FUN_8014E9B0` at `0x8014E9B0` (24 bytes)
/// - Symbol: `daYoshi_c::getPlayerRideOn() const`
/// - Evidence: `work/ghidra/main-gb/export/8014e9b0_FUN_8014e9b0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// The registered actor for `+0x1524`, or `0` when the slot is empty.
///
/// # Side effects
/// One registry lookup; no writes.
///
/// # Safety
/// `wm` must be readable at `+0x1524`; a non-zero value must be a live handle.
///
/// # Confidence
/// high - the guard and lookup shape match the primary target exactly. Ghidra
/// dropped the lookup's argument; r3 is the `+0x1524` word at the call site.
pub unsafe fn wm_secondary_target(wm: usize) -> u32 {
    let key = DaYoshi::at(wm).unk_1524();
    if key == 0 {
        return 0;
    }
    platform::call1(ACTOR_LOOKUP, key)
}

/// Reports whether the interaction object is ready to start a new selection.
///
/// The predicate is true only when all three checks pass: status bit `0x91` is
/// clear, bit 28 of the flag word at `+0x10D4` is clear, and
/// [`wm_retry_exhausted`] is false.
///
/// # Original
/// - Ghidra: `FUN_8014E9D0` at `0x8014E9D0` (96 bytes)
/// - Symbol: `daYoshi_c::checkRideOffAble()`
/// - Evidence: `work/ghidra/main-gb/export/8014e9d0_FUN_8014e9d0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// `1` when all three checks pass, `0` otherwise.
///
/// # Side effects
/// Calls `0x80056CF0` and [`wm_retry_exhausted`]; no writes.
///
/// # Safety
/// `wm` must be readable at `+0x10D4` and through the retry fields.
///
/// # Confidence
/// high - the short-circuit order is reproduced literally.
pub unsafe fn da_yoshi_check_ride_off_able(wm: usize) -> u32 {
    if platform::call2(FN_80056CF0, wm as u32, 0x91) != 0 {
        return 0;
    }
    if (DaPlBase::at(wm).flags_10d4() & 0x1000_0000) != 0 {
        return 0;
    }
    if wm_retry_exhausted(wm) != 0 {
        return 0;
    }
    1
}

/// Re-enables status bit `0xB2` when the secondary-target path is active.
///
/// # Original
/// - Ghidra: `FUN_8014ED50` at `0x8014ED50` (64 bytes)
/// - Symbol: `daYoshi_c::executeState_EatNone()`
/// - Evidence: `work/ghidra/main-gb/export/8014ed50_FUN_8014ed50.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If status bit `0xB2` is set, calls `0x80151C20(wm)`, which sets bit `0x7C`.
///
/// # Safety
/// `wm` must be a live actor.
///
/// # Confidence
/// high - one test and one call.
pub unsafe fn da_yoshi_execute_state_eat_none(wm: usize) {
    if platform::call2(FN_80056CF0, wm as u32, 0xB2) != 0 {
        let _ = platform::call1(FN_80151C20, wm as u32);
    }
}

/// Plays the sound of spitting out what is in Yoshi's mouth.
///
/// The sound id depends on the target's type id at `+8`: `0x15D` when it is
/// `0x13`, otherwise `0xC0`.
///
/// # Original
/// - Ghidra: `FUN_80150020` at `0x80150020` (104 bytes)
/// - Symbol: `daYoshi_c::setEatOutSE()`
/// - Evidence: `work/ghidra/main-gb/export/80150020_FUN_80150020.c`
///
/// # Arguments
/// * `wm` - world-map interaction object; its target handle is at
///   [`TARGET_KEY`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One registry lookup and one sound call `0x80057E70(wm, id, 0)`.
///
/// # Safety
/// `wm` must be live; a non-zero target handle must resolve to a live actor.
///
/// # Confidence
/// high - the type-id comparison and both sound ids are explicit; the sound
/// names are not recovered.
pub unsafe fn wm_play_select_sound(wm: usize) {
    let target = platform::call1(ACTOR_LOOKUP, DaYoshi::at(wm).unk_1520()) as usize;
    if target == 0 {
        return;
    }

    // observed: `*(short *)(target + 8) == 0x13`.
    let kind = FBase::at(target).profile_name();
    let sound = if kind == 0x13 { 0x15D } else { 0xC0 };
    let _ = platform::call3(FN_80057E70, wm as u32, sound, 0);
}

/// Asks the attached actor to accept the owner, returning whether it did.
///
/// The read/write guard at [`NOTIFY_GUARD`] is set for the duration of the
/// virtual call and restored afterwards, exactly like
/// [`wm_notify_attached`]. The return value is folded to one bit with
/// `(-value | value) >> 31`, i.e. "value != 0".
///
/// # Original
/// - Ghidra: `FUN_801507C0` at `0x801507C0` (108 bytes)
/// - Symbol: `daYoshi_c::setEatSpitOutCall(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/801507c0_FUN_801507c0.c`
///
/// # Arguments
/// * `wm` - world-map interaction object.
/// * `target` - actor to ask, or `0`.
///
/// # Returns
/// `1` when the target's virtual `+0x8C` slot returned non-zero, `0` otherwise
/// (including a null target).
///
/// # Side effects
/// Writes `1` then `0` to `+0x1544`; one virtual call with `(target, wm)`.
///
/// # Safety
/// A non-null `target` must have a vtable at `+0x60` with a function at
/// `+0x8C`.
///
/// # Confidence
/// high - the guard, call and sign-fold are explicit.
pub unsafe fn wm_target_accept(wm: usize, target: u32) -> u32 {
    let mut result: u32 = 0;
    if target != 0 {
        DaYoshi::at(wm).set_unk_1544(1);
        result = member_vcall1(target as usize, 0x60, 0x8C, wm as u32);
        DaYoshi::at(wm).set_unk_1544(0);
    }

    // observed: `(-result | result) >> 31`.
    (result.wrapping_neg() | result) >> 31
}
}

pub use from_yoshi::*;

/// The functions that came from `src/game/yoshi.rs`.
mod from_yoshi {
    use crate::game::layouts::{DPyMdlBase};
    use crate::game::layouts::{SFStateVirtualID};
    use crate::game::layouts::{ActUnk80154550Child, DActor, DaYoshi, FBase};
    use crate::game::yoshi::*;


// ===========================================================================
// 1. Owner-interface forwarding helpers
// ===========================================================================

/// Copies the owner's 12-word interaction state block into caller storage.
///
/// The block is produced by `0x800FF680(&block, owner)`, which forwards to the
/// owner's virtual slot `+0x50` with the block address and selector `0x17`.
///
/// # Original
/// - Ghidra: `FUN_80152480` at `0x80152480` (152 bytes)
/// - Symbol: `daYoshi_c::getTongueTipMtx(mMtx_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80152480_FUN_80152480.c`
///
/// # Arguments
/// * `this` - Yoshi actor; the owner pointer is at `+0x14D8`.
/// * `out` - writable 12-word destination.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800FF680`; writes 12 words to `out`.
///
/// # Safety
/// `this+0x14D8` must point at a live interface and `out` must be writable for
/// 48 bytes.
///
/// # Confidence
/// high - the buffer size and the word copy are explicit.
pub unsafe fn da_yoshi_get_tongue_tip_mtx(this: usize, out: usize) -> u32 {
    // observed: the local block is 12 words (0x30 bytes).
    let mut block = crate::platform::GuestLocal::new( [0u8; 48]);
    let owner = DaYoshi::at(this).unk_14d8();
    let _ = call2(FN_800FF680, block.as_mut_ptr() as u32, owner);

    let mut i = 0;
    while i < 12 {
        let word = platform::read_u32(block.as_ptr() as usize + i * 4);
        platform::write_u32(out + i * 4, word);
        i += 1;
    }

    1
}

/// Forwards a 0x10-byte query to the owner interface's virtual `+0x50` slot.
///
/// # Original
/// - Ghidra: `FUN_80152520` at `0x80152520` (56 bytes)
/// - Symbol: `daYoshi_c::getMouthMtx(mMtx_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80152520_FUN_80152520.c`
///
/// # Arguments
/// * `this` - Yoshi actor; the owner pointer is at `+0x14D8`.
/// * `param_2` - destination buffer forwarded to the owner.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One virtual call `owner->+0x50(owner, param_2, 0x10)`.
///
/// # Safety
/// `this+0x14D8` must hold a live object with a vtable at offset 0 and a
/// function at `+0x50`; `param_2` must satisfy that function.
///
/// # Confidence
/// high - the slot, selector and return value are explicit.
pub unsafe fn da_yoshi_get_mouth_mtx(this: usize, param_2: u32) -> u32 {
    let owner = DaYoshi::at(this).unk_14d8() as usize;
    let vtable = DPyMdlBase::at(owner).unk_0() as usize;
    let entry = read_word(vtable, 0x50) as usize;
    let _ = call3(entry, owner as u32, param_2, 0x10);
    1
}

// ===========================================================================
// 2. Secondary-target forwarding
// ===========================================================================

/// Updates the secondary target animation and notifies the primary target.
///
/// When a secondary target exists, its animation is changed with
/// `0x80145BD0(secondary, param_2, param_3)`. Then, only when `param_2 == 0`,
/// the primary target is looked up and, if its `+0x38C` byte is `1`, the Yoshi
/// actor's virtual `+0x3E0` slot is called with `(this, primary_target)`.
///
/// # Original
/// - Ghidra: `FUN_801525A0` at `0x801525A0` (148 bytes)
/// - Symbol: `daYoshi_c::setStar(daPlBase_c::StarSet_e, int)`
/// - Evidence: `work/ghidra/main-gb/export/801525a0_FUN_801525a0.c`
///
/// # Arguments
/// * `this` - Yoshi actor.
/// * `param_2` - animation stop/start selector for `0x80145BD0`.
/// * `param_3` - animation id forwarded to `0x80145BD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80145BD0`, the registry `0x80162D00`, and the actor's virtual
/// `+0x3E0` slot.
///
/// # Safety
/// `this` must be live; non-zero target handles must resolve to live actors.
///
/// # Confidence
/// medium - calls and stores are exact; the meaning of the `+0x38C` byte and
/// the `+0x3E0` slot is inferred from the call shape.
pub unsafe fn da_yoshi_set_star(this: usize, param_2: u32, param_3: u32) {
    let secondary = wm_secondary_target(this);
    if secondary != 0 {
        let _ = call3(FN_80145BD0, secondary, param_2, param_3);
    }

    if param_2 != 0 {
        return;
    }

    let primary = call1(ACTOR_LOOKUP, DaYoshi::at(this).unk_1520()) as usize;
    if primary == 0 {
        return;
    }
    if DActor::at(primary).kind() != 1 {
        return;
    }

    // observed: `(**(code **)(*(int *)(this + 0x60) + 0x3E0))(this, primary)`.
    let _ = member_vcall1(this, 0x60, 0x3E0, primary as u32);
}

/// Forwards a query to the secondary target's virtual `+0x3EC` slot.
///
/// # Original
/// - Ghidra: `FUN_80152750` at `0x80152750` (80 bytes)
/// - Symbol: `daYoshi_c::calcStarCount(int)`
/// - Evidence: `work/ghidra/main-gb/export/80152750_FUN_80152750.c`
///
/// # Arguments
/// * `this` - Yoshi actor.
/// * `param_2` - forwarded to the secondary target.
///
/// # Returns
/// The secondary target's virtual result, or `0` when there is no target.
///
/// # Side effects
/// One registry lookup and one virtual call.
///
/// # Safety
/// A non-zero `+0x1524` must resolve to a live actor with a vtable at `+0x60`
/// and a function at `+0x3EC`.
///
/// # Confidence
/// high - both calls and the null guard are explicit.
pub unsafe fn da_yoshi_calc_star_count(this: usize, param_2: u32) -> u32 {
    let secondary = wm_secondary_target(this) as usize;
    if secondary == 0 {
        return 0;
    }
    member_vcall1(secondary, 0x60, 0x3EC, param_2)
}

// ===========================================================================
// 3. Tongue effect and name helpers
// ===========================================================================

/// Spawns the `Wm_mr_ystonguehit` effect once and plays sound `0x159`.
///
/// The latch at `+0x17BC` is set on the first call; later calls do nothing.
/// The effect goes at the caller's position; its rotation is three zero
/// halfwords, except that the middle component is `0x8000` when the player/variant byte at `+0x348` is `1`.
///
/// # Original
/// - Ghidra: `FUN_80152880` at `0x80152880` (152 bytes)
/// - Symbol: `daYoshi_c::setTongueHitEffect(mVec3_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80152880_FUN_80152880.c`
///
/// # Arguments
/// * `this` - Yoshi actor.
/// * `param_2` - position/owner operand forwarded to `0x8016C890`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x17BC`, calls `0x8016C890("Wm_mr_ystonguehit", 0, param_2,
/// &position, 0)`, and plays sound id `0x159` through the `+0xDEC` interface.
///
/// # Safety
/// `this` must be live; `+0xDEC` must hold a sound interface with a vtable.
///
/// # Confidence
/// high - the string address, latch and sound id are explicit; the three
/// halfwords are copied as observed.
pub unsafe fn da_yoshi_set_tongue_hit_effect(this: usize, param_2: u32) {
    if DaYoshi::at(this).unk_17bc() != 0 {
        return;
    }
    DaYoshi::at(this).set_unk_17bc(1);

    // observed: three `u16` on the stack, all zero except the middle one.
    // The original passes big-endian halfwords; keep byte-level stores so the
    // host endianness cannot change the payload.
    let mut position = crate::platform::GuestLocal::new( [0u8; 6]);
    if DActor::at(this).facing() == 1 {
        platform::write_u16(position.as_mut_ptr() as usize + 2, 0x8000);
    }

    let _ = call5(
        FN_8016C890,
        S_WM_MR_YSTONGUEHIT as u32,
        0,
        param_2,
        position.as_mut_ptr() as u32,
        0,
    );

    // observed: `(**(code **)(*(int *)(this + 0xDEC) + 0x24))(
    //     this + 0xDEC, 0x159, 0)`.
    let iface = this + crate::game::layouts::DaPlBase::OFFSET_UNK_DEC;
    let vtable = FBase::at(iface).id() as usize;
    let entry = read_word(vtable, 0x24) as usize;
    let _ = call3(entry, iface as u32, 0x159, 0);
}

/// Walks up to five `+0x30` child links and returns the parent of the first
/// child whose virtual `+0x0C` predicate returns non-zero.
///
/// The original is five unrolled levels. Every exit returns the object that was
/// current *before* the matching child was tested; after five failed levels it
/// tail-calls itself with the fifth child.
///
/// # Original
/// - Ghidra: `FUN_80154550` at `0x80154550` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daYoshi_c>::superID() const`
/// - Evidence: `work/ghidra/main-gb/export/80154550_FUN_80154550.c`
///
/// # Arguments
/// * `this` - head of the chain; its child at `+0x30` is tested first.
///
/// # Returns
/// The parent of the first matching child, or the recursive result.
///
/// # Side effects
/// One virtual call per level through the child's vtable slot `+0x0C`.
///
/// # Safety
/// Every `+0x30` link must be null or point at a readable object whose first
/// word is a vtable with a function at `+0x0C`.
///
/// # Confidence
/// high - the five levels and the parent-returning exits are explicit; the
/// chain role is the same as `0x80040720` in [`crate::runtime::cpp`].
pub unsafe fn s_f_state_virtual_id_da_yoshi_super_id(this: usize) -> usize {
    let mut current = this;

    // observed: five unrolled `+0x30` levels. The predicate receives the
    // child; every successful exit returns the parent held in `current`.
    let mut level = 0;
    while level < 5 {
        let child = SFStateVirtualID::at(current as usize).unk_30() as usize;
        let vtable = ActUnk80154550Child::at(child).unk_0() as usize;
        let entry = read_word(vtable, 0x0C) as usize;
        if call1(entry, child as u32) != 0 {
            return current;
        }
        current = SFStateVirtualID::at(current as usize).unk_30() as usize;
        level += 1;
    }

    // observed: after the fifth failure the recursion starts at the fifth
    // child, which the loop left in `current`.
    s_f_state_virtual_id_da_yoshi_super_id(current)
}

/// Compares the last `':'`-separated component of an object's name with a
/// supplied name.
///
/// Both sides are split with `strrchr(..., ':')`; the comparison then uses
/// `strcmp` on the component after the final colon. A missing colon is treated
/// as "the whole string" for the supplied name, exactly as the original's
/// `col + 1` pointer arithmetic does for the object's own name.
///
/// # Original
/// - Ghidra: `FUN_80154630` at `0x80154630` (136 bytes)
/// - Symbol: `sFStateID_c<daYoshi_c>::isSameName(const char*) const`
/// - Evidence: `work/ghidra/main-gb/export/80154630_FUN_80154630.c`
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot returns a C string.
/// * `name` - C string to compare against.
///
/// # Returns
/// `true` when the last name components are equal.
///
/// # Side effects
/// One virtual call and two `strrchr`/`strcmp` calls; no writes.
///
/// # Safety
/// `name` must be a NUL-terminated string; the virtual `+0x20` slot must return
/// a NUL-terminated string. As in the original, if that string contains no
/// colon the code forms `base + 1`; callers must ensure the pointer is
/// meaningful enough for `strcmp`.
///
/// # Confidence
/// high - the two `strrchr` calls and the final equality are explicit.
pub unsafe fn s_f_state_id_da_yoshi_is_same_name(this: usize, name: usize) -> bool {
    let mut right = name;

    // observed: `col = strrchr(name, ':'); if (col != 0) right = col + 1;`.
    let colon = call2(FN_802E1C40, right as u32, 0x3A);
    if colon != 0 {
        right = colon.wrapping_add(1) as usize;
    }

    // observed: `(**(code **)(*this + 0x20))(this)` returns the object name.
    let own = vcall0(this, 0x20) as usize;
    let own_colon = call2(FN_802E1C40, own as u32, 0x3A);

    // observed: `strcmp(own_colon + 1, right) == 0`.
    call2(FN_802E1AB4, own_colon.wrapping_add(1), right as u32) == 0
}
}

