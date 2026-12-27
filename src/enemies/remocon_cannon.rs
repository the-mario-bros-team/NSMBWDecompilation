//! daEnRemoconCannon_c: the Remocon cannon (model MG_remo_cannon), a cannon that players take over from a Dokan cannon and aim with the Remocon before it fires.
//! Players queue in a four-slot list (slot_0..slot_3); the cannon waits, wakes, is controlled (aim), fires, ends the fire and recovers its rest angle.
//! States (action_state 1..3 inside each): Wait, Waken, Control (aim), Fire, FireEnd, Recover.
//! Start at da_en_remocon_cannon_execute_state_control (executeState_Control) and da_en_remocon_cannon_initialize_state_fire (initializeState_Fire); the constructor is da_en_remocon_cannon_c_class_init_80af20f0 and the model build is da_en_remocon_cannon_create_model.
//! Sub-objects: the guide (RemoconGuide_c at +0x7BC, guide_wait and guide_st clips) and two effect parts (RemoconPart_c at +0x8FC).

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B3_1384`.
const DATA_80B31384: usize = 0x80B3_1384;
/// Module data at `0x80B3_1388`.
const DATA_80B31388: usize = 0x80B3_1388;
/// Module data at `0x80B3_13D8`.
const DATA_80B313D8: usize = 0x80B3_13D8;
/// Module data at `0x80B3_13C8`.
const F32_80B313C8: usize = 0x80B3_13C8;
/// Module data at `0x80B6_2BDC`.
const STR_80B62BDC: usize = 0x80B6_2BDC;
/// Module data at `0x80B6_2BF4`.
const STR_80B62BF4: usize = 0x80B6_2BF4;
/// Module data at `0x80B3_13A0`.
const F32_80B313A0: usize = 0x80B3_13A0;
/// Module data at `0x80B3_139C`.
const F32_80B3139C: usize = 0x80B3_139C;
/// Module data at `0x80B3_13A4`.
const F32_80B313A4: usize = 0x80B3_13A4;
/// Module data at `0x80B3_13A8`.
const F32_80B313A8: usize = 0x80B3_13A8;
/// Module data at `0x80B6_2BC4`.
const STR_80B62BC4: usize = 0x80B6_2BC4;
/// Module data at `0x80B3_13D4`.
const F32_80B313D4: usize = 0x80B3_13D4;
/// Module data at `0x80B3_13B0`.
const F32_80B313B0: usize = 0x80B3_13B0;
/// Module data at `0x80B7_79F0`.
const STATE_80B779F0: u32 = 0x80B7_79F0;
use crate::game::layouts::{AgModelNode, DActor, DActorMultiState, DBaseActor, DEn, DaEnRemoconCannon, DaPlBase, RemoconCannonOwner, RemoconCannonProbe, RemoconCannonSrc, RemoconCannonTarget, RemoconGuide, RemoconPart};

/// `daPlBase_c::onStatus( int )`.
const DA_PL_BASE_ON_STATUS: usize = 0x8005_6C70;
/// `daPlBase_c::startSoundPlayer( unsigned long, daPlBase_c::SoundOffCheck_e )`.
const DA_PL_BASE_START_SOUND_PLAYER: usize = 0x8005_7E70;
/// `dAcPyKey_c::buttonDown( void ) const`.
const D_AC_PY_KEY_BUTTON_DOWN: usize = 0x8005_E500;
/// `dAcPyKey_c::triggerTwo( void ) const`.
const D_AC_PY_KEY_TRIGGER_TWO: usize = 0x8005_E570;
/// `dGameCom::showFukidashi( int, int )`.
const D_GAME_COM_SHOW_FUKIDASHI: usize = 0x800B_3600;
/// `dGameCom::hideFukidashiForLevel( int, int, int )`.
const D_GAME_COM_HIDE_FUKIDASHI_FOR_LEVEL: usize = 0x800B_3720;
/// `dGameCom::hideFukidashiTemporarily( int, int, int )`.
const D_GAME_COM_HIDE_FUKIDASHI_TEMPORARILY: usize = 0x800B_3750;
/// `dQuake_c::startShock( signed char, dQuake_c::TYPE_SHOCK_e, int, int, bool )`.
const D_QUAKE_START_SHOCK: usize = 0x800D_8B00;
/// `hash_A8370FB0_7FB6C71F`.
const HASH_A8370_FB0_7_FB6_C71_F: usize = 0x8013_F9E0;
/// `dAcPy_c::endDemoDokanCannon( mVec3_c& )`.
const D_AC_PY_END_DEMO_DOKAN_CANNON: usize = 0x8013_FAA0;
/// `dAcPy_c::isDokanCannonIn( void )`.
const D_AC_PY_IS_DOKAN_CANNON_IN: usize = 0x8013_FAC0;
/// `dAcPy_c::setCannonJump( float, float, int )`.
const D_AC_PY_SET_CANNON_JUMP: usize = 0x8014_6E20;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_1: usize = 0x80B3_139C;
const F_0: usize = 0x80B3_13A0;
const F_2: usize = 0x80B3_13A4;
const F_3: usize = 0x80B3_13A8;
const F_4: usize = 0x80B3_13C4;
const F_6: usize = 0x80B3_13CC;
const F_14: usize = 0x80B3_13D0;
const F_24: usize = 0x80B3_13E8;
const F_0_75: usize = 0x80B3_1378;
const F_5500: usize = 0x80B3_13C8;
const F_20: usize = DATA_80B31384;
const F_1_2: usize = DATA_80B31388;
const F_1_4: usize = DATA_80B313D8;
const F_5500_2: usize = F32_80B313C8;
const STR_WM_MG_DISCHARGETAIL01: usize = STR_80B62BDC;
const STR_WM_MG_DISCHARGETAIL02: usize = STR_80B62BF4;
const F_15: usize = 0x80B3_138C;
const F_0_003906: usize = 0x80B3_13D4;
const F_0_2: usize = F32_80B313A0;
const F_1_3: usize = F32_80B3139C;
const F_2_2: usize = F32_80B313A4;
const F_3_2: usize = F32_80B313A8;
const STR_GUIDE_ST: usize = STR_80B62BC4;
const F_0_003906_2: usize = F32_80B313D4;
const F_32: usize = F32_80B313B0;
const STATE_WAIT: u32 = STATE_80B779F0;


// ===========================================================================
// 36. Wave 48: the `obj_tobira` door, the `daEnRotBlock_c` lift helpers and
//     the `daEnRotarionGhost_c` construction/placement helpers in
//     `0x80AF4BF0..0x80AF7BA0`.
//
// These three blocks sit in the previously untranslated `0x80AF0000` bucket.
// The door block is identified by the `Sample_tobira.bti` texture load, the
// lift block by `test_lift`/`g3d/test_lift.brres` and by the
// `daEnRotBlock_c::StateID_Move` descriptor it switches into, and the ghost
// block by the `block_roulette` model bound in the following function at
// `0x80AF7CA0`.
//
// inferred: the export prints no class name for the door or ghost helpers.
// `obj_tobira` rests on the texture name alone, and the ghost grouping rests
// on the shared `+0x6B8`/`+0x6F8` holders with that binder and on its position
// inside the `daEnRotarionGhost_c` registration block.
// ===========================================================================

/// Drops the oldest player from the slot queue: each entry moves up one place and the last entry is
/// cleared to empty.
///
/// # Original
/// - Ghidra: `FUN_80af3540` at `0x80AF3540` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3540_FUN_80af3540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - door actor; the ring starts at `+0x778`.
///
/// # Side effects
/// Writes the four words at `+0x778..+0x784`.
///
/// # Safety
/// `this` must be readable and writable for those sixteen bytes.
///
/// # Confidence
/// high - the three copies and the `-1` sentinel store are literal.
pub unsafe fn remocon_cannon_pop_queue_head_80af3540(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    cannon.set_slot_0(((cannon.slot_1() as u32)) as i32);
    cannon.set_slot_1(((cannon.slot_2() as u32)) as i32);
    cannon.set_slot_2(((cannon.slot_3() as u32)) as i32);
    cannon.set_slot_3(0xFFFF_FFFFu32 as i32);
}

/// Binds the guide's guide_wait animation and sets its rate and blend to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80af2520` at `0x80AF2520` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2520_FUN_80af2520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - guide sub-object (`+0x7BC` of the actor); its model holder is
///   at `+0x04` and its animation holder at `+0x44`.
///
/// # Side effects
/// Calls the holder vtable `+0x1C`, binds `guide_wait` with mode 0 and sets a
/// `1.0` rate and blend.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// high - the three calls and the two `1.0` constants are literal.
pub unsafe fn remocon_guide_bind_wait_clip_80af2520(this: usize) {
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, this as u32, rel(BURST_NAME_GUIDE_WAIT));
    let mut clip_word = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        RemoconGuide::at(this).anm_addr(),
        RemoconGuide::at(this).model_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    let one = ro_f32(F_1);
    call2_f64(BANM_SET_RATE, one as f64, RemoconGuide::at(this).anm_addr());
    call3_f64(MDL_SET_ANM, one as f64, RemoconGuide::at(this).model_addr(), RemoconGuide::at(this).anm_addr());
}

