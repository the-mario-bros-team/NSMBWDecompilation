//! `daEnTobiPuku_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{CheepCheepFlyingObject, CheepCheepFlyingStage, DBaseActor, DaEnTobiPuku};

/// Module data at `0x80B3_1F98`.
const DATA_80B31F98: usize = 0x80B3_1F98;
/// Module data at `0x80B3_1FA4`.
const DATA_80B31FA4: usize = 0x80B3_1FA4;
/// Module data at `0x80B3_1FA8`.
const DATA_80B31FA8: usize = 0x80B3_1FA8;
/// Module data at `0x80B3_1F80`.
const DATA_80B31F80: usize = 0x80B3_1F80;
/// Module data at `0x80B3_1FAC`.
const DATA_80B31FAC: usize = 0x80B3_1FAC;
/// Module data at `0x8042_9DD0`.
const PTR_80429DD0: usize = 0x8042_9DD0;
/// Module data at `0x80B3_1FB0`.
const DATA_80B31FB0: usize = 0x80B3_1FB0;
/// Module data at `0x80B3_1FB4`.
const DATA_80B31FB4: usize = 0x80B3_1FB4;
/// Module data at `0x80B3_1F80`.
const DATA_80B31F80_1F80: usize = 0x80B3_1F80;
/// Module data at `0x80B3_1FB8`.
const DATA_80B31FB8: usize = 0x80B3_1FB8;
/// Module data at `0x80B3_1FBC`.
const DATA_80B31FBC: usize = 0x80B3_1FBC;
/// Module data at `0x80B6_87D0`.
const STR_WM_EN_WATERWAVE_IN: u32 = 0x80B6_87D0;
/// Module data at `0x8042_9D5C`.
const PTR_80429D5C: usize = 0x8042_9D5C;
/// Module data at `0x80B6_87E8`.
const VTABLE_80B687E8: u32 = 0x80B6_87E8;
/// Module data at `0x80B3_30E0`.
const VTABLE_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x8032_95D8`.
const VTABLE_803295D8: u32 = 0x8032_95D8;
/// Module data at `0x8032_9548`.
const VTABLE_80329548: u32 = 0x8032_9548;
/// Module data at `0x80B4_C310`.
const VTABLE_80B4C310: u32 = 0x80B4_C310;
/// Module data at `0x8037_7C48`.
const WORD_80377C48: usize = 0x8037_7C48;
/// Module data at `0x8042_A038`.
const PTR_8042A038: usize = 0x8042_A038;
/// Module data at `0x80B6_87C0`.
const STR_PUKUPUKU: u32 = 0x80B6_87C0;
/// Module data at `0x80B6_87AC`.
const STR_G3D_PUKUPUKU: u32 = 0x80B6_87AC;
/// Module data at `0x80B6_87CC`.
const STR_FLY: u32 = 0x80B6_87CC;
/// Module data at `0x80B3_1F94`.
const DATA_80B31F94: usize = 0x80B3_1F94;


/// Seeds the `met_toge` run speed, flips it by side and arms `+0x5F4`.
///
/// `0x800B2EE0(3)` yields an index into the three-entry table at
/// `0x80B31F98`; the chosen speed is negated when the `+0x348` side byte is
/// `1`. The body then writes the vertical speed, the turn rate and the three
/// speed words from `0x80B31FA4`/`0x80B31FA8`/`0x80B31F80`/`0x80B31FAC`.
///
/// # Original
/// - Ghidra: `FUN_80b0f760` at `0x80B0F760` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f760_FUN_80b0f760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF4`, `+0xF8`, `+0xFC`, `+0x114` and `+0x5F4`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table index, the side test and the six stores are literal.
pub unsafe fn da_en_tobi_puku_initialize_state_jump(this: usize) {
    let index = call1(D_GAME_COM_RND_INT, 3) as usize;
    let speed = read_f32(crate::platform::rel(DATA_80B31F98) + index * 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(DATA_80B31FA4)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(DATA_80B31FA8)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(DATA_80B31F80)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(DATA_80B31FAC)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(crate::platform::rel(DATA_80B31F80)));
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(1);
}

