//! Unit snake_block: class daEnSnakeBlock_c (src/enemies/snake_block.rs), a 0x2B40-byte rail actor derived from dEn_c (layouts/actor/daEnSnakeBlock_c.json).
//! It follows a byte rail (rail pointer at +0x2B1C) with two head segments (+0x540, +0x6FC) and a chain of trailing segments from +0x8B8 (stride 0x1B8, count at +0x2B18).
//! States: Wait, Move, Shake, Stop (StateID_* at 0x80B78498..0x80B78618). Move is executeState_Move (da_en_snake_block_execute_state_move); Shake and Stop are initialized by da_en_snake_block_initialize_state_shake and da_en_snake_block_initialize_state_stop, and Move is initialized by da_en_snake_block_initialize_state_move.
//! The Collapse executors executeState_Collapse1/2/3 are da_en_snake_block_execute_state_collapse1, da_en_snake_block_execute_state_collapse2 and da_en_snake_block_execute_state_collapse3: per-frame integrators of the rail chain.
//! Construction starts at da_en_snake_block_c_class_init, which builds the head pair and the trailing chain through snake_block_construct_head_element_80b03bf0/snake_block_construct_trailing_element_80b03cc0; the chain layout is snake_block_layout_chain_segments_80b04a90.
//! Start with da_en_snake_block_c_class_init, then the state functions above.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;

/// Module data at `0x80B3_1A58`.
const F32_80B31A58: usize = 0x80B3_1A58;
/// Module data at `0x80B6_6498`.
const VTABLE_80B66498: u32 = 0x80B6_6498;
/// Module data at `0x80B6_6724`.
const VTABLE_80B66724: u32 = 0x80B6_6724;
/// Module data at `0x8032_9518`.
const DATA_80329518: u32 = 0x8032_9518;
/// Module data at `0x8032_9578`.
const DATA_80329578: u32 = 0x8032_9578;
/// Module data at `0x80B6_6718`.
const VTABLE_80B66718: u32 = 0x80B6_6718;
/// Module data at `0x80B6_6480`.
const DATA_80B66480: usize = 0x80B6_6480;
/// Module data at `0x8042_A1C8`.
const PTR_8042A1C8: usize = 0x8042_A1C8;
/// Module data at `0x8042_9E98`.
const PTR_80429E98: usize = 0x8042_9E98;
use crate::game::layouts::{AgRailPoint, DActor, DActorMultiState, DBaseActor, DaEnSnakeBlock, FBase, SnakeBlockArea, SnakeBlockFollow, SnakeBlockFrame, SnakeBlockHead, SnakeBlockSection, SnakeBlockSegment};

/// `dBg_ctr_c::__ct( void )`.
const D_BG_CTR_CT: usize = 0x8007_F7A0;
/// `dBg_ctr_c::__dt( void )`.
const D_BG_CTR_DT: usize = 0x8007_F810;
/// `dBg_ctr_c::entry( void )`.
const D_BG_CTR_ENTRY: usize = 0x8007_F900;
/// `dBg_ctr_c::setOfs( float, float, float, float, mVec3_c* )`.
const D_BG_CTR_SET_OFS: usize = 0x8007_FBF0;
/// `dBg_ctr_c::calc( void )`.
const D_BG_CTR_CALC: usize = 0x8007_FDA0;
/// `dRail_c::getRailInfoP( unsigned char )`.
const D_RAIL_GET_RAIL_INFO_P: usize = 0x800D_90C0;
/// `m3d::anmMatClr_c::__dt( void )`.
const ANM_MAT_CLR_DT: usize = 0x8016_5E70;
/// `m3d::anmMatClr_c::getFrameMax( long ) const`.
const ANM_MAT_CLR_GET_FRAME_MAX: usize = 0x8016_6360;
/// `mHeapAllocator_c::createFrmHeapToCurrent( unsigned long, EGG::Heap*, const char*, unsigned long, mHeap::AllocOptBit_t )`.
const M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT: usize = 0x8016_A960;
/// `mHeapAllocator_c::adjustFrmHeapRestoreCurrent( void )`.
const M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT: usize = 0x8016_A9B0;
/// `__nwa( unsigned long )`.
const NWA: usize = 0x802B_9250;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0_5: usize = 0x80B3_1A84;
const F_16: usize = 0x80B3_1A74;
const STR_CREATE: u32 = 0x80B6_6490;
const STATE_STOP: u32 = 0x80B7_8618;
const STATE_SHAKE: u32 = 0x80B7_8518;
const F_0: usize = 0x80B3_1A58;
const F_25: usize = 0x80B3_1AAC;
const STR_RIDDEN: u32 = 0x80B6_6478;
const F_0_2: usize = F32_80B31A58;
const STR_BLOCK_SNAKE_ICE: u32 = 0x80B6_6468;
const STR_G3D_BLOCK_SNAKE_ICE_BRRES: u32 = 0x80B6_644C;
const F_1: usize = 0x80B3_1A5C;
const F_8: usize = 0x80B3_1A60;
const F_NEG_4: usize = 0x80B3_1A68;
const F_NEG_0_1875: usize = 0x80B3_1A64;
const STATE_WAIT: u32 = 0x80B7_8498;
const STATE_MOVE: u32 = 0x80B7_84D8;
const F_1500: usize = 0x80B3_1A9C;
const F_512: usize = 0x80B3_1AA8;
const F_1516: usize = 0x80B3_1A98;


/// Steps the two head segments and then every trailing segment along the rail, using the rail
/// pointer. It deletes the actor when the completion check reports true.
///
/// # Original
/// - Ghidra: `FUN_80b05df0` at `0x80B05DF0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05df0_FUN_80b05df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the rail buffer is at `+0x2B1C`.
///
/// # Side effects
/// Advances every segment along the rail and may call `0x80064D10(actor, 1)`.
///
/// # Safety
/// The rail buffer and every segment must be valid.
///
/// # Confidence
/// high - the three receivers, the rail-buffer argument and the landing test
/// are explicit.
pub unsafe fn da_en_snake_block_execute_state_collapse1(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    let rail = snake.rail() as usize;
    platform::in_frame(rel(0x80B0_43F0u32), || snake_block_advance_rail_step_80b043f0(snake.heads_addr() as usize, rail));
    platform::in_frame(rel(0x80B0_43F0u32), || snake_block_advance_rail_step_80b043f0(snake.unk_6fc_addr() as usize, rail));
    let count = snake.segment_count() as i32;
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        platform::in_frame(rel(0x80B0_43F0u32), || snake_block_advance_rail_step_80b043f0(element, rail));
        element += 0x1B8;
        index += 1;
    }

    if snake_block_is_tail_below_frame_bound_80b05620(actor) {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}

