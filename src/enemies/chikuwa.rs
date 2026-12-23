//! `daEnChikuwa_c`: 13 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{ChikuwaPoint, DActor, DBaseActor, DaEnChikuwa};

/// daEnChikuwa_c::StateID_Wait (states.txt).
const STATE_CHIKUWA_WAIT: usize = 0x80B7_0110;
/// daEnChikuwa_c::StateID_DownMove (states.txt).
const STATE_CHIKUWA_DOWNMOVE: usize = 0x80B7_0150;
/// daEnChikuwa_c::StateID_ZoomUp (states.txt).
const STATE_CHIKUWA_ZOOMUP: usize = 0x80B7_0190;
/// Module data at `0x80B2_BF3C`.
const FLOAT_80B2BF3C: usize = 0x80B2_BF3C;
/// Module data at `0x80B2_BF28`.
const FLOAT_80B2BF28: usize = 0x80B2_BF28;
/// Module data at `0x80B2_BF20`.
const FLOAT_80B2BF20: usize = 0x80B2_BF20;
/// Module data at `0x80B2_BF40`.
const FLOAT_80B2BF40: usize = 0x80B2_BF40;
/// Module data at `0x80B2_BF1C`.
const FLOAT_80B2BF1C: usize = 0x80B2_BF1C;
/// Module data at `0x80B2_BF18`.
const FLOAT_80B2BF18: usize = 0x80B2_BF18;
/// Module data at `0x80B2_BF24`.
const FLOAT_80B2BF24: usize = 0x80B2_BF24;
/// Module data at `0x80B2_BF0C`.
const FLOAT_80B2BF0C: usize = 0x80B2_BF0C;
/// Module data at `0x80B2_BF10`.
const FLOAT_80B2BF10: usize = 0x80B2_BF10;
/// Module data at `0x80B2_BF14`.
const FLOAT_80B2BF14: usize = 0x80B2_BF14;
/// Module data at `0x80B2_BF2C`.
const FLOAT_80B2BF2C: usize = 0x80B2_BF2C;
/// Module data at `0x80B2_BF08`.
const FLOAT_80B2BF08: usize = 0x80B2_BF08;
/// Module data at `0x80B3_D168`.
const STR_80B3D168: usize = 0x80B3_D168;
/// Module data at `0x80B3_D14C`.
const STR_80B3D14C: usize = 0x80B3_D14C;
/// Module data at `0x80B2_BF38`.
const HALF_80B2BF38: usize = 0x80B2_BF38;


/// Main per-frame handler of the door: ticks the machine, the `+0x6AC`
/// countdown and the `+0x6B2` phase selector.
///
/// # Original
/// - Ghidra: `FUN_80a327c0` at `0x80A327C0` (240 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a327c0_FUN_80a327c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; countdown `+0x6AC`, phase `+0x6B2`, speed `+0x114`.
///
/// # Side effects
/// Runs [`chikuwa_countdown_then_change_bg_unit_and_delete_80a324e0`], the two base updates, the countdown, the palette flip
/// and either the low-health speed or the `0x80B70150` dispatch.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - every branch, constant and call is literal; the two empty argument
/// lists of the export are the original `r3` receiver.
pub unsafe fn da_en_chikuwa_execute_state_wait(this: usize) {
    let chikuwa = DaEnChikuwa::at(this);
    platform::in_frame(crate::platform::rel(0x80A3_24E0u32), || chikuwa_countdown_then_change_bg_unit_and_delete_80a324e0(this));
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    if chikuwa.countdown() != 0 {
        chikuwa.set_countdown(chikuwa.countdown() - 1);
    }
    if chikuwa.countdown() < 2 {
        if chikuwa.countdown() == 1 {
            chikuwa.set_palette_value(0);
            chikuwa.set_palette_index(0);
        }
    } else {
        chikuwa_toggle_palette_index_on_frame_bit_2_80a32750(this);
    }

    if chikuwa.phase() < 0x50 {
        if chikuwa.phase() == 0x40 {
            crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(FLOAT_80B2BF3C))));
        }
        if crate::game::layouts::DBaseActor::at(this as usize).gravity() == read_f32(crate::platform::rel(FLOAT_80B2BF28)) {
            if platform::read_u32(DAT_8042A200) & 2 != 0 {
                chikuwa.set_palette_index(chikuwa.palette_index() ^ 1);
            }
        } else {
            chikuwa.set_palette_index(0);
            let dispatch = vmethod(this, VPTR, 0xD4);
            call2(dispatch, this as u32, crate::platform::rel(STATE_CHIKUWA_DOWNMOVE) as u32);
        }
    }
}