/// Rebuilds the guide's transform from its position and Euler angles, applies its scale and commits
/// it to the model.
///
/// # Original
/// - Ghidra: `FUN_80af25a0` at `0x80AF25A0` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af25a0_FUN_80af25a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - guide sub-object; position at `+0xAC`, Euler angles at
///   `+0xB8..+0xBC`.
///
/// # Side effects
/// Calls the holder vtable `+0x1C` and `+0x14`, builds a matrix with
/// `0x80064AF0`/`0x801C0BD0`, applies the three angles with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, then commits it through
/// `0x8016A170` and `+0xC0` through `0x8016A150`.
///
/// # Safety
/// The holder at `+0x04` must be a valid model object.
///
/// # Confidence
/// medium - the matrix pipeline is literal; the `+0xC0` vector role is
/// inferred.
pub unsafe fn remocon_guide_rebuild_transform_80af25a0(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let update = platform::read_u32(platform::read_u32(RemoconGuide::at(this).model_addr() as usize) as usize + 0x1C) as usize;
    call1(update, RemoconGuide::at(this).model_addr());

    let mut position = GuestLocal::new([
        pos.x().to_bits(),
        pos.y().to_bits(),
        pos.z().to_bits(),
    ]);
    let mut angles = GuestLocal::new([
        (RemoconGuide::at(this).angle_x() as u16),
        (RemoconGuide::at(this).angle_y() as u16),
        (RemoconGuide::at(this).angle_z() as u16),
    ]);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    let mut matrix = GuestLocal::new([0u32; 12]);
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        matrix.as_mut_ptr() as u32,
    );

    // observed: the export feeds the middle angle to 0x8016EDD0, the first to
    // 0x8016ECB0 and the third to 0x8016EEF0.
    let mut middle_angle = GuestLocal::new([angles[1]]);
    call2(
        M_MTX_YROT_M,
        matrix.as_mut_ptr() as u32,
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = GuestLocal::new([angles[0]]);
    call2(
        M_MTX_XROT_M,
        matrix.as_mut_ptr() as u32,
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = GuestLocal::new([angles[2]]);
    call2(
        M_MTX_ZROT_M,
        matrix.as_mut_ptr() as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, RemoconGuide::at(this).model_addr(), matrix.as_mut_ptr() as u32);
    call2(SCN_LEAF_SET_SCALE, RemoconGuide::at(this).model_addr(), RemoconGuide::at(this).scale().addr);
    call2(SCN_LEAF_CALC, RemoconGuide::at(this).model_addr(), 0);

    let commit = platform::read_u32(platform::read_u32(RemoconGuide::at(this).model_addr() as usize) as usize + 0x14) as usize;
    call1(commit, RemoconGuide::at(this).model_addr());
}

/// Builds the cannon's body: creates the heap, loads the MG_remo_cannon model with its change_mark
/// and texture-pattern animations, attaches them, and clears the control flags.
///
/// # Original
/// - Ghidra: `FUN_80af2810` at `0x80AF2810` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2810_FUN_80af2810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x524` is a `0x20`-byte render block, `+0x540` the
///   resource and `+0x544` the model holder.
///
/// # Side effects
/// Loads and binds the cannon model, creates the guide sub-object at `+0x7BC`,
/// clears the six per-player/latch bytes and finishes by calling `0x800690E0`.
///
/// # Safety
/// `this` must be a fully constructed actor and the REL data section mapped.
///
/// # Confidence
/// medium - all calls are literal; the render-block argument and the two
/// stack word pairs are typed from their use.
pub unsafe fn da_en_remocon_cannon_create_model(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        cannon.heap_alloc_addr(),
        0xFFFF_FFFF,
        platform::read_u32(BURST_DAT_80377C48),
        0,
        0x20,
    );
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(BURST_DAT_8042A038).wrapping_add(4),
        rel(BURST_NAME_MODEL),
        rel(BURST_MODEL_RESOURCE),
    );
    cannon.set_res_file(resource);
    let node = call2(RES_FILE_GET_RES_MDL, (this + 0x540) as u32, rel(BURST_NAME_MODEL));
    let mut node_word = GuestLocal::new([node]);
    call6(
        MDL_CREATE,
        (this + 0x544) as u32,
        node_word.as_mut_ptr() as u32,
        cannon.heap_alloc_addr(),
        0x23,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, (this + 0x544) as u32);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(BURST_NAME_CHANGE_MARK));
    let mut clip_pair = GuestLocal::new([node, clip]);
    call5(
        ANM_CHR_CREATE,
        cannon.body_anm_addr(),
        clip_pair.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr().add(1) as u32,
        cannon.heap_alloc_addr(),
        0,
    );
    let node2 = call2(RES_FILE_GET_RES_ANM_TEX_PAT, (this + 0x540) as u32, rel(BURST_NAME_MODEL));
    cannon.set_texpat_res(node2);
    let mut node_pair = GuestLocal::new([node, node2]);
    let mut node2_word = GuestLocal::new([node2]);
    call6(
        ANM_TEX_PAT_CREATE,
        cannon.tex_pat_addr(),
        node_pair.as_mut_ptr() as u32,
        node2_word.as_mut_ptr() as u32,
        cannon.heap_alloc_addr(),
        0,
        1,
    );
    let mut node2_copy = GuestLocal::new([cannon.texpat_res()]);
    call5(
        ANM_TEX_PAT_SET_ANM,
        cannon.tex_pat_addr(),
        (this + 0x544) as u32,
        node2_copy.as_mut_ptr() as u32,
        0,
        1,
    );
    let attach = platform::read_u32(cannon.body() as usize + 0x18) as usize;
    call2(attach, (this + 0x544) as u32, cannon.tex_pat_addr());

    let zero = ro_f32(F_0);
    call3_f64(ANM_TEX_PAT_SET_FRAME, zero as f64, cannon.tex_pat_addr(), 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, zero as f64, cannon.tex_pat_addr(), 0);
    platform::in_frame(rel(0x80AF_22F0u32), || remocon_guide_create_80af22f0(cannon.guide_addr() as usize, cannon.heap_alloc_addr() as usize));
    cannon.set_slot_armed_0(0);
    cannon.set_slot_armed_1(0);
    cannon.set_slot_armed_2(0);
    cannon.set_slot_armed_3(0);
    cannon.set_target_flag(0);
    cannon.set_latched(0);
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, cannon.heap_alloc_addr());
}

/// When a player holds the first queue slot, sets the cannon's glow rate from that player's colour,
/// plays a cue, marks the cannon as targeted and shows that player's speech bubble.
///
/// # Original
/// - Ghidra: `FUN_80af2bf0` at `0x80AF2BF0` (256 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2bf0_FUN_80af2bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x778` is the head controller id.
///
/// # Side effects
/// Picks a `1.0`/`2.0`/`3.0`/`4.0` rate from the player's colour field
/// (`+0x14D4`), applies it to the `+0x898` animation holder, plays sound
/// `0x2A6`, places the cannon through `0x80AF2400`, sets `+0x888 = 1`, stores
/// the id at `+0xB54` and registers the tail through `0x800B3600`.
///
/// # Safety
/// The ring head must name a live player object.
///
/// # Confidence
/// medium - the colour-to-rate table is literal; the rate/place calls are
/// identified only by their argument shapes.
pub unsafe fn da_en_remocon_cannon_set_body_color(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let id = (cannon.slot_0() as u32) as i32;
    if id >= 0 {
        let player = call1(DA_PY_MNG_GET_PLAYER, id as u32) as usize;
        let player_obj = DaPlBase::at(player as usize);
        let mut rate = ro_f32(F_0);
        if player != 0 {
            let colour = player_obj.unk_14d4();
            rate = match colour {
                0 => ro_f32(F_1),
                1 => ro_f32(F_2),
                2 => ro_f32(F_3),
                3 => ro_f32(F_4),
                _ => rate,
            };
            call3_f64(ANM_TEX_PAT_SET_FRAME, rate as f64, cannon.tex_pat_addr(), 0);
            call3_f64(
                ANM_TEX_PAT_SET_RATE,
                ro_f32(F_0) as f64,
                cannon.tex_pat_addr(),
                0,
            );
            call3(DA_PL_BASE_START_SOUND_PLAYER, player as u32, 0x2A6, 0);
        }
        call2(rel(BURST_FN_80AF2400), cannon.guide_addr(), id as u32);
        cannon.set_target_flag(1);
        cannon.set_bubble_id((id as u32) as i32);
        call2(D_GAME_COM_SHOW_FUKIDASHI, id as u32, 0xF);
    }
}

/// For each player slot whose player has status 125 and whose armed flag is set, calls the global
/// notifier with that slot.
///
/// # Original
/// - Ghidra: `FUN_80af2f60` at `0x80AF2F60` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2f60_FUN_80af2f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; four per-player flags at `+0xB4C..+0xB4F`.
///
/// # Side effects
/// Calls `0x806F8FD0(registry, slot)` for each matching player.
///
/// # Safety
/// The per-player registry pointer at `0x8082ED60` must be readable.
///
/// # Confidence
/// medium - the four-slot loop and both guards are literal; the callee role is
/// inferred from the "tail" effect names used by the block.
pub unsafe fn da_en_remocon_cannon_undef_80a95c00(this: usize) {
    for slot in 0..4usize {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32);
        if player != 0
            && call2(DA_PL_BASE_IS_STATUS, player, 0x7D) != 0
            && crate::game::layouts::DaEnRemoconCannon::at(this).slot_armed_0_at_u8(slot) != 0
            && platform::read_u32(rel(BURST_DAT_8082ED60)) != 0
        {
            call2(
                rel(0x806F_8FD0),
                platform::read_u32(rel(BURST_DAT_8082ED60)),
                slot as u32,
            );
        }
    }
}

/// Returns 1 when the queued players are all in the Dokan cannon, or when the queue reaches an
/// empty slot; returns 0 as soon as a queued player is not in it.
///
/// # Original
/// - Ghidra: `FUN_80af2ff0` at `0x80AF2FF0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2ff0_FUN_80af2ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - base of the four-slot ring at `+0x778`.
///
/// # Returns
/// `0` at the first slot whose player is still alive, `1` when the ring ends
/// or all four slots were scanned.
///
/// # Side effects
/// Only the two predicate calls.
///
/// # Safety
/// The ring words must be readable.
///
/// # Confidence
/// medium - the export drops the register arguments of `0x8005F900` and
/// `0x8013FAC0`; the slot just read is passed to both, which is the only
/// reading consistent with the loop.
pub unsafe fn remocon_cannon_queue_all_in_cannon_80af2ff0(this: usize) -> u32 {
    let mut index = 0u32;
    let mut probe = this;
    loop {
        let slot = (RemoconCannonProbe::at(probe as usize).unk_778() as i32);
        if slot == -1 {
            return 1;
        }
        // inferred: the export shows `func_0x8005f900();` with no argument.
        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32);
        if call1(D_AC_PY_IS_DOKAN_CANNON_IN, player) == 0 {
            return 0;
        }
        index += 1;
        probe += 4;
        if index > 3 {
            return 1;
        }
    }
}

