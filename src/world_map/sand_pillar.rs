//! `daWmSandPillar_c`: the sand pillar of World 2, 25 functions.
//!
//! Start at [`da_wm_sand_pillar_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmSandPillar`] view of guest memory
//! (`layouts/worldmap/daWmSandPillar_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmSandPillar, FBase, Rec80778a50Owner};
use super::engine::*;

/// Data table at `0x807C_F510`, indexed by `da_wm_sand_pillar_execute_state_move_ready`.
const TBL_807CF510: usize = 0x807C_F510;

/// Data table at `0x807C_F51C`, indexed by `init_sand_pillar_80777ba0`.
const TBL_807CF51C: usize = 0x807C_F51C;

/// Data table at `0x807C_F528`, indexed by `da_wm_sand_pillar_initialize_state_bottom_wait`.
const TBL_807CF528: usize = 0x807C_F528;

/// Data table at `0x807C_F534`, indexed by `da_wm_sand_pillar_execute_state_move_up`.
const TBL_807CF534: usize = 0x807C_F534;

/// Data table at `0x807C_F540`, indexed by `da_wm_sand_pillar_execute_state_move_ready`.
const TBL_807CF540: usize = 0x807C_F540;

/// Data table at `0x807C_F54C`, indexed by `da_wm_sand_pillar_execute_state_move_up`.
const TBL_807CF54C: usize = 0x807C_F54C;

/// Data table at `0x807C_F564`, indexed by `da_wm_sand_pillar_initialize_state_bottom_wait`.
const TBL_807CF564: usize = 0x807C_F564;

/// Data table at `0x807C_F570`, indexed by `da_wm_sand_pillar_initialize_state_top_wait`.
const TBL_807CF570: usize = 0x807C_F570;

/// `"cobSandpillar"`
const STR_COBSANDPILLAR: usize = 0x8081_7830;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_7820;
/// `"daWmSandPillar_c::StateID_Ready"`
const STR_DAWMSANDPILLAR_C_STATEID_READY: usize = 0x8081_7BE8;
/// `"daWmSandPillar_c::StateID_BottomWait"`
const STR_DAWMSANDPILLAR_C_STATEID_BOTTOMWAIT: usize = 0x8081_7C08;
/// `"daWmSandPillar_c::StateID_MoveReady"`
const STR_DAWMSANDPILLAR_C_STATEID_MOVEREADY: usize = 0x8081_7C30;
/// `"daWmSandPillar_c::StateID_MoveUp"`
const STR_DAWMSANDPILLAR_C_STATEID_MOVEUP: usize = 0x8081_7C54;
/// `"daWmSandPillar_c::StateID_TopWait"`
const STR_DAWMSANDPILLAR_C_STATEID_TOPWAIT: usize = 0x8081_7C78;
/// `"daWmSandPillar_c::StateID_MoveDown"`
const STR_DAWMSANDPILLAR_C_STATEID_MOVEDOWN: usize = 0x8081_7C9C;
/// `"daWmSandPillar_c::StateID_BottomWaitForever"`
const STR_DAWMSANDPILLAR_C_STATEID_BOTTOMWAITFOREVER: usize = 0x8081_7CC0;
/// `"daWmSandPillar_c::StateID_TopWaitForever"`
const STR_DAWMSANDPILLAR_C_STATEID_TOPWAITFOREVER: usize = 0x8081_7CEC;
/// `"daWmSandPillar_c::StateID_TopWaitFromTheStart"`
const STR_DAWMSANDPILLAR_C_STATEID_TOPWAITFROMTHESTART: usize = 0x8081_7D18;
/// `"ef_cobSandpillar"`
const STR_EF_COBSANDPILLAR: usize = 0x8081_7848;
/// `"Wm_cs_sandpillar01"`
const STR_WM_CS_SANDPILLAR01: usize = 0x8081_785C;
/// `"Wm_cs_sandpillar02"`
const STR_WM_CS_SANDPILLAR02: usize = 0x8081_7870;
/// `daWmSandPillar_c`'s vtable.
const VTABLE: u32 = 0x8081_7888;


