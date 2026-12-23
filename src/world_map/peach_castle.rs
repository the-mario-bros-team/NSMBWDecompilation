//! `daWmPeachCastle_c`: Peach's Castle on the world map, 11 functions.
//!
//! Start at [`da_wm_peach_castle_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmPeachCastle`] view of guest memory
//! (`layouts/worldmap/daWmPeachCastle_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DInfo, DWmActor, DWmDemoActor, DaWmPeachCastle, RecDaWmPeachCastleCreateModelRecord};
use super::engine::*;

/// Data table at `0x807C_F4D4`, indexed by `da_wm_peach_castle_create_model`.
const TBL_807CF4D4: usize = 0x807C_F4D4;

/// Data table at `0x8081_75BC`, indexed by `da_wm_peach_castle_create_model`.
const TBL_808175BC: usize = 0x8081_75BC;

/// `"cobPeachCastle"`
const STR_COBPEACHCASTLE: usize = 0x8081_75D8;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_75C8;


/// Constructs the `peach` actor and its three-slot pane pool.
///
/// # Original
/// - Ghidra: `FUN_80776df0` at `0x80776df0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776df0_FUN_80776df0.c`
///
/// # Arguments
/// * `this` - storage for the new actor.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Runs `0x800F5FD0`, installs vtable `0x808176C0` at `+0x60`, `-1` at
/// `+0x184`, builds the wrapper at `+0x188`, clears `+0x1A4`, initialises
/// `+0x1A8`, and builds a 3-entry `0x38`-stride pane pool at `+0x1E8`.
/// The interface vtable group at `+0x290` is finished with `0x803295D8`
/// then `0x807FEF40`.
///
/// # Safety
/// `this` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call, vtable and store is literal.
pub unsafe fn da_wm_peach_castle_ctor(this: usize) -> usize {
    let peach_castle = DaWmPeachCastle::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    peach_castle.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(this + DaWmPeachCastle::OFFSET_VPTR, crate::platform::rel(0x8081_76C0));
    abi_call1!(D_HEAP_ALLOCATOR_CT, peach_castle.heap_allocator_addr());
    peach_castle.set_unk_1a4(0);
    abi_call1!(MDL_CT, peach_castle.model_addr());
    abi_call5!(CONSTRUCT_ARRAY, this + 0x1E8, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 3);
    peach_castle.set_unk_294(0);
    peach_castle.set_unk_290(0x8032_95D8);
    peach_castle.set_unk_298(0);
    abi_call1!(M_ALLOCATOR_CT, this + 0x29C);
    peach_castle.set_unk_290(crate::platform::rel(0x807F_EF40));
    this
}


/// Starts the `peach` actor: loads the model, places it and seeds its motion.
///
/// # Original
/// - Ghidra: `FUN_80776f60` at `0x80776f60` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80776f60_FUN_80776f60.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Always `1` (the "actor started" result consumed by the state machine).
///
/// # Side effects
/// Calls [`da_wm_peach_castle_create_model`] (model load), [`da_wm_peach_castle_calc_model`] (transform) and
/// [`init_peach_castle_animation_807770b0`] (per-frame), copies the position `+0xAC..+0xB4` to
/// `+0x128..+0x130` and writes the constant `0x807CF4D0` to `+0x134`.
///
/// # Safety
/// `this` must be a constructed actor.
///
/// # Confidence
/// high - the call order, both copies and the constant are literal.
pub unsafe fn d_collection_coin_date_create(this: usize) -> u32 {
    let wm = DWmActor::at(this);
    let body = DBaseActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8077_7150u32), || da_wm_peach_castle_create_model(this));
    crate::platform::in_frame(crate::platform::rel(0x8077_72A0u32), || da_wm_peach_castle_calc_model(this));
    crate::platform::in_frame(crate::platform::rel(0x8077_70B0u32), || init_peach_castle_animation_807770b0(this));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F4D0))));
    1
}

