//! daEnRouletBlock_c: the block_roulette object, a roulette block that shows a face and drops an item.
//! It has three models (body, glass, empty) and switches between them through empty_active.
//! States: StateID_HitEnd is set by the reset (roulet_block_drop_item_and_enter_hit_end_80af8200); the frame step (roulet_block_handle_bg_hit_and_send_request_80af7e80) picks one of two drop states.
//! The face cycles every nine frames (roulet_block_advance_face_cadence_80af8150); a drop is submitted through roulet_block_submit_drop_if_gate_open_80af8050.
//! Start at roulet_block_handle_bg_hit_and_send_request_80af7e80 (frame step) and roulet_block_drop_item_and_enter_hit_end_80af8200 (reset); the model build is roulet_block_create_models_and_anims_80af7ca0.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DActorMultiState, DBaseActor, DaEnRouletBlock};

/// `daEnBlockMain_c::ObjBgHitCheck( void )`.
const DA_EN_BLOCK_MAIN_OBJ_BG_HIT_CHECK: usize = 0x8002_12C0;
/// `daEnBlockMain_c::playernumber_set( void )`.
const DA_EN_BLOCK_MAIN_PLAYERNUMBER_SET: usize = 0x8002_2390;
/// `hash_9CD6F40D_B8018556`.
const HASH_9_CD6_F40_D_B8018556: usize = 0x8002_2780;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_12: usize = 0x80B3_14FC;
const STR_BLOCK_ROULETTE: u32 = 0x80B6_43B8;
const STR_G3D_BLOCK_ROULETTE_BRRES: u32 = 0x80B6_439C;
const F_0: usize = 0x80B3_1500;
const F_1: usize = 0x80B3_14F0;
const STR_BLOCK_ROULETTE_GLASS: u32 = 0x80B6_43C8;
const STR_BLOCK_ROULETTE_EMPTY: u32 = 0x80B6_43E0;
const F_8: usize = 0x80B3_1504;
const F_0_2: usize = 0x80B3_1528;
const STATE_HIT_END: u32 = 0x80B7_7C70;


/// Creates one roulette block actor. It allocates the object, runs the base constructor, sets up
/// the background control, the heap, the body and empty model holders, the two texture-animation
/// holders and their helper objects, and returns the new actor or 0 if allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80af77b0` at `0x80AF77B0` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af77b0_FUN_80af77b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates `0x7D8` bytes and runs the base constructor plus six helper
/// initialisers.
///
/// # Safety
/// The allocator and every sub-object initialiser must be callable.
///
/// # Confidence
/// high - allocation size, both vtables and every field offset are literal.
pub unsafe fn da_en_roulet_block_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x7D8) as usize;
    let roulet_block = DaEnRouletBlock::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        // observed: a base-class vtable is stored first and replaced below.
        platform::write_u32(base + VPTR, 0x8030_1EA8);
        call1(D_BG_CTR_CT, roulet_block.bg_ctr_addr());
        platform::write_u32(base + VPTR, rel(0x80B6_43F8));
        call1(D_HEAP_ALLOCATOR_CT, roulet_block.heap_alloc_addr());
        platform::write_u32(roulet_block.res_file_addr() as usize, 0);
        call1(MDL_CT, roulet_block.body_mdl_addr());
        call1(MDL_CT, roulet_block.empty_mdl_addr());

        roulet_block.set_pat_res(0);
        platform::write_u32(roulet_block.tex_pat_addr() as usize, 0x8032_95D8);
        roulet_block.set_unk_740(0);
        roulet_block.set_unk_744(0);
        call1(M_ALLOCATOR_CT, roulet_block.unk_748_addr());
        platform::write_u32(roulet_block.tex_pat_addr() as usize, 0x8032_9548);
        roulet_block.set_unk_764(0);

        platform::write_u32(roulet_block.glass_tex_addr() as usize, 0x8032_95D8);
        roulet_block.set_unk_76c(0);
        roulet_block.set_unk_770(0);
        call1(M_ALLOCATOR_CT, roulet_block.unk_774_addr());
        platform::write_u32(roulet_block.glass_tex_addr() as usize, 0x8032_9578);
        roulet_block.set_unk_790(0);
    }
    base
}