/// Grows the chain while it is still extending. It settles the head holder when its flag is set,
/// runs the per-segment step on the head and advances the head position by its velocity. It
/// advances the second head segment only while the segment count times eight is below the growth
/// counter, then advances the trailing segments up to the smaller of the growth counter divided by
/// eight and the last trailing index. It then increments the growth counter and deletes the actor
/// when the completion check reports true.
///
/// # Original
/// - Ghidra: `FUN_80b05f00` at `0x80B05F00` (420 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05f00_FUN_80b05f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Float updates on every segment position, holder settles, `+0x2B30`
/// incremented and a possible call to `0x80064D10(actor, 1)`.
///
/// # Safety
/// Every segment holder and the frame timer must be valid.
///
/// # Confidence
/// high - the guards, the two clamps and every float add are literal; the
/// duplicated `0x8007F950` call in the trailing loop is reproduced as printed.
pub unsafe fn da_en_snake_block_execute_state_collapse2(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    if snake.head_settle() != 0 {
        call1(D_BG_CTR_RELEASE, snake.head_ctrl_addr());
    }
    snake_block_fall_speed_clamp_80b043c0(snake.heads_addr() as usize);
    snake.head_pos().set_x(snake.head_pos().x() + snake.head_vel().x());
    snake.head_pos().set_y(snake.head_pos().y() + snake.head_vel().y());
    snake.head_pos().set_z(snake.head_pos().z() + snake.head_vel().z());

    if ((snake.segment_count() as i32) << 3) < snake.grow_ticks() {
        if snake.tail_settle() != 0 {
            call1(D_BG_CTR_RELEASE, snake.tail_ctrl_addr());
        }
        snake_block_fall_speed_clamp_80b043c0(snake.unk_6fc_addr() as usize);
        snake.tail_pos().set_x(snake.tail_pos().x() + snake.tail_vel().x());
        snake.tail_pos().set_y(snake.tail_pos().y() + snake.tail_vel().y());
        snake.tail_pos().set_z(snake.tail_pos().z() + snake.tail_vel().z());
    }

    let mut limit = snake.grow_ticks() >> 3;
    let last = (snake.segment_count() as i32) - 1;
    if last < limit {
        limit = last;
    }

    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < limit + 1 {
        call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        if SnakeBlockSegment::at(element).settle() != 0 {
            call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        }
        snake_block_fall_speed_clamp_80b043c0(element);
        SnakeBlockSegment::at(element).pos().set_x(SnakeBlockSegment::at(element).pos().x() + SnakeBlockSegment::at(element).vel().x());
        SnakeBlockSegment::at(element).pos().set_y(SnakeBlockSegment::at(element).pos().y() + SnakeBlockSegment::at(element).vel().y());
        SnakeBlockSegment::at(element).pos().set_z(SnakeBlockSegment::at(element).pos().z() + SnakeBlockSegment::at(element).vel().z());
        element += 0x1B8;
        index += 1;
    }

    snake.set_grow_ticks(snake.grow_ticks() + 1);

    if snake_block_is_tail_below_frame_bound_80b05620(actor) {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}

/// The same integration as the growing variant without the growth window. It settles the head
/// holder when flagged, steps the head position by its velocity, always advances the second head
/// segment and every trailing segment, and deletes the actor when the completion check reports
/// true.
///
/// # Original
/// - Ghidra: `FUN_80b06120` at `0x80B06120` (344 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b06120_FUN_80b06120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Float updates on every segment position, holder settles and a possible call
/// to `0x80064D10(actor, 1)`.
///
/// # Safety
/// Every segment holder and the frame timer must be valid.
///
/// # Confidence
/// high - identical arithmetic to the sibling with the growth guards removed,
/// which is exactly the difference between the two exports.
pub unsafe fn da_en_snake_block_execute_state_collapse3(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    if snake.head_settle() != 0 {
        call1(D_BG_CTR_RELEASE, snake.head_ctrl_addr());
    }
    snake_block_fall_speed_clamp_80b043c0(snake.heads_addr() as usize);
    snake.head_pos().set_x(snake.head_pos().x() + snake.head_vel().x());
    snake.head_pos().set_y(snake.head_pos().y() + snake.head_vel().y());
    snake.head_pos().set_z(snake.head_pos().z() + snake.head_vel().z());

    if snake.tail_settle() != 0 {
        call1(D_BG_CTR_RELEASE, snake.tail_ctrl_addr());
    }
    snake_block_fall_speed_clamp_80b043c0(snake.unk_6fc_addr() as usize);
    snake.tail_pos().set_x(snake.tail_pos().x() + snake.tail_vel().x());
    snake.tail_pos().set_y(snake.tail_pos().y() + snake.tail_vel().y());
    snake.tail_pos().set_z(snake.tail_pos().z() + snake.tail_vel().z());

    let count = snake.segment_count() as i32;
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        if SnakeBlockSegment::at(element).settle() != 0 {
            call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        }
        snake_block_fall_speed_clamp_80b043c0(element);
        SnakeBlockSegment::at(element).pos().set_x(SnakeBlockSegment::at(element).pos().x() + SnakeBlockSegment::at(element).vel().x());
        SnakeBlockSegment::at(element).pos().set_y(SnakeBlockSegment::at(element).pos().y() + SnakeBlockSegment::at(element).vel().y());
        SnakeBlockSegment::at(element).pos().set_z(SnakeBlockSegment::at(element).pos().z() + SnakeBlockSegment::at(element).vel().z());
        element += 0x1B8;
        index += 1;
    }

    if snake_block_is_tail_below_frame_bound_80b05620(actor) {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}

// --- 131b.1 `0x80B058A0` rail actor trailing-segment rebuild ----------------

/// Probes both rails. If either reports a live rail, it advances both, plays a sound at the actor
/// position, re-places the trailing segments, raises the live segment count by one up to its cap,
/// and binds each counted trailing segment to the create clip with a staggered frame time. When
/// either rail advanced, it asks the parameter object and requests the Stop state if the answer is
/// nonzero, otherwise the Shake state, through the actor's state-change virtual call.
///
/// # Original
/// - Ghidra: `FUN_80b058a0` at `0x80B058A0` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b058a0_FUN_80b058a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x2B40`-byte rail actor; `+4` stage descriptor, `+0x2B1C`
///   rail payload pointer, `+0x2B28` class parameter object, `+0x2B34` live
///   segment count, `+0x2B38` count cap, `+0x540`/`+0x6FC` the two rails,
///   `+0x8B8` the segment array (stride `0x1B8`).
///
/// # Side effects
/// Advances both rails, plays sound `0x27C`, rewrites every trailing segment
/// position, binds the `"create"` clip on up to `+0x2B38` segments and may
/// dispatch a new state through the actor vtable `+0xD4`.
///
/// # Safety
/// `this`, the rail payload and both rail objects must be live; every segment
/// up to the cap must already be constructed.
///
/// # Confidence
/// high - both probes, the sound id, the `16.0`/`{0.5, 1.0, 1.4, 1.0}` step
/// and the two state words are literal; the closed `for` reproduces the
/// original's `i < *(s32 *)(this+0x2B34)` loop.
pub unsafe fn da_en_snake_block_execute_state_move(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let rail = snake.rail();
    let probed_left = snake_block_step_scaled_pos_past_threshold_80b04680(snake.heads_addr() as usize, rail as usize);
    let probed_right = snake_block_step_scaled_pos_past_threshold_80b04680(snake.unk_6fc_addr() as usize, rail as usize);

    let mut advanced_left = 0u32;
    let mut advanced_right = 0u32;
    if probed_left != 0 || probed_right != 0 {
        // observed: the payload pointer is re-read for each advance.
        advanced_left = snake_block_commit_next_rail_point_80b04740(snake.heads_addr() as usize, snake.rail() as usize);
        advanced_right = snake_block_commit_next_rail_point_80b04740(snake.unk_6fc_addr() as usize, snake.rail() as usize);

        let mut position = GuestLocal::new([0u32; 2]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_MAP_START_SOUND,
            platform::read_u32(0x8042_9D60),
            0x27C,
            position.as_ptr() as u32,
            0,
        );
        snake_block_shift_trail_positions_80b054d0(this);

        let cap = snake.live_cap();
        let mut count = snake.live_count() + 1;
        snake.set_live_count(count);
        if count > cap {
            count = cap;
            snake.set_live_count(count);
        }

        let word = fbase.params();
        let divisor = read_f32(rel(F_0_5) + ((word >> 6) & 0xC) as usize);
        // observed: `fctiwz` truncates toward zero, as `as i32` does.
        let step = (ro_f32(F_16) / divisor) as i32;

        let mut time = 0u32;
        for i in 0..count {
            let segment = snake.segments_addr() as usize + i as usize * 0x1B8;
            // observed: `addi r4,r27,0x6490`: the `"create"` clip name.
            platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(segment, rel(STR_CREATE)));
            call3_f64(
                ANM_MAT_CLR_SET_FRAME,
                time as i32 as f32 as f64,
                SnakeBlockSegment::at(segment).anim_clr_addr(),
                0,
            );
            time = time.wrapping_add(step as u32);
        }
    }

    if advanced_left != 0 || advanced_right != 0 {
        let parameter = snake.param_obj() as usize;
        let found = call2(
            vmethod(parameter, 0, 0x10),
            parameter as u32,
            rel(STATE_STOP),
        );
        let state_vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let target = if found == 0 { rel(STATE_SHAKE) } else { rel(STATE_STOP) };
        call2(
            platform::read_u32(state_vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            this as u32,
            target,
        );
    }
}

// --- 132b.4 `0x80B05740` world-map rail actor rebind ------------------------

/// Binds the head segment and the first trailing segment to the create clip, and the second head
/// segment and the other trailing segments to the ridden clip. It sets the tail animation's rate to
/// zero and its frame to 25, copies two saved position triples into their live slots, clears the
/// live segment count, and sets the count cap to the tail animation's frame count divided by a
/// per-variant step.
///
/// # Original
/// - Ghidra: `FUN_80b05740` at `0x80B05740` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05740_FUN_80b05740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0x2B40`-byte rail actor; `+0x540`/`+0x6FC`/`+0x8B8` the three
///   clip owners, `+0x1B8` the segment stride from `+0xA70`, `+0x2B18` the
///   segment count, `+0x2B34`/`+0x2B38` the live count and its cap.
///
/// # Side effects
/// Rebinds up to `+0x2B18` clips, rewrites six saved floats, clears `+0x2B34`
/// and writes `+0x2B38`.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed and `+0x588` must be a
/// valid animation holder.
///
/// # Confidence
/// high - every name, table index, copy and the `fctiwz` step are literal; the
/// loop starts at 1 because `+0xA70 = +0x8B8 + 0x1B8`.
pub unsafe fn da_en_snake_block_initialize_state_move(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    let fbase = FBase::at(this);
    // observed: the clip names in `r4`: "create" (`0x80B66490`) for `+0x540`
    // and `+0x8B8`, "ridden" (`0x80B66478`) for `+0x6FC` and the later segments.
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.heads_addr() as usize, rel(STR_CREATE)));
    call3_f64(ANM_MAT_CLR_SET_RATE, ro_f32(F_0) as f64, snake.anim_clr_a_addr(), 0);
    call3_f64(ANM_MAT_CLR_SET_FRAME, ro_f32(F_25) as f64, snake.anim_clr_a_addr(), 0);
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.unk_6fc_addr() as usize, rel(STR_RIDDEN)));
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.segments_addr() as usize, rel(STR_CREATE)));

    let segments = snake.segment_count() as i32;
    let mut i = 1;
    while i < segments {
        platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(this + 0xA70 + (i as usize - 1) * 0x1B8, rel(STR_RIDDEN)));
        i += 1;
    }

    let word = fbase.params();
    let divisor = read_f32(rel(F_0_5) + ((word >> 6) & 0xC) as usize);
    // observed: `fctiwz` on `16.0 / divisor`; `16.0/1.4` truncates to 11.
    let step = (ro_f32(F_16) / divisor) as i32;

    snake.head_pos_saved().set_x(snake.head_pos().x());
    snake.head_pos_saved().set_y(snake.head_pos().y());
    snake.head_pos_saved().set_z(snake.head_pos().z());
    snake.tail_pos_saved().set_x(snake.tail_pos().x());
    snake.tail_pos_saved().set_y(snake.tail_pos().y());
    snake.tail_pos_saved().set_z(snake.tail_pos().z());
    snake.set_live_count(0);

    let frame = call2_ret_f32(ANM_MAT_CLR_GET_FRAME_MAX, snake.anim_clr_a_addr(), 0);
    snake.set_live_cap((frame / step as f32) as i32);
}

// --- 136b.10 `0x80B05A80` `daEnSnakeBlock_c` clip binder ---------------------

