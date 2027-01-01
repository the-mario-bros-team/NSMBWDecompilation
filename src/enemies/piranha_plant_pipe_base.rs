//! daEnDpakkunBase_c: shared base of the piranha plant (pakkun) that sits in a warp pipe; base class dEn_c, its own fields start at 0x524.
//! It loads g3d/pakkun.brres and the dokan_attack clip and builds the model and animation (da_en_dpakkun_base_create_mdl).
//! Per frame it computes the model transform and joints (calc_mdl, calc_jnt); the death states are die_vanish and die_ice_break.
//! Player contact goes through hit_callback_fire, which starts the kill; check_quake_death tests the player corners against the bounds.
//! The s_f_state_* functions and the node-callback destructor act on state and callback objects, not on the actor.
//! Start reading at da_en_dpakkun_base_create_mdl, then calc_mdl and hit_callback_fire.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl802EE538, Tbl803533C0};
use crate::game::layouts::{ChainNode};
use crate::game::layouts::{ContactPlayer, ContactRecord, DBaseActor, DEn, DaEnDpakkunBase};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{GAME_HEAP, D_ACTOR_CHANGE_POS_ANGLE, D_ACTOR_SET_SOFT_LIGHT_ENEMY, D_HEAP_ALLOCATOR_CREATE_FRM_HEAP, D_AUDIO_CVT_SND_OBJCT_POS, D_RES_GET_RES, S_STATE_ID_DT, ANM_CHR_CREATE, BMDL_GET_NODE_WORLD_MTX, MDL_CREATE, SCN_LEAF_SET_SCALE, SCN_LEAF_SET_LOCAL_MTX, SCN_LEAF_CALC, M_MTX_XROT_M, M_MTX_YROT_M, M_MTX_ZROT_M, RES_FILE_GET_RES_MDL, RES_FILE_GET_RES_ANM_CHR, D_BASE_ACTOR_GET_CENTER_POS, D_EN_POS_MOVE, PSMTX_CONCAT, PSMTX_TRANS, DL, STRCMP, STRRCHR, D_BASE_ACTOR_CALC_SPEED_Y, DA_PY_MNG_GET_PLAYER, D_CC_DT, MDL_DT, M_EF_CREATE_EFFECT, FANM_DT, D_HEAP_ALLOCATOR_DT, D_EN_DT, F_BASE_DL};
use crate::ui::hud::*;
use super::common_ag::*;


/// Deleting destructor for the node-callback helper: it releases its own storage when the delete
/// flag is positive and returns itself.
///
/// # Original
/// - Ghidra: `FUN_800282a0` at `0x800282A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800282a0_FUN_800282a0.c`
///
/// # Arguments
/// - `this`: the member sub-object (may be null).
/// - `flag`: delete flag; `1` releases the storage, `0` only returns.
///
/// # Returns
/// `this`, as the C++ deleting-destructor ABI requires.
///
/// # Side effects
/// At most one `0x802B9280` release.
///
/// # Safety
/// `this` must be null or a live allocation from the same allocator.
///
/// # Confidence
/// high - the two compare/branch pairs and the release call are literal.
pub unsafe fn da_en_dpakkun_base_c_node_callback_destruct(this: usize, flag: i32) -> usize {
    if this != 0 && flag > 0 {
        platform::call1(DL, p32(this));
    }
    this
}

/// Tears down the player object, the animation, the model and the heap, then the base actor, and
/// frees the actor when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_800282e0` at `0x800282E0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800282e0_FUN_800282e0.c`
///
/// # Arguments
/// - `this`: the actor (may be null).
/// - `flag`: delete flag; `> 0` releases the object after teardown.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Four member destructors, one base destructor and, on a positive flag, one
/// `0x80162920` release.
///
/// # Safety
/// `this` must be null or a live actor; every member must have been built by
/// [`da_en_dfpakkun_construct`].
///
/// # Confidence
/// high - the guard, the four `-1` flags and the call order are literal.
pub unsafe fn da_en_dpakkun_base_destruct(this: usize, flag: i32) -> usize {
    let pakkun = DaEnDpakkunBase::at(this);
    if this != 0 {
        platform::call2(D_CC_DT, p32(pakkun.unk_600_addr() as usize), 0xFFFF_FFFF);
        // observed: the original tests the computed member address, so the
        // inner call is skipped only for the degenerate `this == -0x584`.
        if pakkun.anim_addr() as usize != 0 {
            platform::call2(FANM_DT, p32(pakkun.anim_addr() as usize), 0);
        }
        platform::call2(MDL_DT, p32(pakkun.model_addr() as usize), 0xFFFF_FFFF);
        platform::call2(D_HEAP_ALLOCATOR_DT, p32(pakkun.heap_addr() as usize), 0xFFFF_FFFF);
        platform::call2(D_EN_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(F_BASE_DL, p32(this));
        }
    }
    this
}