/// Constructs the actor whose class vtable is `0x80817888`.
///
/// # Original
/// `FUN_807777B0`, `0x807777B0`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/807777b0_FUN_807777b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0`, `0x80168D10`,
/// `0x8016A5E0`, `0x802D7AA0` twice and `0x8015FC90`; writes `+0x60`,
/// `+0x184..+0x1EC`, `+0x224..+0x250`, `+0x260..+0x4C8`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn da_wm_sand_pillar_ctor(actor: usize) {
    let sand_pillar = DaWmSandPillar::at(actor);
    // observed: 0x802DCD74 supplies `this`; omitted.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    sand_pillar.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmSandPillar::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, sand_pillar.heap_allocator_addr());
    sand_pillar.set_unk_1a8(0);
    abi_call1!(MDL_CT, sand_pillar.model_addr());
    abi_call1!(FANM_CT, sand_pillar.chr_anim_addr());
    platform::write_u32(sand_pillar.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    sand_pillar.set_unk_224(0);
    sand_pillar.set_unk_228(0x8032_95D8);
    sand_pillar.set_unk_22c(0);
    sand_pillar.set_unk_230(0);
    abi_call1!(M_ALLOCATOR_CT, actor + 0x234);
    sand_pillar.set_unk_228(0x8032_9578);
    sand_pillar.set_unk_250(0);
    abi_call1!(EFFECT_CT, actor + 0x260);
    sand_pillar.set_unk_374(0);
    sand_pillar.set_unk_378(0);
    sand_pillar.set_unk_37c(0);
    sand_pillar.set_unk_37d(0);
    sand_pillar.set_unk_380(0);
    sand_pillar.set_unk_384(0);
    sand_pillar.set_unk_260(0x8031_0ED8);
    abi_call1!(EFFECT_CT, actor + 0x388);
    sand_pillar.set_unk_49c(0);
    sand_pillar.set_unk_4a0(0);
    sand_pillar.set_unk_4a4(0);
    sand_pillar.set_unk_4a5(0);
    sand_pillar.set_unk_4a8(0);
    sand_pillar.set_unk_4ac(0);
    sand_pillar.set_unk_388(0x8031_0ED8);
    sand_pillar.set_unk_4b0(crate::platform::rel(0x8081_7930));
    sand_pillar.set_unk_4b4(crate::platform::rel(0x807D_1018));
    sand_pillar.set_unk_4b8(crate::platform::rel(0x8081_7960));
    sand_pillar.set_unk_4bc(crate::platform::rel(0x8081_7978));
    sand_pillar.set_unk_4c0(actor as u32);
    sand_pillar.set_unk_4c4(0);
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x4C8,
        actor + 0x4B4,
        actor + 0x4B8,
        crate::platform::rel(0x8083_2960u32)
    );
    sand_pillar.set_unk_4b0(crate::platform::rel(0x8081_7900));
    // observed: 0x802DCDC0 is a compiler save/restore thunk; omitted.
}

/// Reports the binding state of the `+0x504` slot.
///
/// # Original
/// - Ghidra: `FUN_80777FE0` at `0x80777FE0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777fe0_FUN_80777fe0.c`
///
/// # Arguments
/// * `this` - owner: slot flag at `+0x504`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts one of the `0x808329A0`/`0x80832AE0`/`0x80832B60` cells through the
/// `+0x4B0` object's `+0x18` slot, selected by two `0x800FAE40`/`0x800FB040`
/// queries over the `0x807714F0` handle.
///
/// # Safety
/// `this` must be a live owner; the handle returned by `0x807714F0` must be
/// valid for the two queries.
///
/// # Confidence
/// medium - the message cells and the virtual slot are literal, but the
/// `0x807714F0` export prints no arguments and no receiver, so it is called as
/// the parameterless accessor its prototype shows.
pub unsafe fn da_wm_sand_pillar_execute_state_ready(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let message = this + 0x4B0;
    if sand_pillar.unk_504() == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32));
        return;
    }
    let handle = call0_ret(crate::platform::rel(0x8077_14F0)) as u8;
    let context = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, crate::platform::rel(0x8081_7840u32));
    if abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, handle as u32, context) == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_2AE0u32));
    } else if abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, handle as u32, context) == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_2B60u32));
    } else {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32));
    }
}