/// Binds the head segment, the second head segment and each counted trailing segment to the ridden
/// clip. It sets the playback rate of the two extra animation holders and of every trailing holder
/// to zero, and sets the timer to 60.
///
/// # Original
/// - Ghidra: `FUN_80b05a80` at `0x80B05A80` (180 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05a80_FUN_80b05a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the rail actor; `+0x2B18` the segment count, `+0x8B8` the first
///   segment, `+0x2B24` the timer.
///
/// # Side effects
/// Rebinds `4 + count` clips and writes `+0x2B24`.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed.
///
/// # Confidence
/// high - the four binders, the `0x1B8`/`0x48` layout and the `count + 60`
/// timer are literal. The Ghidra export prints `0x3c` at `0x80B05B14`; the
/// instruction is `addi r0,r0,60` and `r0` still holds the segment count.
pub unsafe fn da_en_snake_block_initialize_state_shake(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    // observed: `addi r4,r30,0x6478` ("ridden") before every 0x80B04120 call.
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.heads_addr() as usize, rel(STR_RIDDEN)));
    call3_f64(ANM_MAT_CLR_SET_RATE, ro_f32(F_0_2) as f64, snake.anim_clr_a_addr(), 0);
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.unk_6fc_addr() as usize, rel(STR_RIDDEN)));
    call3_f64(ANM_MAT_CLR_SET_RATE, ro_f32(F_0_2) as f64, snake.anim_clr_b_addr(), 0);

    let mut k = 0u32;
    while (k as i32) < snake.segment_count() as i32 {
        let segment = snake.segments_addr() as usize + k as usize * 0x1B8;
        platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(segment, rel(STR_RIDDEN)));
        call3_f64(
            ANM_MAT_CLR_SET_RATE,
            ro_f32(F_0_2) as f64,
            SnakeBlockSegment::at(segment).anim_clr_addr(),
            0,
        );
        k += 1;
    }

    snake.set_timer(60);
}

// --- 136c.1 `0x80B05B80` snake-block binder without the timer ----------------

/// Binds the same clips and sets the same rates as the timer variant, but leaves the timer alone.
///
/// # Original
/// - Ghidra: `FUN_80b05b80` at `0x80B05B80` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05b80_FUN_80b05b80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the rail actor; `+0x2B18` the segment count, `+0x8B8` the first
///   segment.
///
/// # Side effects
/// Rebinds `4 + count` clips; no timer write.
///
/// # Safety
/// Every segment up to `+0x2B18` must be constructed.
///
/// # Confidence
/// high - the two bodies are identical over `0x80B05B80..0x80B05C10` and only
/// the timer store differs.
pub unsafe fn da_en_snake_block_initialize_state_stop(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    // observed: `addi r4,r30,0x6478` ("ridden") before every 0x80B04120 call.
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.heads_addr() as usize, rel(STR_RIDDEN)));
    call3_f64(ANM_MAT_CLR_SET_RATE, ro_f32(F_0_2) as f64, snake.anim_clr_a_addr(), 0);
    platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(snake.unk_6fc_addr() as usize, rel(STR_RIDDEN)));
    call3_f64(ANM_MAT_CLR_SET_RATE, ro_f32(F_0_2) as f64, snake.anim_clr_b_addr(), 0);

    let mut k = 0u32;
    while (k as i32) < snake.segment_count() as i32 {
        let segment = snake.segments_addr() as usize + k as usize * 0x1B8;
        platform::in_frame(rel(0x80B0_4120u32), || snake_block_bind_clr_clip_80b04120(segment, rel(STR_RIDDEN)));
        call3_f64(
            ANM_MAT_CLR_SET_RATE,
            ro_f32(F_0_2) as f64,
            SnakeBlockSegment::at(segment).anim_clr_addr(),
            0,
        );
        k += 1;
    }
}


// ---------------------------------------------------------------------------
// 12c. `block_snake_ice` rail actor.
//
// The model string `g3d/block_snake_ice.brres` at `0x80B6644C` ties this run
// together. The actor moves by following a byte rail: each entry is an index
// into the direction table initialised by [`snake_block_advance_rail_step_80b043f0`], and the actor
// advances to the next entry once it has travelled far enough.
// ---------------------------------------------------------------------------

/// Loads the block_snake_ice model resource and its body from the g3d archive, creates the model
/// with the given animation, binds the clip to the model and the material-colour holder, and sets
/// that holder's rate to zero.
///
/// # Original
/// - Ghidra: `FUN_80b03ed0` at `0x80B03ED0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03ed0_FUN_80b03ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - actor block whose model container is at `+4`.
/// * `animation` - animation context passed through to every holder binder.
///
/// # Side effects
/// Allocates the model, writes `+4`, `+8`, `+0x48`, `+0x74` and `+0x78`, and
/// commits the initial transform.
///
/// # Safety
/// The resource manager at `0x8042A038` and all holders must be valid.
///
/// # Confidence
/// high - the two asset strings, the holder offsets and the binder call shapes
/// are explicit.
pub unsafe fn snake_block_bind_model_and_clips_80b03ed0(owner: usize, animation: usize) {
    // observed: no heap setup here (the first call is 0x800DF180); the caller's
    // caller 0x80B04A30 opens it once through 0x8016A960.
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        // "block_snake_ice"
        rel(STR_BLOCK_SNAKE_ICE),
        // "g3d/block_snake_ice.brres"
        rel(STR_G3D_BLOCK_SNAKE_ICE_BRRES),
    );
    SnakeBlockSegment::at(owner).set_model(model);

    let body = call2(
        RES_FILE_GET_RES_MDL,
        (owner + 4) as u32,
        // "block_snake_ice"
        rel(STR_BLOCK_SNAKE_ICE),
    );
    let mut body_slot = GuestLocal::new([body, 0, 0, 0, 0, 0, 0, 0]);
    call6(
        MDL_CREATE,
        SnakeBlockSegment::at(owner).body_addr(),
        body_slot.as_mut_ptr() as u32,
        animation as u32,
        0x32C,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, SnakeBlockSegment::at(owner).body_addr());

    let clip = call2(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        (owner + 4) as u32,
        // "block_snake_ice"
        rel(STR_BLOCK_SNAKE_ICE),
    );
    SnakeBlockSegment::at(owner).set_clip(clip);

    let mut body_ref = GuestLocal::new([body]);
    let mut clip_slot = GuestLocal::new([clip]);
    call6(
        ANM_TEX_SRT_CREATE,
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        animation as u32,
        0,
        1,
    );

    let mut clip_ptr = GuestLocal::new([SnakeBlockSegment::at(owner).clip()]);
    call5(
        ANM_TEX_SRT_SET_ANM,
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
        SnakeBlockSegment::at(owner).body_addr(),
        clip_ptr.as_mut_ptr() as u32,
        0,
        0,
    );

    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        SnakeBlockSegment::at(owner).body_addr(),
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
    );
    call3_f64(
        ANM_TEX_SRT_SET_RATE,
        ro_f32(F_1) as f64,
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
        0,
    );

    let ridden = call2(
        RES_FILE_GET_RES_ANM_CLR,
        (owner + 4) as u32,
        // "ridden"
        rel(STR_RIDDEN),
    );
    let mut body_ref = GuestLocal::new([body]);
    let mut ridden_slot = GuestLocal::new([ridden]);
    call6(
        ANM_MAT_CLR_CREATE,
        SnakeBlockSegment::at(owner).anim_clr_addr(),
        body_ref.as_mut_ptr() as u32,
        ridden_slot.as_mut_ptr() as u32,
        animation as u32,
        0,
        1,
    );

    let mut ridden_ptr = GuestLocal::new([ridden]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        SnakeBlockSegment::at(owner).anim_clr_addr(),
        SnakeBlockSegment::at(owner).body_addr(),
        ridden_ptr.as_mut_ptr() as u32,
        0,
        1,
    );

    call2(
        vmethod(owner + 8, 0, 0x18),
        SnakeBlockSegment::at(owner).body_addr(),
        SnakeBlockSegment::at(owner).anim_clr_addr(),
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        ro_f32(F_0) as f64,
        SnakeBlockSegment::at(owner).anim_clr_addr(),
        0,
    );
}

/// Calls the reset slot on the model, the clip holder and the material-colour holder.
///
/// # Original
/// - Ghidra: `FUN_80b04060` at `0x80B04060` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04060_FUN_80b04060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Three virtual calls on `+8`, `+0x48` and `+0x78`.
///
/// # Safety
/// All three holders must expose valid vtables.
///
/// # Confidence
/// high - the three slots and receivers are explicit.
pub unsafe fn snake_block_call_vslot10_on_model_and_anims_80b04060(owner: usize) {
    call1(vmethod(owner + 8, 0, 0x10), SnakeBlockSegment::at(owner).body_addr());
    call1(
        vmethod(SnakeBlockSegment::at(owner).anim_clr_addr() as usize, 0, 0x10),
        SnakeBlockSegment::at(owner).anim_clr_addr(),
    );
    call1(
        vmethod(SnakeBlockSegment::at(owner).anim_texsrt_addr() as usize, 0, 0x10),
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
    );
}

/// Calls the release slot on the clip holder and the animation holder.
///
/// # Original
/// - Ghidra: `FUN_80b040d0` at `0x80B040D0` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b040d0_FUN_80b040d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Two virtual calls on `+0x48` and `+0x78`.
///
/// # Safety
/// Both holders must expose valid vtables.
///
/// # Confidence
/// high - both slots and receivers are explicit.
pub unsafe fn snake_block_call_vslot14_on_clr_and_srt_80b040d0(owner: usize) {
    call1(
        vmethod(SnakeBlockSegment::at(owner).anim_clr_addr() as usize, 0, 0x14),
        SnakeBlockSegment::at(owner).anim_clr_addr(),
    );
    call1(
        vmethod(SnakeBlockSegment::at(owner).anim_texsrt_addr() as usize, 0, 0x14),
        SnakeBlockSegment::at(owner).anim_texsrt_addr(),
    );
}

/// Looks up the clip with the given name in the model resource, binds it to the material-colour
/// holder against the model, calls the model's rebind slot, and sets the holder's rate to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80b04120` at `0x80B04120` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04120_FUN_80b04120.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Side effects
/// Looks up a clip, rebinds `+0x48`, calls the body vtable `+0x18` slot and
/// sets the blend from `0x80B31A5C`.
///
/// # Safety
/// The model at `+4`, the holders and their vtables must be valid.
///
/// # Confidence
/// medium - the clip lookup shows only one argument in the export; the missing
/// name pointer is marked in the body.
pub unsafe fn snake_block_bind_clr_clip_80b04120(owner: usize, name: u32) {
    // observed: `r4` (the clip name) passes straight through to 0x8023A190.
    let clip = call2(RES_FILE_GET_RES_ANM_CLR, (owner + 4) as u32, name);

    let mut clip_slot = GuestLocal::new([clip]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        SnakeBlockSegment::at(owner).anim_clr_addr(),
        SnakeBlockSegment::at(owner).body_addr(),
        clip_slot.as_mut_ptr() as u32,
        0,
        1,
    );

    call2(
        vmethod(owner + 8, 0, 0x18),
        SnakeBlockSegment::at(owner).body_addr(),
        SnakeBlockSegment::at(owner).anim_clr_addr(),
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        ro_f32(F_1) as f64,
        SnakeBlockSegment::at(owner).anim_clr_addr(),
        0,
    );
}