/// Returns a fixed data pointer. It reads no object state.
///
/// # Original
/// - Ghidra: `FUN_80af78a0` at `0x80AF78A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af78a0_FUN_80af78a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80377a04_80af78a0() -> u32 {
    0x8037_7A04
}

/// Releases whichever model is currently shown: the empty model when empty_active is set, otherwise
/// the body model. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80af7b20` at `0x80AF7B20` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7b20_FUN_80af7b20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor; mode byte at `+0x7D1`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls one virtual release method.
///
/// # Safety
/// The selected owner must hold a vtable whose `+0x14` slot is callable.
///
/// # Confidence
/// medium - the branch, the offsets and the slot are literal; the meaning of
/// the mode byte is inferred from the two alternative owners.
pub unsafe fn da_en_roulet_block_draw_80af7b20(this: usize) -> u32 {
    let roulet = DaEnRouletBlock::at(this);
    let owner = if roulet.empty_active() == 0 {
        roulet.body_mdl_addr() as usize
    } else {
        roulet.empty_mdl_addr() as usize
    };
    call1(vmethod(owner, 0, 0x14), owner as u32);
    1
}

/// Releases the block's background control object. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80af7b70` at `0x80AF7B70` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7b70_FUN_80af7b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls `0x8007F950` on `+0x534`.
///
/// # Safety
/// `+0x534` must be a live move helper.
///
/// # Confidence
/// high - the single call and the constant return are literal.
pub unsafe fn da_en_roulet_block_do_delete(this: usize) -> u32 {
    let roulet = DaEnRouletBlock::at(this);
    call1(D_BG_CTR_RELEASE, roulet.bg_ctr_addr());
    1
}