/// Loads `g3d/model.brres` and builds the `cobSandpillar` panes.
///
/// # Original
/// - Ghidra: `FUN_80777E10` at `0x80777E10` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777e10_FUN_80777e10.c`
///
/// # Arguments
/// * `this` - sand-pillar actor: accessor `+0x18C`, resource `+0x1A8`, model
///   `+0x1AC`, animation `+0x1EC`, second model at `+0x224`/`+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor at priority `0x20`, loads `cobSandpillar` from
/// `g3d/model.brres`, binds two panes through `0x80239E30`/`0x80169D90` and
/// `0x8023A0B0`/`0x801650D0`, copies the second model pointer, binds its
/// animation, sets the `1.0` rate and closes the accessor.
///
/// # Safety
/// `this` must be a live actor and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both model blocks and every binding call match the translated loader
/// family (`load_rot_large`, `load_tarzan_tsuta_model_8073f8e0`).
pub unsafe fn da_wm_sand_pillar_create_model(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        sand_pillar.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBSANDPILLAR),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    sand_pillar.set_unk_1a8(resource);

    let binding = abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR));
    let mut single = crate::platform::GuestLocal::new( [binding]);
    abi_call6!(
        MDL_CREATE,
        sand_pillar.model_addr(),
        single.as_mut_ptr() as u32,
        sand_pillar.heap_allocator_addr(),
        0x27,
        1,
        0
    );

    let animation = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR));
    let mut pair = crate::platform::GuestLocal::new( [binding, animation]);
    abi_call5!(
        ANM_CHR_CREATE,
        sand_pillar.chr_anim_addr(),
        pair.as_mut_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        sand_pillar.heap_allocator_addr(),
        0
    );

    let second = abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR));
    sand_pillar.set_unk_224(second);
    let mut pair = crate::platform::GuestLocal::new( [binding, second]);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        this + 0x228,
        pair.as_mut_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        sand_pillar.heap_allocator_addr(),
        0,
        1
    );

    let mut slot = crate::platform::GuestLocal::new( [sand_pillar.unk_224()]);
    abi_call5!(
        ANM_TEX_SRT_SET_ANM,
        this + 0x228,
        sand_pillar.model_addr(),
        slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.model_addr(),
        (this + 0x228) as u32,
    );
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, sand_pillar.heap_allocator_addr());
}

/// Advances the height gauge of the `+0x4B0` message owner.
///
/// # Original
/// - Ghidra: `FUN_80778500` at `0x80778500` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778500_FUN_80778500.c`
///
/// # Arguments
/// * `this` - gauge owner: step source at `+0x4F4`, accumulator at `+0xE0`,
///   mode word at `+0x504`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `+0x4F4` to `+0xE0`, clamps it against the per-character bounds
/// `0x807CF534[byte]`/`0x807CF54C[byte]` and posts `0x80832A60` or
/// `0x80832B20`.
///
/// # Safety
/// `this` must be a live owner; the byte at `+0x04` must index the two tables.
///
/// # Confidence
/// high - the two table bases, the three comparisons and the two message cells
/// are literal; the `unaff_GQR0` head/tail is the documented spill noise.
pub unsafe fn da_wm_sand_pillar_execute_state_move_up(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize * 4;
    let lower = platform::read_f32(crate::platform::rel(TBL_807CF534) + index);
    let upper = platform::read_f32(crate::platform::rel(TBL_807CF54C) + index);
    platform::call1(crate::platform::rel(0x8077_7F60), this as u32);

    let height = body.scale().y() + sand_pillar.unk_4f4();
    body.scale().set_y(height);

    let message = this + 0x4B0;
    let post = ptr_at(ptr_at(message) + 0x18);
    if sand_pillar.unk_504() == 0 {
        if lower < upper {
            if height <= lower {
                body.scale().set_y(lower);
                abi_call2!(post, message, crate::platform::rel(0x8083_2A60u32));
            }
        } else if lower <= height {
            body.scale().set_y(lower);
            abi_call2!(post, message, crate::platform::rel(0x8083_2A60u32));
        }
    } else if sand_pillar.unk_4f4() <= platform::read_f32(crate::platform::rel(0x807C_F584))
        && height <= lower
    {
        body.scale().set_y(lower);
        abi_call2!(post, message, crate::platform::rel(0x8083_2B20u32));
    }
}