/// Returns 0 if any present player is not in status 90, and 1 when every present player is.
///
/// # Original
/// - Ghidra: `FUN_80af3060` at `0x80AF3060` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3060_FUN_80af3060.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` as soon as a player exists and is not in state `0x5A`, `1` when all
/// four slots are empty or in that state.
///
/// # Side effects
/// Four player lookups and up to four state predicates.
///
/// # Safety
/// The player table behind `0x8005F900` must be valid.
///
/// # Confidence
/// high - the guard, the `0x5A` comparison and the four-slot bound are
/// literal.
pub unsafe fn remocon_cannon_players_all_status_5a_80af3060() -> u32 {
    let mut slot = 0u32;
    loop {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot);
        let free = player != 0 && call2(DA_PL_BASE_IS_STATUS, player, 0x5A) == 0;
        if free {
            return 0;
        }
        slot += 1;
        if slot > 3 {
            return 1;
        }
    }
}

/// Returns 1 when the player's X position falls within the cannon's X reach, widened by a margin of
/// 2.0 or 6.0 units depending on the player's mode.
///
/// # Original
/// - Ghidra: `FUN_80af30c0` at `0x80AF30C0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af30c0_FUN_80af30c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; its x is at `+0xAC`.
/// * `player` - candidate object; x at `+0xAC`, mode at `+0x1090`.
///
/// # Returns
/// `1` when the player's x lies inside the six-unit band (two units when the
/// mode is 3).
///
/// # Side effects
/// None; pure comparison.
///
/// # Safety
/// Both objects must be readable.
///
/// # Confidence
/// high - both comparisons and the two constants (`6.0`, `2.0`, `14.0`) are
/// literal; the latter two were verified in the REL image.
pub unsafe fn remocon_cannon_player_in_x_reach_80af30c0(this: usize, player: usize) -> u32 {
    let player_body = DBaseActor::at(player);
    let player_obj = DaPlBase::at(player);
    let body = DBaseActor::at(this);
    let mut margin = ro_f32(F_6);
    if player_obj.powerup() == 3 {
        margin = ro_f32(F_2);
    }
    let actor_x = body.pos().x();
    let player_x = player_body.pos().x();
    let tolerance = ro_f32(F_14);
    if margin + player_x <= tolerance + actor_x && actor_x - tolerance <= player_x - margin {
        1
    } else {
        0
    }
}

/// Reports whether the cannon can fire: returns 1 when the ammo is spent, otherwise requires the
/// queue to match the armed players exactly.
///
/// # Original
/// - Ghidra: `FUN_80af3130` at `0x80AF3130` (220 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3130_FUN_80af3130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; `+0x778` ring, `+0x7B4` ring mode.
///
/// # Returns
/// `1` when the ring is non-empty and holds exactly the controller ids
/// reported by the per-frame input table.
///
/// # Side effects
/// Fills a four-word stack array in [`remocon_cannon_collect_player_ids_from_flag_bits_80af3210`].
///
/// # Safety
/// The ring and the controller table must be readable.
///
/// # Confidence
/// medium - the nested comparison and the "remaining == 0" idiom are literal;
/// the ring/controller meaning is inferred from the surrounding block.
pub unsafe fn remocon_cannon_can_fire_80af3130(this: usize) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    let mut ids = GuestLocal::new([0xFFFF_FFFFu32; 4]);
    let count = remocon_cannon_collect_player_ids_from_flag_bits_80af3210(this, ids.as_mut_ptr());
    if platform::in_frame(rel(0x80AF_2FF0u32), || remocon_cannon_queue_all_in_cannon_80af2ff0(this)) == 0 {
        return 0;
    }
    if ((cannon.ammo() as u32) as i32) < 1 {
        return 1;
    }
    let filled = remocon_cannon_queue_fill_count_80af3300(this);
    if count != filled {
        return 0;
    }
    let mut remaining = count;
    for i in 0..count as usize {
        let mut probe = this;
        for _ in 0..count {
            if ids[i] == RemoconCannonProbe::at(probe as usize).unk_778() {
                remaining -= 1;
            }
            probe += 4;
        }
    }
    // observed 0x80AF31E8 `cntlzw` + 0x80AF31F0 `rlwnm r3,r3,r0,31,31`: the result
    // is 1 when clz is 0 or 32, i.e. `remaining <= 0` signed (clz=0 means bit 31 set).
    ((remaining as i32) <= 0) as u32
}

/// Writes the ids of the armed players into the out array, pads the four words with -1, and returns
/// how many were written.
///
/// # Original
/// - Ghidra: `FUN_80af3210` at `0x80AF3210` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3210_FUN_80af3210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_this` - unused by the body; kept for the original call shape.
/// * `out` - four-word output; initialised to `0xFFFFFFFF`.
///
/// # Returns
/// The number of plugged controllers written, 0 to 4.
///
/// # Side effects
/// Writes the four words at `out`.
///
/// # Safety
/// `out` must be writable for four words.
///
/// # Confidence
/// high - the bit tests and the two-store-per-iteration pattern are literal.
pub unsafe fn remocon_cannon_collect_player_ids_from_flag_bits_80af3210(_this: usize, out: *mut u32) -> u32 {
    platform::write_u32(out as usize, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 4, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 8, 0xFFFF_FFFF);
    platform::write_u32(out as usize + 12, 0xFFFF_FFFF);
    let flags = platform::read_u8(BURST_DAT_80429CA8);
    let mut count = 0u32;
    let mut cursor = out;
    if flags & 1 != 0 {
        platform::write_u32(cursor as usize, 0);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 2 != 0 {
        platform::write_u32(cursor as usize, 1);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 4 != 0 {
        platform::write_u32(cursor as usize, 2);
        cursor = cursor.add(1);
        count += 1;
    }
    if flags & 8 == 0 {
        return count;
    }
    platform::write_u32(cursor as usize, 3);
    count + 1
}

/// Clears the ammo count and places the given player id in the first free queue slot; returns 1 on
/// success and 0 when the queue is full.
///
/// # Original
/// - Ghidra: `FUN_80af32b0` at `0x80AF32B0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af32b0_FUN_80af32b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`, mode at `+0x7B4`.
/// * `value` - controller id to store.
///
/// # Returns
/// `1` when a slot was free, `0` when the ring is full.
///
/// # Side effects
/// Clears `+0x7B4` and writes one ring word.
///
/// # Safety
/// `this` must be writable at the ring.
///
/// # Confidence
/// high - the reset, the `-1` test and the store are literal.
pub unsafe fn remocon_cannon_enqueue_player_80af32b0(this: usize, value: u32) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    cannon.set_ammo(0 as i32);
    for i in 0..4usize {
        if platform::read_i32(this + i * 4 + DaEnRemoconCannon::OFFSET_SLOT_0) == -1 {
            crate::game::layouts::DaEnRemoconCannon::at(this).set_slot_0_at(i, value);
            return 1;
        }
    }
    0
}

/// Returns how many queue slots are filled, counting from the head.
///
/// # Original
/// - Ghidra: `FUN_80af3300` at `0x80AF3300` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3300_FUN_80af3300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`.
///
/// # Returns
/// The index of the first empty slot, or 4 when all are occupied.
///
/// # Side effects
/// None.
///
/// # Safety
/// The four ring words must be readable.
///
/// # Confidence
/// high - the four `-1` tests are literal.
pub unsafe fn remocon_cannon_queue_fill_count_80af3300(this: usize) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    if ((cannon.slot_0() as u32) as i32) == -1 {
        return 0;
    }
    if ((cannon.slot_1() as u32) as i32) == -1 {
        return 1;
    }
    if ((cannon.slot_2() as u32) as i32) == -1 {
        return 2;
    }
    if ((cannon.slot_3() as u32) as i32) == -1 {
        return 3;
    }
    4
}

/// Returns 1 when the head player is present and has the second button pressed.
///
/// # Original
/// - Ghidra: `FUN_80af3350` at `0x80AF3350` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3350_FUN_80af3350.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; head id at `+0x778`.
///
/// # Returns
/// `1` when both lookups succeed, otherwise `0`.
///
/// # Side effects
/// Two lookups only.
///
/// # Safety
/// The player table must be valid.
///
/// # Confidence
/// medium - the two calls are literal; their roles are inferred from the
/// neighbouring ring helpers.
pub unsafe fn remocon_cannon_queue_head_player_pressed_two_80af3350(this: usize) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    let player = call1(DA_PY_MNG_GET_PLAYER, (cannon.slot_0() as u32));
    if player == 0 {
        return 0;
    }
    if call1(D_AC_PY_KEY_TRIGGER_TWO, player.wrapping_add(0xEA4)) == 0 {
        return 0;
    }
    1
}

/// Fires the head of the queue, pops it, and returns 1 when the queue is empty afterwards.
///
/// # Original
/// - Ghidra: `FUN_80af33a0` at `0x80AF33A0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af33a0_FUN_80af33a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; ring at `+0x778`.
///
/// # Returns
/// `1` when the ring was already empty or the new head is empty.
///
/// # Side effects
/// Calls [`da_en_remocon_cannon_fire_player`] with the ring head as the player slot, then shifts the
/// ring through [`remocon_cannon_pop_queue_head_80af3540`].
///
/// # Safety
/// The ring must be readable and writable.
///
/// # Confidence
/// high - the shift and the leading-zero test are literal, and the callee
/// operands are visible: `lwz r4,r3+0x778` at `0x80AF33B4` is still live at
/// `bl 0x80AF3400` (`0x80AF33C8`) with `r3 = this`.
pub unsafe fn remocon_cannon_fire_head_and_pop_80af33a0(this: usize) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    let slot = (cannon.slot_0() as u32);
    if slot == u32::MAX {
        return 1;
    }
    platform::in_frame(rel(0x80AF_3400u32), || da_en_remocon_cannon_fire_player(this, slot));
    remocon_cannon_pop_queue_head_80af3540(this);
    let head = (cannon.slot_0() as u32).wrapping_add(1);
    // observed: `countLeadingZeros(x) >> 5`, i.e. "head == 0".
    (head == 0) as u32
}