/// Rebuilds the block's pose from its position and rotation, then pushes the resulting transform,
/// the scale and a calc update to the model that is currently shown.
///
/// # Original
/// - Ghidra: `FUN_80af7ba0` at `0x80AF7BA0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7ba0_FUN_80af7ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - `daEnRotarionGhost_c` actor; matrix at `+0x7C`, mode at `+0x7D1`.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and updates the selected animation owner.
///
/// # Safety
/// `this` must be a live actor and the owner at `+0x6B8`/`+0x6F8` valid.
///
/// # Confidence
/// medium - every call and buffer is literal; the three matrix helpers are
/// identified by their call shape only.
pub unsafe fn roulet_block_rebuild_transform_80af7ba0(this: usize) {
    let roulet = DaEnRouletBlock::at(this);
    let body = DBaseActor::at(this);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut rotation = GuestLocal::new([
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        PSMTX_TRANS,
        position[0] as f64,
        (ro_f32(F_12) + position[1]) as f64,
        position[2] as f64,
        body.matrix_addr(),
    );

    // observed: the export copies the second halfword of the rotation triple
    // into the first slot of a two-halfword buffer.
    let mut yaw = GuestLocal::new([rotation[1], 0]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        yaw.as_mut_ptr() as u32,
    );

    let owner = if roulet.empty_active() == 0 {
        roulet.body_mdl_addr() as usize
    } else {
        roulet.empty_mdl_addr() as usize
    };
    call2(SCN_LEAF_SET_LOCAL_MTX, owner as u32, body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, owner as u32, body.scale().addr);
    call2(SCN_LEAF_CALC, owner as u32, 0);
}

/// Loads the block_roulette body model, the glass and empty models and their texture animations,
/// and sets up the heap that holds them for the owner block.
///
/// # Original
/// - Ghidra: `FUN_80af7ca0` at `0x80AF7CA0` (472 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7ca0_FUN_80af7ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the owner from
///   the incoming `r3` (`mr r27,r3`).
///
/// # Arguments
/// * `owner` - block-roulette actor; the incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6B4`, `+0x738` and four holders, then finishes the model setup.
///
/// # Safety
/// The archive manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - the three node names, the resource path, the element sizes and
/// every call are literal.
pub unsafe fn roulet_block_create_models_and_anims_80af7ca0(owner: usize) {
    let roulet = DaEnRouletBlock::at(owner);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        roulet.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_BLOCK_ROULETTE), // "block_roulette"
        rel(STR_G3D_BLOCK_ROULETTE_BRRES), // "g3d/block_roulette.brres"
    );
    platform::write_u32(roulet.res_file_addr() as usize, model);

    let mut body = GuestLocal::new([0u32; 1]);
    body[0] = call2(RES_FILE_GET_RES_MDL, roulet.res_file_addr(), rel(STR_BLOCK_ROULETTE));
    let body_node = body[0];
    call6(
        MDL_CREATE,
        roulet.body_mdl_addr(),
        body.as_ptr() as u32,
        roulet.heap_alloc_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, roulet.body_mdl_addr());

    let mut animation = GuestLocal::new([0u32; 1]);
    animation[0] = call2(RES_FILE_GET_RES_ANM_TEX_PAT, roulet.res_file_addr(), rel(STR_BLOCK_ROULETTE));
    roulet.set_pat_res(animation[0]);
    call6(
        ANM_TEX_PAT_CREATE,
        roulet.tex_pat_addr(),
        body.as_mut_ptr() as u32,
        animation.as_mut_ptr() as u32,
        roulet.heap_alloc_addr(),
        0,
        1,
    );
    let mut selection = GuestLocal::new([roulet.pat_res()]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        roulet.tex_pat_addr(),
        roulet.body_mdl_addr(),
        selection.as_mut_ptr() as u32,
        0,
        1,
    );
    call2(
        vmethod(roulet.body_mdl_addr() as usize, 0, 0x18),
        roulet.body_mdl_addr(),
        roulet.tex_pat_addr(),
    );
    // 0x80B31500 = 0.0, 0x80B314F0 = 1.0: loop start and speed.
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        ro_f32(F_0) as f64,
        roulet.tex_pat_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        ro_f32(F_1) as f64,
        roulet.tex_pat_addr(),
        0,
    );

    let mut glass = GuestLocal::new([0u32; 1]);
    glass[0] = call2(RES_FILE_GET_RES_ANM_TEX_SRT, roulet.res_file_addr(), rel(STR_BLOCK_ROULETTE_GLASS));
    let glass_node = glass[0];
    call6(
        ANM_TEX_SRT_CREATE,
        roulet.glass_tex_addr(),
        body.as_mut_ptr() as u32,
        glass.as_mut_ptr() as u32,
        roulet.heap_alloc_addr(),
        0,
        1,
    );
    let mut glass_only = GuestLocal::new([glass_node]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        roulet.glass_tex_addr(),
        roulet.body_mdl_addr(),
        glass_only.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        roulet.body_mdl_addr(),
        roulet.glass_tex_addr(),
    );

    let mut empty = GuestLocal::new([0u32; 1]);
    empty[0] = call2(RES_FILE_GET_RES_MDL, roulet.res_file_addr(), rel(STR_BLOCK_ROULETTE_EMPTY));
    call6(
        MDL_CREATE,
        roulet.empty_mdl_addr(),
        empty.as_ptr() as u32,
        roulet.heap_alloc_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, roulet.empty_mdl_addr());
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, roulet.heap_alloc_addr());
}