/// Advances the height gauge with the full step/clamp state machine.
///
/// # Original
/// - Ghidra: `FUN_80778320` at `0x80778320` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778320_FUN_80778320.c`
///
/// # Arguments
/// * `this` - gauge owner: character byte at `+0x04`, accumulator at `+0xE0`,
///   step at `+0x4F4`, direction at `+0x4F8`, hold counter at `+0x4FC`, mode at
///   `+0x4EC`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Accumulates the step, flips `+0x4F8` from the per-character `0x807CF510`
/// table, clamps against `0x807CF540`/`0x807CF54C`, decrements `+0x4FC` and
/// posts `0x80832A20` when it reaches zero.
///
/// # Safety
/// `this` must be a live owner with the `+0x04` byte indexing the tables.
///
/// # Confidence
/// high - the four table bases and the two clamp branches are literal.
pub unsafe fn da_wm_sand_pillar_execute_state_move_ready(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize * 4;
    let upper = platform::read_f32(crate::platform::rel(TBL_807CF540) + index);
    let limit = platform::read_f32(crate::platform::rel(TBL_807CF54C) + index);

    if sand_pillar.unk_4ec() == 1 {
        let previous = body.scale().y();
        let old_step = sand_pillar.unk_4f4();
        platform::call1(crate::platform::rel(0x8077_7F60), this as u32);
        // observed: +0xE0 and the step +0x4F4 are read again after 0x80777F60
        // (which moves the step); the sign test uses the step from before it.
        let step = sand_pillar.unk_4f4();
        let zero = platform::read_f32(crate::platform::rel(0x807C_F584));
        body.scale().set_y(body.scale().y() + step);
        if zero == step {
            if old_step > zero {
                sand_pillar.set_unk_4f8(-platform::read_f32(crate::platform::rel(TBL_807CF510) + index));
            } else if old_step < zero {
                sand_pillar.set_unk_4f8(f32::from_bits(platform::read_u32(crate::platform::rel(TBL_807CF510) + index)));
            }
        }
        let current = body.scale().y();
        if previous < limit && current >= limit {
            sand_pillar.set_unk_4f8(zero);
            sand_pillar.set_unk_4fc(sand_pillar.unk_4fc() - 1);
        } else if previous > upper && current <= upper {
            sand_pillar.set_unk_4f8(zero);
        }
        if sand_pillar.unk_4fc() < 1 {
            let message = this + 0x4B0;
            let post = ptr_at(ptr_at(message) + 0x18);
            abi_call2!(post, message, crate::platform::rel(0x8083_2A20u32));
        }
    }
}

/// Steps a clamped value toward its target by at most one increment.
///
/// `+0x4F4` moves toward `+0x4F8` by `+0x500` and never overshoots: when
/// approaching from below it is clamped up to the target, when approaching
/// from above it is clamped down.
///
/// # Original
/// - Ghidra: `FUN_80777f60` at `0x80777F60` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777f60_FUN_80777f60.c`
///
/// # Arguments
/// - `this`: object; value `+0x4F4`, target `+0x4F8`, step `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4F4` at most twice.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - both branches, both clamps and the two `fcmpu` guards are literal.
pub unsafe fn step_value_toward_target_80777f60(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let mut value = sand_pillar.unk_4f4();
    let target = sand_pillar.unk_4f8();
    if value < target {
        value += sand_pillar.unk_500();
        sand_pillar.set_unk_4f4(value);
        if value <= target {
            return;
        }
        sand_pillar.set_unk_4f4(target);
        return;
    }
    if value <= target {
        return;
    }
    value -= sand_pillar.unk_500();
    sand_pillar.set_unk_4f4(value);
    if target <= value {
        return;
    }
    sand_pillar.set_unk_4f4(target);
}