/// Water-wave timered state machine.
///
/// # Original
/// - Ghidra: `FUN_80b0f800` at `0x80B0F800` (560 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b0f800_FUN_80b0f800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water-wave actor; `+0x5EC` is the two-state selector,
///   `+0x5F0` the re-arm countdown, `+0x5F8..+0x600` the effect record and
///   `+0x604` the effect-slot vtable owner.
///
/// # Side effects
/// Decrements `+0x5F0`, refreshes `+0x5FC` from the stage surface height, runs
/// the two shared base steps, advances the state machine, and on a transition
/// writes the whole effect record, requests `0x1DB`/`0x1DC` on the sound
/// manager and `6`/`7` on the water helper.
///
/// # Safety
/// The actor, its `+0x604` vtable owner, the stage pointer at `0x80429DD0`
/// and the sound manager at `0x80429D5C` must be live.
///
/// # Confidence
/// high - the two states, the surface field and every call argument are
/// literal; the float at the `+0xB0` call is the raw stage field, not the
/// `+0x5FC` sum (the `fadds` writes `f0`, and only `f0` is stored).
pub unsafe fn da_en_tobi_puku_execute_state_jump(this: usize) {
    let surface_y = || CheepCheepFlyingStage::at(platform::read_u32(PTR_80429DD0) as usize).unk_8fec4();

    if crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() != 0 {
        // 0x80B0F828: tick the countdown and keep the slot glued to the surface.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() - 1);
        let surface = surface_y();
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(DATA_80B31FB0)) + surface);
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        // observed: `lwzu r12,0x604(r3)`: r3 = this + 0x604, then r4 = this +
        // 0x5F8, r5 = r6 = 0 and f1 = surface.
        let slot_b0 = crate::platform::guest_fn!(
            platform::read_u32(vtable + 0xB0) as usize,
            fn(u32, f64, u32, u32, u32) -> u32
        );
        let _ = slot_b0((this + DaEnTobiPuku::OFFSET_UNK_604) as u32, surface as f64, (this + DaEnTobiPuku::OFFSET_UNK_5F8) as u32, 0, 0);
    }

    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);

    // 0x80B0F884: the two-state selector at `+0x5EC`.
    let mut event = 0u32;
    let state = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5ec() as i32;
    if state == 0 {
        if read_f32(crate::platform::rel(DATA_80B31FB4)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() >= surface_y() {
            crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(1);
            event = 1;
        }
    } else if state == 1
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(DATA_80B31F80_1F80))
        && read_f32(crate::platform::rel(DATA_80B31FB8)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() < surface_y()
    {
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(2);
        event = 2;
    }

    if event != 0 {
        // 0x80B0F914: arm the effect record and pick the sound/water arm.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(0x50);
        let surface = surface_y();
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f8(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(DATA_80B31FB0)) + surface);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_600(platform::read_u32(crate::platform::rel(DATA_80B31FBC)));
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        let _ = call6(
            platform::read_u32(vtable + 0xA0) as usize,
            (this + DaEnTobiPuku::OFFSET_UNK_604) as u32,
            crate::platform::rel(STR_WM_EN_WATERWAVE_IN),
            0,
            (this + DaEnTobiPuku::OFFSET_UNK_5F8) as u32,
            0,
            0,
        );

        let sound = platform::read_u32(PTR_80429D5C);
        let (slot, id, mode) = if event == 1 { (0, 0x1DB, 7) } else { (1, 0x1DC, 6) };
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(slot);
        let mut record = if event == 1 {
            crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2])
        } else {
            crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2])
        };
        call2(D_AUDIO_CVT_SND_OBJCT_POS, record.as_mut_ptr() as u32, (this + DaEnTobiPuku::OFFSET_UNK_5F8) as u32);
        call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, id, record.as_ptr() as u32, 0);
        let _ = call2_f64_2u32(
            D_BG_SET_WATER_IN_WAVE,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f8() as f64,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5fc() as f64,
            platform::read_u32(PTR_80429DD0),
            mode,
        );
    }
}