/// Frame step of the block. While the block is available it asks the background check for a mode;
/// when a mode is chosen it switches the state record, sets the mode flags and submits a drop
/// request built from the position, drop_side, the current item and fixed trailing bytes. Returns 1
/// when a drop was submitted, otherwise 0.
///
/// # Original
/// - Ghidra: `FUN_80af7e80` at `0x80AF7E80` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af7e80_FUN_80af7e80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// `1` when a mode was taken and the request submitted, otherwise `0`.
///
/// # Side effects
/// Writes `+0x68A`, `+0x689`, the class state record and the request buffer.
///
/// # Safety
/// The `+0x394` state object and the class vtable must be valid.
///
/// # Confidence
/// medium - the two state records, the request words and the calls are
/// literal; the meaning of `0x800212C0`'s two modes is inferred from the two
/// flag pairs the body writes.
pub unsafe fn roulet_block_handle_bg_hit_and_send_request_80af7e80(actor: usize) -> u32 {
    let roulet = DaEnRouletBlock::at(actor);
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    let state = invoke_slot(multi.state_mgr_addr() as usize, 0x28) as usize;
    let available = call2(
        vmethod(state, 0, 0x14),
        state as u32,
        rel(0x80B7_7C2C),
    );

    if available != 0 {
        // observed 0x80AF7ED8: `rlwinm rc r0,r3,0,24,31` narrows the result to a byte
    // before the zero/`== 1` tests.
    let mode = call1(DA_EN_BLOCK_MAIN_OBJ_BG_HIT_CHECK, actor as u32) & 0xFF;
        if mode != 0 {
            let class_vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
            if mode == 1 {
                call2(
                    platform::read_u32(class_vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                    actor as u32,
                    0x8035_2A34,
                );
                roulet.set_unk_68a(2);
                roulet.set_unk_689(0);
            } else {
                call2(
                    platform::read_u32(class_vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
                    actor as u32,
                    0x8035_2A74,
                );
                roulet.set_unk_68a(1);
                roulet.set_unk_689(1);
            }

            let mut request = GuestLocal::new([0u32; 6]);
            request[0] = body.pos().x().to_bits();
            // 0x80B31504 = 8.0: the drop sits eight units to one side.
            request[1] = if roulet.drop_side() == 2 {
                (body.pos().y() + ro_f32(F_8)).to_bits()
            } else {
                (body.pos().y() - ro_f32(F_8)).to_bits()
            };
            request[2] = body.pos().z().to_bits();
            request[3] = (roulet.unk_694() as u32) << 24;
            request[4] = platform::in_frame(rel(0x80AF_8000u32), || roulet_block_item_for_current_frame_80af8000(actor));
            request[5] = 2 << 24;
            call2(
                W73_FN_80022600,
                actor as u32,
                request.as_mut_ptr() as u32,
            );
            return 1;
        }
    }
    0
}

/// Returns the item id for the current frame of the tex_pat animation, by reading a fixed table at
/// the truncated frame number.
///
/// # Original
/// - Ghidra: `FUN_80af8000` at `0x80AF8000` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8000_FUN_80af8000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object with the holder at `+0x73C`.
///
/// # Returns
/// The item id selected by the current frame.
///
/// # Side effects
/// None; the holder is only queried.
///
/// # Safety
/// The holder and the table must be readable; the table is indexed without a
/// bounds check, exactly as in the export.
///
/// # Confidence
/// high - the float-to-int truncation, the table address and the stride are
/// literal.
pub unsafe fn roulet_block_item_for_current_frame_80af8000(actor: usize) -> u32 {
    let roulet = DaEnRouletBlock::at(actor);
    let frame = call2_ret_f32(W73_FN_80166EE0, roulet.tex_pat_addr(), 0);
    let index = frame as i32 as usize;
    platform::read_u32(rel(0x80B3_1508) + index * 4)
}

/// Submits the item drop when the gate allows it. The gate is asked with the current item; if it is
/// open, the drop is sent with the player handle when one exists, otherwise without it, using the
/// same request layout as the frame step.
///
/// # Original
/// - Ghidra: `FUN_80af8050` at `0x80AF8050` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8050_FUN_80af8050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Submits a request through one of the two `main.dol` helpers.
///
/// # Safety
/// The actor's `+0x394` sub-object and the two helpers must be valid.
///
/// # Confidence
/// medium - every field and call is literal; the gate's meaning is inferred
/// from the early return.
pub unsafe fn roulet_block_submit_drop_if_gate_open_80af8050(actor: usize) {
    let roulet = DaEnRouletBlock::at(actor);
    let body = DBaseActor::at(actor);
    let item = platform::in_frame(rel(0x80AF_8000u32), || roulet_block_item_for_current_frame_80af8000(actor));
    if call2(W73_FN_80022770, actor as u32, item) & 0xFF != 0 {
        return;
    }

    let handle = call1(DA_EN_BLOCK_MAIN_PLAYERNUMBER_SET, actor as u32);
    let mut request = GuestLocal::new([0u32; 6]);
    request[0] = body.pos().x().to_bits();
    request[1] = if roulet.drop_side() == 2 {
        (body.pos().y() + ro_f32(F_8)).to_bits()
    } else {
        (body.pos().y() - ro_f32(F_8)).to_bits()
    };
    request[2] = body.pos().z().to_bits();
    request[3] = (roulet.unk_694() as u32) << 24;
    request[4] = item;
    request[5] = 2 << 24;

    if handle == 0 {
        call3(W73_FN_800226D0, actor as u32, request.as_mut_ptr() as u32, 0);
    } else {
        call4(
            HASH_9_CD6_F40_D_B8018556,
            actor as u32,
            request.as_mut_ptr() as u32,
            handle,
            0,
        );
    }
}

/// Advances the visible face on a nine-frame cadence. When face_countdown reaches zero it moves
/// face to the next value, resets the countdown to nine, sets the tex_pat frame from the frame
/// table for frame_group and the new face, and plays the face sound. Otherwise it counts the
/// countdown down.
///
/// # Original
/// - Ghidra: `FUN_80af8150` at `0x80AF8150` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8150_FUN_80af8150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object with countdown `+0x7CC`, face `+0x7D0`
///   and variant `+0x7C8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the countdown and face word, the holder frame and a sound event.
///
/// # Safety
/// The holder and the sound manager must be valid.
///
/// # Confidence
/// high - the masks, the table stride, the countdown value and the sound id
/// are literal.
pub unsafe fn roulet_block_advance_face_cadence_80af8150(actor: usize) {
    let roulet = DaEnRouletBlock::at(actor);
    let body = DBaseActor::at(actor);
    let countdown = roulet.face_countdown();
    if countdown == 0 {
        let face = (roulet.face() as u32 + 1) & 3;
        roulet.set_face_countdown(9);
        roulet.set_face(face as u8);

        // observed: four floats per variant, four variants per group.
        let entry = roulet.frame_group() as usize * 4 + face as usize;
        let frame = read_f32(rel(F_0_2) + entry * 4);
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            frame as f64,
            roulet.tex_pat_addr(),
            0,
        );

        let mut position = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(MAP_SOUND),
            0x276,
            position.as_mut_ptr() as u32,
            0,
        );
    } else {
        roulet.set_face_countdown(countdown - 1);
    }
}