/// Adds the offset vector to the segment position, rebuilds the model's transform from the new
/// position, sets the model scale to one on each axis, and calls one more model slot.
///
/// # Original
/// - Ghidra: `FUN_80b041a0` at `0x80B041A0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b041a0_FUN_80b041a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor; its position is at `+0xA4`.
/// * `offset` - pointer to three `f32` values added to the position.
///
/// # Side effects
/// Writes a 60-byte matrix, three floats and calls the holder vtable `+0x14`.
///
/// # Safety
/// `owner` and `offset` must be readable; the matrix scratch is local.
///
/// # Confidence
/// high - the position offsets, matrix builder and holder calls are explicit.
pub unsafe fn snake_block_rebuild_model_matrix_at_offset_80b041a0(owner: usize, offset: usize) {
    let x = SnakeBlockSegment::at(owner).pos().x() + read_f32(offset);
    let y = SnakeBlockSegment::at(owner).pos().y() + read_f32(offset + 4);
    let z = SnakeBlockSegment::at(owner).pos().z() + read_f32(offset + 8);

    // The original keeps x/y/z in three consecutive locals and passes their
    // address to 0x80064AF0, then reads the same locals back for the matrix
    // builder. The Rust mirrors that by round-tripping through one buffer.
    let mut vector = GuestLocal::new([x.to_bits(), y.to_bits(), z.to_bits()]);
    call3(D_ACTOR_CHANGE_POS_ANGLE, vector.as_mut_ptr() as u32, 0, 1);
    let x = f32::from_bits(vector[0]);
    let y = f32::from_bits(vector[1]);
    let z = f32::from_bits(vector[2]);

    let mut matrix = GuestLocal::new([0u8; 60]);
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        matrix.as_mut_ptr() as u32,
    );
    call2(SCN_LEAF_SET_LOCAL_MTX, SnakeBlockSegment::at(owner).body_addr(), matrix.as_mut_ptr() as u32);

    let blend = ro_f32(F_1);
    let mut scale = GuestLocal::new([blend.to_bits(); 3]);
    call2(SCN_LEAF_SET_SCALE, SnakeBlockSegment::at(owner).body_addr(), scale.as_mut_ptr() as u32);
    call2(SCN_LEAF_CALC, SnakeBlockSegment::at(owner).body_addr(), 0);

    call1(vmethod(owner + 8, 0, 0x14), SnakeBlockSegment::at(owner).body_addr());
}

/// Writes the given position into the segment, latches the follow target if none is set, and
/// registers the background controller around the target with an 8-unit margin and three callbacks.
/// It then sets the segment's controller flag word to 4 and activates the controller.
///
/// # Original
/// - Ghidra: `FUN_80b04270` at `0x80B04270` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04270_FUN_80b04270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `target` - actor to follow; latched when `+0x1B0` is still zero.
/// * `position` - pointer to three words copied into `+0xA4..+0xAC`.
///
/// # Side effects
/// Writes `+0xA4..+0xAC`, `+0x1B0`, `+0x198` and registers a controller.
///
/// # Safety
/// The target and position pointer must be readable and the actor writable.
///
/// # Confidence
/// high - the register layout of the `0x8007FA40` call was checked against the
/// instruction stream, which shows exactly four float and eight integer
/// arguments (Ghidra prints three trailing dead words).
pub unsafe fn snake_block_init_follow_and_ctrl_80b04270(owner: usize, target: usize, position: usize) {
    let x = platform::read_u32(position);
    let y = platform::read_u32(position + 4);
    let z = platform::read_u32(position + 8);
    SnakeBlockSegment::at(owner).pos().set_x(f32::from_bits(x));
    SnakeBlockSegment::at(owner).pos().set_y(f32::from_bits(y));
    SnakeBlockSegment::at(owner).pos().set_z(f32::from_bits(z));

    if SnakeBlockSegment::at(owner).follow_target() == 0 {
        SnakeBlockSegment::at(owner).set_follow_target(target as u32);
    }

    let follow = SnakeBlockSegment::at(owner).follow_target() as usize;
    let follow_obj = SnakeBlockFollow::at(follow as usize);
    let dx = SnakeBlockSegment::at(owner).pos().x() - follow_obj.unk_ac();
    let dy = SnakeBlockSegment::at(owner).pos().y() - follow_obj.unk_b0();
    let margin = ro_f32(F_8);

    call12_f64x4(
        0x8007_FA40,
        (dx - margin) as f64,
        (margin + dy) as f64,
        (margin + dx) as f64,
        (dy - margin) as f64,
        SnakeBlockSegment::at(owner).ctrl_addr(),
        follow as u32,
        rel(0x80B0_4580),
        rel(0x80B0_4660),
        rel(0x80B0_4670),
        1,
        0,
        0,
    );

    SnakeBlockSegment::at(owner).set_follow_flags(4);
    call1(D_BG_CTR_ENTRY, SnakeBlockSegment::at(owner).ctrl_addr());
}

/// Updates the background controller's rectangle around the follow target with the same 8-unit
/// margin, sets bit 2 of the controller flag word, and calls a further controller routine.
///
/// # Original
/// - Ghidra: `FUN_80b04340` at `0x80B04340` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04340_FUN_80b04340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor with a latched follow target at `+0x1B0`.
///
/// # Side effects
/// Calls `0x8007FBF0` on `+0xC8`, sets bit 1 of `+0x198` and calls
/// `0x8007FDA0`.
///
/// # Safety
/// The follow target and the controller block must be valid.
///
/// # Confidence
/// high - the rectangle arithmetic, the bit set and the two calls are explicit.
pub unsafe fn snake_block_update_follow_ctrl_rect_80b04340(owner: usize) {
    let follow = SnakeBlockSegment::at(owner).follow_target() as usize;
    let follow_obj = SnakeBlockFollow::at(follow as usize);
    let dx = SnakeBlockSegment::at(owner).pos().x() - follow_obj.unk_ac();
    let dy = SnakeBlockSegment::at(owner).pos().y() - follow_obj.unk_b0();
    let margin = ro_f32(F_8);

    call6_f64x4(
        D_BG_CTR_SET_OFS,
        (dx - margin) as f64,
        (margin + dy) as f64,
        (margin + dx) as f64,
        (dy - margin) as f64,
        SnakeBlockSegment::at(owner).ctrl_addr(),
        0,
    );

    SnakeBlockSegment::at(owner).set_follow_flags(SnakeBlockSegment::at(owner).follow_flags() | 2);
    call1(D_BG_CTR_CALC, SnakeBlockSegment::at(owner).ctrl_addr());
}

/// Adds -0.1875 to the falling speed and clamps the result to a floor of -4.
///
/// # Original
/// - Ghidra: `FUN_80b043c0` at `0x80B043C0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b043c0_FUN_80b043c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor with vertical speed at `+0xB4`.
///
/// # Side effects
/// Two `f32` writes at `+0xB4`.
///
/// # Safety
/// `owner` must be writable.
///
/// # Confidence
/// high - the add and both clamp stores are explicit.
pub unsafe fn snake_block_fall_speed_clamp_80b043c0(owner: usize) {
    let minimum = ro_f32(F_NEG_4);
    let speed = SnakeBlockSegment::at(owner).vel().y() + ro_f32(F_NEG_0_1875);
    SnakeBlockSegment::at(owner).vel().set_y(speed);
    if speed < minimum {
        SnakeBlockSegment::at(owner).vel().set_y(minimum);
    }
}