/// Allocates and constructs the `0x718`-byte sibling of the `larry` actor.
///
/// The class vtable is `0x80B687E8`. On top of the shared `+0x524`/`+0x540`/
/// `+0x544`/`+0x584` chain the body clears `+0x5BC`, builds the `+0x5CC`
/// animation holder under vtable `0x803295D8` and replaces that word by
/// `0x80329548` afterwards, clears `+0x5E8` and constructs the `+0x604`
/// member with vtable `0x80B4C310`.
///
/// # Original
/// - Ghidra: `FUN_80b0eef0` at `0x80B0EEF0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eef0_FUN_80b0eef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x718` bytes and writes eight members.
///
/// # Safety
/// The allocator, the three holder constructors and `0x802D7AA0` must be
/// callable.
///
/// # Confidence
/// high - the size, both vtables, the four clears and every call are literal.
pub unsafe fn da_en_tobi_puku_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x718) as usize;
    let object_obj = CheepCheepFlyingObject::at(object as usize);
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + VPTR, crate::platform::rel(VTABLE_80B687E8));
        call1(D_HEAP_ALLOCATOR_CT, object_obj.unk_524_addr());
        object_obj.set_unk_540(0);
        call1(MDL_CT, object_obj.unk_544_addr());
        call1(FANM_CT, (object + CheepCheepFlyingObject::OFFSET_UNK_584) as u32);
        object_obj.set_unk_584(crate::platform::rel(VTABLE_80B330E0));
        object_obj.set_unk_5bc(0);
        object_obj.set_unk_5c0(VTABLE_803295D8);
        object_obj.set_unk_5c4(0);
        object_obj.set_unk_5c8(0);
        call1(M_ALLOCATOR_CT, object_obj.unk_5cc_addr());
        object_obj.set_unk_5c0(VTABLE_80329548);
        object_obj.set_unk_5e8(0);
        call1(EFFECT_CT, (object + CheepCheepFlyingObject::OFFSET_UNK_604) as u32);
        object_obj.set_unk_604(crate::platform::rel(VTABLE_80B4C310));
    }
    object
}

/// Rebuilds the `met_toge` matrix and seeds the reference transform.
///
/// The body normalises the position/facing triple with `0x80064AF0`, builds
/// the translation matrix with `0x801C0BD0`, applies the three facing words
/// and copies the result into the model holder at `+0x544` and the `+0x464`
/// offset vector.
///
/// # Original
/// - Ghidra: `FUN_80b0f4a0` at `0x80B0F4A0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f4a0_FUN_80b0f4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and both holder transforms.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call, offset and component is literal.
pub unsafe fn cheep_cheep_flying_commit_transform_matrix_80b0f4a0(this: usize) {
    let body = DBaseActor::at(this);
    let tobi_puku = DaEnTobiPuku::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut facing = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        facing.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        PSMTX_TRANS,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        body.matrix_addr(),
    );
    let mut yaw = crate::platform::GuestLocal::new( [facing[1]]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [facing[0]]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [facing[2]]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_LOCAL_MTX, tobi_puku.unk_544_addr(), body.matrix_addr());
    let mut offset = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z().to_bits(),
    ]);
    call2(
        SCN_LEAF_SET_SCALE,
        tobi_puku.unk_544_addr(),
        offset.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_CALC, tobi_puku.unk_544_addr(), 0);
}