/// Resets the block. It copies spawn_height to the Y position, clears the four flag bytes, and on
/// the first reset it installs the callback triples, clears one bit of flags, plays the reset
/// effect and submits the drop. It then sets empty_active, clears the mode byte and switches the
/// block to its hit-end state.
///
/// # Original
/// - Ghidra: `FUN_80af8200` at `0x80AF8200` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8200_FUN_80af8200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `block_roulette` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the callback triple, the flag words and the class
/// state record; may emit an effect and a drop request.
///
/// # Safety
/// The three callbacks must be valid code and the class vtable must expose
/// slot `+0xD4`.
///
/// # Confidence
/// high - every store, the callback addresses, the mask and the state record
/// are literal.
pub unsafe fn roulet_block_drop_item_and_enter_hit_end_80af8200(actor: usize) {
    let roulet = DaEnRouletBlock::at(actor);
    let body = DBaseActor::at(actor);
    body.pos().set_y(roulet.spawn_height());
    roulet.set_unk_675(0);
    roulet.set_unk_676(0);
    roulet.set_unk_677(0);
    roulet.set_unk_678(0);

    if roulet.empty_active() == 0 {
        // observed: the same three callbacks are installed at two offsets.
        for (offset, callback) in [
            (0x7A4usize, 0x8002_1140usize),
            (0x7A8, 0x8002_1150),
            (0x7AC, 0x8002_1160),
        ] {
            platform::write_u32(actor + offset, callback as u32);
        }
        for (offset, callback) in [
            (0x574usize, 0x8002_1140usize),
            (0x578, 0x8002_1150),
            (0x57C, 0x8002_1160),
        ] {
            platform::write_u32(actor + offset, callback as u32);
        }
        // observed: clears bit 9 of the flag word.
        roulet.set_flags(roulet.flags() & 0xFFFF_FDFF);
        call5_f64x2(
            FN_800B1100,
            roulet.unk_7bc() as f64,
            roulet.unk_7c0() as f64,
            platform::read_u32(DAT_80429F30),
            platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
            1,
        );
        platform::in_frame(rel(0x80AF_8050u32), || roulet_block_submit_drop_if_gate_open_80af8050(actor));
    }

    roulet.set_empty_active(1);
    roulet.set_unk_68a(0);
    call2(
        vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
        actor as u32,
        rel(STATE_HIT_END),
    );
}

