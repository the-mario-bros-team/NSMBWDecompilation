//! `daObjPipeBase_c : dActor_c` - the warp pipe that moves (rises, sinks,
//! launches), shared by the `daPipeUp_c`/`Down`/`Left`/`Right`/`UpNg` actors.
//!
//! Start at [`create_mdl_80045710`] (`createMdl`): it builds the two models of the
//! pipe and their colour animations. The layout view is
//! `crate::game::layouts::DaObjPipeBase` (`layouts/objects/daObjPipeBase_c.json`).
//! The pipe's collision is a `dBg_ctr_c` at `+0x4E4`, its length a float at
//! `+0x5C8`. Addresses are `main.dol`.

use crate::game::layouts::{DActor, DBaseActor, DaObjPipeBase};
use crate::game::player::{
    w92_call_f64_u32_u32, W92_DOKAN_A_80307A58 as RES_NAME_A, W92_DOKAN_B_80307A64 as RES_NAME_B,
    W92_DOKAN_BRRES_80307A38 as BRRES_PATH, W92_DOKAN_NAME_80307A4C as BRRES_NAME,
    W92_FILE_HEAP_8042A038 as RES_MANAGER_PTR, W92_GAME_HEAP_80377C48 as GAME_HEAP_PTR,
    W92_HANDLE_LOOKUP_8023A200 as GET_RES_ANM_TEX_PAT, W92_HANDLE_LOOKUP_8023A270 as GET_RES_ANM_TEX_SRT,
    W92_MODEL_FLUSH_8016A8E0 as ADJUST_FRM_HEAP, W92_MODEL_LOOKUP_800DF180 as GET_RES,
    W92_ANIM_RESOLVE_80239E30 as GET_RES_MDL, W92_POLY_ATTACH_80167B20 as TEX_SRT_SET_FRAME,
    W92_POLY_BIND_80167420 as TEX_SRT_CREATE, W92_POLY_SET_80167800 as TEX_SRT_SET_ANM,
    W92_PRIM_ATTACH_80166EF0 as TEX_PAT_SET_FRAME, W92_PRIM_BIND_80166830 as TEX_PAT_CREATE,
    W92_PRIM_SET_80166BD0 as TEX_PAT_SET_ANM, W92_SCRATCH_INIT_800690C0 as CREATE_FRM_HEAP,
    W92_SHAPE_BIND_80169D90 as MDL_CREATE, W92_SHAPE_COMMIT_80064BF0 as SET_SOFT_LIGHT_MAP_OBJ,
    W92_SPEED_BIAS_8042B828 as LENGTH_BIAS, W92_SPEED_SCALE_8042B820 as LENGTH_TO_SCALE,
    W92_TRACK_RELEASE_8007FDA0 as BG_CTR_CALC, W92_TRACK_RETIME_8007FD10 as BG_CTR_SET_OFS_Y1,
};
use crate::platform::{self, read_f32, GuestLocal};

/// Pipe directions, as `0x80045590` (create) takes them.
pub(crate) const PIPE_DIR_RIGHT: u32 = 0;
pub(crate) const PIPE_DIR_LEFT: u32 = 1;
pub(crate) const PIPE_DIR_UP: u32 = 2;
pub(crate) const PIPE_DIR_DOWN: u32 = 3;
/// The pipe create helper (no name in the symbol map).
const CREATE_PIPE: usize = 0x8004_5590;

/// The `create` of one pipe direction: builds the pipe, then stores the
/// direction's visible rectangle. `visible_rect` is the REL table of four
/// floats `{offset.x, offset.y, size.x, size.y}`. Returns `1`.
pub(crate) unsafe fn create_pipe_facing(this: usize, direction: u32, visible_rect: usize) -> u32 {
    platform::call4(CREATE_PIPE, this as u32, direction, 0, 0);
    let actor = DActor::at(this);
    actor.visible_offset().set_x(read_f32(platform::rel(visible_rect)));
    actor.visible_offset().set_y(read_f32(platform::rel(visible_rect + 4)));
    actor.visible_size().set_x(read_f32(platform::rel(visible_rect + 8)));
    actor.visible_size().set_y(read_f32(platform::rel(visible_rect + 0xC)));
    1
}

/// Buffer flags of `m3d::mdl_c::create` for the pipe models.
const MDL_BUFFER_FLAGS: u32 = 0x227;
/// Vtable slot of `m3d::bmdl_c` that attaches an animation to the model.
const MDL_VTABLE_SET_ANM: usize = 0x18;