/// Advances the segment one step along the byte rail. If the flag byte is set it releases the
/// background controller. On first use it fills the global direction table and sets a guard flag. A
/// zero rail entry means the rail has ended, so the falling speed is clamped and the segment coasts
/// by its velocity. Any other entry steps the position by the table entry for that direction, and
/// when the move from the committed point reaches 16 units it commits the point and advances the
/// rail index.
///
/// # Original
/// - Ghidra: `FUN_80b043f0` at `0x80B043F0` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b043f0_FUN_80b043f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail; `+0x1AC` is the current index.
///
/// # Side effects
/// Initialises the BSS direction table, may call `0x8007F950`, writes the
/// position, committed point, rail index and vertical speed.
///
/// # Safety
/// The rail payload and the actor must be readable/writable.
///
/// # Confidence
/// high - the table initialiser, the two rail branches and the distance test
/// are explicit.
pub unsafe fn snake_block_advance_rail_step_80b043f0(owner: usize, rail: usize) {
    if platform::read_u8(rel(0x80B7_8430)) == 0 {
        let zero = ro_u32(F_0);
        platform::write_u32(rel(0x80B7_8438), zero);
        platform::write_u32(rel(0x80B7_843C), zero);
        platform::write_u32(rel(0x80B7_8440), zero);
        platform::write_u32(rel(0x80B7_8444), platform::read_u32(rel(0x80B3_1A6C)));
        platform::write_u32(rel(0x80B7_8448), zero);
        platform::write_u32(rel(0x80B7_844C), platform::read_u32(rel(0x80B3_1A70)));
        platform::write_u32(rel(0x80B7_8450), platform::read_u32(rel(0x80B3_1A70)));
        platform::write_u32(rel(0x80B7_8454), zero);
        platform::write_u32(rel(0x80B7_8458), platform::read_u32(rel(0x80B3_1A6C)));
        platform::write_u32(rel(0x80B7_845C), zero);
        // The guard is written last, exactly as in the original.
        platform::write_u8(rel(0x80B7_8430), 1);
    }

    if SnakeBlockSegment::at(owner).settle() != 0 {
        call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(owner).ctrl_addr());
    }

    let index = SnakeBlockSegment::at(owner).rail_index() as usize;
    let direction = platform::read_u8(rail + index) as usize;
    if direction == 0 {
        snake_block_fall_speed_clamp_80b043c0(owner);
        SnakeBlockSegment::at(owner).pos().set_x(SnakeBlockSegment::at(owner).pos().x() + SnakeBlockSegment::at(owner).vel().x());
        SnakeBlockSegment::at(owner).pos().set_y(SnakeBlockSegment::at(owner).pos().y() + SnakeBlockSegment::at(owner).vel().y());
        SnakeBlockSegment::at(owner).pos().set_z(SnakeBlockSegment::at(owner).pos().z() + SnakeBlockSegment::at(owner).vel().z());
    } else {
        let x = SnakeBlockSegment::at(owner).pos().x() + read_f32(rel(0x80B7_8438) + direction * 8);
        let y = SnakeBlockSegment::at(owner).pos().y() + read_f32(rel(0x80B7_843C) + direction * 8);
        let dx = x - SnakeBlockSegment::at(owner).committed().x();
        SnakeBlockSegment::at(owner).pos().set_x(x);
        let dy = y - SnakeBlockSegment::at(owner).committed().y();
        SnakeBlockSegment::at(owner).pos().set_y(y);

        let distance = call1_f64_ret_f32(MATH_SQRT, (dx * dx + dy * dy) as f64);
        if ro_f32(F_16) as f64 <= distance as f64 {
            SnakeBlockSegment::at(owner).committed().set_x(SnakeBlockSegment::at(owner).pos().x());
            SnakeBlockSegment::at(owner).committed().set_y(SnakeBlockSegment::at(owner).pos().y());
            SnakeBlockSegment::at(owner).committed().set_z(SnakeBlockSegment::at(owner).pos().z());
            SnakeBlockSegment::at(owner).set_rail_index(SnakeBlockSegment::at(owner).rail_index() + 1);
        }
    }
}

/// Contact handler. When the other actor is a player (its player-type byte is 1, or is 2 and its
/// kind query returns a value other than 0xFF) and the controller is in the Wait state, it switches
/// to the Move state.
///
/// # Original
/// - Ghidra: `FUN_80b04580` at `0x80B04580` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04580_FUN_80b04580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `other` - the actor that touched it.
///
/// # Side effects
/// May call the `+0xD4` state switch on `owner`.
///
/// # Safety
/// Both actors and the controller/class vtables must be valid.
///
/// # Confidence
/// high - both player predicates and the single state comparison are explicit.
pub unsafe fn snake_block_contact_wait_to_move_80b04580(owner: usize, other: usize) {
    let other_act = DActor::at(other);
    let multi = DActorMultiState::at(owner);
    let mut is_player = false;
    if other_act.kind() == 1 {
        is_player = true;
    } else if other_act.kind() == 2 {
        let kind = call1(vmethod(other, 0x60, 0x6C), other as u32) as usize;
        if platform::read_u8(kind) != 0xFF {
            is_player = true;
        }
    }

    if is_player {
        if state_has_name(controller_state(multi.state_mgr_addr() as usize), rel(STATE_WAIT as usize)) != 0 {
            call2(
                vmethod(owner + DActor::OFFSET_VPTR, 0, 0xD4),
                owner as u32,
                rel(STATE_MOVE),
            );
        }
    }
}

/// Steps the position by the scaled table move for the current rail direction. Returns 1 if the new
/// position is at least 16 units from the committed point on either axis, else 0.
///
/// # Original
/// - Ghidra: `FUN_80b04680` at `0x80B04680` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04680_FUN_80b04680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail.
///
/// # Returns
/// `1` when either axis moved at least the threshold, `0` otherwise.
///
/// # Side effects
/// Writes the probed position at `+0xA4`/`+0xA8`; no calls.
///
/// # Safety
/// The actor and the rail payload must be readable.
///
/// # Confidence
/// high - the scale table, direction table and both distance tests are
/// explicit.
pub unsafe fn snake_block_step_scaled_pos_past_threshold_80b04680(owner: usize, rail: usize) -> u32 {
    let threshold = ro_f32(F_16);
    let index = SnakeBlockSegment::at(owner).rail_index() as usize;
    let direction = platform::read_u8(rail + index) as i8 as usize;
    let scale = read_f32(rel(F_0_5) + SnakeBlockHead::at(owner).scale_index() as usize * 4);

    let x = SnakeBlockSegment::at(owner).pos().x() + scale * read_f32(rel(0x80B7_8460usize).wrapping_add(direction.wrapping_mul(8)));
    let y = SnakeBlockSegment::at(owner).pos().y() + scale * read_f32(rel(0x80B7_8464usize).wrapping_add(direction.wrapping_mul(8)));
    SnakeBlockSegment::at(owner).pos().set_x(x);
    SnakeBlockSegment::at(owner).pos().set_y(y);

    if threshold <= (x - SnakeBlockSegment::at(owner).committed().x()).abs()
        || threshold <= (y - SnakeBlockSegment::at(owner).committed().y()).abs()
    {
        1
    } else {
        0
    }
}

/// Advances the committed point by 16 units along the current rail direction and copies it to the
/// position. It also copies the Z position into the committed Z, increments the rail index, and
/// returns 1 when the entry after the new index is zero (rail finished).
///
/// # Original
/// - Ghidra: `FUN_80b04740` at `0x80B04740` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04740_FUN_80b04740.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
/// * `rail` - pointer to the byte rail.
///
/// # Returns
/// `1` when the entry after the new index is zero (rail finished), else `0`.
///
/// # Side effects
/// Writes `+0xA4`, `+0xA8`, `+0xBC`, `+0xC0`, `+0xC4` and `+0x1AC`.
///
/// # Safety
/// The rail payload and the actor must be readable/writable.
///
/// # Confidence
/// high - the step arithmetic and the zero test are explicit.
pub unsafe fn snake_block_commit_next_rail_point_80b04740(owner: usize, rail: usize) -> u32 {
    let next_index = SnakeBlockSegment::at(owner).rail_index() + 1;
    let index = SnakeBlockSegment::at(owner).rail_index() as usize;
    let direction = platform::read_u8(rail + index) as i8 as usize;
    let step = ro_f32(F_16);

    let mut step_x = step * read_f32(rel(0x80B7_8460usize).wrapping_add(direction.wrapping_mul(8)));
    let mut step_y = step * read_f32(rel(0x80B7_8464usize).wrapping_add(direction.wrapping_mul(8)));

    SnakeBlockSegment::at(owner).committed().set_z(SnakeBlockSegment::at(owner).pos().z());
    step_x = SnakeBlockSegment::at(owner).committed().x() + step_x;
    step_y = SnakeBlockSegment::at(owner).committed().y() + step_y;
    SnakeBlockSegment::at(owner).set_rail_index(next_index);
    SnakeBlockSegment::at(owner).pos().set_x(step_x);
    SnakeBlockSegment::at(owner).pos().set_y(step_y);
    SnakeBlockSegment::at(owner).committed().set_x(step_x);
    SnakeBlockSegment::at(owner).committed().set_y(step_y);

    let next = platform::read_u8(rail + next_index as usize);
    (next == 0) as u32
}

/// Per-frame update. Runs the controller update slot, then four local helpers in order, and retires
/// the actor when the last helper reports true. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_80b04880` at `0x80B04880` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04880_FUN_80b04880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `owner` - rail actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs five update calls and may retire the actor.
///
/// # Safety
/// The controller and all four local helpers must accept this actor.
///
/// # Confidence
/// high - the call order and the retire test are explicit; the four helper
/// roles are unknown and keep their addresses.
pub unsafe fn da_en_snake_block_execute(owner: usize) -> u32 {
    let multi = DActorMultiState::at(owner);
    call1(
        vmethod(multi.state_mgr_addr() as usize, 0, 0x10),
        multi.state_mgr_addr(),
    );
    // unknown: local rail helpers, not translated in this pass.
    call1(rel(0x80B0_4C90), owner as u32);
    call1(rel(0x80B0_55D0), owner as u32);
    call1(rel(0x80B0_4E10), owner as u32);
    if call1(rel(0x80B0_5670), owner as u32) != 0 {
        call2(D_ACTOR_DELETE_ACTOR, owner as u32, 0);
    }
    1
}

/// Allocates and constructs one block actor. It runs the base actor constructor, sets the actor's
/// vtable, constructs its heap sub-object, builds the head pair and the trailing chain with their
/// element constructors, and clears the rail pointer, the word after it and the timer. It returns
/// the actor, or 0 if allocation failed.
///
/// # Original
/// - Ghidra: `FUN_80b03b40` at `0x80B03B40` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03b40_FUN_80b03b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 if the allocator failed.
///
/// # Side effects
/// Allocates heap memory, runs the base constructor, installs two containers
/// and clears three counters.
///
/// # Safety
/// The allocator and both element constructors must be callable.
///
/// # Confidence
/// high - the size, the vtable store, both container shapes and every cleared
/// field are literal.
pub unsafe fn da_en_snake_block_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x2B40) as usize;
    let snake_block = DaEnSnakeBlock::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, rel(VTABLE_80B66498));
        call1(D_HEAP_ALLOCATOR_CT, snake_block.render_heap_addr());
        call5(
            CONSTRUCT_ARRAY,
            snake_block.heads_addr(),
            rel(0x80B0_3BF0),
            rel(0x80B0_3E20),
            0x1BC,
            2,
        );
        call5(
            CONSTRUCT_ARRAY,
            snake_block.segments_addr(),
            rel(0x80B0_3CC0),
            rel(0x80B0_3D80),
            0x1B8,
            0x14,
        );
        snake_block.set_rail(0);
        snake_block.set_rail_len(0);
        snake_block.set_timer(0);
    }
    actor
}