/// Places the muzzle point at the world position of the body's node 2, from the body's world
/// matrix.
///
/// # Original
/// - Ghidra: `FUN_80af3640` at `0x80AF3640` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3640_FUN_80af3640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; model holder at `+0x544`, output vector at `+0x798`.
///
/// # Side effects
/// Writes the twelve-byte position at `+0x798`.
///
/// # Safety
/// The holder must be a live model object.
///
/// # Confidence
/// high - the three-call sequence and the node index are literal.
pub unsafe fn remocon_cannon_muzzle_from_node2_80af3640(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    call1(BMDL_GET_RES_MDL, (this + DaEnRemoconCannon::OFFSET_BODY) as u32);
    let mut matrix = GuestLocal::new([0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (this + DaEnRemoconCannon::OFFSET_BODY) as u32,
        2,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        cannon.muzzle_pos().addr,
    );
}

/// Steps the aim angle toward a target angle in fixed increments and returns 1 when it has moved to
/// a new value between the current angle and the target.
///
/// # Original
/// - Ghidra: `FUN_80af3690` at `0x80AF3690` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3690_FUN_80af3690.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; current angle at `+0x7A4`.
/// * `target` - requested angle after the initial update.
///
/// # Returns
/// `1` when a probe angle was accepted, `0` after thirteen iterations.
///
/// # Side effects
/// Calls `0x80AF3840` first, then writes `+0x7A4` on success.
///
/// # Safety
/// `this` must be readable and writable at `+0x7A4`.
///
/// # Confidence
/// medium - the thirteen-by-three unrolled probes are literal; the argument
/// shape of `0x80AF3840` is taken from this call site.
pub unsafe fn remocon_cannon_step_aim_angle_80af3690(this: usize, target: i16) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    let before = (cannon.aim_angle() as u16) as i16;
    call2(rel(BURST_FN_80AF3840), this as u32, target as i32 as u32);
    let after = (cannon.aim_angle() as u16) as i16;

    if before < after {
        let mut step: i32 = -0x3CE0;
        let mut rounds = 13;
        loop {
            for _ in 0..3 {
                let probe = step as i16;
                if before < probe && probe <= after {
                    cannon.set_aim_angle((probe as u16) as i16);
                    return 1;
                }
                step += 800;
                if step > 0x8000 {
                    step = 0x8000;
                }
            }
            rounds -= 1;
            if rounds == 0 {
                break;
            }
        }
    } else if after < before {
        let mut step: i32 = 0x3CE0;
        let mut rounds = 13;
        loop {
            for _ in 0..3 {
                let probe = step as i16;
                if probe < before && after <= probe {
                    cannon.set_aim_angle((probe as u16) as i16);
                    return 1;
                }
                step -= 800;
                if step < -0x8000 {
                    step = -0x8000;
                }
            }
            rounds -= 1;
            if rounds == 0 {
                break;
            }
        }
    }
    0
}

/// While the cannon's owner is in its wait state and the cannon is not latched, a player who
/// presses the button within reach is checked against the muzzle; on a hit the player's slot is
/// queued and the cannon is latched.
///
/// # Original
/// - Ghidra: `FUN_80af3950` at `0x80AF3950` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3950_FUN_80af3950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; owner slot at `+0x394`, latch at `+0xB50`.
/// * `player` - candidate player object; mode byte at `+0x38C`.
///
/// # Side effects
/// May insert into the ring through [`remocon_cannon_enqueue_player_80af32b0`] and set `+0xB50`.
///
/// # Safety
/// The owner chain and the player object must be valid.
///
/// # Confidence
/// medium - the guard chain is literal; the two role-specific calls are
/// identified by their position in the chain.
pub unsafe fn remocon_cannon_latch_player_in_reach_80af3950(this: usize, player: usize) {
    let player_act = DActor::at(player);
    let player_sup = DaPlBase::at(player);
    let cannon = DaEnRemoconCannon::at(this);
    let multi = DActorMultiState::at(this);
    if player_act.kind() != 1 {
        return;
    }
    let owner_fn =
        platform::read_u32(platform::read_u32(multi.state_mgr_addr() as usize) as usize + 0x28)
            as usize;
    // observed: `lwzu r12,0x394(r3)`: r3 = this + 0x394 at the `bctrl`.
    let owner = call1(owner_fn, multi.state_mgr_addr()) as usize;
    let owner_test = platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize;
    let matched = call2(owner_test, owner as u32, rel(BURST_STATE_FIRST));
    if matched != 0
        && cannon.latched() == 0
        && call1(
            D_AC_PY_KEY_BUTTON_DOWN,
            (player + crate::game::layouts::DaPlBase::OFFSET_UNK_EA4) as u32,
        ) != 0
        && crate::platform::call2(
            crate::platform::rel(0x80AF_30C0usize),
            this as u32,
            player as u32,
        ) != 0
    {
        let mut position = GuestLocal::at_frame_unwritten(8, [0u32; 3]);
        call2(
            rel(BURST_FN_80AF3570),
            position.as_mut_ptr() as u32,
            this as u32,
        );
        if call3(
            HASH_A8370_FB0_7_FB6_C71_F,
            player as u32,
            position.as_mut_ptr() as u32,
            0,
        ) != 0
        {
            let slot_fn = platform::read_u32(player_sup.unk_60() as usize + 0x6C) as usize;
            let slot = call1(slot_fn, player as u32) as usize;
            // observed 0x80AF3A20: `extsb r4,r0` before the call, so 0xFF is -1.
            crate::platform::call2(
                crate::platform::rel(0x80AF_32B0usize),
                this as u32,
                platform::read_u8(slot) as i8 as i32 as u32,
            );
            cannon.set_latched(1);
        }
    }
}

/// Wait state: moves to the waken state when the head player is in the Dokan cannon, and hands over
/// to the control state once the queue is ready.
///
/// # Original
/// - Ghidra: `FUN_80af3a90` at `0x80AF3A90` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3a90_FUN_80af3a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, ring at `+0x778`.
///
/// # Side effects
/// Writes `+0x360` and `+0x7B4`, and may switch to `0x80B77A70`.
///
/// # Safety
/// The player table and class vtable must be valid.
///
/// # Confidence
/// medium - the state machine is literal; `0x8005F900`/`0x8013FAC0` have
/// their arguments inferred, as in [`remocon_cannon_queue_all_in_cannon_80af2ff0`].
pub unsafe fn da_en_remocon_cannon_execute_state_wait(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let act = DActor::at(this);
    let state = act.action_state() as i32;
    if state == 1 {
        let head = (cannon.slot_0() as u32) as i32;
        if head != -1 {
            // inferred: the export drops both arguments.
            let player = call1(DA_PY_MNG_GET_PLAYER, head as u32);
            if call1(D_AC_PY_IS_DOKAN_CANNON_IN, player) != 0 {
                act.set_action_state(2);
            }
        }
    } else if state == 2 {
        if platform::in_frame(rel(0x80AF_3060u32), || remocon_cannon_players_all_status_5a_80af3060()) != 0 {
            cannon.set_ammo(0 as i32);
        }
        if platform::in_frame(rel(0x80AF_3130u32), || remocon_cannon_can_fire_80af3130(this)) != 0 {
            let set_state =
                platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
            call2(set_state, this as u32, rel(BURST_STATE_SECOND));
        }
    }
}

/// Starts the waken state: sets the vertical speed to 0.75, clears the horizontal speed, plays the
/// wake-up cue, sets a 32-frame timer and derives the turn step from it.
///
/// # Original
/// - Ghidra: `FUN_80af3b40` at `0x80AF3B40` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3b40_FUN_80af3b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; velocity at `+0xE8..+0xF0`, timer `+0x500`, step
///   `+0x788`.
///
/// # Side effects
/// Writes the three velocities, `+0x500 = 32` and `+0x788 = 0x400`; plays
/// sound `0x2A9` at the actor position.
///
/// # Safety
/// `this` must be writable and the effect manager mapped.
///
/// # Confidence
/// medium - the constants `24.0` and `0.75` were verified in the REL image;
/// the timer/step roles are inferred from their use in the frame steps.
pub unsafe fn da_en_remocon_cannon_initialize_state_waken(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let en = DEn::at(this);
    let body = DBaseActor::at(this);
    let interval = ro_f32(F_24) / ro_f32(F_0_75);
    body.speed().set_x(ro_f32(F_0));
    body.speed().set_y(ro_f32(F_0_75));
    body.speed().set_z(ro_f32(F_0));

    let mut position = GuestLocal::new([0u32; 3]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(BURST_DAT_80429D60),
        0x2A9,
        position.as_mut_ptr() as u32,
        0,
    );

    let ticks = interval as i32;
    en.set_timer_0(ticks as u16);
    cannon.set_turn_step(((0x8000 / ticks) as u16) as i16);
}

/// Waken state: turns the cannon toward its spin target and, when the timer has run out and the
/// turn is complete, moves to the control state.
///
/// # Original
/// - Ghidra: `FUN_80af3c00` at `0x80AF3C00` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3c00_FUN_80af3c00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; spin at `+0x7AA`, sweep timer at `+0x500`, step at
///   `+0x788`.
///
/// # Side effects
/// Calls `0x8006CD40`, increments `+0x7AA`, advances the pitch and may switch
/// to `0x80B77A70`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// medium - the angle arithmetic is literal; `0x8006CD40` is shown with no
/// argument in the export.
pub unsafe fn da_en_remocon_cannon_execute_state_waken(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let en = DEn::at(this);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    cannon.set_spin_angle(((cannon.spin_angle() as u16).wrapping_add(0x400)) as i16);
    let step = (cannon.turn_step() as u16) as i16 as i32 as u32;
    let done = call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x102) as u32,
        0xFFFF_8000,
        step,
    );
    if en.timer_0() == 0 && done != 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, rel(BURST_STATE_SECOND));
    }
}

/// Starts the control state: centres the aim, binds the change_mark clip on the body and guide,
/// places the guide, shows the start effect and sets the fire timer to 70.
///
/// # Original
/// - Ghidra: `FUN_80af3c80` at `0x80AF3C80` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3c80_FUN_80af3c80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`.
///
/// # Side effects
/// Writes `+0x102 = 0x8000`, `+0x7B8 = 13`, `+0x360 = 1` and `+0xB58 = 0x46`;
/// rebinds the `+0x8C4` clip; samples the cannon position through
/// [`remocon_cannon_mark_node_position_80af45b0`] and spawns the effect with its z forced to `5500.0`.
///
/// # Safety
/// The model holder and effect manager must be live.
///
/// # Confidence
/// medium - the stores and calls are literal; the stack block passed to
/// `0x8016C890` is typed as a vec3 from its use.
pub unsafe fn da_en_remocon_cannon_initialize_state_control(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    body.angle().set_y((0x8000 as u16) as i16);
    cannon.set_control_timer(0xD as i32);
    act.set_action_state(1);
    platform::in_frame(rel(0x80AF_2BF0u32), || da_en_remocon_cannon_set_body_color(this));

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(BURST_NAME_CHANGE_MARK));
    let mut clip_word = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        cannon.body_anm_addr(),
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        1,
    );
    let one = ro_f32(F_1);
    call2_f64(BANM_SET_RATE, one as f64, cannon.body_anm_addr());
    call3_f64(MDL_SET_ANM, one as f64, (this + 0x544) as u32, cannon.body_anm_addr());

    let mut position = GuestLocal::new([0u32; 3]);
    platform::in_frame(rel(0x80AF_45B0u32), || remocon_cannon_mark_node_position_80af45b0(position.as_mut_ptr() as usize, this));
    // observed: the export overwrites the third word with 0x80B313C8 (5500.0)
    // before spawning the effect.
    position[2] = ro_f32(F_5500).to_bits();
    call5(
        M_EF_CREATE_EFFECT,
        rel(BURST_NAME_EFFECT),
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );
    cannon.set_fire_timer(0x46 as i32);
}

