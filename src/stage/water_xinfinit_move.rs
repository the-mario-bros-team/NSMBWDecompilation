//! `daWaterXinfinitMove_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaWaterXinfinitMove, SFStateMgr, SSelectionRecordS};
use crate::game::bases::*;


/// Counts the `+0x1A498` timer down and re-evaluates `+0xB0` when it reaches
/// zero.
///
/// # Original
/// - Ghidra: `FUN_80753b20` at `0x80753B20` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753b20_FUN_80753b20.c`
///
/// # Arguments
/// * `this` - the actor; timer `+0x1A498`, Y at `+0xB0`, state byte `+0x348`
///   (read by the callee).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x1A498` (floored at zero) and, only when it is zero, overwrites
/// `+0xB0` with `0x807537D0(value, this)`.
///
/// # Safety
/// `this` must be live; `0x807537D0` takes `f1` and `r3 = this` and returns
/// `f1`.
///
/// # Confidence
/// high - the counter, the guard and the call are literal.
pub unsafe fn da_water_xinfinit_move_execute_state_move(this: usize) {
    let base_actor = DBaseActor::at(this);
    let timer = crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateMoveThis::at(this as usize).unk_1a498();
    if timer != 0 {
        crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateMoveThis::at(this as usize).set_unk_1a498( timer - 1);
    }
    if crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateMoveThis::at(this as usize).unk_1a498() == 0 {
        let value = base_actor.pos().y();
        base_actor.pos().set_y(call_f32_ret_u32(crate::platform::rel(0x8075_37D0), value, this as u32));
    }
}

/// Drives the `+0x1A4A8` window: bails out to virtual `+0x394` slot `+0x18`
/// while either mask word is set, otherwise steps the axis unless it is already
/// settled at its edge.
///
/// # Original
/// - Ghidra: `FUN_807538e0` at `0x807538E0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807538e0_FUN_807538e0.c`
///
/// # Arguments
/// * `this` - owner; mask words `+0x358`/`+0x35C`, direction `+0x348`,
///   window side `+0x1A4A4`, coordinate `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x394` virtual slot with `0x80831FD0`, or calls
/// [`water_xinfinit_move_step_window_latch`] and stores the result back at `+0xB0`.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable valid.
///
/// # Confidence
/// medium - the raw words at `0x8075390C..0x80753918` are
/// `and r5,r0,r0` / `and r6,r4,r4` / `or. r0,r4,r0` / `beq`, so the two
/// `0x8042A078` mask loads are dead and the real guard is
/// `(+0x358 | +0x35C) == 0`; the Ghidra export's two masked tests are not what
/// the object code does. Everything else - the `+0x1A4A4`/`+0x348` settled
/// pairs and the `0x80831FD0` slot argument - is literal.
pub unsafe fn da_water_xinfinit_move_execute_state_switch_wait(this: usize) {
    let water_xinfinit_move = DaWaterXinfinitMove::at(this);
    let base_actor = DBaseActor::at(this);
    // observed 0x807538F8..0x80753914: both words are ANDed with the pair at
    // `[0x8042A078]` before the OR - `and r0,r5,r0` / `and r4,r6,r4`.
    let table = platform::read_u32(0x8042_A078) as usize;
    let masks = (crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateSwitchWaitThis::at(this as usize).unk_358() & SSelectionRecordS::at(table).unk_0())
        | (water_xinfinit_move.unk_35c() & SSelectionRecordS::at(table as usize).hi());
    if masks != 0 {
        let interface = crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateSwitchWaitThis::at(this as usize).state_mgr() as usize;
        abi_call2!(
            SFStateMgr::at(interface as usize).unk_18() as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8083_1FD0u32)
        );
        return;
    }

    let side = water_xinfinit_move.unk_1a4a4();
    let direction = DActor::at(this).facing();
    let settled = (side == 0 && direction == 0) || (side == 1 && direction == 1);
    if !settled {
        let moved = water_xinfinit_move_step_window_latch(base_actor.pos().y(), this);
        base_actor.pos().set_y(moved);
    }
}