/// Constructs one head-pair element in place. It sets the segment vtable, initializes its two
/// holder pairs, its animation holder and its embedded list, and finishes by setting the head
/// vtable.
///
/// # Original
/// - Ghidra: `FUN_80b03bf0` at `0x80B03BF0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03bf0_FUN_80b03bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: storage for one element; the caller owns it.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Writes the vtables and the cleared fields listed above and runs three
/// embedded constructors.
///
/// # Safety
/// `element` must point at `0x1BC` writable bytes.
///
/// # Confidence
/// high - every store and every embedded constructor is literal; the store
/// order (including the double write at `+0x48`) is preserved.
pub unsafe fn snake_block_construct_head_element_80b03bf0(element: usize) -> usize {
    SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66724));
    SnakeBlockSegment::at(element).set_model(0);
    call1(MDL_CT, SnakeBlockSegment::at(element).body_addr());
    SnakeBlockSegment::at(element).set_unk_4c(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_clr_addr() as usize, ANM_BASE_VTABLE as u32);
    SnakeBlockSegment::at(element).set_unk_50(0);
    call1(M_ALLOCATOR_CT, SnakeBlockSegment::at(element).unk_54_addr());
    SnakeBlockSegment::at(element).set_unk_70(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_clr_addr() as usize, DATA_80329518);
    SnakeBlockSegment::at(element).set_clip(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_texsrt_addr() as usize, ANM_BASE_VTABLE as u32);
    SnakeBlockSegment::at(element).set_unk_7c(0);
    SnakeBlockSegment::at(element).set_unk_80(0);
    call1(M_ALLOCATOR_CT, SnakeBlockSegment::at(element).unk_84_addr());
    SnakeBlockSegment::at(element).set_unk_a0(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_texsrt_addr() as usize, DATA_80329578);
    call1(D_BG_CTR_CT, SnakeBlockSegment::at(element).ctrl_addr());
    SnakeBlockSegment::at(element).set_follow_target(0);
    SnakeBlockSegment::at(element).set_unk_1b4(0);
    SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66718));
    element
}

/// Constructs one trailing element in place with the same field setup as the head-pair constructor,
/// keeping the trailing vtable.
///
/// # Original
/// - Ghidra: `FUN_80b03cc0` at `0x80B03CC0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03cc0_FUN_80b03cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: storage for one trailing element.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Same stores as [`snake_block_construct_head_element_80b03bf0`], minus the final vtable write.
///
/// # Safety
/// `element` must point at `0x1B8` writable bytes.
///
/// # Confidence
/// high - the body is the sibling with the final store removed, which is
/// exactly what the export shows.
pub unsafe fn snake_block_construct_trailing_element_80b03cc0(element: usize) -> usize {
    SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66724));
    SnakeBlockSegment::at(element).set_model(0);
    call1(MDL_CT, SnakeBlockSegment::at(element).body_addr());
    SnakeBlockSegment::at(element).set_unk_4c(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_clr_addr() as usize, ANM_BASE_VTABLE as u32);
    SnakeBlockSegment::at(element).set_unk_50(0);
    call1(M_ALLOCATOR_CT, SnakeBlockSegment::at(element).unk_54_addr());
    SnakeBlockSegment::at(element).set_unk_70(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_clr_addr() as usize, DATA_80329518);
    SnakeBlockSegment::at(element).set_clip(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_texsrt_addr() as usize, ANM_BASE_VTABLE as u32);
    SnakeBlockSegment::at(element).set_unk_7c(0);
    SnakeBlockSegment::at(element).set_unk_80(0);
    call1(M_ALLOCATOR_CT, SnakeBlockSegment::at(element).unk_84_addr());
    SnakeBlockSegment::at(element).set_unk_a0(0);
    platform::write_u32(SnakeBlockSegment::at(element).anim_texsrt_addr() as usize, DATA_80329578);
    call1(D_BG_CTR_CT, SnakeBlockSegment::at(element).ctrl_addr());
    SnakeBlockSegment::at(element).set_follow_target(0);
    SnakeBlockSegment::at(element).set_unk_1b4(0);
    element
}

/// Destroys one trailing element. It restores the trailing vtable, releases its animation holder
/// and holder pairs, and frees its storage when the mode is positive. It returns the element.
///
/// # Original
/// - Ghidra: `FUN_80b03d80` at `0x80B03D80` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03d80_FUN_80b03d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: element to destruct; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Four holder releases with `-1` as the clip id and an optional free.
///
/// # Safety
/// `element` must be null or a live element.
///
/// # Confidence
/// high - the vtable store, the four releases and the guarded free are
/// literal, and the release offsets match the constructors.
pub unsafe fn snake_block_destruct_trailing_element_80b03d80(element: usize, mode: i32) -> usize {
    if element != 0 {
        SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66724));
        call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        call2(D_BG_CTR_DT, SnakeBlockSegment::at(element).ctrl_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, SnakeBlockSegment::at(element).anim_texsrt_addr(), 0xFFFF_FFFF);
        call2(ANM_MAT_CLR_DT, SnakeBlockSegment::at(element).anim_clr_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, SnakeBlockSegment::at(element).body_addr(), 0xFFFF_FFFF);
        if mode > 0 {
            call1(DL, element as u32);
        }
    }
    element
}

/// Destroys one head-pair element. It sets the head vtable, releases the animation holder, switches
/// to the trailing vtable and releases it again, then releases the remaining holders and frees the
/// storage when the mode is positive.
///
/// # Original
/// - Ghidra: `FUN_80b03e20` at `0x80B03E20` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b03e20_FUN_80b03e20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `element`: head element to destruct; may be null.
/// - `mode`: positive values also free the storage.
///
/// # Returns
/// `element`, unchanged.
///
/// # Side effects
/// Two vtable stores (head, then base), the four holder releases and an
/// optional free.
///
/// # Safety
/// `element` must be null or a live head element.
///
/// # Confidence
/// high - the two vtable stores and the release sequence are literal; the
/// duplicate guard is documented rather than reproduced.
pub unsafe fn snake_block_destruct_element_80b03e20(element: usize, mode: i32) -> usize {
    if element != 0 {
        SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66718));
        call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        SnakeBlockSegment::at(element).set_vtable(rel(VTABLE_80B66724));
        call1(D_BG_CTR_RELEASE, SnakeBlockSegment::at(element).ctrl_addr());
        call2(D_BG_CTR_DT, SnakeBlockSegment::at(element).ctrl_addr(), 0xFFFF_FFFF);
        call2(ANM_TEX_SRT_DT, SnakeBlockSegment::at(element).anim_texsrt_addr(), 0xFFFF_FFFF);
        call2(ANM_MAT_CLR_DT, SnakeBlockSegment::at(element).anim_clr_addr(), 0xFFFF_FFFF);
        call2(MDL_DT, SnakeBlockSegment::at(element).body_addr(), 0xFFFF_FFFF);
        if mode > 0 {
            call1(DL, element as u32);
        }
    }
    element
}

// ---------------------------------------------------------------------------
// Segment-wide frame operations
// ---------------------------------------------------------------------------

/// Opens a render list on the actor's animation context with a global setting word, installs the
/// segment models, rebuilds the rail direction buffer, and closes the render list.
///
/// # Original
/// - Ghidra: `FUN_80b04a30` at `0x80B04A30` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04a30_FUN_80b04a30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Opens and commits a render list and re-binds every segment model.
///
/// # Safety
/// The actor and the actor sub-object must be valid.
///
/// # Confidence
/// medium - the call order and the six arguments are literal, but
/// `0x80B04E90` (the rail-buffer builder) is still untranslated, so it is
/// called by address.
pub unsafe fn snake_block_init_render_and_rail_80b04a30(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    call6(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        snake.render_heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
        0,
    );
    platform::in_frame(rel(0x80B0_4D00u32), || snake_block_run_helper_3ed0_on_all_segments_80b04d00(actor));
    // untranslated: 0x80B04E90 fills the rail direction buffer; kept by
    // address so the call order stays literal.
    call1(rel(0x80B0_4E90), actor as u32);
    call1(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT, snake.render_heap_addr());
}

/// Runs the per-segment release helper on the two head segments and on each counted trailing
/// segment.
///
/// # Original
/// - Ghidra: `FUN_80b04c90` at `0x80B04C90` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04c90_FUN_80b04c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Two holder releases on the two fixed segments and two per trailing segment.
///
/// # Safety
/// Every segment's holders must expose valid vtables.
///
/// # Confidence
/// high - the two fixed receivers, the loop bound and the `0x1B8` stride are
/// explicit.
pub unsafe fn snake_block_run_helper_40d0_on_all_segments_80b04c90(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    platform::in_frame(rel(0x80B0_40D0u32), || snake_block_call_vslot14_on_clr_and_srt_80b040d0(snake.heads_addr() as usize));
    platform::in_frame(rel(0x80B0_40D0u32), || snake_block_call_vslot14_on_clr_and_srt_80b040d0(snake.unk_6fc_addr() as usize));
    let count = snake.segment_count();
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        platform::in_frame(rel(0x80B0_40D0u32), || snake_block_call_vslot14_on_clr_and_srt_80b040d0(element));
        element += 0x1B8;
        index += 1;
    }
}

/// Loads the segment model onto the two head segments and onto each counted trailing segment, using
/// the actor's animation context.
///
/// # Original
/// - Ghidra: `FUN_80b04d00` at `0x80B04D00` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04d00_FUN_80b04d00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the animation context is at `+0x524`.
///
/// # Side effects
/// Loads the model on the two fixed segments and on every trailing segment.
///
/// # Safety
/// The resource manager, the animation context and every segment must be valid.
///
/// # Confidence
/// high - the three receivers, the loop bound and the `0x1B8` stride are
/// explicit.
pub unsafe fn snake_block_run_helper_3ed0_on_all_segments_80b04d00(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    platform::in_frame(rel(0x80B0_3ED0u32), || snake_block_bind_model_and_clips_80b03ed0(snake.heads_addr() as usize, snake.render_heap_addr() as usize));
    platform::in_frame(rel(0x80B0_3ED0u32), || snake_block_bind_model_and_clips_80b03ed0(snake.unk_6fc_addr() as usize, snake.render_heap_addr() as usize));
    let count = snake.segment_count();
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        platform::in_frame(rel(0x80B0_3ED0u32), || snake_block_bind_model_and_clips_80b03ed0(element, snake.render_heap_addr() as usize));
        element += 0x1B8;
        index += 1;
    }
}