/// Landing handler: runs the ground step and, on contact flag 2, resets the
/// height to `+0x69C` and dispatches `0x80B70190`.
///
/// # Original
/// - Ghidra: `FUN_80a328d0` at `0x80A328D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a328d0_FUN_80a328d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Side effects
/// Two base updates, the `1.0` ground step `0x80097170`, and on contact the
/// `+0x5B4` record reset, a `0.0` blend, four `0.0` words, the `+0x69C` height
/// restore and the state dispatch.
///
/// # Safety
/// `this` and its collision record must be live.
///
/// # Confidence
/// high - the contact query, the five stores and the dispatch are literal; the
/// `0x80097170` call takes `1.0` as its double argument.
pub unsafe fn da_en_chikuwa_execute_state_down_move(this: usize) {
    let body = DBaseActor::at(this);
    let chikuwa = DaEnChikuwa::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    call3_f64(
        DO_STUFF_AND_MARK_DEAD,
        read_f32(crate::platform::rel(FLOAT_80B2BF20)) as f64,
        this as u32,
        body.pos().addr,
    );
    if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 2) != 0 {
        call1(D_BG_CTR_RELEASE, chikuwa.collision_addr());
        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            read_f32(crate::platform::rel(FLOAT_80B2BF28)) as f64,
            chikuwa.prop_holder_addr(),
            0,
        );
        let zero = read_f32(crate::platform::rel(FLOAT_80B2BF28)).to_bits();
        chikuwa.set_timer(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(chikuwa.spawn_y());
        let dispatch = vmethod(this, VPTR, 0xD4);
        call2(dispatch, this as u32, crate::platform::rel(STATE_CHIKUWA_ZOOMUP) as u32);
    }
}

/// Advances the `+0x6B8` timer; on reaching `1.0` it emits the landing effect,
/// re-arms the target and mirrors the timer into the three speed words.
///
/// # Original
/// - Ghidra: `FUN_80a329b0` at `0x80A329B0` (200 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a329b0_FUN_80a329b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; timer `+0x6B8`, spawn X/Y `+0x698`/`+0x69C`.
///
/// # Side effects
/// Adds `0.05` to the timer, clamps it at `1.0`, calls `0x80077860`,
/// `0x80A326F0` and `0x80162510`, then copies the timer into `+0xDC..+0xE4`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// high - the step, the comparison, the two fixed-point conversions and the
/// three mirrored stores are literal.
pub unsafe fn da_en_chikuwa_execute_state_zoom_up(this: usize) {
    let chikuwa = DaEnChikuwa::at(this);
    let one = read_f32(crate::platform::rel(FLOAT_80B2BF20));
    let timer = chikuwa.timer() + read_f32(crate::platform::rel(FLOAT_80B2BF40));
    chikuwa.set_timer(timer);
    if one <= timer {
        let y = read_f32(crate::platform::rel(FLOAT_80B2BF1C)) + chikuwa.spawn_y();
        chikuwa.set_timer(one);
        let stage = platform::read_u32(DAT_80429DD0);
        let x = chikuwa.spawn_x() - read_f32(crate::platform::rel(FLOAT_80B2BF18));
        call5(
            D_BG_BG_UNIT_CHANGE,
            stage,
            (x as i32 as u32) & 0xFFFF,
            ((-y) as i32 as u32) & 0xFFFF,
            0,
            7,
        );
        platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || chikuwa_set_cached_object_draw_flag_80a326f0(this, 1));
        call1(F_BASE_DELETE_REQUEST, this as u32);
    }
    let value = chikuwa.timer().to_bits();
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(f32::from_bits(value));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(f32::from_bits(value));
}