/// Control state: plays the guide animation, counts the control timer down into the aim phase,
/// steers the aim toward the player's target with sound on each step, and moves to the fire state
/// when the fire timer ends.
///
/// # Original
/// - Ghidra: `FUN_80af3d60` at `0x80AF3D60` (524 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3d60_FUN_80af3d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, steer at `+0x7A4`/`+0x7A6`, spin at
///   `+0x7AA`, head at `+0xB54`.
///
/// # Side effects
/// Updates the guide matrix, the steer and spin angles, plays sounds `0x5F5`
/// and the tail sound, and may switch to `0x80B77AB0`.
///
/// # Safety
/// The actor, its holders and the player/effect tables must be valid.
///
/// # Confidence
/// medium - every branch and store is literal; three callees (`0x80AF3850`,
/// `0x800B3720`/`0x800B3750`) have inferred roles.
pub unsafe fn da_en_remocon_cannon_execute_state_control(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let refresh = platform::read_u32(cannon.body() as usize + 0x1C) as usize;
    call1(refresh, (this + 0x544) as u32);
    let state = act.action_state() as i32;
    let previous = (cannon.aim_angle() as u16) as i16;

    if state == 1 {
        platform::in_frame(rel(0x80AF_2520u32), || remocon_guide_bind_wait_clip_80af2520(cannon.guide_addr() as usize));
        act.set_action_state(2 as u32);
    } else if state == 2 {
        let timer = ((cannon.control_timer() as u32) as i32) - 1;
        cannon.set_control_timer((timer as u32) as i32);
        if timer < 1 {
            act.set_action_state(3 as u32);
        }
    } else if state == 3 {
        let steer = call1(rel(BURST_FN_80AF3850), this as u32) as i16;
        cannon.set_steer_angle((steer as u16) as i16);
        platform::in_frame(rel(0x80AF_3690u32), || remocon_cannon_step_aim_angle_80af3690(this, steer));
        let current = (cannon.aim_angle() as u16) as i16;

        if current < previous {
            cannon.set_spin_angle(((cannon.spin_angle() as u16).wrapping_sub(0x300)) as i16);
            let mut position = GuestLocal::new([0u32; 3]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
            call5(
                SND_OBJCT_CMN_MAP_HOLD_SOUND,
                platform::read_u32(BURST_DAT_80429D60),
                0x5F5,
                platform::read_u32(this),
                position.as_mut_ptr() as u32,
                0,
            );
            cannon.set_fire_timer(((((cannon.fire_timer() as u32) as i32) - 1) as u32) as i32);
        } else if previous < current {
            cannon.set_spin_angle(((cannon.spin_angle() as u16).wrapping_add(0x300)) as i16);
            let mut position = GuestLocal::new([0u32; 3]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, position.as_mut_ptr() as u32, body.pos().addr);
            call5(
                SND_OBJCT_CMN_MAP_HOLD_SOUND,
                platform::read_u32(BURST_DAT_80429D60),
                0x5F5,
                platform::read_u32(this),
                position.as_mut_ptr() as u32,
                0,
            );
            cannon.set_fire_timer(((((cannon.fire_timer() as u32) as i32) - 1) as u32) as i32);
        }

        call1(
            ABS,
            (current as i32 - previous as i32) as u32,
        );

        if ((cannon.fire_timer() as u32) as i32) == 0 {
            call3(
                D_GAME_COM_HIDE_FUKIDASHI_FOR_LEVEL,
                (cannon.bubble_id() as u32),
                0xF,
                0x3C,
            );
            cannon.set_fire_timer((((-1) as i32) as u32) as i32);
        }

        if platform::in_frame(rel(0x80AF_3350u32), || remocon_cannon_queue_head_player_pressed_two_80af3350(this)) != 0 {
            call6(
                D_QUAKE_START_SHOCK,
                platform::read_u32(BURST_DAT_8042A008),
                // observed: `lwz r0,0x778` / `extsb r4,r0`: the word's low byte.
                (cannon.slot_0() as u32) as u8 as i8 as i32 as u32,
                8,
                2,
                0,
                0,
            );
            if ((cannon.fire_timer() as u32) as i32) > 0 {
                call3(
                    D_GAME_COM_HIDE_FUKIDASHI_TEMPORARILY,
                    (cannon.bubble_id() as u32),
                    0xF,
                    0,
                );
            }
            cannon.set_bubble_id(0xFFFF_FFFFu32 as i32);
            let set_state =
                platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
            call2(set_state, this as u32, rel(BURST_STATE_THIRD));
        }
    }
}

/// Starts the fire state: samples the muzzle point, plays the sound and the shoot clip, emits the
/// two discharge effects and a coloured effect for the holding player, and clears the target flag.
///
/// # Original
/// - Ghidra: `FUN_80af3f70` at `0x80AF3F70` (452 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3f70_FUN_80af3f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads `this` from the
///   incoming `r3` (`mr r27,r3`).
///
/// # Arguments
/// * `this` - the cannon actor; the incoming `r3`.
///
/// # Side effects
/// Writes the sampled position at `+0x78C..+0x794`, `+0x360 = 1` and
/// `+0x888 = 0`; rebinds the `shoot` clip; spawns `Wm_mg_discharge01`,
/// `Wm_mg_discharge02` and the colour-specific `Wm_mg_discharge03_*`.
///
/// # Safety
/// The model holder and the effect manager must be live.
///
/// # Confidence
/// medium - the spawn sequence is literal; when the colour field is outside
/// 0..3 the export reuses the player pointer as the effect name, which is
/// preserved literally.
pub unsafe fn da_en_remocon_cannon_initialize_state_fire(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    en.set_timer_0(0);

    let mut sampled = GuestLocal::new([0u32; 3]);
    call2(rel(BURST_FN_80AF3570), sampled.as_mut_ptr() as u32, this as u32);
    cannon.fire_pos().set_x(f32::from_bits(sampled[0]));
    cannon.fire_pos().set_y(f32::from_bits(sampled[1]));
    cannon.fire_pos().set_z(f32::from_bits(sampled[2]));
    let mut world = GuestLocal::new([0u32; 3]);
    call2(D_AUDIO_CVT_SND_OBJCT_POS, world.as_mut_ptr() as u32, cannon.fire_pos().addr);
    call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(BURST_DAT_80429D60),
        0x5F6,
        world.as_mut_ptr() as u32,
        0,
    );

    act.set_action_state(1);
    let shoot = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(BURST_NAME_SHOOT));
    let mut shoot_word = GuestLocal::new([shoot]);
    call4(
        ANM_CHR_SET_ANM,
        cannon.body_anm_addr(),
        (this + 0x544) as u32,
        shoot_word.as_mut_ptr() as u32,
        1,
    );
    let one = ro_f32(F_1);
    call2_f64(BANM_SET_RATE, one as f64, cannon.body_anm_addr());
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0) as f64,
        (this + 0x544) as u32,
        cannon.body_anm_addr(),
    );

    let mut pos_sample = GuestLocal::new([0u32; 3]);
    call2(
        rel(BURST_FN_80AF3570),
        pos_sample.as_mut_ptr() as u32,
        this as u32,
    );
    let mut origin = GuestLocal::new([
        pos_sample[0],
        pos_sample[1],
        ro_f32(F_5500).to_bits(),
    ]);
    let mut rotation = GuestLocal::new([0u16; 3]);
    rotation[2] = ((cannon.steer_angle() as u16) as i16).wrapping_neg() as u16;

    call5(
        M_EF_CREATE_EFFECT,
        rel(BURST_NAME_DISCHARGE_01),
        0,
        origin.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        0,
    );
    call5(
        M_EF_CREATE_EFFECT,
        rel(BURST_NAME_DISCHARGE_02),
        0,
        origin.as_mut_ptr() as u32,
        rotation.as_mut_ptr() as u32,
        0,
    );

    let player = call1(DA_PY_MNG_GET_PLAYER, (cannon.slot_0() as u32)) as usize;
    let player_obj = DaPlBase::at(player as usize);
    if player != 0 {
        let colour = player_obj.unk_14d4();
        let mut name = player as u32;
        match colour {
            0 => name = rel(BURST_NAME_DISCHARGE_R),
            1 => name = rel(BURST_NAME_DISCHARGE_G),
            2 => name = rel(BURST_NAME_DISCHARGE_B),
            3 => name = rel(BURST_NAME_DISCHARGE_Y),
            _ => {}
        }
        call5(
            M_EF_CREATE_EFFECT,
            name,
            0,
            origin.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32,
            0,
        );
    }

    cannon.set_target_flag(0);
}

/// Fire state: when its timer runs out it fires the head of the queue; if the queue is then empty
/// it starts the fire-end wait, otherwise it retries after three frames.
///
/// # Original
/// - Ghidra: `FUN_80af4150` at `0x80AF4150` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4150_FUN_80af4150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; state at `+0x360`, timer at `+0x500`.
///
/// # Side effects
/// Updates the `+0x544` holder and may switch to `0x80B77AF0`.
///
/// # Safety
/// The holder and class vtable must be valid.
///
/// # Confidence
/// high - the two states, the timer values `3`/`0x78` and both transitions are
/// literal.
pub unsafe fn da_en_remocon_cannon_execute_state_fire(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let en = DEn::at(this);
    let act = DActor::at(this);
    let update = platform::read_u32(cannon.body() as usize + 0x1C) as usize;
    call1(update, (this + 0x544) as u32);
    let state = act.action_state() as i32;
    if state == 1 {
        if en.timer_0() == 0 {
            if platform::in_frame(rel(0x80AF_33A0u32), || remocon_cannon_fire_head_and_pop_80af33a0(this)) == 0 {
                en.set_timer_0(3);
            } else {
                en.set_timer_0(0x78);
                act.set_action_state(2);
            }
        }
    } else if state == 2 && en.timer_0() == 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, rel(BURST_STATE_FOURTH));
    }
}