/// Deleting destructor: releases the object through `0x802B9280` when asked.
///
/// # Original
/// - Ghidra: `FUN_80777910` at `0x80777910` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777910_FUN_80777910.c`
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `free`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees `this` through `0x802B9280` when both arguments allow it.
///
/// # Safety
/// `this` must be null or a live object allocated by the matching allocator.
///
/// # Confidence
/// high - the two guards and the call are literal; the class is `// unknown:`.
pub unsafe fn delete_object_80777910(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Deleting destructor twin of [`delete_object_80777910`], at a second address.
///
/// # Original
/// - Ghidra: `FUN_80777950` at `0x80777950` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777950_FUN_80777950.c`
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `free`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees `this` through `0x802B9280` when both arguments allow it.
///
/// # Safety
/// `this` must be null or a live object allocated by the matching allocator.
///
/// # Confidence
/// high - the body is instruction-for-instruction identical to
/// [`delete_object_80777910`]; the class is `// unknown:`.
pub unsafe fn delete_object_80777950(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_80777990` at `0x80777990` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777990_FUN_80777990.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - two visible null/positive guards and two calls, identical to
/// [`destroy_member_then_free_when_flagged_806357e0`].
pub unsafe fn destroy_state_object_80777990(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Byte-twin of [`destroy_state_object_80777990`] with one extra redundant branch.
///
/// # Original
/// - Ghidra: `FUN_807779f0` at `0x807779F0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807779f0_FUN_807779f0.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - the raw words differ from `0x80777990` only by a second
/// `beq 0x80777A28` after the outer guard, which changes no behaviour.
pub unsafe fn destroy_state_object_807779f0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Resets a per-type float object to rate `1.0` and installs the table word.
///
/// # Original
/// - Ghidra: `FUN_80778640` at `0x80778640` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778640_FUN_80778640.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate/transform object at
///   `+0x1EC` and the table slot at `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(1.0, this + 0x1EC)` (constant at `0x807CF580`) and stores
/// the word at `0x807CF570 + (type & 0xFF) * 4` into `+0x4F0`.
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - the `rlwinm 2,22,29` index, both base addresses and the `lwz`/`stw`
/// pair are literal; `0x801680E0` uses the established `(f32, u32)` ABI.
pub unsafe fn da_wm_sand_pillar_initialize_state_top_wait(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let fbase = FBase::at(this);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.chr_anim_addr(),
    );
    let index = (fbase.params() & 0xFF) as usize;
    sand_pillar.set_unk_4f0(platform::read_u32(crate::platform::rel(TBL_807CF570) + index * 4));
}

/// Resets a per-type float object to rate `1.0`, clears its start value and
/// installs the table word.
///
/// # Original
/// - Ghidra: `FUN_807786e0` at `0x807786E0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807786e0_FUN_807786e0.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate object at `+0x1EC`,
///   the table slot at `+0x4F0` and the start value at `+0x4F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(1.0, this + 0x1EC)`, writes the `0.0` at `0x807CF584`
/// into `+0x4F4` and stores `0x807CF570[(type & 0xFF)]` into `+0x4F0`.
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - all three constants, both index computations and the `stfs`/`lwz`
/// stores are literal.
pub unsafe fn da_wm_sand_pillar_initialize_state_top_wait_forever(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let fbase = FBase::at(this);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.chr_anim_addr(),
    );
    sand_pillar.set_unk_4f4(platform::read_f32(crate::platform::rel(0x807C_F584)));
    let index = (fbase.params() & 0xFF) as usize;
    sand_pillar.set_unk_4f0(platform::read_u32(crate::platform::rel(TBL_807CF570) + index * 4));
}

/// Resets a per-type float object to rate `0.0` and stores the negated table
/// value.
///
/// # Original
/// - Ghidra: `FUN_80778770` at `0x80778770` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778770_FUN_80778770.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate object at `+0x1EC`,
///   the current value at `+0x4F4` and the limit at `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(0.0, this + 0x1EC)` (constant `0x807CF584`), writes that
/// same `0.0` into `+0x4F4`, and stores `-0x807CF510[(type & 0xFF)]` into
/// `+0x4F8` (the `lfs 0x18(r3)` / `fneg` pair, table base `0x807CF4F8`).
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - the `0x807CF4F8 + 0x18` table base, the `fneg` and the two stores
/// are literal. `lfs` targets `f0`, not GPR `r0`, so the `rlwinm` index is not
/// clobbered by the constant load.
pub unsafe fn da_wm_sand_pillar_initialize_state_move_down(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let fbase = FBase::at(this);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F584)),
        sand_pillar.chr_anim_addr(),
    );
    sand_pillar.set_unk_4f4(platform::read_f32(crate::platform::rel(0x807C_F584)));
    let index = (fbase.params() & 0xFF) as usize;
    sand_pillar.set_unk_4f8(-platform::read_f32(crate::platform::rel(TBL_807CF510) + index * 4));
}

/// Runs the spawn initialisation of the sand pillar.
///
/// # Original
/// - Ghidra: `FUN_80777BA0` at `0x80777BA0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777ba0_FUN_80777ba0.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC..+0xB4`, character
///   byte `+0x04`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Loads the model through [`da_wm_sand_pillar_create_model`], snapshots the spawn point into
/// `+0x128..+0x134` (with `350.0` as the fourth word), rebuilds the matrix
/// through [`da_wm_sand_pillar_calc_model`], mirrors the position into `+0x254..+0x25C`, and
/// replaces the y coordinate with the per-character table value
/// `0x807CF51C[byte]`.
///
/// # Safety
/// `this` must be a live actor; `+0x04` must index the character tables.
///
/// # Confidence
/// high - every store is a literal `lfs`/`stfs` pair and both table bases are
/// read out of the ELF.
pub unsafe fn init_sand_pillar_80777ba0(this: usize) -> u32 {
    let sand_pillar = DaWmSandPillar::at(this);
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8077_7E10u32), || da_wm_sand_pillar_create_model(this));

    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(platform::read_f32(crate::platform::rel(0x807C_F57C))); // 350.0

    crate::platform::in_frame(crate::platform::rel(0x8077_7D20u32), || da_wm_sand_pillar_calc_model(this));

    let index = (fbase.params() & 0xFF) as usize * 4;
    let height = platform::read_f32(crate::platform::rel(TBL_807CF51C) + index); // -320.0
    sand_pillar.set_unk_254(body.pos().x());
    body.pos().set_y(height);
    sand_pillar.set_unk_258(height);
    sand_pillar.set_unk_25c(body.pos().z());
    1
}