/// Destructor of the `0x7F8`-byte `met_toge` actor.
///
/// The body releases the `+0x604` member, the `+0x5C0` holder, the `+0x584`
/// animation holder, the `+0x544` model holder and the `+0x524` base, then runs
/// the free `0x80162920` when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80b0fa30` at `0x80B0FA30` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fa30_FUN_80b0fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being destroyed.
/// - `mode`: positive to also free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Five holder releases and the conditional free.
///
/// # Safety
/// `this` must be a live object with all five holders constructed.
///
/// # Confidence
/// high - every release and the two guards are literal.
pub unsafe fn cheep_cheep_flying_destroy_80b0fa30(this: usize, mode: i32) -> usize {
    let tobi_puku = DaEnTobiPuku::at(this);
    if this != 0 {
        if this + DaEnTobiPuku::OFFSET_UNK_604 != 0 {
            call2(EFFECT_DT, (this + DaEnTobiPuku::OFFSET_UNK_604) as u32, 0);
        }
        call2(ANM_TEX_PAT_DT, tobi_puku.unk_5c0_addr(), 0xFFFF_FFFF);
        if tobi_puku.unk_584_addr() as usize != 0 {
            call2(FANM_DT, tobi_puku.unk_584_addr(), 0);
        }
        call2(MDL_DT, tobi_puku.unk_544_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, tobi_puku.unk_524_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Clears a chain node and optionally frees its storage (third copy).
///
/// Identical to [`s_f_state_id_da_en_teresa_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80b0fbf0` at `0x80B0FBF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fbf0_FUN_80b0fbf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the chain node.
/// - `count`: positive to also free the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - identical to the literal body of [`s_f_state_id_da_en_teresa_destruct`].
pub unsafe fn s_f_state_id_da_en_tobi_puku_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the `met_toge` block.
///
/// # Original
/// - Ghidra: `FUN_80b0fd10` at `0x80B0FD10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd10_FUN_80b0fd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_tobi_puku_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the `met_toge` block.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_tobi_puku_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80b0fd40` at `0x80B0FD40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd40_FUN_80b0fd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_tobi_puku_execute_state`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_tobi_puku_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Binds the `pukupuku` model, its `fly` clip pair and its damage animation.
///
/// # Original
/// - Ghidra: `FUN_80b0f5a0` at `0x80B0F5A0` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f5a0_FUN_80b0f5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`/`+0x544` are the model and node holders,
///   `+0x540` the model record, `+0x584` the clip pair and `+0x5BC`/`+0x5C0`
///   the damage handle and holder.
///
/// # Side effects
/// Resets and finishes `+0x524`, loads `g3d/pukupuku.brres`, binds the node and
/// the `fly` clip pair, blends both animations at `1.0`, binds the damage
/// record through the `+0x544` slot `+0x18` and clears both damage rates.
///
/// # Safety
/// The archive manager at `0x8042A038`, the animator argument at `0x80377C48`
/// and every holder must be live.
///
/// # Confidence
/// high - every call argument is literal; the `r1+0x08..0x20` duplicates are
/// reproduced as the exact stack slots the four pointer calls read.
pub unsafe fn cheep_cheep_flying_bind_model_and_clips_80b0f5a0(this: usize) {
    let tobi_puku = DaEnTobiPuku::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        tobi_puku.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(WORD_80377C48),
        0,
        0x20,
    );

    let model_record = call3(
        D_RES_GET_RES,
        platform::read_u32(PTR_8042A038) + 4,
        crate::platform::rel(STR_PUKUPUKU),
        crate::platform::rel(STR_G3D_PUKUPUKU),
    );
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_540(model_record);

    let model = call2(RES_FILE_GET_RES_MDL, (this + DaEnTobiPuku::OFFSET_UNK_540) as u32, crate::platform::rel(STR_PUKUPUKU));
    let mut node = crate::platform::GuestLocal::new( [model]);
    call6(
        MDL_CREATE,
        tobi_puku.unk_544_addr(),
        node.as_ptr() as u32,
        tobi_puku.unk_524_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, tobi_puku.unk_544_addr());

    let anim = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnTobiPuku::OFFSET_UNK_540) as u32, crate::platform::rel(STR_FLY));
    let mut model_pair = crate::platform::GuestLocal::new( [model]);
    let mut anim_pair = crate::platform::GuestLocal::new( [anim]);
    call5(
        ANM_CHR_CREATE,
        tobi_puku.unk_584_addr(),
        model_pair.as_ptr() as u32,
        anim_pair.as_ptr() as u32,
        tobi_puku.unk_524_addr(),
        0,
    );
    let mut anim_attach = crate::platform::GuestLocal::new( [anim]);
    call4(
        ANM_CHR_SET_ANM,
        tobi_puku.unk_584_addr(),
        tobi_puku.unk_544_addr(),
        anim_attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B31F94)) as f64,
        tobi_puku.unk_544_addr(),
        tobi_puku.unk_584_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B31F94)) as f64,
        tobi_puku.unk_584_addr(),
    );

    let damage = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + DaEnTobiPuku::OFFSET_UNK_540) as u32, crate::platform::rel(STR_PUKUPUKU));
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5bc(damage);

    let mut damage_model = crate::platform::GuestLocal::new( [model]);
    let mut damage_handle = crate::platform::GuestLocal::new( [damage]);
    call6(
        ANM_TEX_PAT_CREATE,
        tobi_puku.unk_5c0_addr(),
        damage_model.as_ptr() as u32,
        damage_handle.as_ptr() as u32,
        tobi_puku.unk_524_addr(),
        0,
        1,
    );
    let mut damage_attach = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5bc()]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        tobi_puku.unk_5c0_addr(),
        tobi_puku.unk_544_addr(),
        damage_attach.as_ptr() as u32,
        0,
        1,
    );

    // 0x80B0F708: the node holder's slot `+0x18` takes the damage holder.
    w131_vt1(tobi_puku.unk_544_addr() as usize, 0x18, tobi_puku.unk_5c0_addr());

    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(crate::platform::rel(DATA_80B31F80_1F80)) as f64,
        tobi_puku.unk_5c0_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B31F80_1F80)) as f64,
        tobi_puku.unk_5c0_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, tobi_puku.unk_524_addr());
}