/// Starts the fire-end state: zeroes the texture-pattern rate, binds the change_mark clip with a
/// three-frame blend and sets the body rate to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80af4210` at `0x80AF4210` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4210_FUN_80af4210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; cannon holder at `+0x898`, guide animation at `+0x8C4`.
///
/// # Side effects
/// Sets the rate and blend to `0.0`, rebinds `change_mark` and restores the
/// `1.0` blend.
///
/// # Safety
/// Both holders must be live.
///
/// # Confidence
/// medium - the calls and constants are literal; the two-mode pairing is
/// inferred from `0x801680E0`/`0x80169F80` usage elsewhere in this file.
pub unsafe fn da_en_remocon_cannon_initialize_state_fire_end(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let zero = ro_f32(F_0);
    call3_f64(ANM_TEX_PAT_SET_FRAME, zero as f64, cannon.tex_pat_addr(), 0);
    call3_f64(ANM_TEX_PAT_SET_RATE, zero as f64, cannon.tex_pat_addr(), 0);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + 0x540) as u32, rel(BURST_NAME_CHANGE_MARK));
    let mut clip_word = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        cannon.body_anm_addr(),
        (this + 0x544) as u32,
        clip_word.as_mut_ptr() as u32,
        3,
    );
    let one = ro_f32(F_1);
    call3_f64(MDL_SET_ANM, one as f64, (this + 0x544) as u32, cannon.body_anm_addr());
    call2_f64(BANM_SET_RATE, one as f64, cannon.body_anm_addr());
}

/// Recover state: turns the cannon back toward its rest angle at 1024 units per frame and returns
/// to the wait state once the timer is done and the turn is complete.
///
/// # Original
/// - Ghidra: `FUN_80af43c0` at `0x80AF43C0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af43c0_FUN_80af43c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - Actor; spin at `+0x7AA`, timer at `+0x500`, step at `+0x788`.
///
/// # Side effects
/// Calls `0x8006CD40`, decrements `+0x7AA`, advances the pitch and may switch
/// to `0x80B779F0`.
///
/// # Safety
/// `this` must be writable.
///
/// # Confidence
/// high - the mirrored arithmetic and the state switch are literal.
pub unsafe fn da_en_remocon_cannon_execute_state_recover(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let en = DEn::at(this);
    call1(D_BASE_ACTOR_POS_MOVE, this as u32);
    cannon.set_spin_angle(((cannon.spin_angle() as u16).wrapping_sub(0x400)) as i16);
    let step = (cannon.turn_step() as u16) as i16 as i32 as u32;
    let done = call3(S_LIB_CHASE_ANGLE, (this + 0x102) as u32, 0, step);
    if en.timer_0() == 0 && done != 0 {
        let set_state = platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize;
        call2(set_state, this as u32, rel(BURST_STATE_FIRST));
    }
}

/// Returns a clamped aim angle (within plus or minus 13500) for the head player's position, or 0
/// when no player is queued.
///
/// # Original
/// - Ghidra: `FUN_80af38b0` at `0x80AF38B0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af38b0_FUN_80af38b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x778` is the slot word handed to `0x800B3980` (`-1`
///   short-circuits to `0`).
///
/// # Returns
/// The scaled slot angle, clamped to `-13500..=13500`. Values inside the range
/// are returned untruncated, as the shipped `lwz` does.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// medium - the guard, both constants, the `2^52` conversion, the `1.4`
/// multiply and both clamps are literal; `0x800B3980`'s contract is inferred
/// from its callers in `game::bases`.
pub unsafe fn remocon_cannon_queue_head_player_angle_clamped_80af38b0(this: usize) -> u32 {
    let cannon = DaEnRemoconCannon::at(this);
    let slot = (cannon.slot_0() as u32);
    if slot == 0xFFFF_FFFF {
        return 0;
    }

    let raw = w136_call_f32x2_u32(
        W136_FN_800B3980,
        ro_f32(F_20),
        ro_f32(F_1_2),
        slot,
    );
    // observed: `extsh` + the `2^52 + 2^31` bias make the conversion exact, so
    // the value is the signed halfword returned by the callee.
    let scaled = ((raw as i16) as f32 * ro_f32(F_1_4)) as i32;

    let narrow = scaled as i16;
    if narrow > 13500 {
        return 13500;
    }
    if narrow < -13500 {
        return (-13500i32) as u32;
    }
    scaled as u32
}

// --- 128c.8 `0x80AF2CF0` four-player colour/position marker publisher --------

/// For each armed player in the field, places both effect parts at the player's position, sets
/// their two colours from the player's colour, and updates them.
///
/// # Original
/// - Ghidra: `FUN_80af2cf0` at `0x80AF2CF0` (624 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2cf0_FUN_80af2cf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the marker actor; `+0xB4C` the four slot bytes, `+0x8FC`/`+0xA24`
///   the two effect objects.
///
/// # Side effects
/// Six virtual calls per live slot and one position copy.
///
/// # Safety
/// Both effect objects, their vtables and the player table must be live.
///
/// # Confidence
/// high - the four colour words, both descriptor strings and the three virtual
/// slots are literal. The colour mode is read from the player, not the actor:
/// the raw stream loads it through `r31`, which the loop sets to the player
/// object at `0x80AF2D5C` (`docs/SPEC_WAVE145_ENEMIES.md` has this as `this`).
pub unsafe fn da_en_remocon_cannon_effect_discharge_tail(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let mut position = GuestLocal::new([0u32; 3]);
    let mut slot = 0usize;
    while slot < 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot as u32) as usize;
        let player_obj = DaPlBase::at(player as usize);
        let player_body = DBaseActor::at(player as usize);
        if player != 0
            && call2(DA_PL_BASE_IS_STATUS, player as u32, 0x7D) == 0
            && crate::game::layouts::DaEnRemoconCannon::at(this).slot_armed_0_at_u8(slot as usize) != 0
        {
            position[0] = player_body.pos().x().to_bits();
            position[1] = player_body.pos().y().to_bits();
            position[2] = ro_f32(F_5500_2).to_bits();

            let mut first = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
            let mut second = crate::platform::GuestLocal::<u32>::new( 0xFFFF_FFFFu32);
            // observed: `lwz r0,0x14D4(r31)` where `r31` is the player object
            // (`mr r31,r3` at `0x80AF2D5C`), so the colour mode is per player.
            let mode = (player_obj.unk_14d4() as i32);
            if mode == 0 {
                *first = 0xFFCC_DDFF;
                *second = 0xFF29_70FF;
            } else if mode == 1 {
                *first = 0xCCFF_CEFF;
                *second = 0x29FF_33FF;
            } else if mode == 2 {
                *first = 0x00FF_FFFF;
                *second = 0x006C_FFFF;
            } else if mode == 3 {
                *first = 0xFFFF_ACFF;
                *second = 0xFFFF_00FF;
            }

            let mut index = 0usize;
            while index < 2 {
                let object = if index == 0 { cannon.parts_addr() as usize } else { this + 0xA24 };
                let descriptor = if index == 0 {
                    rel(STR_WM_MG_DISCHARGETAIL01)
                } else {
                    rel(STR_WM_MG_DISCHARGETAIL02)
                };
                let vtable = platform::read_u32(object) as usize;
                call6(
                    platform::read_u32(vtable + 0xA0) as usize,
                    object as u32,
                    descriptor as u32,
                    0,
                    position.as_ptr() as u32,
                    0,
                    0,
                );
                call5(
                    platform::read_u32(vtable + 0x5C) as usize,
                    object as u32,
                    (first.as_ptr() as *const u32) as u32,
                    (second.as_ptr() as *const u32) as u32,
                    0,
                    3,
                );
                call5(
                    platform::read_u32(vtable + 0x60) as usize,
                    object as u32,
                    *first & 0xFF,
                    *second & 0xFF,
                    0,
                    3,
                );
                index += 1;
            }
        }
        slot += 1;
    }
}

// --- 133b.13 `0x80AF3400` player-slot launch ---------------------------------

/// Aims a player's cannon shot from the aim angle and the body radius, sends the Dokan end-demo
/// call, and arms that player's slot.
///
/// # Original
/// - Ghidra: `FUN_80af3400` at `0x80AF3400` (308 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3400_FUN_80af3400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the launcher; `+0x78C` the attachment record, `+0x7A4` the launch
///   angle, `+4` the radius selector word.
/// - `slot`: player slot index (incoming `r4`).
///
/// # Side effects
/// Attaches, sets two motion values, requests sound `142` and raises one flag
/// byte in the `+0xB4C` table.
///
/// # Safety
/// The slot must resolve to a live player and the `+0x60` vtable slot `+0x6C`
/// must return a valid index pointer.
///
/// # Confidence
/// medium - the radius table, the `qr3` widen, the `1/256` scale and both trig
/// calls are literal; the contracts of `0x8013FAA0` and `0x80146E20` and the
/// meaning of the four radius words are `// inferred:`.
pub unsafe fn da_en_remocon_cannon_fire_player(this: usize, slot: u32) {
    let cannon = DaEnRemoconCannon::at(this);
    let player = call1(DA_PY_MNG_GET_PLAYER, slot) as usize;
    if player == 0 {
        return;
    }

    call2(D_AC_PY_END_DEMO_DOKAN_CANNON, player as u32, cannon.fire_pos().addr);

    let radius_index = (cannon.unk_4() & 3) as usize;
    let radius = read_f32(rel(F_15) + radius_index * 4);
    let angle = (cannon.aim_angle() as u16) as f32 * ro_f32(F_0_003906);
    let sine = w141_sin16(angle);
    let cosine = w141_cos16(angle);

    w151_motion_pair(
        D_AC_PY_SET_CANNON_JUMP,
        player as u32,
        1000,
        radius * cosine,
        radius * sine,
    );
    call2(DA_PL_BASE_ON_STATUS, player as u32, 0x8E);

    let index = call1(vmethod(player, 0x60, 0x6C), player as u32) as usize;
    let offset = platform::read_u8(index) as i8 as i32;
    platform::write_u8(
        (this as i32 + 0xB4C + offset) as u32 as usize,
        1,
    );
}