/// Creates the heap, asks the class object of the actor to run its virtual method on the actor,
/// then releases the heap.
///
/// # Original
/// - Ghidra: `FUN_8002cd10` at `0x8002CD10` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cd10_FUN_8002cd10.c`
///
/// # Arguments
/// - `this`: burst scene with the buffer at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the buffer, invokes one virtual method and detaches the buffer.
///
/// # Safety
/// `+0x60` must be a live object with a `+0x2D4` slot and `+0x524` a buffer
/// accepted by both callees.
///
/// # Confidence
/// medium - all calls, operands and the slot index are literal; the buffer's
/// role and the `GAME_HEAP` argument are unnamed.
pub unsafe fn da_en_dpakkun_base_allocate(this: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(pakkun.heap_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP as usize),
        0,
        0x20,
    );
    let release = vtable_method(this, 0x60, 0x2D4);
    platform::call1(release, p32(this));
    platform::call1(THUNK_8016A8E0, p32(pakkun.heap_addr() as usize));
}

/// Loads the pakkun archive, resolves the pakkun model and the dokan_attack clip, and binds both to
/// the model and animation records using the heap.
///
/// # Original
/// - Ghidra: `FUN_8002cd70` at `0x8002CD70` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cd70_FUN_8002cd70.c`
///
/// # Arguments
/// - `this`: burst scene; archive `+0x540`, records `+0x544`/`+0x584`,
///   buffer `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, writes `+0x540` and fills both model records.
///
/// # Safety
/// `+0x524` must be the cleared buffer, the archive root at
/// `SDA_BASE - 0x5648` must be loaded, and both records must accept the
/// six-/five-operand bindings.
///
/// # Confidence
/// medium - every load, offset, immediate and call is literal; the inline
/// `.sdata` name `0x80427860` is passed by address (not a name-table pointer),
/// and the `0x820` flag word is identified only from its call shape.
pub unsafe fn da_en_dpakkun_base_create_mdl(this: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        p32(NAME_PAKKUN_D),
        p32(S_G3D_PAKKUN_BRRES_D),
    );
    pakkun.set_pakkun_res(archive);

    let mut model = GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(this + 0x540), p32(NAME_PAKKUN_D)));
    platform::call6(
        MDL_CREATE,
        p32(pakkun.model_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(pakkun.heap_addr() as usize),
        0x820,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(pakkun.model_addr() as usize));

    let mut animation = GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + 0x540), p32(S_DOKAN_ATTACK_D)));
    platform::call5(
        ANM_CHR_CREATE,
        p32(pakkun.anim_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(animation.as_mut_ptr() as usize),
        p32(pakkun.heap_addr() as usize),
        0,
    );
}

/// Resets the player object only when the phase is 2, then runs the shared base post-execute with
/// the phase.
///
/// # Original
/// - Ghidra: `FUN_8002cf80` at `0x8002CF80` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cf80_FUN_8002cf80.c`
///
/// # Arguments
/// - `this`: burst scene with the player at `+0x600`.
/// - `phase`: phase selector; only `2` takes the reset arm.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May reset the animation player and runs the shared scene update.
///
/// # Safety
/// `+0x600` must be a live animation player.
///
/// # Confidence
/// high - the comparison, the guard and both calls are literal.
pub unsafe fn da_en_dpakkun_base_post_execute(this: usize, phase: u32) {
    let pakkun = DaEnDpakkunBase::at(this);
    if phase == 2 {
        platform::call1(FN_8008C2C0_D, p32(pakkun.unk_600_addr() as usize));
    }
    platform::call2(FN_80095480_D, p32(this), phase);
}

/// Returns 1 when the base pre-draw passes and the state query answers zero, and 0 otherwise.
///
/// # Original
/// - Ghidra: `FUN_8002cfd0` at `0x8002CFD0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002cfd0_FUN_8002cfd0.c`
///
/// # Arguments
/// - `this`: burst scene with the manager at `+0x394`.
///
/// # Returns
/// `1` when the query answered zero, `0` otherwise (and `0` when the gate
/// failed).
///
/// # Side effects
/// Two virtual calls.
///
/// # Safety
/// `+0x394` must be a live manager with slots `+0x28`/`+0x14`, and the object
/// returned by `+0x28` must carry a vtable with slot `+0x14`.
///
/// # Confidence
/// medium - the guards, slots and record address are literal; the meaning of
/// the returned flag is inferred from the `clz` normalisation, and Ghidra's
/// `FUN_800954a0()` prints no operand although `r3` still holds `this`.
pub unsafe fn da_en_dpakkun_base_pre_draw(this: usize) -> u32 {
    if platform::call1(FN_800954A0_D, p32(this)) == 0 {
        return 0;
    }
    let query = platform::call1(vtable_method(this, 0x394, 0x28), p32(this + 0x394)) as usize;
    let answer = platform::call2(vtable_method(query, 0, 0x14), p32(query), DAT_8035324C);
    (answer == 0) as u32
}