/// Runs one frame of the `peach` actor.
///
/// # Original
/// - Ghidra: `FUN_807770b0` at `0x807770b0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807770b0_FUN_807770b0.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the `FlagA0` pane ([`attach_castle_flag_animation_807774d0`]), updates the model through
/// its vtable slot `+0x18`, clears `+0x2B8` ([`set_unk_2b8_80777130`]) and, unless the
/// actor state is `8`, queues event `9` through `0x801016B0`.
///
/// # Safety
/// `this` and its model must be live.
///
/// # Confidence
/// medium - the export drops the `this` argument of `0x807774D0`; the vtable
/// call and the event arguments are literal.
pub unsafe fn init_peach_castle_animation_807770b0(this: usize) {
    // observed: the export prints `FUN_807774d0()` without its `this`.
    crate::platform::in_frame(crate::platform::rel(0x8077_74D0u32), || attach_castle_flag_animation_807774d0(this));
    // observed: the C calls the vtable slot at +0x18 with (model, animation).
    vmethod1(this + 0x1A8, 0x18, (this + 0x290) as u32);
    set_unk_2b8_80777130(this);
    let state = abi_call1!(0x800F_D820, this);
    if state != 8 {
        abi_call5!(
            0x8010_16B0,
            platform::read_u32(0x8042_A1AC),
            9,
            this,
            platform::read_u32(0x8042_A1A0),
            200
        );
    }
}

/// Clears the actor flag word at `+0x2B8`.
///
/// # Original
/// - Ghidra: `FUN_80777130` at `0x80777130` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777130_FUN_80777130.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `this + 0x2B8`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn set_unk_2b8_80777130(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    peach_castle.set_unk_2b8(0);
}

/// Loads the `cobPeachCastle` model and its three flag panes.
///
/// # Original
/// - Ghidra: `FUN_80777150` at `0x80777150` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777150_FUN_80777150.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; the object under construction is the incoming `r3` (`mr r24,r3`).
///
/// # Arguments
/// * `this` - the actor under construction, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `0x808175D4` wrapper, loads `cobPeachCastle` from
/// `g3d/model.brres` (`0x808175C8`/`0x808175D8`), installs the model at
/// `+0x1A4`, fills the three `0x38`-stride pane records at `+0x1E8` from the
/// `cobPeachCastleFlag` names at `0x808175BC` (colour bytes at `0x807CF4D4`,
/// clip time `0x807CF4E0`), binds the pane group at `+0x290`, then releases
/// the wrapper (`0x800F2A20`, `0x800690E0`).
///
/// # Safety
/// Must run on the target with the actor under construction.
///
/// # Confidence
/// high - every address, pool size and loop bound is literal.
pub unsafe fn da_wm_peach_castle_create_model(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        peach_castle.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBPEACHCASTLE),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    peach_castle.set_unk_1a4(archive);
    let model = abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A4, crate::platform::rel(STR_COBPEACHCASTLE));
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        MDL_CREATE,
        peach_castle.model_addr(),
        model_word.as_mut_ptr() as u32,
        peach_castle.heap_allocator_addr(),
        0x20,
        1,
        0
    );
    for index in 0..3usize {
        let name = platform::read_u32(crate::platform::rel(TBL_808175BC) + index * 4);
        let pane = abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x1A4, name);
        let mut model_arg = crate::platform::GuestLocal::new( [model]);
        let mut pane_arg = crate::platform::GuestLocal::new( [pane]);
        let record = this + 0x1E8 + index * 0x38;
        abi_call5!(
            ANM_CHR_CREATE,
            record,
            model_arg.as_mut_ptr() as u32,
            pane_arg.as_mut_ptr() as u32,
            peach_castle.heap_allocator_addr(),
            0
        );
        RecDaWmPeachCastleCreateModelRecord::at(record).set_unk_34(platform::read_u32(crate::platform::rel(TBL_807CF4D4) + index * 4) as u8);
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_F4E0)),
            record as u32,
        );
        call_f32_u32(
            FANM_SET_FRAME,
            platform::read_f32(crate::platform::rel(0x807C_F4E0)),
            record as u32,
        );
    }
    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    abi_call5!(
        ANM_CHR_BLEND_CREATE,
        this + 0x290,
        model_arg.as_mut_ptr() as u32,
        8,
        peach_castle.heap_allocator_addr(),
        0
    );
    abi_call1!(0x800F_2A20, peach_castle.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, peach_castle.heap_allocator_addr());
}