// --- 134b.10 `0x80AF2400` `Wm_en_burst_m` cannon placement -------------------

/// Puts the guide into its shooting state: sets its texture-pattern rate from the player's colour
/// and binds the guide_st clip.
///
/// # Original
/// - Ghidra: `FUN_80af2400` at `0x80AF2400` (284 bytes; the `blr` at
///   `0x80AF251C` is one word past the TSV extent)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2400_FUN_80af2400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the cannon actor; `+0x80` the cannon holder, `+0x44` the guide
///   holder and `+4` the model root.
/// - `player`: player slot passed to `0x8005F900`.
///
/// # Side effects
/// Writes the `+0x80`/`+0x44` animation state and binds the guide clip.
///
/// # Safety
/// Both holders must be live; `player` must be a legal slot.
///
/// # Confidence
/// high - all four rates, both clip calls and the `guide_st` name are literal;
/// the sole open item was the four-byte-early extent, and the trailing `blr`
/// belongs to this body.
pub unsafe fn da_en_remocon_cannon_setup_guide(actor: usize, player: u32) {
    let target = call1(DA_PY_MNG_GET_PLAYER, player) as usize;
    let target_obj = RemoconCannonTarget::at(target as usize);
    let mut rate = ro_f32(F_0_2);

    if target != 0 {
        match target_obj.unk_14d4() {
            1 => rate = ro_f32(F_1_3),
            2 => rate = ro_f32(F_2_2),
            3 => rate = ro_f32(F_3_2),
            _ => {}
        }
        call3(ANM_TEX_PAT_SET_PLAY_MODE, RemoconGuide::at(actor).tex_pat_addr(), 1, 0);
        call3_f64(
            MDL_SET_ANM,
            ro_f32(F_0_2) as f64,
            RemoconGuide::at(actor).model_addr(),
            RemoconGuide::at(actor).tex_pat_addr(),
        );
        call3_f64(ANM_TEX_PAT_SET_FRAME, rate as f64, RemoconGuide::at(actor).tex_pat_addr(), 0);
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_0_2) as f64,
            RemoconGuide::at(actor).tex_pat_addr(),
            0,
        );
    }

    let mut clip = GuestLocal::new([call2(RES_FILE_GET_RES_ANM_CHR, actor as u32, rel(STR_GUIDE_ST) as u32)]);
    call4(
        ANM_CHR_SET_ANM,
        RemoconGuide::at(actor).anm_addr(),
        RemoconGuide::at(actor).model_addr(),
        clip.as_mut_ptr() as u32,
        1,
    );
    call2_f64(
        BANM_SET_RATE,
        ro_f32(F_1_3) as f64,
        RemoconGuide::at(actor).anm_addr(),
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_0_2) as f64,
        RemoconGuide::at(actor).model_addr(),
        RemoconGuide::at(actor).anm_addr(),
    );
}

// --- 136b.8 `0x80AF3570` cannon guide world position -------------------------

/// Writes a point 32 units from the cannon's muzzle base at the aim angle into the out vector,
/// using the sine for the first component and the cosine for the second.
///
/// # Original
/// - Ghidra: `FUN_80af3570` at `0x80AF3570` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3570_FUN_80af3570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: writable three-float destination.
/// - `src`: the cannon guide; `+0x798`/`+0x79C`/`+0x7A0` the origin and
///   `+0x7A4` the angle in turns.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must be writable and `src` must cover `+0x7A8`.
///
/// # Confidence
/// high - both `qr3` widens, the `32.0` radius and the three stores are
/// literal; the trig helpers are already translated.
pub unsafe fn da_en_remocon_cannon_calc_tilt_pos(out: usize, src: usize) {
    let src_obj = RemoconCannonSrc::at(src);
    let turns = src_obj.unk_7a4() as f32 * ro_f32(F_0_003906_2);
    let sine = w141_sin16(turns);
    let cosine = w141_cos16(turns);
    let radius = ro_f32(F_32);

    // observed: the stores run `+8`, `+0`, `+4`.
    write_f32(out + 8, src_obj.unk_7a0());
    write_f32(out, src_obj.unk_798() + radius * sine);
    write_f32(out + 4, src_obj.unk_79c() + radius * cosine);
}

// --- 136c.5 `0x80AF42C0` cannon-sweep tail helper ----------------------------

/// Fire-end state: once the wait has run out and the model animation has stopped, returns to the
/// wait state and clears the latch.
///
/// # Original
/// - Ghidra: `FUN_80af42c0` at `0x80AF42C0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af42c0_FUN_80af42c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the pointer-cannon actor; `+0x544` the animation owner, `+0x7A4`
///   the guide angle, `+0x8C4` the controller.
///
/// # Side effects
/// Advances `+0x7A4`, may dispatch one BSS state object and clears `+0xB50`.
///
/// # Safety
/// The owner vtable and the controller must be live.
///
/// # Confidence
/// medium - the two conditions and the two stores are literal; `0x80AF3840`
/// has no export row and is decoded as the 16-byte `0x8015F4F0` tail thunk
/// (`extsh r4` / `li r5,0x400` / `+0x7A4`).
pub unsafe fn da_en_remocon_cannon_execute_state_fire_end(this: usize) {
    let cannon = DaEnRemoconCannon::at(this);
    let owner = cannon.body() as usize;
    let owner_obj = RemoconCannonOwner::at(owner as usize);
    call1(owner_obj.unk_1c() as usize, (this + 0x544) as u32);

    let arrived = call2(rel(W154_FN_80AF3840), this as u32, 0);
    if arrived != 0 && call1(FANM_IS_STOP, cannon.body_anm_addr()) != 0 {
        w130_state_call(this, rel(STATE_WAIT));
        cannon.set_latched(0);
    }
}

// --- 137c.2 `0x80AF3850` burst-cannon steer-target snap ---------------------

/// Returns the aim angle for the head player, rounded to the nearest 800-unit step.
///
/// # Original
/// - Ghidra: `FUN_80af3850` at `0x80AF3850` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3850_FUN_80af3850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x778` is the controller-id ring read by
///   [`remocon_cannon_queue_head_player_angle_clamped_80af38b0`].
///
/// # Returns
/// The steer target as a sign-extended `s16` angle in the same units as
/// `+0x7A4`: a multiple of `800`.
///
/// # Side effects
/// None. The call to [`remocon_cannon_queue_head_player_angle_clamped_80af38b0`] only reads the actor and its controller
/// record.
///
/// # Safety
/// `this` and the `+0x778` slot must be live.
///
/// # Confidence
/// high - the bias, the reciprocal multiply, the sign fix and the final `extsh`
/// are literal, and the only callee is translated ([`remocon_cannon_queue_head_player_angle_clamped_80af38b0`]).
pub unsafe fn remocon_cannon_aim_angle_rounded_800_80af3850(this: usize) -> i32 {
    // observed: `bl 0x80AF38B0` then `extsh r0,r0` on the `r3` result.
    let value = (platform::in_frame(rel(0x80AF_38B0u32), || remocon_cannon_queue_head_player_angle_clamped_80af38b0(this)) as u16) as i16;
    // observed: `addi r0,r3,-400` / `addi r0,r3,400` with `blt` between them.
    let biased = if value < 0 {
        value.wrapping_sub(400)
    } else {
        value.wrapping_add(400)
    };
    // observed: `mulhw` with `0x51EB851F`, `srawi 8`, plus one for a negative
    // quotient - that is exactly a truncating divide by 800.
    let quotient = (biased as i32) / 800;
    // observed: `mulli r0,r0,800` then `extsh r3,r0`.
    ((quotient * 800) as u16 as i16) as i32
}

// --- 137f.2 `0x80AF3840` guide-angle step thunk -----------------------------

/// Turns the aim angle toward the given angle at 400 units per step.
///
/// # Original
/// - Ghidra: `FUN_80af3840` at `0x80AF3840` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af3840_FUN_80af3840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x7A4` is the current guide angle (`s16`).
/// - `angle`: the target angle; only the low 16 bits are used and they are
///   sign-extended.
///
/// # Returns
/// The helper's `r3` verdict.
///
/// # Safety
/// `this + 0x7A4` must be a valid `s16` angle word.
///
/// # Confidence
/// medium - the four instructions are literal; the callee's argument roles are
/// inferred from the `(s16*, s16, size)` shape and its callers.
pub unsafe fn da_en_remocon_cannon_undef_80a964e0(this: usize, angle: i32) -> u32 {
    // observed: `extsh r4,r4` / `li r5,400` / `addi r3,r3,0x7A4`.
    let halfword = (angle as u16) as i16;
    call3(
        S_LIB_CHASE_ANGLE,
        (this + 0x7A4) as u32,
        (halfword as i32) as u32,
        400,
    )
}


/// Destroys a state object with its destructor and frees it when the mode is positive; returns the
/// object.
///
/// # Original
/// - Ghidra: `FUN_80af4bf0` at `0x80AF4BF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4bf0_FUN_80af4bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the guard, the comma-operator order and both calls are literal.
pub unsafe fn s_f_state_virtual_id_da_en_remocon_cannon_destruct(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(S_STATE_ID_DT, state as u32, 0);
        if mode > 0 {
            call1(DL, state as u32);
        }
    }
    state
}