/// Runs the per-segment reset helper on the two head segments and on each counted trailing segment.
///
/// # Original
/// - Ghidra: `FUN_80b04d80` at `0x80B04D80` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04d80_FUN_80b04d80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Three virtual calls per segment.
///
/// # Safety
/// Every segment's holders must expose valid vtables.
///
/// # Confidence
/// high - the receivers, the loop bound and the stride are explicit.
pub unsafe fn snake_block_run_helper_4060_on_all_segments_80b04d80(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    platform::in_frame(rel(0x80B0_4060u32), || snake_block_call_vslot10_on_model_and_anims_80b04060(snake.heads_addr() as usize));
    platform::in_frame(rel(0x80B0_4060u32), || snake_block_call_vslot10_on_model_and_anims_80b04060(snake.unk_6fc_addr() as usize));
    let count = snake.segment_count();
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        platform::in_frame(rel(0x80B0_4060u32), || snake_block_call_vslot10_on_model_and_anims_80b04060(element));
        element += 0x1B8;
        index += 1;
    }
}

/// Stores in the actor's variant field the word selected from a table by the top bits of the
/// actor's parameter word.
///
/// # Original
/// - Ghidra: `FUN_80b04df0` at `0x80B04DF0` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04df0_FUN_80b04df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the spawn word is at `+4`.
///
/// # Side effects
/// One word write at `+0x2B28`.
///
/// # Safety
/// The table at `0x80B66480` must hold four readable words.
///
/// # Confidence
/// high - the index mask and the table address are literal; the word's meaning
/// (a state descriptor pointer) is inferred from its use as a vtable receiver.
pub unsafe fn snake_block_set_param_obj_from_table_80b04df0(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    let fbase = FBase::at(actor);
    let index = ((fbase.params() >> 0x1A) & 0x3C) as usize;
    snake.set_param_obj(platform::read_u32(rel(DATA_80B66480) + index));
}