/// Advances the `+0x1A498` timer, re-samples `+0xB0` when it expires, and
/// drives the tilt sub-object from the button masks.
///
/// # Original
/// - Ghidra: `FUN_807539E0` at `0x807539E0` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807539e0_FUN_807539e0.c`
///
/// # Arguments
/// * `this` - actor; timer `+0x1A498`, Y `+0xB0`, mode `+0x1A4A4`, state
///   `+0x348`, masks `+0x358`/`+0x35C`, sub-object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this + 0xB0`, `+0x348`, `+0x1A498`; calls `0x807537D0` and the
/// `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `this` must be live and the pad globals at `0x8042A078` initialised.
///
/// # Confidence
/// high - the countdown, the `f32` resample and both mask tests are explicit;
/// the `+0x394` vtable is called through the slot address as the brief
/// requires.
pub unsafe fn da_water_xinfinit_move_execute_state_switch_move(this: usize) {
    let water_xinfinit_move = DaWaterXinfinitMove::at(this);
    let base_actor = DBaseActor::at(this);
    let actor = DActor::at(this);
    let mut timer = water_xinfinit_move.unk_1a498();
    if timer != 0 {
        timer -= 1;
        water_xinfinit_move.set_unk_1a498(timer);
    }
    if water_xinfinit_move.unk_1a498() == 0 {
        let y = call_f32_ret_u32(crate::platform::rel(0x8075_37D0), base_actor.pos().y(), this as u32);
        base_actor.pos().set_y(y);
    }

    let pad = platform::read_u32(0x8042_A078) as usize;
    let pressed = SSelectionRecordS::at(pad as usize).hi() & water_xinfinit_move.unk_35c();
    let held = SSelectionRecordS::at(pad).unk_0() & crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateSwitchMoveThis::at(this as usize).unk_358();
    if (pressed | held) == 0 {
        let mode = water_xinfinit_move.unk_1a4a4();
        if mode == 0 {
            actor.set_facing(1);
        } else if mode == 1 {
            actor.set_facing(0);
        }
        let vtable = crate::game::layouts::RecDaWaterXinfinitMoveExecuteStateSwitchMoveThis::at(this as usize).state_mgr() as usize;
        let function = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(function, this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8083_1F90u32));
    } else if water_xinfinit_move.unk_1a4a4() == 0 && actor.facing() == 1 {
        water_xinfinit_move.set_unk_1a498(3);
    } else if water_xinfinit_move.unk_1a4a4() == 1 && actor.facing() == 0 {
        water_xinfinit_move.set_unk_1a498(3);
    }
}


/// Constructs the large `daWaterMove_c` actor (`0x1A4C8` bytes).
///
/// The object embeds two `0x80169CD0` spline/motion holders at `+0x3F0` and
/// `+0x430`, two `0x8016A5E0` effect controllers at `+0x47C` and `+0x4A8`, and
/// two `0x802DC9A0` arrays at `+0x59C` and `+0xD578`, plus two more small
/// arrays at `+0xD6E0` and `+0xD730`.
///
/// # Original
/// `FUN_807531D0`, `0x807531D0`, 420 bytes,
/// `work/ghidra/rel-d_basesNP/export/807531d0_FUN_807531d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C signature is `void`.
///
/// # Side effects
/// Allocates `0x1A4C8` bytes, calls the base constructor and several
/// container/effect constructors, and fills the actor through `+0xD818`.
/// The trailing `0x802DCDBC` register-restore thunk is omitted.
///
/// # Safety
/// The allocator and all called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daWaterMove_c` state table that shares this vtable family.
pub unsafe fn da_water_xinfinit_move_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1A4C8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_2FB0));
        abi_call1!(0x8006_9020, actor + DaWaterXinfinitMove::OFFSET_UNK_3D0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaWaterXinfinitMove::OFFSET_UNK_3F0);
        abi_call1!(0x8016_9CD0, actor + DaWaterXinfinitMove::OFFSET_UNK_430);
        DaWaterXinfinitMove::at(actor as usize).set_unk_470(0x8032_95D8);
        DaWaterXinfinitMove::at(actor as usize).set_unk_474(0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_478(0);
        abi_call1!(0x8016_A5E0, actor + DaWaterXinfinitMove::OFFSET_UNK_47C);
        DaWaterXinfinitMove::at(actor as usize).set_unk_470(0x8032_9578);
        DaWaterXinfinitMove::at(actor as usize).set_unk_498(0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_49c(0x8032_95D8);
        DaWaterXinfinitMove::at(actor as usize).set_unk_4a0(0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_4a4(0);
        abi_call1!(0x8016_A5E0, actor + DaWaterXinfinitMove::OFFSET_UNK_4A8);
        DaWaterXinfinitMove::at(actor as usize).set_unk_49c(0x8032_9578);
        DaWaterXinfinitMove::at(actor as usize).set_unk_4c4(0);
        abi_call1!(0x8006_9020, actor + DaWaterXinfinitMove::OFFSET_UNK_514);
        abi_call1!(0x8006_9020, actor + DaWaterXinfinitMove::OFFSET_UNK_530);
        DaWaterXinfinitMove::at(actor as usize).set_unk_54c(0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_550(0);
        abi_call1!(0x8016_A010, actor + DaWaterXinfinitMove::OFFSET_UNK_554);
        DaWaterXinfinitMove::at(actor as usize).set_unk_554(crate::platform::rel(0x807E_35A8));
        // unknown: 0x80601CD0 is the element constructor used by the array
        // builder 0x802DC9A0; the counts/sizes are explicit.
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterXinfinitMove::OFFSET_UNK_59C,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x1130
        );
        DaWaterXinfinitMove::at(actor as usize).set_unk_d3dc(0xFFFF_FFFF);
        DaWaterXinfinitMove::at(actor as usize).set_unk_d3e0(0xFF);
        abi_call1!(0x8016_A010, actor + DaWaterXinfinitMove::OFFSET_UNK_D3F0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_d3f0(crate::platform::rel(0x807E_35C8));
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterXinfinitMove::OFFSET_UNK_D578,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterXinfinitMove::OFFSET_UNK_D6E0,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + DaWaterXinfinitMove::OFFSET_UNK_D730,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        DaWaterXinfinitMove::at(actor as usize).set_unk_d814(0);
        DaWaterXinfinitMove::at(actor as usize).set_unk_d818(0);
    }
    actor // r3: the new actor, or 0 (`mr r3,r28`)
}

/// Registers the three `daWaterXinfinitMove_c` states.
///
/// The names start `StateID_S`, `StateID_S` and `StateID_M`; all three share
/// the state vtable `0x808131F8`, the destructor `0x80753F60`, and the
/// parameter blocks at `0x80813110`, `0x80813134`, `0x80813158`.
///
/// # Original
/// `FUN_80753CE0`, `0x80753CE0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80753ce0_FUN_80753ce0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links three state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor and parameter address is explicit.
pub unsafe fn da_water_xinfinit_move_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_1F90),
        crate::platform::rel(0x8081_317C),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3110),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_1F80),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1FD0),
        crate::platform::rel(0x8081_31A8),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3134),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_1FC0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2010),
        crate::platform::rel(0x8081_31D4),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3158),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_2000),
    );
}