/// Builds the model transform from the actor position and angles, lifts it by 8.0 or 16.0 depending
/// on the state query, applies the rot_z angle, and updates the model and its joints.
///
/// # Original
/// - Ghidra: `FUN_8002d0c0` at `0x8002D0C0` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d0c0_FUN_8002d0c0.c`
///
/// # Arguments
/// - `this`: burst scene with position `+0xAC`, angles `+0x100`, sprite record
///   `+0x7C`, emitter `+0x544`, manager `+0x394` and the `+0x6D4` halfword.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Normalises the angle triple on the stack, emits two translation matrices,
/// writes four angles and rebinds the sprite record.
///
/// # Safety
/// `+0x7C` must be a live sprite record, `+0x544` a live emitter and `+0x394`
/// a manager whose `+0x28`/`+0x14` chain is valid.
///
/// # Confidence
/// medium - every load, store, matrix and call is literal, including the
/// `16.0`/`8.0` selection; the NW4R helper roles and the meaning of the
/// manager flag are inferred from their call shapes.
pub unsafe fn da_en_dpakkun_base_calc_mdl(this: usize) {
    let pos = DBaseActor::at(this).pos();
    let pakkun = DaEnDpakkunBase::at(this);
    let mut position = GuestLocal::new([
        pos.x(),
        pos.y(),
        pos.z(),
    ]);
    let mut angles = GuestLocal::new([
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;
    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);

    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(this + 0x7C),
    );

    let query = platform::call1(vtable_method(this, 0x394, 0x28), p32(this + 0x394)) as usize;
    let answer = platform::call2(vtable_method(query, 0, 0x14), p32(query), W204_RECORD_5334C);
    let zero = read_f32(F32_SDA2_ZERO_7C70_D);
    let lift = if answer != 0 {
        read_f32(F32_SDA2_8_7C68_D)
    } else {
        read_f32(F32_SDA2_16_7C6C_D)
    };

    let mut third = GuestLocal::new([angles[2]]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(this + 0x7C),
        p32(third.as_mut_ptr() as usize),
    );

    let mut up = GuestLocal::new([0u32; 12]);
    call_3f_1u(
        PSMTX_TRANS,
        zero,
        lift,
        zero,
        p32(up.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(this + 0x7C),
        p32(up.as_mut_ptr() as usize),
        p32(this + 0x7C),
    );

    let mut extra = GuestLocal::new([(pakkun.rot_z() as u16)]);
    platform::call2(
        M_MTX_ZROT_M,
        p32(this + 0x7C),
        p32(extra.as_mut_ptr() as usize),
    );

    let mut down = GuestLocal::new([0u32; 12]);
    call_3f_1u(
        PSMTX_TRANS,
        zero,
        -lift,
        zero,
        p32(down.as_mut_ptr() as usize),
    );
    platform::call3(
        PSMTX_CONCAT,
        p32(this + 0x7C),
        p32(down.as_mut_ptr() as usize),
        p32(this + 0x7C),
    );

    let mut first = GuestLocal::new([angles[0]]);
    platform::call2(
        M_MTX_XROT_M,
        p32(this + 0x7C),
        p32(first.as_mut_ptr() as usize),
    );
    let mut second = GuestLocal::new([angles[1]]);
    platform::call2(
        M_MTX_YROT_M,
        p32(this + 0x7C),
        p32(second.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(pakkun.model_addr() as usize), p32(this + 0x7C));
    platform::call2(SCN_LEAF_SET_SCALE, p32(pakkun.model_addr() as usize), p32(this + 0xDC));
    platform::call2(SCN_LEAF_CALC, p32(pakkun.model_addr() as usize), 0);
    platform::call1(FN_8002D260_D, p32(this));
}

/// Handles player contact: returns 1 at once when the kill latch is set, runs an alternate sound
/// path when the params flag bit 15 is set, otherwise posts the impact sound, sets the side offset
/// and starts the kill.
///
/// # Original
/// - Ghidra: `FUN_8002d480` at `0x8002D480` (348 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d480_FUN_8002d480.c`
///
/// # Arguments
/// - `this`: burst scene; latch `+0x6AC`, flags `+0x04`, position `+0xAC`,
///   offsets `+0xD0`, effect handle `+0x510`.
/// - `_unused`: the export's second word; only forwarded to `0x80097E50` as
///   `r4`, never read here.
/// - `contact`: collision record whose `+0x04` word is the player object.
///
/// # Returns
/// `1` in every path.
///
/// # Side effects
/// May post one sound, run the impact script, bind a collision record and
/// start the burst through `0x8002DB10`.
///
/// # Safety
/// `contact` and the player object must be live; the manager words at
/// `0x8042A050` / `0x80429D5C` / `0x80429D40` must be initialised.
///
/// # Confidence
/// medium - every guard, offset, immediate and call is literal; the three-float
/// vector built at `0x8002D4D0..0x8002D500` is written to the stack and never
/// read again (dead stores kept as `_position`), and the roles of the manager
/// words are inferred from their callees.
pub unsafe fn da_en_dpakkun_base_hit_callback_fire(this: usize, _unused: u32, contact: usize) -> u32 {
    let pos = DBaseActor::at(this).pos();
    let pakkun = DaEnDpakkunBase::at(this);
    if pakkun.kill_latch() != 0 {
        return 1;
    }
    if (crate::game::layouts::FBase::at(this as usize).params() >> 16) & 1 != 0 {
        // observed: `r3..r5` still hold `this`, the unused word and `contact`.
        platform::call3(FN_80097E50_D, p32(this), _unused, p32(contact));
        return 1;
    }

    let player = ContactRecord::at(contact).player() as usize;

    // observed: the three floats are added and stored to the stack before the
    // virtual call, but no later instruction reads them.
    let _position = [
        pos.x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        pos.z(),
    ];

    let class_ptr = platform::call1(vtable_method(player, 0x60, 0x6C), p32(player)) as usize;
    let class = platform::read_u8(class_ptr);
    if class < 4 {
        let handle = platform::call1(FN_8009F6D0_D, p32(this + 0x510));
        w205d_call_2f_4u(
            FN_800E20A0_D,
            read_f32(F32_SDA2_ZERO_63F8_D) as f64,
            read_f32(F32_SDA2_6_63F4_D) as f64,
            platform::read_u32(G_SDA_5630_D),
            p32(this),
            handle,
            // observed 0x8002D510 `extsb r29,r29` + 0x8002D53C `mr r6,r29`.
            class as i8 as i32 as u32,
        );
    }

    let mut sound = GuestLocal::new([0u32; 2]);
    platform::call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        p32(sound.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_D),
        0x17B,
        p32(sound.as_mut_ptr() as usize),
        0,
    );

    // observed 0x8002D56C..0x8002D58C: `cror 2,1,2` folds `v >= 0`, and the
    // `cntlzw>>5` of the extracted bit is 1 only when that is false.
    let side = (!(ContactPlayer::at(player).unk_e8() >= read_f32(F32_SDA2_ZERO_7C70_D))) as u32;
    let mut offset = GuestLocal::new([0.0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(offset.as_mut_ptr() as usize),
        p32(this),
    );
    platform::call5(
        FN_80066630_D,
        platform::read_u32(G_SDA_5940_D),
        p32(offset.as_mut_ptr() as usize),
        side,
        1,
        0,
    );

    platform::in_frame(0x8002_DB10u32, || da_en_dpakkun_base_kill(this, player));
    1
}

/// Returns 1 when one of the first four player slots has a player object that passes a second
/// check, and 0 when none does.
///
/// # Original
/// - Ghidra: `FUN_8002dab0` at `0x8002DAB0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002dab0_FUN_8002dab0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` on the first slot that passes both probes, `0` when all four fail.
///
/// # Side effects
/// Up to eight player-table queries; no writes.
///
/// # Safety
/// The player table behind both probes must be initialised.
///
/// # Confidence
/// high - the loop bound, both `cmpi`/`beq` pairs and the two forwarded
/// registers are literal; Ghidra prints `FUN_8004dd00()` with no operand
/// although `r3` holds the first probe's answer.
pub unsafe fn da_en_dpakkun_base_is_player_demo() -> u32 {
    let mut slot = 0u32;
    loop {
        let first = platform::call1(DA_PY_MNG_GET_PLAYER, slot);
        if first != 0 {
            let second = platform::call1(FN_8004DD00_D, first);
            if second != 0 {
                return 1;
            }
        }
        slot += 1;
        if slot > 3 {
            return 0;
        }
    }
}

/// Sets the kill latch, bumps the player counter for low-class players, posts the kill sound,
/// spawns the Wm_en_burst_m effect at the actor position, and runs the death setup.
///
/// # Original
/// - Ghidra: `FUN_8002db10` at `0x8002DB10` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002db10_FUN_8002db10.c`
///
/// # Arguments
/// - `this`: burst scene; latch `+0x6AC`, position `+0xAC`, offsets `+0xD0`.
/// - `player`: contact player object whose `+0x60` class carries slot `+0x6C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the latch, may increment one player counter, posts a sound, spawns the
/// effect and stamps the scene through `0x8002DE80`.
///
/// # Safety
/// `player` must be a live object with a `+0x6C` class slot; the counter block
/// at `0x80429FB0`, the sound object at `0x80429D5C` and the effect system must
/// be initialised.
///
/// # Confidence
/// medium - every store, guard, id and call is literal; Ghidra prints
/// `FUN_800cea20(global)` with one operand although `r4` still holds the class
/// byte, which the callee reads as its slot index.
pub unsafe fn da_en_dpakkun_base_kill(this: usize, player: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    pakkun.set_kill_latch(1);

    let class_ptr = platform::call1(vtable_method(player, 0x60, 0x6C), p32(player)) as usize;
    let class = platform::read_u8(class_ptr);
    if class < 4 {
        platform::call2(
            FN_800CEA20_D,
            platform::read_u32(G_SDA_56D0_D),
            class as u32,
        );
    }

    let mut sound = GuestLocal::new([0u32; 2]);
    platform::call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        p32(sound.as_mut_ptr() as usize),
        p32(this + 0xAC),
    );
    platform::call4(
        FN_80197F00_D,
        platform::read_u32(G_SDA_5924_D),
        0x1AA,
        p32(sound.as_mut_ptr() as usize),
        0,
    );

    let mut position = GuestLocal::new([0.0f32; 3]);
    platform::call2(
        D_BASE_ACTOR_GET_CENTER_POS,
        p32(position.as_mut_ptr() as usize),
        p32(this),
    );
    platform::call5(
        M_EF_CREATE_EFFECT,
        S_WM_EN_BURST_M_D as u32,
        0,
        p32(position.as_mut_ptr() as usize),
        0,
        0,
    );

    platform::call2(FN_8002DE80_D, p32(this), p32(player));
}

/// Returns 1 when one of the four corners of the actor's center offset by the player's half-extents
/// lies inside the bounds rectangle, and 0 otherwise. The corner offset table is filled on first
/// use.
///
/// # Original
/// - Ghidra: `FUN_8002dcb0` at `0x8002DCB0` (460 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002dcb0_FUN_8002dcb0.c`
///
/// # Arguments
/// - `this`: scene record; reads `+0x6A8` (player index used as table index)
///   and passes itself to `0x8006CED0`.
///
/// # Returns
/// `1` when any corner is inside the rectangle, `0` otherwise.
///
/// # Side effects
/// On the first call (guarded by `SDA_BASE - 0x5A18`) writes eight floats to
/// [`TABLE_CORNER_OFFSETS_E`] and latches the flag byte; always writes the
/// three-`f32` stack buffer consumed by `0x8006CED0`.
///
/// # Safety
/// `this` must be readable at `+0x6A8`, `SDA_BASE - 0x5880` must hold a
/// readable record, and the table at `0x803533C0` must be writable.
///
/// # Confidence
/// high - the initialisation stores, the `rlwinm` index scaling, the four
/// `fcmpo` corner tests and the `li r3,1`/`li r3,0` result are all literal. The
/// corner coordinates are reconstructed as `!(x < left || right <= x ||
/// bottom < y || y <= top)` so the short-circuit order and the NaN behaviour of
/// the original survive.
pub unsafe fn da_en_dpakkun_base_check_quake_death(this: usize) -> u32 {
    let pakkun = DaEnDpakkunBase::at(this);
    if platform::read_u8(G_SDA_5A18_E) == 0 {
        let x_off = read_f32(F32_SDA2_12_E);
        let y_off = read_f32(F32_SDA2_20_E);
        write_f32(TABLE_CORNER_OFFSETS_E, x_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_4(y_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_8(x_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_c(y_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_10(y_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_14(x_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_18(y_off);
        Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).set_unk_1c(x_off);
        platform::write_u8(G_SDA_5A18_E, 1);
    }

    let mut position = GuestLocal::new([0.0f32; 3]);
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call2(D_BASE_ACTOR_GET_CENTER_POS, p32(position_ptr), p32(this));

    let player = pakkun.player_index() as usize;
    let offset_x = Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).arr_0(player);
    let offset_y = Tbl803533C0::at(TABLE_CORNER_OFFSETS_E).arr_4(player);

    let x_plus = position[0] + offset_x;
    let x_minus = position[0] - offset_x;
    let y_plus = position[1] + offset_y;
    let y_minus = position[1] - offset_y;

    let bounds = platform::read_u32(G_SDA_5880_E) as usize;
    let left = read_f32(bounds + 0x38);
    let bottom = read_f32(bounds + 0x3C);
    let right = left + read_f32(bounds + 0x40);
    let top = bottom - read_f32(bounds + 0x44);

    let inside = |x: f32, y: f32| -> bool {
        x >= left && x < right && y <= bottom && y > top
    };

    if inside(x_plus, y_plus)
        || inside(x_plus, y_minus)
        || inside(x_minus, y_plus)
        || inside(x_minus, y_minus)
    {
        1
    } else {
        0
    }
}

/// Sets the kill latch and the death-pending flag, copies the death speeds, fall limit,
/// acceleration, state and variant values from a static table, and records the actor facing and a
/// killer slot.
///
/// # Original
/// - Ghidra: `FUN_8002de80` at `0x8002DE80` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002de80_FUN_8002de80.c`
///
/// # Arguments
/// - `this`: scene record; `+0x348` is the owner/player byte copied to
///   `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6AC` (word `1`), `+0x432` (byte `1`), the four floats
/// `+0x414..+0x420`, the three words `+0x424..+0x42C`, and the two bytes
/// `+0x430`/`+0x431`. The tail of the shipped body also re-stores three loaded
/// words and one byte into its own dead stack slots; those stores are omitted.
///
/// # Safety
/// `this` must be writable from `+0x414` through `+0x432` and readable at
/// `+0x348`. The static block at `0x802EE538` must be readable.
///
/// # Confidence
/// high - the seven `lwz`s from `0x802EE538`, the four `lfs` conversions to
/// floats, the `stw`/`stfs`/`stb` field order and `lbz r0,0x25(r1)` (byte 16..23
/// of the word at `0x802EE554`) map one-to-one.
pub unsafe fn da_en_dpakkun_base_set_death_info_vanish(this: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    let en = DEn::at(this);
    pakkun.set_kill_latch(1);
    en.set_death_pending(1);

    en.set_death_speed_x(read_f32(DAT_802EE538_E));
    en.set_death_speed_y(Tbl802EE538::at(DAT_802EE538_E).unk_4());
    en.set_death_fall_limit(Tbl802EE538::at(DAT_802EE538_E).unk_8());
    en.set_death_accel(Tbl802EE538::at(DAT_802EE538_E).unk_c());

    en.set_death_state(Tbl802EE538::at(DAT_802EE538_E).unk_10());
    en.set_death_unk_428(Tbl802EE538::at(DAT_802EE538_E).unk_14());
    en.set_death_unk_42c(Tbl802EE538::at(DAT_802EE538_E).unk_18());

    en.set_death_variant(crate::game::layouts::DActor::at(this as usize).facing());
    en.set_death_killer_slot((Tbl802EE538::at(DAT_802EE538_E).unk_1c() >> 16) as u8);
}

/// Calls two virtual methods of the class object on the actor, then clears the actor counter and
/// sets the Y angle to zero.
///
/// # Original
/// - Ghidra: `FUN_8002e250` at `0x8002E250` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002e250_FUN_8002e250.c`
///
/// # Arguments
/// - `this`: scene record; `+0x60` holds the vtable pointer of the animated
///   member.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls on the `+0x60` member, then `+0x274 = 0` (word) and
/// `+0x102 = 0` (halfword).
///
/// # Safety
/// `this + 0x60` must hold a readable vtable and both slots must point at code
/// with the observed ABI.
///
/// # Confidence
/// high - both call sites keep `this` in `r3` (`lwz r12,0x60(r3)` before the
/// first `bcctr`, `mr r3,r31` before the second), so each method receives
/// `this`; Ghidra prints the first one with an empty parameter list. The two
/// zero stores are `stw r0,0x274(r31)` and `sth r0,0x102(r31)`.
pub unsafe fn da_en_dpakkun_base_initialize_state_die_vanish(this: usize) {
    platform::call1(vtable_method(this, 0x60, 0x2D8), p32(this));
    platform::call1(vtable_method(this, 0x60, 0x98), p32(this));
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y(0);
}

/// Per-frame update of the ice-break death: updates the child node and the actor transform,
/// advances rot_z by a per-index step, moves the Y angle by a step that is subtracted for the
/// facing index and added otherwise, then runs the position update.
///
/// # Original
/// - Ghidra: `FUN_8002e440` at `0x8002E440` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002e440_FUN_8002e440.c`
///
/// # Arguments
/// - `this`: scene record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual/static calls, two halfword updates at `+0x6D4`/`+0x102` and
/// the `0x80097170` position update on `+0xAC`.
///
/// # Safety
/// `this + 0x544` must hold a readable vtable; the SDA2 tables must be readable
/// and `+0xAC..+0xB4` writable.
///
/// # Confidence
/// high - `lha`/`lhax` loads, `add`/`subf` and `sth` stores are literal. Ghidra
/// types the last argument of `0x80097170` as a `double`; the shipped
/// instruction is `lfs r1, -0x7C74(r2)` (a single-precision `1.0f`), so the
/// call is modelled with [`call_f32_2u`]. The second index is computed by
/// `rlwinm r0,r5,1,23,30`, which equals `2 * u` for a `u8`.
pub unsafe fn da_en_dpakkun_base_execute_state_die_ice_break(this: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    let en = DEn::at(this);
    platform::call1(vtable_method(this, 0x544, 0x1C), p32(pakkun.model_addr() as usize));
    platform::call1(D_BASE_ACTOR_CALC_SPEED_Y, p32(this));
    platform::call1(D_EN_POS_MOVE, p32(this));

    let index = en.unk_459() as usize;

    let step_6d4 = platform::read_u16(TABLE_S16_6D4_E + index * 2) as i16;
    let animator = (pakkun.rot_z() as u16) as i16;
    pakkun.set_rot_z((animator.wrapping_add(step_6d4) as u16) as i16);

    let step_102 = platform::read_u16(TABLE_S16_102_E + index * 2) as i16;
    let current = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    if crate::game::layouts::DActor::at(this as usize).facing() as usize == index {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_sub(step_102) as u16) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((current.wrapping_add(step_102) as u16) as i16);
    }

    call_f32_2u(
        FN_80097170_E,
        read_f32(F32_SDA2_ONE_7C74_E),
        p32(this),
        p32(this + 0xAC),
    );
}

/// Destroys the state-ID object and frees it when the flag is positive, returning the object.
///
/// # Original
/// - Ghidra: `FUN_8002ec10` at `0x8002EC10` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ec10_FUN_8002ec10.c`
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: destroy flag; `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged, so the caller can chain the release.
///
/// # Side effects
/// Destroys the embedded sub-object and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body. The second `beq cr0` at `0x8002EC34` re-tests the already-non-zero
/// first comparison, so it is never taken and does not add a parameter.
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_base_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks down the state-ID child chain and returns the last node before the child that answers the
/// virtual check.
///
/// # Original
/// - Ghidra: `FUN_8002ed50` at `0x8002ED50` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ed50_FUN_8002ed50.c`
///
/// # Arguments
/// - `this`: first node of the chain; never probed itself.
///
/// # Returns
/// The node whose `+0x30` child reported non-zero, or the terminal result of
/// the recursion when five levels produced zero.
///
/// # Side effects
/// One virtual call and one word load per level; no writes.
///
/// # Safety
/// Every visited node must have a readable `+0x30` word and the child must hold
/// a readable vtable with a valid `+0x0C` slot.
///
/// # Confidence
/// high - `lwz r3,0x30(r3)` / `lwz r12,0x0(r3)` / `lwz r12,0xc(r12)` /
/// `bcctr` / `cmpi` / `beq` / `lwz r31,0x30(r31)` repeat five times and end in
/// `lwz r3,0x30(r31)` / `bl 0x8002ed50` / `mr r31,r3`. The child is passed in
/// `r3`, so the probe receives the child itself (Ghidra prints an empty
/// parameter list).
pub unsafe fn s_f_state_virtual_id_da_en_dpakkun_base_super_id(this: usize) -> usize {
    let mut node = this;
    loop {
        let child = ChainNode::at(node).child() as usize;
        if platform::call1(vtable_method(child, 0, 0x0C), p32(child)) != 0 {
            return node;
        }
        // 0x8002ED80: `+0x30` is loaded again after the probe.
        node = ChainNode::at(node).child() as usize;
    }
}

/// Compares the part of the object's name after the colon with the part of the key after its colon,
/// and returns true when they match.
///
/// # Original
/// - Ghidra: `FUN_8002ee30` at `0x8002EE30` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ee30_FUN_8002ee30.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key` must
/// be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `cmpi` map one-to-one.
///
/// # Note
/// When `0x802E1C40` finds no separator in the name the result is `0`, and the
/// original still forms `0 + 1` as the comparison pointer; the reconstruction
/// keeps that arithmetic rather than guarding it.
pub unsafe fn s_f_state_id_da_en_dpakkun_base_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(STRRCHR, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, name, 0x3A);

    platform::call2(STRCMP, tail.wrapping_add(1), key_tail) == 0
}

/// Forwards the execute call to the state object through the interface dispatch.
///
/// # Original
/// - Ghidra: `FUN_8002eef0` at `0x8002EEF0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002eef0_FUN_8002eef0.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x18` as an interface table.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802dcbfc` /
/// `ori r0,r0,0` (padding) map one-to-one. This is a byte-identical duplicate of
/// [`s_f_state_id_da_en_dfpakkun_execute_state`], hence also of the `r12` selector convention used there.
pub unsafe fn s_f_state_id_da_en_dpakkun_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards the finalize call to the state object through the interface dispatch.
///
/// # Original
/// - Ghidra: `FUN_8002ef20` at `0x8002EF20` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002ef20_FUN_8002ef20.c`
///
/// # Arguments
/// - `a`: source operand, object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the dispatch stub performs.
///
/// # Safety
/// The callee dereferences `a + 0x24` as an interface table.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_dpakkun_base_execute_state`] with `addi r12,r5,0x24` instead of
/// `0x18`; byte-identical duplicate of [`s_f_state_id_da_en_dfpakkun_finalize_state`].
pub unsafe fn s_f_state_id_da_en_dpakkun_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}

/// Reads model nodes 7, 6 and 5 into the pose records, lifts node 6 by 6.0 in y and stores the
/// lifted record, and stores a copy with the z component reduced by 48.0.
///
/// # Original
/// - Ghidra: `FUN_8002d260` at `0x8002D260` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002d260_FUN_8002d260.c`
/// - observed: the `blr` is at `0x8002D330` and the next entry starts at
///   `0x8002D340`, so the extent is `0xD4` (212) bytes with four words of
///   padding - the `functions.tsv` size is exact.
/// - observed: the two scratch blocks are `0x30` bytes each (`0x38(r1)` and
///   `0x8(r1)`); the export sizes them `52`/`48` because it counts the frame,
///   not the writes.
/// - observed: the translation triple is `(f1, f2, f3) = (0.0, 6.0, 0.0)`:
///   `lfs f1,-0x7c70(r2)` / `lfs f2,-0x7c64(r2)` / `fmr f3,f1`.
///
/// # Arguments
/// - `this`: burst scene; part object at `+0x544`, pose block
///   `+0x5C4..+0x5FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs one animation reset, five node reads, one matrix concatenation and five
/// record copies; writes `+0x5C4..+0x5FC`.
///
/// # Safety
/// `+0x544` must be a live part object whose nodes `5`, `6` and `7` exist, and
/// `this + 0x5C4 .. this + 0x600` must be writable.
///
/// # Confidence
/// high - every load, store, constant, node index and call order is literal.
/// The `0x80168180`/`0x8016F130` roles (read one node's matrix into a scratch
/// block / copy it to a 12-byte record) are the ones the sibling bodies
/// `0x8002F730` and `0x80033650` already use, and `0x801C0BD0`/`0x801C0540`
/// are the same translation/concat pair as in [`da_en_dpakkun_base_calc_mdl`]. The meaning of
/// the `48.0` shortening is not identified.
pub unsafe fn da_en_dpakkun_base_calc_jnt(this: usize) {
    let pakkun = DaEnDpakkunBase::at(this);
    platform::call1(FN_80168400_D, p32(pakkun.model_addr() as usize));

    let mut node = GuestLocal::new([0u32; 12]);
    let node_ptr = p32(node.as_mut_ptr() as usize);

    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(pakkun.model_addr() as usize), 7, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(pakkun.node7_pos().addr as usize));

    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(pakkun.model_addr() as usize), 6, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(pakkun.node6_pos().addr as usize));

    let zero = read_f32(F32_SDA2_ZERO_7C70_D);
    let mut offset = GuestLocal::new([0u32; 12]);
    let offset_ptr = p32(offset.as_mut_ptr() as usize);
    call_3f_1u(
        PSMTX_TRANS,
        zero,
        read_f32(F32_SDA2_6_7C64_F222),
        zero,
        offset_ptr,
    );
    platform::call3(PSMTX_CONCAT, node_ptr, offset_ptr, node_ptr);

    platform::call2(FN_8016F130_D, node_ptr, p32(pakkun.node6_lift_pos().addr as usize));

    // observed: a verbatim triple copy with the `z` component shortened by
    // `48.0` (`fsubs f0,f1,f0`), not a matrix operation.
    pakkun.set_unk_5dc(pakkun.node6_lift_pos().x());
    pakkun.set_unk_5e0(pakkun.node6_lift_pos().y());
    pakkun.set_unk_5e4(pakkun.node6_lift_pos().z() - read_f32(F32_SDA2_48_7C60_F222));

    platform::call3(BMDL_GET_NODE_WORLD_MTX, p32(pakkun.model_addr() as usize), 5, node_ptr);
    platform::call2(FN_8016F130_D, node_ptr, p32(pakkun.node5_pos().addr as usize));
}