/// Rebuilds the actor matrix and binds it to the `+0x1AC` holder.
///
/// # Original
/// - Ghidra: `FUN_80777D20` at `0x80777D20` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777d20_FUN_80777d20.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, model holder `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform at `+0x7C`, applies the three rotations, then copies
/// the transform and the `+0xDC` node and enables the draw adapter.
///
/// # Safety
/// `this` must be live and the holder at `+0x1AC` initialised.
///
/// # Confidence
/// high - the three floats and three halfwords are the lost arguments of
/// `0x801C0BD0`/`0x8016EF50`; the stack slots at `0x80777D50..0x80777D94`
/// prove the argument order.
pub unsafe fn da_wm_sand_pillar_calc_model(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);

    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());

    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, sand_pillar.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, sand_pillar.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, sand_pillar.model_addr(), 0);
}

/// Enters the rising state: start height, frame budget and clip.
///
/// # Original
/// - Ghidra: `FUN_80778100` at `0x80778100` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778100_FUN_80778100.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the countdown `+0x4F0 = 0x807CF564[byte]` (`100`), the height
/// `+0xE0 = 0x807CF528[byte]` (`0.5`), binds the `cobSandPillar` clip at the
/// `1.0` rate, and clears the `+0x4EC` flag.
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - the two table words, the string argument and the `1.0` constant are
/// all literal.
pub unsafe fn da_wm_sand_pillar_initialize_state_bottom_wait(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize * 4;
    sand_pillar.set_unk_4f0(platform::read_u32(crate::platform::rel(TBL_807CF564) + index));
    body.scale().set_y(platform::read_f32(crate::platform::rel(TBL_807CF528) + index));

    let clip = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        ANM_CHR_SET_ANM,
        sand_pillar.chr_anim_addr(),
        sand_pillar.model_addr(),
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        sand_pillar.chr_anim_addr(),
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.model_addr(),
        sand_pillar.chr_anim_addr(),
    );
    sand_pillar.set_unk_4ec((0) as i32);
}

/// Re-binds the rising clip without touching the frame budget.
///
/// # Original
/// - Ghidra: `FUN_80778200` at `0x80778200` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778200_FUN_80778200.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the height `+0xE0 = 0x807CF528[byte]` (`0.5`), binds the
/// `cobSandPillar` clip at the `1.0` rate, and clears `+0x4EC`.
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - identical to [`da_wm_sand_pillar_initialize_state_bottom_wait`] minus the `+0x4F0` table store.
pub unsafe fn da_wm_sand_pillar_initialize_state_bottom_wait_forever(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize * 4;
    body.scale().set_y(platform::read_f32(crate::platform::rel(TBL_807CF528) + index));

    let clip = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        ANM_CHR_SET_ANM,
        sand_pillar.chr_anim_addr(),
        sand_pillar.model_addr(),
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        sand_pillar.chr_anim_addr(),
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.model_addr(),
        sand_pillar.chr_anim_addr(),
    );
    sand_pillar.set_unk_4ec((0) as i32);
}

/// Integrates the pillar height and latches the bottom wait state.
///
/// # Original
/// - Ghidra: `FUN_807787E0` at `0x807787E0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807787e0_FUN_807787e0.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; height `+0xE0`, step `+0x4F4`,
///   state machine `+0x4B0`, character byte `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the step, clamps the height to `0x807CF528[byte]` (`0.5`) and, when
/// the height reaches it, posts the `StateID_BottomWait` descriptor
/// `0x808329A0` through the `+0x4B0` object's `+0x18` slot.
///
/// # Safety
/// `this` must be live; the byte at `+0x04` must index the character table.
///
/// # Confidence
/// high - the `fcmpo`/`cror`/`bc 4,2` window at `0x80778828..0x80778830` folds
/// to `height <= limit`, the `unaff_GQR0` head/tail is the documented GQR0
/// spill noise, and the state descriptor is the one registered under
/// `daWmSandPillar_c::StateID_BottomWait`.
pub unsafe fn da_wm_sand_pillar_execute_state_move_down(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize * 4;
    let limit = platform::read_f32(crate::platform::rel(TBL_807CF528) + index); // 0.5

    step_value_toward_target_80777f60(this);

    let height = body.scale().y() + sand_pillar.unk_4f4();
    body.scale().set_y(height);

    if height <= limit {
        body.scale().set_y(limit);
        let message = this + 0x4B0;
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32)); // StateID_BottomWait
    }
}