/// Deleting destructor of the `ankou` actor.
///
/// # Original
/// - Ghidra: `FUN_80a32d90` at `0x80A32D90` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32d90_FUN_80a32d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `object`: the actor being destroyed; may be null.
/// - `mode`: positive values also release the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Safety
/// `object` must be null or a fully constructed `0x6E0`-byte actor.
///
/// # Confidence
/// high - the null test, the two calls and the constant return are literal;
/// only the class name is inferred from the adjacent constructor.
pub unsafe fn chikuwa_release_state_object_80a32d90(object: usize, mode: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if mode > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Argument-swapping forwarder of the `ankou` destructor.
///
/// # Original
/// - Ghidra: `FUN_80a32eb0` at `0x80A32EB0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32eb0_FUN_80a32eb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the reshuffle is literal; the target's role is not established.
pub unsafe fn s_f_state_id_da_en_chikuwa_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the forwarder above.
///
/// # Original
/// - Ghidra: `FUN_80a32ee0` at `0x80A32EE0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32ee0_FUN_80a32ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`s_f_state_id_da_en_chikuwa_execute_state`].
pub unsafe fn s_f_state_id_da_en_chikuwa_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Spawn initialiser: centres the actor, installs the `0x8007FB10` probe record
/// and dispatches the first state.
///
/// # Original
/// - Ghidra: `FUN_80a31f80` at `0x80A31F80` (436 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a31f80_FUN_80a31f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs the `obj_chikuwa_block` builder, offsets and mirrors the position into
/// `+0xAC`/`+0xB8`/`+0x698`, clears the four `+0x6BC` colour bytes to `0xFF`,
/// installs the three-argument collision record at `+0x5B4`, seeds the
/// `+0x318`/`+0x320` geometry and the `+0xE8` speed words, searches a
/// class-`0x18E` actor at the spawn point and dispatches `0x80B70110`.
///
/// # Safety
/// `this` and the stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - every store and call is literal; the seven-word collision record
/// is reconstructed field by field from the stack slots, and the first word of
/// the `0x80B2BF2C` block (`-2.0`) is reused as a float.
pub unsafe fn chikuwa_init_spawn_and_collision_80a31f80(this: usize) -> u32 {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let chikuwa = DaEnChikuwa::at(this);
    platform::in_frame(crate::platform::rel(0x80A3_2320u32), || chikuwa_bind_block_prop_model_80a32320(this));

    let one = read_f32(crate::platform::rel(FLOAT_80B2BF20));
    let half_extent = read_f32(crate::platform::rel(FLOAT_80B2BF1C));
    let small = read_f32(crate::platform::rel(FLOAT_80B2BF18));
    let x = body.pos().x() + small;
    let y = body.pos().y() - half_extent;
    chikuwa.set_found_handle(0);
    body.pos().set_x(x);
    body.pos().set_y(y);
    body.prev_pos().set_x(x);
    body.prev_pos().set_y(y);
    body.prev_pos().set_z(body.pos().z());
    chikuwa.set_spawn_x(x);
    chikuwa.set_spawn_y(y);
    chikuwa.set_spawn_z(body.pos().z());

    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);

    // observed: the export keeps `local_20` (16.0) but never reads it again.
    let mut record = crate::platform::GuestLocal::new( [
        read_f32(crate::platform::rel(FLOAT_80B2BF24)).to_bits(),
        read_f32(crate::platform::rel(FLOAT_80B2BF1C)).to_bits(),
        read_f32(crate::platform::rel(FLOAT_80B2BF18)).to_bits(),
        read_f32(crate::platform::rel(FLOAT_80B2BF18)).to_bits(),
        crate::platform::rel(0x80A3_2470usize) as u32,
        0,
        0,
    ]);
    let mut favour = crate::platform::GuestLocal::new( [one.to_bits(); 3]);
    call6(
        D_BG_CTR_SET,
        chikuwa.collision_addr(),
        this as u32,
        record.as_mut_ptr() as u32,
        3,
        act.layer() as u32,
        favour.as_mut_ptr() as u32,
    );
    chikuwa.set_unk_684(0xC000_0000);
    call1(D_BG_CTR_ENTRY, chikuwa.collision_addr());

    let zero = read_f32(crate::platform::rel(FLOAT_80B2BF28));
    let eight = read_f32(crate::platform::rel(FLOAT_80B2BF0C));
    let sixteen = read_f32(crate::platform::rel(FLOAT_80B2BF10));
    let sixteen_b = read_f32(crate::platform::rel(FLOAT_80B2BF14));
    let minus_two = read_f32(crate::platform::rel(FLOAT_80B2BF2C));

    chikuwa.set_colour_0(0xFF);
    chikuwa.set_colour_1(0xFF);
    chikuwa.set_colour_2(0xFF);
    chikuwa.set_colour_3(0xFF);

    body.speed().set_x(zero);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    body.speed_target().set_x(zero);
    body.speed_target().set_y(minus_two);
    body.speed_target().set_z(zero);
    body.set_gravity(zero);
    chikuwa.set_guard(4);

    act.visible_offset().set_x(read_f32(crate::platform::rel(FLOAT_80B2BF08)));
    act.visible_offset().set_y(eight);
    act.visible_size().set_x(sixteen);
    act.visible_size().set_y(sixteen_b);

    let mut point = crate::platform::GuestLocal::new( [
        chikuwa.spawn_x() - eight,
        half_extent + chikuwa.spawn_y(),
    ]);
    if platform::in_frame(crate::platform::rel(0x80A3_2660u32), || chikuwa_find_actor_18e_at_position_80a32660(this, point.as_mut_ptr() as usize)) != 0 {
        platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || chikuwa_set_cached_object_draw_flag_80a326f0(this, 0));
    }

    let dispatch = vmethod(this, VPTR, 0xD4);
    call2(dispatch, this as u32, crate::platform::rel(STATE_CHIKUWA_WAIT) as u32);
    1
}