/// Runs the per-segment release helper on the two head segments and on each counted trailing
/// segment. It also sets the low flag bit of the second head segment's flag word.
///
/// # Original
/// - Ghidra: `FUN_80b04e10` at `0x80B04E10` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04e10_FUN_80b04e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the flag word of the second segment is at
///   `+0x894` (`+0x6FC + 0x198`).
///
/// # Side effects
/// Sets bit 0 of the second segment's flag word and runs the follow-controller
/// release on every segment.
///
/// # Safety
/// Every segment's `+0x1B0` follow target must be readable.
///
/// # Confidence
/// high - the two fixed receivers, the flag store and the loop are literal;
/// the flag/offset identity (`0x894 = 0x6FC + 0x198`) is arithmetic.
pub unsafe fn snake_block_run_helper_4340_and_set_tail_flag_80b04e10(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    platform::in_frame(rel(0x80B0_4340u32), || snake_block_update_follow_ctrl_rect_80b04340(snake.heads_addr() as usize));
    platform::in_frame(rel(0x80B0_4340u32), || snake_block_update_follow_ctrl_rect_80b04340(snake.unk_6fc_addr() as usize));
    snake.set_tail_follow_flags(snake.tail_follow_flags() | 1);
    let count = snake.segment_count();
    let mut element = snake.segments_addr() as usize;
    let mut index = 0;
    while index < count {
        platform::in_frame(rel(0x80B0_4340u32), || snake_block_update_follow_ctrl_rect_80b04340(element));
        element += 0x1B8;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// Position and timing helpers
// ---------------------------------------------------------------------------

/// Shifts the recorded positions one step down the trailing chain. Working from the last trailing
/// segment toward the first, each segment takes the x and y of the segment before it and gets the
/// constant z. The first trailing segment then takes the head's x and y, with the constant z.
///
/// # Original
/// - Ghidra: `FUN_80b054d0` at `0x80B054D0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b054d0_FUN_80b054d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor; the live trailing count is at `+0x2B18`.
///
/// # Side effects
/// Writes `+0xA4`/`+0xA8`/`+0xAC` of every trailing segment from index `1` up,
/// plus `+0x95C`/`+0x960`/`+0x964` of segment `0`.
///
/// # Safety
/// The trailing array must hold `count` elements of `0x1B8` bytes.
///
/// # Confidence
/// high - both pointer walks, the `0x1B8` stride and the three tail stores are
/// literal; the descending index form is the same order the two pointers use.
pub unsafe fn snake_block_shift_trail_positions_80b054d0(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    let count = snake.segment_count();
    // z of the whole chain, in `0x80B31A9C` (the export re-reads the same word
    // for the tail; one read is enough).
    let z = ro_u32(F_1500);

    let mut index = count - 1;
    while 0 < index {
        let source = actor + (index as usize - 1) * 0x1B8 + 0x8B8;
        let target = actor + index as usize * 0x1B8 + 0x8B8;
        SnakeBlockSegment::at(target).pos().set_x(SnakeBlockSegment::at(source).pos().x());
        SnakeBlockSegment::at(target).pos().set_y(SnakeBlockSegment::at(source).pos().y());
        SnakeBlockSegment::at(target).pos().set_z(f32::from_bits(z));
        index -= 1;
    }

    // Head position into trailing segment 0 (`0x8B8 + 0xA4 = 0x95C`).
    platform::write_u32(actor + DaEnSnakeBlock::OFFSET_SEGMENTS + 164, snake.head_pos().x().to_bits());
    platform::write_u32(actor + DaEnSnakeBlock::OFFSET_SEGMENTS + 168, snake.head_pos().y().to_bits());
    platform::write_u32(actor + DaEnSnakeBlock::OFFSET_SEGMENTS + 172, z);
}

/// Copies the head's x and y into the actor's position triple and sets its z to the constant.
///
/// # Original
/// - Ghidra: `FUN_80b055d0` at `0x80B055D0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b055d0_FUN_80b055d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// `actor` must be writable and `+0x5E4` readable.
///
/// # Confidence
/// high - three word copies and the constant `z` are the whole body.
pub unsafe fn snake_block_copy_head_pos_to_body_80b055d0(actor: usize) {
    let snake = DaEnSnakeBlock::at(actor);
    let body = DBaseActor::at(actor);
    let z = ro_u32(F_1500);
    body.pos().set_x(snake.head_pos().x());
    body.pos().set_y(snake.head_pos().y());
    body.pos().set_z(f32::from_bits(z));
}

/// Returns true when the actor's stored bound lies below the span of two bounds in the global frame
/// record, less a 16-unit margin. It only tests and writes nothing.
///
/// # Original
/// - Ghidra: `FUN_80b05620` at `0x80B05620` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05620_FUN_80b05620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Returns
/// `true` while the actor is below the floor.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80429E00` must hold a valid frame pointer.
///
/// # Confidence
/// high - the pointer indirection, both frame fields and the threshold are
/// explicit.
pub unsafe fn snake_block_is_tail_below_frame_bound_80b05620(actor: usize) -> bool {
    let snake = DaEnSnakeBlock::at(actor);
    let frame = platform::read_u32(0x8042_9E00) as usize;
    let frame_obj = SnakeBlockFrame::at(frame as usize);
    snake.tail_pos().y()
        < (frame_obj.unk_3c() - frame_obj.unk_44()) - ro_f32(F_16)
}

/// Returns false while the controller is in the Wait state. Otherwise it returns true once the
/// actor's Z position has reached 512 plus the sum of two values in the frame record.
///
/// # Original
/// - Ghidra: `FUN_80b05670` at `0x80B05670` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b05670_FUN_80b05670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the rail actor.
///
/// # Returns
/// `true` when the state changed and the timer has run out.
///
/// # Side effects
/// One controller accessor and one name comparison; nothing is written.
///
/// # Safety
/// The controller at `+0x394` and the frame pointer at `0x80429E00` must be
/// valid.
///
/// # Confidence
/// medium - the name comparison and the two frame fields are literal, but the
/// `+0x394` controller and the `0x80B78498` state name are identified from the
/// sibling callbacks in this module rather than from a symbol.
pub unsafe fn snake_block_is_past_frame_x_unless_wait_80b05670(actor: usize) -> bool {
    let multi = DActorMultiState::at(actor);
    let body = DBaseActor::at(actor);
    if state_has_name(controller_state(multi.state_mgr_addr() as usize), rel(STATE_WAIT as usize)) != 0 {
        return false;
    }

    let frame = platform::read_u32(0x8042_9E00) as usize;
    let frame_obj = SnakeBlockFrame::at(frame as usize);
    // observed 0x80B056E4/0x80B056E8: `fadds f2,f3,f2` (0x38 + 0x40) first, then
    // `fadds f0,f0,f2` (const + that).
    ro_f32(F_512)
        + (frame_obj.unk_38() + frame_obj.unk_40())
        <= body.pos().x()
}

/// Tears down the given object if it is non-null, frees its storage when the mode is positive, and
/// returns the object pointer.
///
/// # Original
/// - Ghidra: `FUN_80b068d0` at `0x80B068D0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b068d0_FUN_80b068d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this` - object to tear down; may be null.
/// - `mode` - when positive, the object is also released to the heap.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base teardown `0x8015F800(this, 0)` and, for a positive `mode`, the
/// heap release `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a live object or null, and both callees must be callable.
///
/// # Confidence
/// high - the guard, the two calls and the returned pointer are literal.
pub unsafe fn s_f_state_virtual_id_da_en_snake_block_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Forwards a call through the interface descriptor embedded in the first object. The second object
/// is the receiver and first argument, and the first object is the last argument.
///
/// # Original
/// - Ghidra: `FUN_80b069f0` at `0x80B069F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b069f0_FUN_80b069f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_snake_block_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Same forwarder as s_f_state_id_da_en_snake_block_execute_state, through a second descriptor embedded in the first object.
///
/// # Original
/// - Ghidra: `FUN_80b06a20` at `0x80B06A20` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b06a20_FUN_80b06a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_snake_block_execute_state`]; only the address differs.
pub unsafe fn s_f_state_id_da_en_snake_block_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// --- 130b.8 `0x80B04A90` chain-segment initialiser --------------------------

/// Lays out the chain. The head segment is placed first, then the body segments along negative X at
/// a 16-unit pitch with Z 1500, then the tail segment. The start point comes from a 16-byte entry
/// of the stage section, and the body count is the segment count. It then stores the segment count
/// plus one as the tail index, sets a flag to 1, and stores a variant byte taken from the seed
/// word.
///
/// # Original
/// - Ghidra: `FUN_80b04a90` at `0x80B04A90` (512 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04a90_FUN_80b04a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain actor; `+4` stage descriptor, `+0x2B18` segment count,
///   `+0x540`/`+0x8B8`/`+0x6FC` segment objects.
///
/// # Side effects
/// Places every segment, then writes `+0x6EC`, `+0x6F8`, `+0x8A8` and `+0x8B4`.
///
/// # Safety
/// `this`, the stage section record and the area block must be live.
///
/// # Confidence
/// medium - every offset, stride and float is literal; the area-null guard is
/// kept but the port returns instead of reproducing the original's read through
/// address `0x3C` (the guard is dead in practice).
pub unsafe fn snake_block_layout_chain_segments_80b04a90(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    let fbase = FBase::at(this);
    let word = fbase.params();
    let section = call1(D_RAIL_GET_RAIL_INFO_P, (word >> 4) & 0xF) as usize;
    let section_obj = SnakeBlockSection::at(section as usize);

    let mut area = platform::read_u32(DAT_80429E98) as usize
        + platform::read_u8(
            (platform::read_u32(DAT_8042A1C8) as usize).wrapping_add(0x120E),
        ) as usize
            * 0x3B0;
    if SnakeBlockArea::at(area as usize).unk_2c() == 0 {
        // observed 0x80B04B00/0x80B04B08: the record is cleared to null and the
        // stream then still reads its `+0x3C` word, i.e. `*(u32 *)0x3C`.
        area = 0;
    }

    let segments = section_obj.unk_2() as usize;
    let table = SnakeBlockArea::at(area as usize).unk_3c() as usize
        + segments * 0x10
        + ((word >> 8) & 0xFF0) as usize;
    let a = read_i16(table);
    let b = read_i16(table + 2);

    let count = snake.segment_count() as i32;
    // observed: the raw `mode = (word >> 20) & 1` in r6 is overwritten by the
    // callee before `0x8007FA40`, so `0x80B04270` takes only three arguments.
    let mut x = ro_f32(F_8)
        + (a as f32 + ro_f32(F_16) * count as f32);
    let y = -(b as f32) - ro_f32(F_8);

    let mut position = GuestLocal::new([0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, x);
    write_f32(base + 4, y);
    write_f32(base + 8, ro_f32(F_1516));
    platform::in_frame(rel(0x80B0_4270u32), || snake_block_init_follow_and_ctrl_80b04270(snake.heads_addr() as usize, this, base));

    for i in 0..count {
        write_f32(base, x);
        write_f32(base + 8, ro_f32(F_1500));
        platform::in_frame(rel(0x80B0_4270u32), || snake_block_init_follow_and_ctrl_80b04270(snake.segments_addr() as usize + i as usize * 0x1B8, this, base));
        x -= ro_f32(F_16);
    }

    write_f32(base, x);
    write_f32(base + 8, ro_f32(F_1516));
    platform::in_frame(rel(0x80B0_4270u32), || snake_block_init_follow_and_ctrl_80b04270(snake.unk_6fc_addr() as usize, this, base));

    snake.set_unk_6ec((count + 1) as u32);
    snake.set_unk_8a8(1);
    let variant = (word >> 8) & 3;
    snake.set_unk_6f8(variant);
    snake.set_unk_8b4(variant);
}

/// Builds the chain's step-direction string. It sums the absolute steps over a run of stage points
/// to get the total, allocates total plus two bytes, and fills it with direction codes: a pair for
/// the shorter axis, then single bytes for the excess on the longer axis. Both ends of the buffer
/// are zeroed.
///
/// # Original
/// - Ghidra: `FUN_80b04e90` at `0x80B04E90` (1592 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b04e90_FUN_80b04e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the stage object; `+4` the packed section/start/offset word,
///   `+0x2B1C` the allocated buffer and `+0x2B20` the step count.
///
/// # Side effects
/// Writes `+0x2B20`, allocates through `0x802B9250` into `+0x2B1C` and fills
/// that buffer. When the section's `+0x2C` word is zero the code clears its
/// section pointer and then still reads `0x3C`, i.e. it dereferences the null
/// record; the port reproduces that address computation.
///
/// # Safety
/// The object's `+4` word must describe a section that has the point table the
/// nibble selects; the allocator must be callable.
///
/// # Confidence
/// high - all 398 instructions decode; every offset, mask and direction byte is
/// literal, there is no float and no indirect call, and the two emission arms
/// are the export's two `min`/excess cases.
pub unsafe fn snake_block_build_rail_direction_buffer_80b04e90(this: usize) {
    let snake = DaEnSnakeBlock::at(this);
    let fbase = FBase::at(this);
    // observed: `lwz r0,4(r3)` / `rlwinm r3,r0,28,28,31` / `bl 0x800D90C0`.
    let param = fbase.params();
    let entry = call1(D_RAIL_GET_RAIL_INFO_P, (param >> 4) & 0xF) as usize;

    // observed: `lwz r4,-0x5E38(r4=0x80430000)` (0x8042A1C8) / `lbz r0,0x120E(r4)`
    // / `mulli r0,r0,0x3B0` / `lwz r5,-0x6168(r5)` (0x80429E98) / `add`.
    let section_index = platform::read_u8(platform::read_u32(PTR_8042A1C8) as usize + 0x120E);
    let mut section = platform::read_u32(PTR_80429E98) as usize + section_index as usize * 0x3B0;
    // observed: `lwz r0,0x2C(r4)` / `cmpwi` / `beq` -> `li r4,0`.
    if SnakeBlockSection::at(section as usize).unk_2c() == 0 {
        section = 0;
    }

    // observed: `lhz r0,2(r3)` (point base selector), `lwz r6,4(r30)` /
    // `rlwinm r4,r6,24,20,27` (offset), `lwz r5,0x3C(r4)` (point table),
    // `lhz r3,4(r3)` (point count).
    let count = platform::read_u16(entry + 4) as i32;
    let points = (((param >> 8) & 0xFF0) as usize)
        + SnakeBlockSection::at(section as usize).unk_3c() as usize
        + platform::read_u16(entry + 2) as usize * 0x10;
    let start = ((param >> 12) & 0xFF) as i32;

    // observed: the first pass walks from `start` to `count - 1`, one 16-byte
    // point per iteration, and uses `lha`/`srawi 4` for both components.
    let mut total = 0i32;
    let mut point = points;
    for _ in start..(count - 1) {
        let dx = ((AgRailPoint::at(point as usize).unk_10() as i32) >> 4)
            - ((read_i16(point) as i32) >> 4);
        let dy = ((AgRailPoint::at(point as usize).unk_12() as i32) >> 4)
            - ((AgRailPoint::at(point as usize).unk_2() as i32) >> 4);
        // observed: two `bl 0x802DE514` calls, results added as `s16`.
        let ax = call1(ABS, dx as u32) as u16 as i16 as i32;
        let ay = call1(ABS, dy as u32) as u16 as i16 as i32;
        total = total
            .wrapping_add(ax)
            .wrapping_add(ay);
        point += 0x10;
    }
    snake.set_rail_len(total as u32);
    // observed: `addi r3,r16,2` / `bl 0x802B9250` / `stw r3,0x2B1C(r30)`.
    let buffer = call1(NWA, total.wrapping_add(2) as u32) as usize;
    snake.set_rail(buffer as u32);

    // observed: `li r8,1` (out offset) then the same run again; the doubled
    // stores of the export are the compiler's unrolled fill of the two
    // direction bytes per step.
    let mut out = 1usize;
    let mut point = points;
    for _ in start..(count - 1) {
        // observed: `lha`/`srawi 4`/`subf` then the `(short)` truncation.
        let dx = (((AgRailPoint::at(point as usize).unk_10() as i32) >> 4)
            - ((read_i16(point) as i32) >> 4)) as i16;
        let dy = (((AgRailPoint::at(point as usize).unk_12() as i32) >> 4)
            - ((AgRailPoint::at(point as usize).unk_2() as i32) >> 4)) as i16;
        let ax = call1(ABS, dx as i32 as u32) as u16 as i16 as i32;
        let ay = call1(ABS, dy as i32 as u32) as u16 as i16 as i32;
        // observed: three-way sign selects into the hdir/vdir bytes.
        let hdir = if dx < 0 {
            3u8
        } else if dx > 0 {
            4u8
        } else {
            0u8
        };
        let vdir = if dy < 0 {
            1u8
        } else if dy > 0 {
            2u8
        } else {
            0u8
        };
        // observed: `if (ay < ax)` selects the pair-then-hdir arm; the other
        // arm emits pair-then-vdir.
        if ay < ax {
            for _ in 0..ay {
                platform::write_u8(buffer + out, hdir);
                platform::write_u8(buffer + out + 1, vdir);
                out += 2;
            }
            let mut excess = ax - ay;
            while excess > 0 {
                platform::write_u8(buffer + out, hdir);
                out += 1;
                excess -= 1;
            }
        } else {
            for _ in 0..ax {
                platform::write_u8(buffer + out, hdir);
                platform::write_u8(buffer + out + 1, vdir);
                out += 2;
            }
            let mut excess = ay - ax;
            while excess > 0 {
                platform::write_u8(buffer + out, vdir);
                out += 1;
                excess -= 1;
            }
        }
        point += 0x10;
    }

    // observed: `**(0x2B1C) = 0` and `*(0x2B1C + total + 1) = 0`.
    platform::write_u8(buffer, 0);
    platform::write_u8(buffer + (total as usize) + 1, 0);
}