/// Destroys one registered `daWaterXinfinitMove_c` state object.
///
/// # Original
/// `FUN_80753F60`, `0x80753F60`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80753f60_FUN_80753f60.c`.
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
pub unsafe fn da_water_xinfinit_move_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Refreshes the `+0x514` effect and re-binds the `+0x1A4B8` handle.
///
/// # Original
/// - Ghidra: `FUN_80753780` at `0x80753780` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753780_FUN_80753780.c`
///
/// # Arguments
/// * `this` - the actor; effect at `+0x514`, handle at `+0x1A4B8`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800EDEB0(this+0x514)` and `0x800EBB30([0x8042A100], handle)`.
///
/// # Safety
/// `this`, `this+0x514` and `[0x8042A100]` must be live.
///
/// # Confidence
/// medium - both calls and both offsets are literal; `0x800EDEB0` and
/// `0x800EBB30` are unclaimed and are named by address only.
pub unsafe fn water_xinfinit_move_refresh_effect(this: usize) -> u32 {
    abi_call1!(0x800E_DEB0, this + DaWaterXinfinitMove::OFFSET_UNK_514);
    abi_call2!(
        0x800E_BB30,
        platform::read_u32(0x8042_A100),
        DaWaterXinfinitMove::at(this).unk_1a4b8()
    );
    1
}