/// Builds the `obj_chikuwa_block` child prop and binds it to the actor.
///
/// # Original
/// - Ghidra: `FUN_80a32320` at `0x80A32320` (328 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32320_FUN_80a32320.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; model holder `+0x524`, resource `+0x540`, animation
///   holder `+0x544`, prop holder `+0x584`.
///
/// # Side effects
/// Loads `g3d/obj_chikuwa_block.brres` under the name `obj_chikuwa_block`,
/// installs the `0x23`-byte record, creates the second record from the same
/// model, runs the holder's `+0x18` slot and applies the `1.0`/`0.0` blends.
///
/// # Safety
/// `this`, the resource manager `0x8042A038` and the holder at `+0x544` must
/// be valid.
///
/// # Confidence
/// high - both strings, the record sizes and every call argument are literal.
pub unsafe fn chikuwa_bind_block_prop_model_80a32320(this: usize) {
    let chikuwa = DaEnChikuwa::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        chikuwa.model_loader_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B3D168) as u32,
        crate::platform::rel(STR_80B3D14C) as u32,
    );
    chikuwa.set_model(resource);

    let model = call2(RES_FILE_GET_RES_MDL, (this + DaEnChikuwa::OFFSET_MODEL) as u32, crate::platform::rel(STR_80B3D168) as u32);
    let mut model_record = crate::platform::GuestLocal::new( [model]);
    call6(
        MDL_CREATE,
        chikuwa.anim_holder_addr(),
        model_record.as_mut_ptr() as u32,
        chikuwa.model_loader_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, chikuwa.anim_holder_addr());

    let clip = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + DaEnChikuwa::OFFSET_MODEL) as u32, crate::platform::rel(STR_80B3D168) as u32);
    let mut pair = crate::platform::GuestLocal::new( [model, clip]);
    let mut clip_record = crate::platform::GuestLocal::new( [clip]);
    call6(
        ANM_TEX_PAT_CREATE,
        chikuwa.prop_holder_addr(),
        pair.as_mut_ptr() as u32,
        clip_record.as_mut_ptr() as u32,
        chikuwa.model_loader_addr(),
        0,
        1,
    );
    call5(
        ANM_TEX_PAT_SET_ANM,
        chikuwa.prop_holder_addr(),
        chikuwa.anim_holder_addr(),
        clip_record.as_mut_ptr() as u32,
        0,
        1,
    );
    let vtable = platform::read_u32(chikuwa.anim_holder_addr() as usize) as usize;
    call2(
        platform::read_u32(vtable + 0x18) as usize,
        chikuwa.anim_holder_addr(),
        chikuwa.prop_holder_addr(),
    );
    call3_f64(
        ANM_TEX_PAT_SET_FRAME,
        read_f32(crate::platform::rel(FLOAT_80B2BF20)) as f64,
        chikuwa.prop_holder_addr(),
        0,
    );
    call3_f64(
        ANM_TEX_PAT_SET_RATE,
        read_f32(crate::platform::rel(FLOAT_80B2BF28)) as f64,
        chikuwa.prop_holder_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, chikuwa.model_loader_addr());
}