/// Places the `cobPeachCastle` model from its position and three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_807772a0` at `0x807772a0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807772a0_FUN_807772a0.c`
///
/// # Arguments
/// * `this` - actor; position at `+0xAC..+0xB4`, angles at
///   `+0x100..+0x104`, matrix at `+0x7C`, model at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Identical sequence to [`da_wm_peach_calc_model`] but with the model at `+0x1A8`.
///
/// # Safety
/// The actor and its model must be live.
///
/// # Confidence
/// high - the position words are the lost `f32` arguments of `0x801C0BD0`;
/// all other calls are literal.
pub unsafe fn da_wm_peach_castle_calc_model(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    let body = DBaseActor::at(this);
    // observed: the three position words are the lost arguments of 0x801C0BD0.
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, peach_castle.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, peach_castle.model_addr(), body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, peach_castle.model_addr(), 0);
}

/// Handles one door/flag event of the `cobPeachCastle` actor.
///
/// # Original
/// - Ghidra: `FUN_80777350` at `0x80777350` (380 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777350_FUN_80777350.c`
///
/// # Arguments
/// * `this` - actor; main door at `+0x220`, second door at `+0x258`, done
///   flag at `+0x139`.
/// * `event` - animation/event id; `-1` is ignored.
/// * `start` - nonzero to start the matching door animation.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Events `0x11`/`0x13` build the main `LeftDoor` pane
/// ([`attach_castle_left_door_animation_80777550`]); events `0x4E`/`0x14` build the second door
/// ([`restart_second_left_door_animation_807775e0`]) and event `0x4E` also reopens the castle gate
/// ([`set_peach_castle_course_flag_80777670`]). Each start sets the clip speed, then plays sound cue
/// `0x31` or `0x32`. The tail polls `0x80169020` and raises `+0x139` when the
/// animation is finished; any other event raises it immediately.
///
/// # Safety
/// Both door objects and the pane group at `+0x290` must be live.
///
/// # Confidence
/// medium - the branches are literal; the roles of the event ids and the two
/// `0x80105240` sound cues are inferred from the surrounding names.
pub unsafe fn d_collection_coin_date_vt_0x60(this: usize, event: i32, start: u32) {
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if event == -1 {
        return;
    }
    if platform::call1(0x800F_60E0, this as u32) == 0 {
        demo.set_unk_139(1);
        return;
    }
    if start != 0 {
        if event == 0x11 || event == 0x13 {
            crate::platform::in_frame(crate::platform::rel(0x8077_7550u32), || attach_castle_left_door_animation_80777550(this));
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_F4E0)),
                (this + 0x220) as u32,
            );
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F4E4)),
                (this + 0x220) as u32,
            );
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x31,
                body.pos().addr,
                1
            );
        } else if event == 0x4E || event == 0x14 {
            if event == 0x4E {
                crate::platform::in_frame(crate::platform::rel(0x8077_7670u32), || set_peach_castle_course_flag_80777670(this as u32));
            }
            crate::platform::in_frame(crate::platform::rel(0x8077_75E0u32), || restart_second_left_door_animation_807775e0(this));
            call_f32_u32(
                FANM_SET_FRAME,
                platform::read_f32(crate::platform::rel(0x807C_F4E0)),
                (this + 0x258) as u32,
            );
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_F4E8)),
                (this + 0x258) as u32,
            );
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x32,
                body.pos().addr,
                1
            );
        }
    }
    if event == 0x11 || event == 0x13 {
        if abi_call1!(FANM_IS_STOP, this + 0x220) != 0 {
            demo.set_unk_139(1);
        }
    } else if event == 0x4E || event == 0x14 {
        if abi_call1!(FANM_IS_STOP, this + 0x258) != 0 {
            demo.set_unk_139(1);
        }
    } else {
        demo.set_unk_139(1);
    }
}