/// Switches the pillar to its top height and re-binds the clip.
///
/// # Original
/// - Ghidra: `FUN_80778880` at `0x80778880` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778880_FUN_80778880.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the `cobSandPillar` clip at the `1.0` rate and finally writes
/// `+0xE0 = 0x807CF534[byte]` (`2.0`).
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - table offset `+0x3C` resolves to `0x807CF534` and the store really is
/// the last instruction of the body.
pub unsafe fn da_wm_sand_pillar_initialize_state_top_wait_from_the_start(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let clip = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1A8, crate::platform::rel(STR_COBSANDPILLAR)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        ANM_CHR_SET_ANM,
        sand_pillar.chr_anim_addr(),
        sand_pillar.model_addr(),
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        sand_pillar.chr_anim_addr(),
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        sand_pillar.model_addr(),
        sand_pillar.chr_anim_addr(),
    );

    let index = (fbase.params() & 0xFF) as usize * 4;
    body.scale().set_y(platform::read_f32(crate::platform::rel(TBL_807CF534) + index)); // 2.0
}


/// Registers the nine `daWmSandPillar_c` states and their tuning block.
///
/// The states are `Ready`, `Bottom`, `MoveRe...`, `MoveUp`, `TopWai...`,
/// `MoveDo...`, a second `Bottom`, a second `TopWai...` and a third
/// `TopWai...`. All descriptors use the state vtable `0x80817D48`, the
/// destructor `0x80779380`, and nine-word parameter blocks from `0x80817AA0`
/// to `0x80817BC0` (stride `0x24`).
///
/// Before the registrations the function copies four tuning words into
/// `0x808177FC..0x80817810` and pushes the class-name node whose callback is
/// the unexported `0x80779360`; after that node it copies one more word into
/// `0x8083294C`.
///
/// # Original
/// `FUN_80778C20`, `0x80778C20`, 1856 bytes,
/// `work/ghidra/rel-d_basesNP/export/80778c20_FUN_80778c20.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies five configuration words, builds nine state descriptors at
/// `0x80832960..0x80832B60`, and pushes ten registry nodes.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - all nine names, parameter blocks, vtable and config words are
/// explicit; only the role of `0x80779360` is unknown.
pub unsafe fn register_sand_pillar_states_80778c20() {
    platform::write_u32(crate::platform::rel(0x8081_77FC), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_7808), platform::read_u32(crate::platform::rel(0x807C_F588)));
    platform::write_u32(crate::platform::rel(0x8081_780C), platform::read_u32(crate::platform::rel(0x807C_F58C)));
    platform::write_u32(crate::platform::rel(0x8081_7810), platform::read_u32(crate::platform::rel(0x807C_F590)));

    // unknown: 0x80779360 has no exported function body; it is the class-name
    // node callback and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8077_9360), crate::platform::rel(0x8083_2940));
    platform::write_u32(crate::platform::rel(0x8083_294C), platform::read_u32(0x8042_CF84));

    register_state_desc(
        crate::platform::rel(0x8083_2960),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_READY),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7AA0),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2950),
    );
    register_state_desc(
        crate::platform::rel(0x8083_29A0),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_BOTTOMWAIT),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7AC4),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2990),
    );
    register_state_desc(
        crate::platform::rel(0x8083_29E0),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_MOVEREADY),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7AE8),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_29D0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2A20),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_MOVEUP),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7B0C),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2A10),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2A60),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_TOPWAIT),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7B30),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2A50),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2AA0),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_MOVEDOWN),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7B54),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2A90),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2AE0),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_BOTTOMWAITFOREVER),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7B78),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2AD0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2B20),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_TOPWAITFOREVER),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7B9C),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2B10),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2B60),
        crate::platform::rel(STR_DAWMSANDPILLAR_C_STATEID_TOPWAITFROMTHESTART),
        crate::platform::rel(0x8081_7D48),
        crate::platform::rel(0x8081_7BC0),
        crate::platform::rel(0x8077_9380),
        crate::platform::rel(0x8083_2B50),
    );
}