/// Per-slot colour callback: copies the animation slot byte into the
/// `+0x6BC + slot` colour and re-arms the `+0x6B4` guard.
///
/// # Original
/// - Ghidra: `FUN_80a32470` at `0x80A32470` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32470_FUN_80a32470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; colour array `+0x6BC..+0x6BF`, guard `+0x6B4`.
/// - `actor`: callback source; class byte `+0x38C`, vtable slot `+0x6C`.
///
/// # Side effects
/// One byte in the colour array and the `+0x6B4` halfword.
///
/// # Safety
/// `actor` must expose a callable `+0x6C` slot returning a byte pointer.
///
/// # Confidence
/// medium - the branch, the slot, the indexed store and the constant are
/// literal; the returned byte is both index and value, which is why the slot is
/// read once.
pub unsafe fn chikuwa_record_player_slot_on_contact_80a32470(this: usize, actor: usize) {
    let callback_actor = DActor::at(actor);
    let chikuwa = DaEnChikuwa::at(this);
    let slot = callback_actor.kind();
    if slot == 1 || slot == 2 {
        let get_slot = vmethod(actor, VPTR, 0x6C);
        let index_ptr = call1(get_slot, actor as u32) as usize;
        let index = platform::read_u8(index_ptr);
        // observed 0x80A324B4: `extsb r3,r4` before `add r3,r31,r3` — the
        // index is sign-extended.
        platform::write_u8(this + (index as i8 as isize) as usize + DaEnChikuwa::OFFSET_COLOUR_0, index);
        chikuwa.set_guard(4);
    }
}

/// Four-slot colour/timer machine: arms the `+0x6B4` guard while any colour is
/// still `-1`, then counts it down and spawns the landing effect.
///
/// # Original
/// - Ghidra: `FUN_80a324e0` at `0x80A324E0` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a324e0_FUN_80a324e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; colour bytes `+0x6BC..+0x6BF`, guard `+0x6B4`,
///   speed `+0x114`.
///
/// # Side effects
/// Writes the guard, decrements it, and on expiry calls `0x80A326F0`, the
/// stage helper `0x80077860` at the `-8.0`/`+16.0` offset and `0x80162510`.
///
/// # Safety
/// The stage object at `0x80429DD0` must be live.
///
/// # Confidence
/// medium - the nested guards, the stores and the three calls are literal; the
/// effect helper `0x80077860` is only known by its argument shape.
pub unsafe fn chikuwa_countdown_then_change_bg_unit_and_delete_80a324e0(this: usize) {
    let body = DBaseActor::at(this);
    let chikuwa = DaEnChikuwa::at(this);
    let c0 = chikuwa.colour_0() as i8;
    let c1 = chikuwa.colour_1() as i8;
    let c2 = chikuwa.colour_2() as i8;
    let c3 = chikuwa.colour_3() as i8;
    if c0 >= 0 || c1 >= 0 || c2 >= 0 || c3 >= 0 {
        chikuwa.set_guard(4);
    }

    if c0 == -1
        && c1 == -1
        && c2 == -1
        && c3 == -1
        && body.gravity() == read_f32(crate::platform::rel(FLOAT_80B2BF28))
    {
        if chikuwa.guard() == 0 {
            platform::in_frame(crate::platform::rel(0x80A3_26F0u32), || chikuwa_set_cached_object_draw_flag_80a326f0(this, 1));
            let stage = platform::read_u32(DAT_80429DD0);
            let x = body.pos().x() - read_f32(crate::platform::rel(FLOAT_80B2BF18));
            let y = -(read_f32(crate::platform::rel(FLOAT_80B2BF1C)) + body.pos().y());
            call5(
                D_BG_BG_UNIT_CHANGE,
                stage,
                (x as i32 as u32) & 0xFFFF,
                (y as i32 as u32) & 0xFFFF,
                0,
                7,
            );
            call1(F_BASE_DELETE_REQUEST, this as u32);
        } else {
            chikuwa.set_guard(chikuwa.guard() - 1);
        }
    }
}