/// A one-word argument block in guest memory (the game passes `ResMdl`,
/// `ResAnm*` and friends by address).
unsafe fn arg(value: u32) -> GuestLocal<[u32; 1]> {
    let mut slot = GuestLocal::new([0u32; 1]);
    slot[0] = value;
    slot
}

/// Calls `model->setAnm(animation)` through the model's vtable.
unsafe fn attach_anim(model: u32, animation: u32) {
    let vtable = platform::read_u32(model as usize) as usize;
    let set_anm = platform::read_u32(vtable + MDL_VTABLE_SET_ANM) as usize;
    platform::call2(set_anm, model, animation);
}

/// Creates the pipe's models and their texture animations.
///
/// Builds the `obj_dokan` heap and `.brres`, one `m3d` model for each of the
/// `_A` and `_B` meshes, then a texture-pattern and a texture-scroll animation
/// for each model, all set to `frame` (the pipe's colour).
///
/// # Original
/// - `daObjPipeBase_c::createMdl(float)`, `0x80045710` (732 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045710_FUN_80045710.c`
///
/// # Arguments
/// - `frame`: animation frame, `f64` in `f1`.
/// - `this`: the pipe.
///
/// # Side effects
/// Fills the model, resource and animation members (`+0x394..+0x4E4`) and
/// calls the `nw4r`/`m3d` helpers named above.
///
/// # Safety
/// `this` must be a live `daObjPipeBase_c` and the game heap must be live.
///
/// # Confidence
/// medium - every call and store is literal; which model each animation
/// belongs to follows the order of the calls.
pub unsafe fn create_mdl_80045710(frame: f64, this: usize) {
    let pipe = DaObjPipeBase::at(this);
    let allocator = pipe.allocator_addr();
    platform::call5(
        CREATE_FRM_HEAP,
        allocator,
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP_PTR),
        0,
        0x20,
    );
    let res = platform::call3(
        GET_RES,
        platform::read_u32(RES_MANAGER_PTR) + 4,
        BRRES_NAME as u32,
        BRRES_PATH as u32,
    );
    pipe.set_res_file(res);
    let res_file = pipe.addr() + DaObjPipeBase::OFFSET_RES_FILE as u32;

    let model_a = pipe.model_a_addr();
    let model_b = pipe.model_b_addr();
    let mut mdl_a = arg(platform::call2(GET_RES_MDL, res_file, RES_NAME_A as u32));
    platform::call6(MDL_CREATE, model_a, mdl_a.as_mut_ptr() as u32, allocator, MDL_BUFFER_FLAGS, 1, 0);
    platform::call1(SET_SOFT_LIGHT_MAP_OBJ, model_a);

    let res_mdl_b = platform::call2(GET_RES_MDL, res_file, RES_NAME_B as u32);
    let mut mdl_b = arg(res_mdl_b);
    platform::call6(MDL_CREATE, model_b, mdl_b.as_mut_ptr() as u32, allocator, MDL_BUFFER_FLAGS, 1, 0);
    platform::call1(SET_SOFT_LIGHT_MAP_OBJ, model_b);

    // observed: both `_A` and `_B` animations are created against the `_B` ResMdl.
    let pat_a = platform::call2(GET_RES_ANM_TEX_PAT, res_file, RES_NAME_A as u32);
    let mut pat_mdl = arg(res_mdl_b);
    let mut pat_res = arg(pat_a);
    let tex_pat_a = pipe.tex_pat_a_addr();
    platform::call6(
        TEX_PAT_CREATE,
        tex_pat_a,
        pat_mdl.as_mut_ptr() as u32,
        pat_res.as_mut_ptr() as u32,
        allocator,
        0,
        1,
    );
    let mut pat_res = arg(pat_a);
    platform::call5(TEX_PAT_SET_ANM, tex_pat_a, model_a, pat_res.as_mut_ptr() as u32, 0, 1);
    attach_anim(model_a, tex_pat_a);
    w92_call_f64_u32_u32(TEX_PAT_SET_FRAME, frame, tex_pat_a, 0);

    let pat_b = platform::call2(GET_RES_ANM_TEX_PAT, res_file, RES_NAME_B as u32);
    let mut pat_mdl = arg(res_mdl_b);
    let mut pat_res = arg(pat_b);
    let tex_pat_b = pipe.tex_pat_b_addr();
    platform::call6(
        TEX_PAT_CREATE,
        tex_pat_b,
        pat_mdl.as_mut_ptr() as u32,
        pat_res.as_mut_ptr() as u32,
        allocator,
        0,
        1,
    );
    let mut pat_res = arg(pat_b);
    platform::call5(TEX_PAT_SET_ANM, tex_pat_b, model_b, pat_res.as_mut_ptr() as u32, 0, 1);
    attach_anim(model_b, tex_pat_b);
    w92_call_f64_u32_u32(TEX_PAT_SET_FRAME, frame, tex_pat_b, 0);

    let srt_a = platform::call2(GET_RES_ANM_TEX_SRT, res_file, RES_NAME_A as u32);
    let mut srt_mdl = arg(res_mdl_b);
    let mut srt_res = arg(srt_a);
    let tex_srt_a = pipe.tex_srt_a_addr();
    platform::call6(
        TEX_SRT_CREATE,
        tex_srt_a,
        srt_mdl.as_mut_ptr() as u32,
        srt_res.as_mut_ptr() as u32,
        allocator,
        0,
        1,
    );
    let mut srt_res = arg(srt_a);
    platform::call5(TEX_SRT_SET_ANM, tex_srt_a, model_a, srt_res.as_mut_ptr() as u32, 0, 1);
    attach_anim(model_a, tex_srt_a);
    w92_call_f64_u32_u32(TEX_SRT_SET_FRAME, frame, tex_srt_a, 0);

    let srt_b = platform::call2(GET_RES_ANM_TEX_SRT, res_file, RES_NAME_B as u32);
    let mut srt_mdl = arg(res_mdl_b);
    let mut srt_res = arg(srt_b);
    let tex_srt_b = pipe.tex_srt_b_addr();
    platform::call6(
        TEX_SRT_CREATE,
        tex_srt_b,
        srt_mdl.as_mut_ptr() as u32,
        srt_res.as_mut_ptr() as u32,
        allocator,
        0,
        1,
    );
    let mut srt_res = arg(srt_b);
    platform::call5(TEX_SRT_SET_ANM, tex_srt_b, model_b, srt_res.as_mut_ptr() as u32, 0, 1);
    attach_anim(model_b, tex_srt_b);
    w92_call_f64_u32_u32(TEX_SRT_SET_FRAME, frame, tex_srt_b, 0);

    platform::call1(ADJUST_FRM_HEAP, allocator);
}