/// Destroys one registered `daWmSandPillar_c` state object.
///
/// # Original
/// `FUN_80779380`, `0x80779380`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80779380_FUN_80779380.c`.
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
/// high - every sand-pillar state registration names this callback.
pub unsafe fn destroy_state_object_80779380(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(S_STATE_ID_DT, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Inserts `item` into a singly linked list head stored at `+0x0C`.
///
/// Probes the candidate through its own vtable slot `+0x0C`. When that predicate
/// returns `0` the candidate is accepted: it is stored at `owner + 0x0C` and the
/// *link* address `owner + 4` is returned so the caller can splice it. A
/// non-zero predicate result rejects the candidate and returns null.
///
/// # Original
/// - Ghidra: `FUN_80778a50` at `0x80778A50` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80778a50_FUN_80778a50.c`
///
/// # Arguments
/// * `owner` - node whose `+0x0C` slot receives the accepted candidate.
/// * `item` - candidate object; its vtable lives at offset `0`, slot `+0x0C` is
///   the acceptance predicate.
///
/// # Returns
/// `owner + 4` when `item` is accepted, `0` otherwise.
///
/// # Side effects
/// Calls `item`'s vtable slot `+0x0C` and, on acceptance, writes `item` to
/// `owner + 0x0C`.
///
/// # Safety
/// `item` must point to a live object whose vtable has a valid slot `+0x0C`;
/// `owner` must be writable at `+0x0C`.
///
/// # Confidence
/// high - `lwz r12,0x0(r31)` / `lwz r12,0xc(r12)` / `bcctr`, the `cmpwi` of the
/// result, the `stw r31,0xc(r30)` and the two return values (`addi r3,r30,4`
/// versus `li r3,0`) are all explicit in the raw words.
pub unsafe fn insert_item_list_head_80778a50(owner: usize, item: usize) -> usize {
    if vmethod0(item, 0xC) == 0 {
        Rec80778a50Owner::at(owner).set_unk_c(item as u32);
        owner + 4
    } else {
        0
    }
}

/// Starts the sand-pillar effect on both effect objects.
///
/// # Original
/// - Ghidra: `FUN_807789A0` at `0x807789A0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807789a0_FUN_807789a0.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; model `+0x1AC`, effect objects
///   `+0x260` and `+0x388`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `ef_cobSandPillar` handle from the `+0x1AC` model, derives a
/// 12-byte placement record, then calls the `+0xA0` virtual on both effect
/// objects with `Wm_cs_sandpillar01` and `Wm_cs_sandpillar02`.
///
/// # Safety
/// `this` must be live and both effect objects must expose a vtable at their
/// own address.
///
/// # Confidence
/// high - all three strings and the three call targets are explicit; the two
/// `+0xA0` slots are reached through the load-and-call form because the vtable
/// pointer sits at `+0x260`/`+0x388`, not at offset 0.
pub unsafe fn start_sand_pillar_effects_807789a0(this: usize) {
    let sand_pillar = DaWmSandPillar::at(this);
    let mut handle = crate::platform::GuestLocal::new( [abi_call1!(BMDL_GET_RES_MDL, sand_pillar.model_addr())]);
    let name = abi_call2!(
        M3D_GET_NODE_ID,
        handle.as_mut_ptr() as u32,
        crate::platform::rel(STR_EF_COBSANDPILLAR) // "ef_cobSandPillar"
    );
    let mut placement = crate::platform::GuestLocal::new( [0u32; 3]); // 12-byte stack record
    abi_call3!(
        BMDL_GET_NODE_WORLD_MTX_MULT_VEC_ZERO,
        sand_pillar.model_addr(),
        name,
        placement.as_mut_ptr() as u32
    );

    let first = this + 0x260;
    let first_spawn = ptr_at(ptr_at(first) + 0xA0);
    abi_call6!(
        first_spawn,
        first,
        crate::platform::rel(STR_WM_CS_SANDPILLAR01), // "Wm_cs_sandpillar01"
        0,
        placement.as_mut_ptr() as u32,
        0,
        0
    );

    let second = this + 0x388;
    let second_spawn = ptr_at(ptr_at(second) + 0xA0);
    abi_call6!(
        second_spawn,
        second,
        crate::platform::rel(STR_WM_CS_SANDPILLAR02), // "Wm_cs_sandpillar02"
        0,
        placement.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80778bc0` at `0x80778BC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778bc0_FUN_80778bc0.c`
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
/// - Ghidra: `FUN_80778bc0` at `0x80778BC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778bc0_FUN_80778bc0.c`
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
pub unsafe fn call_interface_slot_18_80778bc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80778bf0` at `0x80778BF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778bf0_FUN_80778bf0.c`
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
/// - Ghidra: `FUN_80778bf0` at `0x80778BF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778bf0_FUN_80778bf0.c`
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
pub unsafe fn call_interface_slot_c_80778bf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