/// Tears down a state object when one is given: it runs the state's cleanup and deletes the object
/// when count is positive. Returns the object unchanged.
///
/// # Original
/// - Ghidra: `FUN_80af8660` at `0x80AF8660` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8660_FUN_80af8660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to the export of [`delete_rot_block_state_80af6190`].
pub unsafe fn s_f_state_id_da_en_roulet_block_destruct(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(S_STATE_ID_DT, this, 0);
        if (count as i32) > 0 {
            call1(DL, this);
        }
    }
    this
}

/// Same teardown as s_f_state_id_da_en_roulet_block_destruct: cleans up a state object when one is given, deletes it when count
/// is positive, and returns it unchanged.
///
/// # Original
/// - Ghidra: `FUN_80af86c0` at `0x80AF86C0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af86c0_FUN_80af86c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: state object; `0` is accepted and returned unchanged.
/// - `count`: positive selects the second-stage initialiser.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, for a positive `count`,
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live state object when non-zero.
///
/// # Confidence
/// high - byte-identical to the export of [`delete_rot_block_state_80af6190`]; the 4-byte size
/// difference is alignment padding only.
pub unsafe fn s_f_state_virtual_id_da_en_roulet_block_destruct(this: u32, count: u32) -> u32 {
    if this != 0 {
        call2(S_STATE_ID_DT, this, 0);
        if (count as i32) > 0 {
            call1(DL, this);
        }
    }
    this
}

/// Walks a chain of linked objects. It tests up to five links with each object's test slot and
/// returns the node that holds the link whose test passed; when none of the five pass it continues
/// the walk from the fifth link.
///
/// # Original
/// - Ghidra: `FUN_80af8800` at `0x80AF8800` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af8800_FUN_80af8800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: node to start from; the first tested node is `+0x30`.
///
/// # Returns
/// The node at which the test returned non-zero, or the recursion's result.
///
/// # Side effects
/// Calls the `+0x0C` slot of each visited node's vtable.
///
/// # Safety
/// Every `+0x30` chain entry must be a live object with a readable vtable.
///
/// # Confidence
/// high - the five unrolled tests and the recursive tail are literal.
pub unsafe fn s_f_state_virtual_id_da_en_roulet_block_super_id(this: usize) -> usize {
    let mut current = this;
    for _ in 0..5 {
        let node = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(node) as usize;
        let test = platform::read_u32(vtable + 0xC) as usize;
        if call1(test, node as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
    platform::in_frame(rel(0x80AF_8800u32), || s_f_state_virtual_id_da_en_roulet_block_super_id(current))
}

/// Compares the name of an object with a given name, ignoring everything up to the colon in each,
/// and returns true when the two match.
///
/// # Original
/// - Ghidra: `FUN_80af88e0` at `0x80AF88E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af88e0_FUN_80af88e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object with a `+0x00` vtable whose `+0x20` slot returns its name.
/// - `name`: C string to compare against.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// Two `strchr` and one `strcmp` call; no memory writes.
///
/// # Safety
/// Both names must be valid NUL-terminated strings.
///
/// # Confidence
/// high - the two scans and the comparison are literal.
pub unsafe fn s_f_state_id_da_en_roulet_block_is_same_name(this: usize, name: u32) -> bool {
    let colon = call2(STRRCHR, name, 0x3A);
    let expected = if colon != 0 { colon + 1 } else { name };
    let vtable = platform::read_u32(this) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, this as u32);
    let own_colon = call2(STRRCHR, own, 0x3A);
    call2(STRCMP, own_colon + 1, expected) == 0
}

/// Deleting-destructor thunk. It forwards the call to the destructor of the sub-object at the first
/// embedded offset of the given object, passing the same argument.
///
/// # Original
/// - Ghidra: `FUN_80af89a0` at `0x80AF89A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af89a0_FUN_80af89a0.c`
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
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_roulet_block_execute_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second deleting-destructor thunk. It forwards the call to the destructor of the sub-object at
/// the second embedded offset, passing the same argument.
///
/// # Original
/// - Ghidra: `FUN_80af89d0` at `0x80AF89D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af89d0_FUN_80af89d0.c`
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
/// The hidden `r12` this-adjust operand must be valid; `interface_call` models
/// it.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_en_roulet_block_execute_state`]; the hidden operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_roulet_block_finalize_state(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