/// Calls one interface slot of the object passed as param_1, using param_2 as the argument.
///
/// # Original
/// - Ghidra: `FUN_80af4d10` at `0x80AF4D10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4d10_FUN_80af4d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_remocon_cannon_execute_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Calls a second interface slot of the object passed as param_1, using param_2 as the argument.
///
/// # Original
/// - Ghidra: `FUN_80af4d40` at `0x80AF4D40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af4d40_FUN_80af4d40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn s_f_state_id_da_en_remocon_cannon_finalize_state(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Constructs a new Remocon cannon actor: the enemy base, heap, model, animation holders, the two
/// background chains, the guide and the two effect parts; returns the new actor or 0.
///
/// # Original
/// - Ghidra: `FUN_80af20f0` at `0x80AF20F0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af20f0_FUN_80af20f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the unused `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The image ends `mr r3,r27` /
///   `bl _restgpr_26`, so the `this` the old `call1` passed to the helper is the
///   return value.
///
/// # Returns
/// The newly allocated actor, or `0` when `0x801628C0` failed.
///
/// # Side effects
/// Allocates one actor, writes its class vtable at `+0x60`, four embedded
/// holders and the two-element container at `+0x8FC`.
///
/// # Safety
/// Requires the `main.dol` allocator and the REL data section to be mapped.
///
/// # Confidence
/// high - every allocation, initialiser and vtable store is literal.
pub unsafe fn da_en_remocon_cannon_c_class_init_80af20f0() -> usize {
    let this = call1(F_BASE_NW, 0xB60) as usize;
    let remocon_cannon = DaEnRemoconCannon::at(this as usize);
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + crate::game::layouts::DaEnRemoconCannon::OFFSET_VPTR, rel(BURST_VT_CLASS));
        call1(D_HEAP_ALLOCATOR_CT, remocon_cannon.heap_alloc_addr());
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_res_file(0);
        call1(MDL_CT, (this + DaEnRemoconCannon::OFFSET_BODY) as u32);
        remocon_cannon.set_unk_584(BURST_ANIM_VT_TEMP);
        remocon_cannon.set_unk_588(0);
        remocon_cannon.set_unk_58c(0);
        call1(M_ALLOCATOR_CT, remocon_cannon.unk_590_addr());
        remocon_cannon.set_unk_584(BURST_ANIM_VT_HOLDER);
        remocon_cannon.set_unk_5ac(0);
        call1(D_BG_CTR_CT, remocon_cannon.bg_ctr_a_addr());
        call1(D_BG_CTR_CT, remocon_cannon.bg_ctr_b_addr());
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_aim_angle(0);
        platform::write_u32(remocon_cannon.guide_addr() as usize, 0);
        call1(MDL_CT, remocon_cannon.unk_7c0_addr());
        call1(FANM_CT, (this + DaEnRemoconCannon::OFFSET_UNK_800) as u32);
        remocon_cannon.set_unk_800(rel(BURST_VT_SUB));
        remocon_cannon.set_unk_838(0);
        remocon_cannon.set_unk_83c(BURST_ANIM_VT_TEMP);
        remocon_cannon.set_unk_840(0);
        remocon_cannon.set_unk_844(0);
        call1(M_ALLOCATOR_CT, remocon_cannon.unk_848_addr());
        remocon_cannon.set_unk_83c(BURST_ANIM_VT_SECOND);
        remocon_cannon.set_unk_864(0);
        remocon_cannon.set_unk_88c(rel(BURST_VT_CALLBACK));
        remocon_cannon.set_unk_890(this as u32);
        crate::game::layouts::DaEnRemoconCannon::at(this as usize).set_texpat_res(0);
        platform::write_u32(remocon_cannon.tex_pat_addr() as usize, BURST_ANIM_VT_TEMP);
        remocon_cannon.set_unk_89c(0);
        remocon_cannon.set_unk_8a0(0);
        call1(M_ALLOCATOR_CT, remocon_cannon.unk_8a4_addr());
        platform::write_u32(remocon_cannon.tex_pat_addr() as usize, BURST_ANIM_VT_SECOND);
        remocon_cannon.set_unk_8c0(0);
        call1(FANM_CT, remocon_cannon.body_anm_addr());
        platform::write_u32(remocon_cannon.body_anm_addr() as usize, rel(BURST_VT_SUB));
        call5(
            CONSTRUCT_ARRAY,
            remocon_cannon.parts_addr(),
            rel(BURST_FN_80AF2290) as u32,
            rel(0x80A0_5DF0),
            0x128,
            2,
        );
    }
    this
}

/// Constructs one of the cannon's effect parts: runs the effect base constructor, sets its vtable
/// and clears its motion fields.
///
/// # Original
/// - Ghidra: `FUN_80af2290` at `0x80AF2290` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af2290_FUN_80af2290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - uninitialised `0x128`-byte sub-object.
///
/// # Returns
/// `this`, so the container constructor can chain it.
///
/// # Side effects
/// Installs vtable `0x80329958` at `+0x00` and clears `+0x114..+0x124`.
///
/// # Safety
/// `this` must be writable for `0x128` bytes.
///
/// # Confidence
/// high - the vtable store and the six constant stores are literal.
pub unsafe fn remocon_part_ctor_80af2290(this: usize) -> usize {
    // observed 0x80AF2290: the export prints `func_0x802d7aa0()`, but `r3`
    // still holds `this`, which `0x802D7AA0` initialises as its object.
    call1(EFFECT_CT, this as u32);
    RemoconPart::at(this).set_vtable(BURST_SUB_VT);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(0));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(0));
    RemoconPart::at(this).set_unk_11c(0);
    RemoconPart::at(this).set_unk_11d(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_flags_120(0);
    RemoconPart::at(this).set_unk_124(0);
    this
}

/// Creates the guide: loads the MG_remo_cannon model and guide animations, attaches them to the
/// cannon's heap and sets the guide's scale to 1.0.
///
/// # Original
/// - Ghidra: `FUN_80af22f0` at `0x80AF22F0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af22f0_FUN_80af22f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - cannon sub-object; model pointer lands at `+0x00`.
/// * `holder` - parent model holder passed to the binders.
///
/// # Side effects
/// Loads `g3d/MG_remo_cannon.brres`, binds the `MG_remo_cannon_guide` node and
/// the `guide_wait` clip, and writes `1.0f` at `+0xC0..+0xC8`.
///
/// # Safety
/// `this` and `holder` must be valid mapped objects.
///
/// # Confidence
/// medium - the calls and stores are literal; the role of the `+0xC0` triple
/// is inferred to be an animation blend triple.
pub unsafe fn remocon_guide_create_80af22f0(this: usize, holder: usize) {
    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(BURST_DAT_8042A038).wrapping_add(4),
        rel(BURST_NAME_MODEL),
        rel(BURST_MODEL_RESOURCE),
    );
    platform::write_u32(this, resource);
    let guide = call2(RES_FILE_GET_RES_MDL, this as u32, rel(BURST_NAME_GUIDE));
    let mut guide_word = GuestLocal::new([guide]);
    call6(
        MDL_CREATE,
        RemoconGuide::at(this).model_addr(),
        guide_word.as_mut_ptr() as u32,
        holder as u32,
        0x23,
        1,
        0,
    );
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, this as u32, rel(BURST_NAME_GUIDE_WAIT));
    let mut clip_pair = GuestLocal::new([guide, clip]);
    call5(
        ANM_CHR_CREATE,
        RemoconGuide::at(this).anm_addr(),
        clip_pair.as_mut_ptr() as u32,
        clip_pair.as_mut_ptr().add(1) as u32,
        holder as u32,
        0,
    );
    let node = call2(RES_FILE_GET_RES_ANM_TEX_PAT, this as u32, rel(BURST_NAME_GUIDE));
    RemoconGuide::at(this).set_tex_pat_res(node);
    let mut node_pair = GuestLocal::new([guide, node]);
    let mut node_word = GuestLocal::new([node]);
    call6(
        ANM_TEX_PAT_CREATE,
        RemoconGuide::at(this).tex_pat_addr(),
        node_pair.as_mut_ptr() as u32,
        node_word.as_mut_ptr() as u32,
        holder as u32,
        0,
        1,
    );
    let one = ro_f32(F_1);
    crate::game::layouts::DBaseActor::at(this as usize).prev_pos().set_z(one);
    crate::game::layouts::DBaseActor::at(this as usize).pos_change().set_x(one);
    crate::game::layouts::DBaseActor::at(this as usize).pos_change().set_y(one);
}

/// Writes the world position of the model's mark node into the out vector.
///
/// # Original
/// - Ghidra: `FUN_80af45b0` at `0x80AF45B0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af45b0_FUN_80af45b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `out` - twelve-byte output vector.
/// * `actor` - Actor; model holder at `+0x544`.
///
/// # Side effects
/// Writes `out`; looks up the `mark` node and uses its `+0xC` index.
///
/// # Safety
/// `out` must be writable and the model holder live.
///
/// # Confidence
/// medium - the call chain is literal; the `+0xC` field is used as the node
/// index, which is the only reading consistent with the following sample call.
pub unsafe fn remocon_cannon_mark_node_position_80af45b0(out: usize, actor: usize) {
    let mut holder = GuestLocal::new(call1(BMDL_GET_RES_MDL, (actor + DaEnRemoconCannon::OFFSET_BODY) as u32));
    let node = call2(
        RES_MDL_GET_RES_NODE,
        holder.as_mut_ptr() as u32,
        rel(BURST_NAME_MARK),
    ) as usize;
    let rec_node = AgModelNode::at(node as usize);
    let index = if node == 0 {
        0
    } else {
        rec_node.unk_c()
    };
    let mut matrix = GuestLocal::new([0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        (actor + DaEnRemoconCannon::OFFSET_BODY) as u32,
        index,
        matrix.as_mut_ptr() as u32,
    );
    call2(M_MTX_MULT_VEC_ZERO, matrix.as_mut_ptr() as u32, out as u32);
}

/// State `Recover`, entry: sets the speeds `+0xE8..+0xF0`, the frame count
/// `+0x500` and the turn step `+0x788` (half a turn, `0x8000`, over that count).
///
/// # Original
/// - Address: `0x80AF4350` (`d_enemiesNP`), 88 bytes.
/// - Listing: `tools/disasm-ppc.js`.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_remocon_cannon_initialize_state_recover(this: usize) {
    let speed = crate::platform::read_f32(crate::platform::rel(0x80B3_1378));
    let distance = crate::platform::read_f32(crate::platform::rel(0x80B3_13E8));
    let zero = crate::platform::read_f32(crate::platform::rel(0x80B3_13A0));
    crate::platform::write_f32(this + 0xE8, zero);
    crate::platform::write_f32(this + 0xEC, -speed);
    crate::platform::write_f32(this + 0xF0, zero);
    let frames = (distance / speed) as i32 as u16;
    crate::platform::write_u16(this + 0x500, frames);
    // `divw` leaves an undefined result for a zero count.
    let step = 0x8000_i32.checked_div(i32::from(frames as i16)).unwrap_or(0);
    crate::platform::write_u16(this + 0x788, step as u16);
}