/// Sets the actor's vertical scale from the pipe length.
///
/// # Original
/// - `daObjPipeBase_c::calc_scale()`, `0x800459F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800459f0_FUN_800459f0.c`
///
/// # Side effects
/// Writes `scale.y`.
///
/// # Safety
/// `this` must be a live pipe.
///
/// # Confidence
/// medium - the multiply is literal; the factor is known only by address.
pub unsafe fn calc_scale(this: usize) {
    let pipe = DaObjPipeBase::at(this);
    DBaseActor::at(this)
        .scale()
        .set_y(read_f32(LENGTH_TO_SCALE) * pipe.length());
}

/// Per-frame update: recalculates the collision and the vertical scale.
///
/// # Original
/// - `daObjPipeBase_c::execute()`, `0x80045B10` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045b10_FUN_80045b10.c`
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `dBg_ctr_c::calc` on the pipe's collision, then [`calc_scale`].
///
/// # Safety
/// `this` must be a live pipe.
///
/// # Confidence
/// high - one call, one call to a body in this file, one constant return.
pub unsafe fn execute_80045b10(this: usize) -> u32 {
    platform::call1(BG_CTR_CALC, DaObjPipeBase::at(this).bg_ctr().addr);
    calc_scale(this);
    1
}

/// Sets the pipe length and moves the collision's top edge to match.
///
/// # Original
/// - `daObjPipeBase_c::calcDownLength(float)`, `0x80045D00` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80045d00_FUN_80045d00.c`
///
/// # Arguments
/// - `length`: new length, `f64` in `f1`.
/// - `this`: the pipe.
///
/// # Side effects
/// Stores `length` and calls `dBg_ctr_c::setOfsY1(length + bias)`.
///
/// # Safety
/// `this` must be a live pipe.
///
/// # Confidence
/// medium - the store and the call are literal; the bias word is known only by
/// address.
pub unsafe fn calc_down_length(length: f64, this: usize) {
    let pipe = DaObjPipeBase::at(this);
    pipe.set_length(length as f32);
    w92_call_f64_u32_u32(
        BG_CTR_SET_OFS_Y1,
        read_f32(LENGTH_BIAS) as f64 + length,
        pipe.bg_ctr().addr,
        0,
    );
}