/// Destroys a `daWaterMove_c` actor (`0x1A4C8` bytes) and optionally frees it.
///
/// Tears the object down in construction-reverse order: the three
/// `0x802DC9A0`-built arrays at `+0xD730`, `+0xD6E0` (four records of `4`
/// bytes) and `+0xD578` (twenty `0xC`-byte records), the two `0x8016A5E0`
/// sub-objects at `+0xD3F0` and `+0x554`, the `0x80069020` effect holders at
/// `+0x530`/`+0x514`, the motion holders at `+0x49C`/`+0x470`, the animation
/// holders at `+0x430`/`+0x3F0` and the resource accessor at `+0x3D0`, then runs
/// the base teardown `0x800671B0`.
///
/// # Original
/// - Ghidra: `FUN_80753b80` at `0x80753B80` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753b80_FUN_80753b80.c`
///
/// # Arguments
/// * `this` - the actor, or `0`. The `0x802DCD74` `_savegpr_27` prologue leaves
///   `r3` = `this` and `r4` = `free`; Ghidra models it as a 64-bit return and
///   reads `this` from the high half.
/// * `free` - only a positive value releases `this` through `0x80162920`.
///
/// # Returns
/// `this` unchanged, matching the `r3` restore at the epilogue.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` three times, `0x8016A030` twice,
/// `0x80069060` three times, `0x801676A0`/`0x80169D20` twice each,
/// `0x800671B0` once and, when `free > 0`, `0x80162920(this)`.
///
/// # Safety
/// `this` must be zero or a fully constructed instance of the
/// `0x1A4C8`-byte water-move actor whose arrays and sub-objects are live.
///
/// # Confidence
/// high - all five call targets, the three array descriptors, the twelve
/// offsets and the `free > 0` guard are literal; the class name is
/// `// inferred:` from [`da_water_xinfinit_move_c_class_init`], the constructor of the same size that
/// fills exactly these fields.
pub unsafe fn da_water_move_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the `this + 0x514`, `this + 0xD3F0` and `this + 0x554`
        // `addic.` guards can only fail when `this` is negative, so they are
        // unconditional for a real object.
        abi_call4!(0x802D_CA98, this + DaWaterXinfinitMove::OFFSET_UNK_D730, crate::platform::rel(0x8064_6C90u32), 4, 0x14);
        abi_call4!(0x802D_CA98, this + DaWaterXinfinitMove::OFFSET_UNK_D6E0, crate::platform::rel(0x8064_6C90u32), 4, 0x14);
        abi_call4!(0x802D_CA98, this + DaWaterXinfinitMove::OFFSET_UNK_D578, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x14);
        abi_call2!(0x8016_A030, this + DaWaterXinfinitMove::OFFSET_UNK_D3F0, 0);

        abi_call4!(0x802D_CA98, this + DaWaterXinfinitMove::OFFSET_UNK_59C, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x1130);
        abi_call2!(0x8016_A030, this + DaWaterXinfinitMove::OFFSET_UNK_554, 0);

        abi_call2!(0x8006_9060, this + DaWaterXinfinitMove::OFFSET_UNK_530, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + DaWaterXinfinitMove::OFFSET_UNK_514, 0xFFFF_FFFF);

        abi_call2!(0x8016_76A0, this + DaWaterXinfinitMove::OFFSET_UNK_49C, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, this + DaWaterXinfinitMove::OFFSET_UNK_470, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, this + DaWaterXinfinitMove::OFFSET_UNK_430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, this + DaWaterXinfinitMove::OFFSET_UNK_3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + DaWaterXinfinitMove::OFFSET_UNK_3D0, 0xFFFF_FFFF);

        abi_call2!(0x8006_71B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Steps the `+0x1A4A8` window exactly like [`water_move_step_bounce_window`] and latches the
/// matching `+0x1A490`/`+0x1A494` word into `+0x1A498`.
///
/// # Original
/// - Ghidra: `FUN_807537d0` at `0x807537D0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807537d0_FUN_807537d0.c`
///
/// # Arguments
/// * `x` - current coordinate.
/// * `this` - owner; direction byte `+0x348`, window `+0x1A4A8`/`+0x1A4AC`,
///   ceiling `+0x1A4B0`, latch pair `+0x1A490`/`+0x1A494` -> `+0x1A498`.
///
/// # Returns
/// The stepped coordinate, or the edge when it clamps.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the offsets (including the two `addis`-relative window bases), the
/// `0x807CE8A0 = 0.0625` / `0x807CE8A4 = 0.125` constants, the `+0x1A4B0`
/// clamp and the two latch writes are literal. `cmpli 1` restricts the
/// negation to the exact direction value `1`, unlike [`water_move_step_bounce_window`]'s
/// `cmpli 1` on a plain byte.
pub unsafe fn water_xinfinit_move_step_window_latch(x: f32, this: usize) -> f32 {
    let actor = DActor::at(this);
    let water_xinfinit_move = DaWaterXinfinitMove::at(this);
    let direction = actor.facing();
    let (delta, edge_index) = if direction != 0 {
        (x - water_xinfinit_move.unk_1a4ac(), 1usize)
    } else {
        (water_xinfinit_move.unk_1a4a8() - x, 0usize)
    };

    let mut step = delta * platform::read_f32(crate::platform::rel(0x807C_E8A0))
        + platform::read_f32(crate::platform::rel(0x807C_E8A4));
    let ceiling = water_xinfinit_move.unk_1a4b0();
    if step >= ceiling {
        step = ceiling;
    }
    if direction == 1 {
        step = -step;
    }
    let moved = x + step;

    if edge_index == 0 {
        let edge = water_xinfinit_move.unk_1a4a8();
        if moved < edge {
            return moved;
        }
        actor.set_facing(1);
        water_xinfinit_move.set_unk_1a498(water_xinfinit_move.unk_1a490());
        edge
    } else {
        let edge = crate::game::layouts::RecWaterXinfinitMoveStepWindowLatchThis::at(this as usize).unk_1a4a8(edge_index);
        if edge < moved {
            return moved;
        }
        actor.set_facing(0);
        water_xinfinit_move.set_unk_1a498(water_xinfinit_move.unk_1a494());
        edge
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80754080` at `0x80754080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754080_FUN_80754080.c`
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
/// - Ghidra: `FUN_80754080` at `0x80754080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754080_FUN_80754080.c`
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
pub unsafe fn call_interface_slot_18_80754080(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807540b0` at `0x807540B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807540b0_FUN_807540b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807540b0` at `0x807540B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807540b0_FUN_807540b0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_807540b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