/// Searches the running actor list for a class-`0x18E` object at a position and
/// caches its first word.
///
/// # Original
/// - Ghidra: `FUN_80a32660` at `0x80A32660` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32660_FUN_80a32660.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the found handle is cached at `+0x5B0`.
/// - `target`: two `f32` words, the X/Y position to match.
///
/// # Returns
/// The matching object, or `0` when the list is exhausted.
///
/// # Side effects
/// Writes `+0x5B0` on a match.
///
/// # Safety
/// `target` must point at 8 readable bytes and the actor list must be running.
///
/// # Confidence
/// medium - the iterator `0x80162D50`, the class id `0x18E` and the two
/// comparisons are literal. The export renders the two loads as
/// `(float)puVar1[0x2B]`/`[0x2C]`, i.e. the f32 words at `+0xAC`/`+0xB0`.
pub unsafe fn chikuwa_find_actor_18e_at_position_80a32660(this: usize, target: usize) -> u32 {
    let chikuwa = DaEnChikuwa::at(this);
    let point = ChikuwaPoint::at(target);
    let mut node: usize = 0;
    loop {
        node = call2(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x18E, node as u32) as usize;
        if node == 0 {
            return 0;
        }
        if DBaseActor::at(node as usize).pos().x() == read_f32(target)
            && DBaseActor::at(node as usize).pos().y() == point.y()
        {
            break;
        }
    }
    chikuwa.set_found_handle(platform::read_u32(node));
    node as u32
}

/// Sets or clears the `+0x124` byte on the object cached at `+0x5B0`.
///
/// # Original
/// - Ghidra: `FUN_80a326f0` at `0x80A326F0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a326f0_FUN_80a326f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; the handle is read from `+0x5B0`.
/// - `enable`: `0` clears the byte, any other value sets it to `1`.
///
/// # Side effects
/// One byte store on the resolved object.
///
/// # Safety
/// `+0x5B0` must be a handle accepted by `0x80162D00`.
///
/// # Confidence
/// high - the handle lookup, the null guard and the two stored values are
/// literal.
pub unsafe fn chikuwa_set_cached_object_draw_flag_80a326f0(this: usize, enable: i32) {
    let chikuwa = DaEnChikuwa::at(this);
    let object = call1(F_MANAGER_SEARCH_BASE_BY_ID, chikuwa.found_handle()) as usize;
    if object != 0 {
        platform::write_u8(object + DBaseActor::OFFSET_DRAW_ENABLED, if enable == 0 { 0 } else { 1 });
    }
}

/// Flips the `+0x6A4` palette index and its `+0x6B0` halfword when controller
/// bit 1 is held.
///
/// # Original
/// - Ghidra: `FUN_80a32750` at `0x80A32750` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a32750_FUN_80a32750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor base; index `+0x6A4`, value `+0x6B0`.
///
/// # Side effects
/// Two stores when the global input word at `0x8042A200` has bit 1 set.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the bit test, the XOR and the table read are literal; the global
/// `0x8042A200` is treated as a controller word, as in [`kopone_try_acquire_target_player_80ab1b10`]'s
/// siblings, but its exact owner is not printed.
pub unsafe fn chikuwa_toggle_palette_index_on_frame_bit_2_80a32750(this: usize) {
    let chikuwa = DaEnChikuwa::at(this);
    if platform::read_u32(DAT_8042A200) & 2 == 0 {
        return;
    }
    let index = chikuwa.palette_index() ^ 1;
    chikuwa.set_palette_index(index);
    chikuwa.set_palette_value(platform::read_u16(crate::platform::rel(HALF_80B2BF38) + index as usize * 2));
}