/// Rebuilds the `FlagA0` pane and binds it to the castle model.
///
/// # Original
/// - Ghidra: `FUN_807774d0` at `0x807774d0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807774d0_FUN_807774d0.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases and rebuilds the pane at `+0x1E8` with the name `FlagA0`
/// (`0x80817660`, index `0x0F`), sets its clip speed from `0x807CF4E8`,
/// and binds it as pane slot `0` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - both pane ids, the name pointer and the clip constant are literal.
pub unsafe fn attach_castle_flag_animation_807774d0(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, this + 0x1E8);
    abi_call5!(
        0x800D_FB00,
        peach_castle.model_addr(),
        this + 0x1E8,
        0x0F,
        crate::platform::rel(0x8081_7660u32),
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x1E8) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        0,
        (this + 0x1E8) as u32,
    );
}

/// Rebuilds the main `LeftDoor` pane and binds it to the castle model.
///
/// # Original
/// - Ghidra: `FUN_80777550` at `0x80777550` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777550_FUN_80777550.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases and rebuilds the pane at `+0x220` with the name `LeftDoor`
/// (`0x808176B8`, index `2`), sets both clip times from `0x807CF4E0` and
/// binds it as pane slot `1` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - both pane ids, the name pointer and the clip constants are literal.
pub unsafe fn attach_castle_left_door_animation_80777550(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, this + 0x220);
    abi_call5!(
        0x800D_FB00,
        peach_castle.model_addr(),
        this + 0x220,
        2,
        crate::platform::rel(0x8081_76B8u32),
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x220) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x220) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        1,
        (this + 0x220) as u32,
    );
}

/// Rebuilds the second `LeftDoor` pane at `+0x258`.
///
/// # Original
/// - Ghidra: `FUN_807775e0` at `0x807775e0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807775e0_FUN_807775e0.c`
///
/// # Arguments
/// * `this` - actor; model at `+0x1A8`, pane group at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`attach_castle_left_door_animation_80777550`] but for the door record at `+0x258`; the pane is
/// still bound as slot `1` of the group at `+0x290`.
///
/// # Safety
/// The model and the pane group must be live.
///
/// # Confidence
/// high - the duplicate body differs only in the record offset, which is
/// literal.
pub unsafe fn restart_second_left_door_animation_807775e0(this: usize) {
    let peach_castle = DaWmPeachCastle::at(this);
    abi_call1!(DS_CHR_LIB_RELEASE_ANIM, this + 0x258);
    abi_call5!(
        0x800D_FB00,
        peach_castle.model_addr(),
        this + 0x258,
        2,
        crate::platform::rel(0x8081_76B8u32),
        0
    );
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x258) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_F4E0)),
        (this + 0x258) as u32,
    );
    call_f32_u32x3(
        ANM_CHR_BLEND_ATTACH,
        platform::read_f32(crate::platform::rel(0x807C_F4E8)),
        (this + 0x290) as u32,
        1,
        (this + 0x258) as u32,
    );
}

/// Opens the castle gate when the local player is not already past it.
///
/// # Original
/// - Ghidra: `FUN_80777670` at `0x80777670` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777670_FUN_80777670.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800FD8A0` reports no active player, allocates a `0x10`-entry,
/// `0x28`-stride object through `0x800E0380(_DAT_8042A040, -1)` and
/// `0x800CE3F0`, then writes mode `2` to `manager + 0x60` (`0x80429F7C`).
///
/// # Safety
/// The global manager and allocator must be live.
///
/// # Confidence
/// medium - the calls and the store are literal; the meaning of the
/// allocation (gate effect vs. message) is inferred from the caller.
pub unsafe fn set_peach_castle_course_flag_80777670(this: u32) {
    if platform::call1(0x800F_D8A0, this) == 0 {
        let object = abi_call2!(
            D_SAVE_MNG_GET_SAVE_GAME,
            platform::read_u32(0x8042_A040),
            0xFFFF_FFFF
        );
        abi_call4!(D_MJ2D_GAME_ON_COURSE_DATA_FLAG, object, 0, 0x28, 0x10);
        let manager = platform::read_u32(0x8042_9F7C) as usize;
        let info = DInfo::at(manager);
        info.set_unk_60(2);
    }
}
