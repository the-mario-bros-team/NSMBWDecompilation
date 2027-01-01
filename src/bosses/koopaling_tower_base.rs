//! `dEnTorideKokoopa_c`, the shared base of the tower Koopalings (33 functions,
//! `0x800A9440..0x800B0780`).
//!
//! It adds to `dEnBoss_c` what every tower fight needs: how a Koopaling takes fireballs, shell
//! hits and quakes, the sliding-shell attack, the wand's collision, the effects when it lands, and
//! small queries the per-Koopaling classes call. Start with [`d_en_toride_kokoopa_execute_state_shell_atk`] (the shell slide) and
//! [`d_en_toride_kokoopa_set_fire_damage`] (a fireball hit). The fields are in
//! `layouts/bosses/dEnTorideKokoopa_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{RecW224ReactionParamsA224};
use crate::game::layouts::{RecDEnTorideKokoopaEffectNames, RecDEnTorideKokoopaUnk754, RecSFStateVirtualIdDEnTorideKokoopaSuperIdNode};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActorMultiState};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DBaseActor, DEn, DEnBoss, DEnTorideKokoopa};
use crate::game::stage::*;

/// `fBase_c`'s profile ID (`+0x8`), which tells the tower bosses apart.
const PROFILE_ID: usize = 0x8;
/// Table of per-facing x signs (`+1`, `-1`).
const SIDE_SIGN_TABLE: usize = W69_SIDE_TABLE;
const ZERO: usize = W224D_F_ZERO;
const ONE: usize = W224D_F_ONE;
const MINUS_ONE: usize = W224D_F_MONE;
/// z of every effect and joint position (5500.0).
const EFFECT_Z: usize = W224B_F_5500;
/// Frames stored in `+0x84C` by the damage sequences.
const DAMAGE_FRAMES: u32 = 60;
/// Largest look angle (`+0x792`).
const LOOK_ANGLE_MAX: i16 = 0x1800;
/// The largest player slot that scores for a hit.
const LAST_PLAYER: u32 = 3;
const GRAVITY_HIT: usize = W225E_F_M0275;
const HIT_LAUNCH_SPEED_Y: usize = W225E_F_65;

/// Engine functions this class calls.
mod call {
    use super::*;
    /// `nw4r::g3d::ResFile::GetResAnmChr`.
    pub(super) const GET_RES_ANM_CHR: usize = FN_8023A0B0_A223;
    /// `m3d::anmChr_c::setAnm`.
    pub(super) const ANM_CHR_SET_ANM: usize = FN_801651F0_A223;
    /// `m3d::mdl_c::setAnm`.
    pub(super) const MDL_SET_ANM: usize = FN_80169F80_A223;
    /// `m3d::fanm_c::setRate`.
    pub(super) const SET_RATE: usize = FN_801680E0_A223;
    /// `m3d::fanm_c::checkFrame`.
    pub(super) const CHECK_FRAME: usize = FN_801690E0_C;
    /// `m3d::bmdl_c::getNodeWorldMtxMultVecZero`.
    pub(super) const NODE_WORLD_POS: usize = W224B_FN_80168230;
    /// `m3d::anmMatClr_c::setFrame`.
    pub(super) const MAT_CLR_SET_FRAME: usize = W224B_FN_801662F0;
    /// `mEf::createEffect`.
    pub(super) const CREATE_EFFECT: usize = W29_EFFECT_PATH;
    /// `dCc_c::release`.
    pub(super) const COLLISION_RELEASE: usize = COLLISION_AREA_UNREGISTER;
    /// `daPyMng_c::getPlayer`.
    pub(super) const GET_PLAYER: usize = W224_PLAYER_LOOKUP_E;
    /// `fManager_c::searchBaseByID`.
    pub(super) const SEARCH_BASE_BY_ID: usize = 0x8016_2D00;
    /// `fBase_c::deleteRequest`.
    pub(super) const DELETE_REQUEST: usize = 0x8016_2510;
    /// `dScoreMng_c::ScoreSet`.
    pub(super) const SCORE_SET: usize = 0x800E_20A0;
    /// The score call of the quake hit (`0x800E23C0`).
    pub(super) const QUAKE_SCORE_SET: usize = FN_800E23C0_F;
    /// `sLib::chaseAngle`.
    pub(super) const CHASE_ANGLE: usize = FN_8015F4F0_F;
    /// `cM::atan2s`.
    pub(super) const ATAN2: usize = W38_ANGLE_CONV;
    /// `dBc_c::getUnitType`.
    pub(super) const GET_UNIT_TYPE: usize = W61_CALL_80070BA0;
    /// `dBc_c::checkFootEnm`.
    pub(super) const CHECK_FOOT: usize = 0x8007_2BC0;
}

/// Slots of the actor vtable at `+0x60` that this class calls; a suffix is the slot offset where
/// what the override does is not known.
mod slot {
    /// Called by every damage sequence before the collision is released.
    pub(super) const SLOT_98: usize = 0x98;
    /// Changes the actor's state; takes the state ID.
    pub(super) const CHANGE_STATE: usize = 0xD4;
    /// On the actor that hit: returns a pointer to the byte naming its player.
    pub(super) const PLAYER_NO: usize = 0x6C;
    pub(super) const WAND_CHECK_3F0: usize = 0x3F0;
    pub(super) const WAND_HIT_3F4: usize = 0x3F4;
    pub(super) const BLITZ_PREPARE_484: usize = 0x484;
    pub(super) const BLITZ_HAND_POS: usize = 0x4E4;
    pub(super) const BECOME_KOKOOPA: usize = 0x4D8;
    pub(super) const BECOME_SHELL: usize = 0x4DC;
    pub(super) const SHELL_540: usize = 0x540;
    /// Returns the horizontal reach of a jump.
    pub(super) const JUMP_REACH: usize = 0x4E0;
    /// Animation frame at which the blitz appears.
    pub(super) const BLITZ_CREATE_FRAME: usize = 0x510;
    /// Animation frame at which the blitz is shot.
    pub(super) const BLITZ_SHOOT_FRAME: usize = 0x514;
    /// Returns the angle, per facing, that the Koopaling turns to.
    pub(super) const FACING_ANGLE: usize = 0x520;
    pub(super) const LAND_ON_EFFECT: usize = 0x530;
    pub(super) const SHELL_544: usize = 0x544;
    pub(super) const SHELL_548: usize = 0x548;
    pub(super) const AFTER_LAND_560: usize = 0x560;
    pub(super) const SHELL_570: usize = 0x570;
}

/// State descriptors (in BSS, so their names cannot be read from the image).
mod state {
    use super::*;
    /// Entered after a fireball.
    pub(super) const AFTER_FIRE: u32 = W224B_DAT_80358404 as u32;
    /// Entered after a quake.
    pub(super) const AFTER_QUAKE: u32 = W224D_DAT_803584C4 as u32;
    /// Entered when the shell slide ends.
    pub(super) const AFTER_SHELL: u32 = W225F_DAT_803585C4_F as u32;
    /// The state in which the blitz is created.
    pub(super) const BLITZ_CREATE: u32 = W225_DESC_80358304_C as u32;
    /// The state in which the blitz is shot.
    pub(super) const BLITZ_SHOOT: u32 = W225_DESC_80358344_C as u32;
}

/// The byte naming the player who controls `actor`.
///
/// # Safety
/// `actor` must be a live actor.
unsafe fn player_no(actor: usize) -> u8 {
    read_u8(platform::call1(actor_method(actor, slot::PLAYER_NO), actor as u32) as usize)
}

/// Rewinds the material-colour animation when the `+0x6A4` record asks for it.
///
/// # Safety
/// `this` must be a live tower Koopaling.
unsafe fn rewind_mat_clr(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    if read_u32(tower.unk_6a4() as usize + 0x3C) != 0 {
        call1_f64_ptr2(call::MAT_CLR_SET_FRAME, read_f32(ZERO) as f64, tower.mat_clr_anim_addr(), 1);
    }
}

/// Deletes the base whose ID is at `+0x770`, if it still exists.
///
/// # Safety
/// `this` must be a live tower Koopaling.
unsafe fn delete_linked_base(this: usize) {
    let id = DEnTorideKokoopa::at(this).base_id();
    let found = if id == 0 { 0 } else { platform::call1(call::SEARCH_BASE_BY_ID, id) };
    if found != 0 {
        platform::call1(call::DELETE_REQUEST, found);
    }
}

/// Starts the animation `name` of the resource file: looks it up, gives it to the animation and
/// the model, and sets its play rate to the float at `rate_at`.
///
/// # Safety
/// `this` must be a live tower Koopaling and `name` a readable resource name.
unsafe fn start_anim(this: usize, name: u32, mode: u32, rate_at: usize) {
    let tower = DEnTorideKokoopa::at(this);
    // The looked-up animation is the first word of a five-word stack record.
    let mut record = crate::platform::GuestLocal::new([0u32; 5]);
    record[0] = platform::call2(call::GET_RES_ANM_CHR, tower.res_file_addr(), name);
    platform::call4(
        call::ANM_CHR_SET_ANM,
        tower.anim_addr(),
        tower.model_addr(),
        record.as_mut_ptr() as u32,
        mode,
    );
    call1_f64_ptr2(call::MDL_SET_ANM, read_f32(ZERO) as f64, tower.model_addr(), tower.anim_addr());
    call1_f64_ptr(call::SET_RATE, read_f32(rate_at) as f64, tower.anim_addr());
}

/// What both "knocked off" states do: play the hit animation, drop the collision and throw the
/// Koopaling straight up.
///
/// # Safety
/// `this` must be a live tower Koopaling.
unsafe fn start_knock_off(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    let base = DBaseActor::at(this);
    let hit_anim = tower.unk_75c() as usize;
    if read_u32(hit_anim + 4) != 0 {
        start_anim(this, read_u32(hit_anim), 0, ONE);
    }
    platform::call1(actor_method(this, slot::SLOT_98), this as u32);
    platform::call1(call::COLLISION_RELEASE, tower.collision().addr);
    base.set_gravity(read_f32(GRAVITY_HIT));
    base.speed().set_x(read_f32(ZERO));
    base.speed().set_y(read_f32(HIT_LAUNCH_SPEED_Y));
    base.speed().set_z(read_f32(ZERO));
    base.set_flags_120(base.flags_120() & !0x8);
}

/// Adds the Koopaling's effect at its own position, `z` forced to [`EFFECT_Z`].
///
/// # Safety
/// `this` must be a live tower Koopaling.
unsafe fn create_jump_effect(this: usize) {
    let base = DBaseActor::at(this);
    let names = DEnTorideKokoopa::at(this).effect_names() as usize;
    let effect = RecDEnTorideKokoopaEffectNames::at(names).unk_4();
    if effect != 0 {
        let position = crate::platform::GuestLocal::new([base.pos().x(), base.pos().y(), read_f32(EFFECT_Z)]);
        platform::call5(call::CREATE_EFFECT, effect, 0, position.as_ptr() as u32, 0, 0);
    }
}

/// Starts the 60-frame `+0x84C` timer.
///
/// # Safety
/// `this` must be a live tower Koopaling.
unsafe fn tower_timer(this: usize) {
    write_u32(this + DEnTorideKokoopa::OFFSET_UNK_84C, DAMAGE_FRAMES);
}

/// Address of the x bound for `facing` in `move_limit` (`+0x840`).
fn move_limit_at(this: usize, facing: usize) -> usize {
    this + DEnTorideKokoopa::OFFSET_MOVE_LIMIT + facing * 4
}

// ---------------------------------------------------------------------------
// 0x800B0440
// ---------------------------------------------------------------------------

/// `sFStateVirtualID_c` destructor: destroys the state ID and frees it when `release` is positive.
///
/// Shared teardown used by the fukidashi family: the object is first released
/// through `0x8015F800`, then `0x802B9280` frees it when `release` is positive.
///
/// # Original
/// - Ghidra: `FUN_800b0440` at `0x800B0440` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0440_FUN_800b0440.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`.
///
/// # Arguments
/// - `this`: object to destroy.
/// - `release`: positive to also free the storage.
///
/// # Returns
/// `this`, so callers can chain the teardown into an expression.
///
/// # Side effects
/// Calls the two callees; no direct writes.
///
/// # Safety
/// `this` must be null or a live object accepted by both callees.
///
/// # Confidence
/// high - both calls, their arguments and the guard are literal.
pub unsafe fn s_f_state_virtual_id_d_en_toride_kokoopa_destruct(this: usize, release: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if release > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B05B0
// ---------------------------------------------------------------------------

/// `sFStateVirtualID_c::superID`: climbs the `+0x30` chain of state IDs to the first one whose
/// next link answers yes to vtable slot `+0x0C`.
///
/// Each link's query is vtable slot `+0x0C`. The export prints the call with no
/// visible argument; the receiver in `r3` is restored from the vtable owner, as
/// the sibling vtable callers in this file do.
///
/// # Original
/// - Ghidra: `FUN_800b05b0` at `0x800B05B0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b05b0_FUN_800b05b0.c`
/// - observed: five repeated `iVar1 = (**(code **)(**(int **)(p + 0x30) + 0xc))()`
///   checks, each followed by `p = *(int *)(p + 0x30)`; the innermost path calls
///   `FUN_800b05b0(*(undefined4 *)(p + 0x30))`.
///
/// # Arguments
/// - `this`: first node of the chain.
///
/// # Returns
/// The first node (`this` included) whose query is non-zero, or the recursive
/// result from the fifth.
///
/// # Side effects
/// Calls up to five virtual query methods per level; no direct writes.
///
/// # Safety
/// Each `+0x30` link must be null or a live object with a readable vtable and a
/// callable `+0x0C` slot.
///
/// # Confidence
/// medium - the traversal, the five-link bound and the tail call are literal;
/// the receiver argument of the vcall is restored from the vtable owner.
pub unsafe fn s_f_state_virtual_id_d_en_toride_kokoopa_super_id(this: usize) -> usize {
    let mut node = this;
    let mut link = 0;
    while link < 5 {
        let next = RecSFStateVirtualIdDEnTorideKokoopaSuperIdNode::at(node).unk_30() as usize;
        if platform::call1(object_method(next, 0x0C), next as u32) != 0 {
            return node;
        }
        node = RecSFStateVirtualIdDEnTorideKokoopaSuperIdNode::at(node).unk_30() as usize;
        link += 1;
    }
    platform::in_frame(0x800B_05B0u32, || s_f_state_virtual_id_d_en_toride_kokoopa_super_id(node))
}

// ---------------------------------------------------------------------------
// 0x800B0690
// ---------------------------------------------------------------------------

/// `sFStateID_c::isSameName`: whether this state's name and `path` end in the same text after
/// their last `:`.
///
/// Both strings are truncated after their last `:` (`0x3A`) and compared with
/// `0x802E1AB4`; equal tails yield `true`.
///
/// # Original
/// - Ghidra: `FUN_800b0690` at `0x800B0690` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0690_FUN_800b0690.c`
/// - observed: `FUN_802e1c40(param_2,0x3a)`, the vcall `(**(code **)(*param_1 +
///   0x20))(param_1)`, a second `FUN_802e1c40`, then `FUN_802e1ab4(iVar1 + 1,
///   param_2)` and `return iVar1 == 0;`.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its path string.
/// - `path`: candidate path.
///
/// # Returns
/// `true` when both tails are equal.
///
/// # Side effects
/// Calls the virtual path getter and the two string helpers.
///
/// # Safety
/// `this` must be a live object with a readable vtable and a callable `+0x20`
/// slot; `path` must be a readable NUL-terminated string.
///
/// # Confidence
/// high - the argument order and the final equality test are literal.
pub unsafe fn s_f_state_id_d_en_toride_kokoopa_is_same_name(this: usize, path: usize) -> bool {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path as u32, 0x3A);
    if colon != 0 {
        rhs = colon as usize + 1;
    }
    let object_path = platform::call1(object_method(this, 0x20), this as u32);
    let lhs_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    platform::call2(0x802E_1AB4, lhs_colon + 1, rhs as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x800B0750
// ---------------------------------------------------------------------------

/// `sFStateID_c::executeState`: calls the state ID's execute member (`+0x18`) on `second`.
///
/// # Original
/// - Ghidra: `FUN_800b0750` at `0x800B0750` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0750_FUN_800b0750.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; this body has no other statements.
///
/// # Safety
/// The callee must accept the three integer arguments.
///
/// # Confidence
/// high - the single call and its exact argument order are literal.
pub unsafe fn s_f_state_id_d_en_toride_kokoopa_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x800B0780
// ---------------------------------------------------------------------------

/// `sFStateID_c::finalizeState`: calls the state ID's finalize member (`+0x24`) on `second`.
///
/// # Original
/// - Ghidra: `FUN_800b0780` at `0x800B0780` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b0780_FUN_800b0780.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`.
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: value passed in the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// Same contract as [`s_f_state_id_d_en_toride_kokoopa_execute_state`].
///
/// # Confidence
/// high - the export is byte-for-byte the same call.
pub unsafe fn s_f_state_id_d_en_toride_kokoopa_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x800A9550
// ---------------------------------------------------------------------------

/// `setFireDead`: the last fireball. Drops the collision, scores it for the player, rewinds the
/// colour animation and records the death motion (fall and spin) for `dEn_c` to play.
///
/// The sequence is:
/// 1. `r30 = !(f32[this+0xAC] < f32[other+0xAC])`, computed with the
///    `fcmpo`/`mfcr`/`rlwinm 1,31,31`/`cntlzw`/`rlwinm 27,24,31` idiom, i.e.
///    "not less" including the unordered case;
/// 2. the virtual `+0x98` of `this`;
/// 3. [`COLLISION_AREA_UNREGISTER`] on `this + 0x79C`;
/// 4. `+0x792` and `+0x790` are zeroed;
/// 5. `other`'s virtual `+0x6C` is asked for a kind byte; when that byte is
///    `<= 3` the effect spawner `0x800E20A0` runs with the two
///    `r2 - 0x63F8`/`r2 - 0x63F4` sample offsets, the `r13 - 0x5630` owner,
///    `this` and the literal `6` (the original leaves `r6` untouched);
/// 6. `[this+0x770]` is resolved through `0x80162D00` and, if non-zero,
///    handed to `0x80162510`;
/// 7. when `[[this+0x6A4]+0x3C]` is non-zero, `0x801662F0(this+0x67C, 1,
///    0.0f)` is called;
/// 8. the `+0x84C` timer is armed with `60` and bit `0x8` of `+0x120` is
///    cleared;
/// 9. words `+0x00..+0x18` of the record at [`W224_REACTION_PARAMS_A224`] are
///    copied in order into `this + 0x414..+0x42C`,
///    then `+0x430 = r30`, `+0x431 = kind byte of other's virtual +0x6C` and
///    `+0x432 = 1`.
///
/// # Original
/// - Ghidra: `FUN_800a9550` at `0x800A9550` (452 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a9550_FUN_800a9550.c`
/// - observed: `fc010040` `fcmpo` at `0x800A9578`, then `mfcr r0` /
///   `rlwinm r0,r0,1,31,31` / `cntlzw r0,r0` / `rlwinm r30,r0,27,24,31`
/// - observed: `lwz r12,0x60(r3); lwz r12,0x98(r12)` for step 2 and
///   `lwz r12,0x60(r4); lwz r12,0x6c(r12)` for the kind byte
/// - observed: `lwz r3,0xffffa9d0(r13)` / `lfs r1,0xffff9c08(r2)` /
///   `lfs r2,0xffff9c0c(r2)` / `li r5,6` before `bl 0x800e20a0`
/// - observed: `rlwinm r0,r0,0,29,27` clears bit `0x8` of `+0x120`
/// - observed: the eight loads from `0x802F0900` are stacked at `r1+8` and
///   re-loaded after the second virtual call; the `stb r30,0x24(r1)` store
///   overwrites the low byte of the `+0x1C` slot only
/// - observed: the trailing `stb r7,0x25(r1)` after the frame restore is a
///   dead stack write and is not modelled
///
/// # Arguments
/// - `this`: the actor receiving the block (`+0x414..+0x432`, `+0x6A4`,
///   `+0x770`, `+0x790..+0x792`, `+0x79C`, `+0x84C`).
/// - `other`: the actor whose `+0xAC` and kind byte drive the setup.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls on `this`, two on `other`, one collision-area unregister,
/// one effect spawn and the whole `+0x414..+0x432` block rewrite.
///
/// # Safety
/// Both actors must be live with readable vtable words at `+0x60`; the
/// `r13 - 0x5630` owner word must hold a valid effect manager when the kind
/// byte is `<= 3`.
///
/// # Confidence
/// high - all 113 instructions were re-read; the only inference is the
/// `r6` operand of `0x800E20A0`, which the original does not set (the helper
/// passes `0` there), and the record layout, which the `d_en_initialize_state_die_fall` family
/// also consumes.
pub unsafe fn d_en_toride_kokoopa_set_fire_dead(this: usize, other: usize) {
    // Which side of the attacker this is on (1 also when the x positions are unordered).
    let other_side = u8::from(!(DBaseActor::at(this).pos().x() < DBaseActor::at(other).pos().x()));
    let tower = DEnTorideKokoopa::at(this);

    platform::call1(actor_method(this, slot::SLOT_98), this as u32);
    platform::call1(call::COLLISION_RELEASE, tower.collision().addr);
    tower.set_look_angle(0);
    tower.set_unk_790(0);

    let killer = player_no(other);
    if u32::from(killer) <= LAST_PLAYER {
        call2_f64_u32x3_A224(
            call::SCORE_SET,
            read_f32(W92_F_SAMPLE_X) as f64,
            read_f32(W69_F_SAMPLE_Y) as f64,
            read_u32(W69_G_NOTICE_OWNER),
            this as u32,
            6,
            killer as i8 as i32 as u32,
        );
    }
    delete_linked_base(this);
    rewind_mat_clr(this);

    tower_timer(this);
    let base = DBaseActor::at(this);
    base.set_flags_120(base.flags_120() & !0x8);

    // The death motion record: speed x and y, fall limit, gravity, state and two more words.
    let speed_x = read_u32(W224_REACTION_PARAMS_A224);
    let speed_y = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_4();
    let fall_limit = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_8();
    let accel = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_c();
    let death_state = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_10();
    let word_428 = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_14();
    let word_42c = RecW224ReactionParamsA224::at(W224_REACTION_PARAMS_A224).unk_18();

    let killer_slot = player_no(other);

    let enemy = DEn::at(this);
    enemy.set_death_speed_x(f32::from_bits(speed_x));
    enemy.set_death_speed_y(f32::from_bits(speed_y));
    enemy.set_death_fall_limit(f32::from_bits(fall_limit));
    enemy.set_death_accel(f32::from_bits(accel));
    enemy.set_death_state(death_state);
    enemy.set_death_unk_428(word_428);
    enemy.set_death_unk_42c(word_42c);
    enemy.set_death_variant(other_side);
    enemy.set_death_killer_slot(killer_slot);
    enemy.set_death_pending(1);
}

// ---------------------------------------------------------------------------
// 0x800AA400
// ---------------------------------------------------------------------------

/// `calcLookAngle`: the tilt towards the watched player, kept within `0..0x1800`.
///
/// The tracked actor is `0x8005F900([this+0x764])`; its `+0xB0` and `+0xAC`
/// floats are compared against the actor's own `+0x788`/`+0x784` and the pair
/// goes through the `1/256`-turn `atan2` at [`W38_ANGLE_CONV`] with the
/// absolute value taken on the *second* operand (the horizontal delta).
///
/// # Original
/// - Ghidra: `FUN_800aa400` at `0x800AA400` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa400_FUN_800aa400.c`
/// - observed: `lfs r2,0xac(r3)` / `fsubs f2,f2,f0` with `f0 = [this+0x784]`,
///   `lfs r1,0xb0(r3)` / `fsubs f1,f1,f0` with `f0 = [this+0x788]`,
///   `fabs f0,f2` / `frsp f2,f0`, `bl 0x801611c0`
/// - observed: `7c600735` is `extsh r0,r3`, then `sth r3,0x792(r31)`, then
///   `bc 4,0` to the `0x1800` test (`6144`), storing `0` or `0x1800`
/// - observed: the pre-clamp store is kept, so the clamped value is written a
///   second time on the two out-of-range paths
///
/// # Arguments
/// - `this`: the actor; `+0x764` is the tracked id, `+0x784`/`+0x788` the own
///   position, `+0x792` the aim angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One id lookup and at most two stores to `+0x792`.
///
/// # Safety
/// `+0x764` must resolve to a readable actor when non-zero; the original does
/// not test the result before reading `+0xB0`/`+0xAC`.
///
/// # Confidence
/// high - every load, the `fabs` operand and both clamp bounds are literal.
pub unsafe fn d_en_toride_kokoopa_calc_look_angle(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    let target = platform::call1(call::GET_PLAYER, tower.look_player_no()) as usize;
    let origin = tower.look_origin();
    let dy = DBaseActor::at(target).pos().y() - origin.y();
    let dx = (DBaseActor::at(target).pos().x() - origin.x()).abs();
    let angle = call2_f64_i16(call::ATAN2, dy as f64, dx as f64);
    tower.set_look_angle(angle);
    if angle < 0 {
        tower.set_look_angle(0);
    } else if angle > LOOK_ANGLE_MAX {
        tower.set_look_angle(LOOK_ANGLE_MAX);
    }
}

// ---------------------------------------------------------------------------
// 0x800AA6A0
// ---------------------------------------------------------------------------

/// `blitzMove`: moves the blitz (`target`) to the Koopaling's hand.
///
/// When `target` is non-null the body runs `this`'s virtual `+0x484`, fills a
/// twelve-byte scratch triple through `this`'s virtual `+0x4E4` (scratch in
/// `r3`, `this` in `r4`), caches the triple at `+0x774..+0x77C` and writes it
/// to `target + 0xAC..+0xB4`. The first component is taken from the scratch
/// register itself, the other two are re-read from the cache.
///
/// # Original
/// - Ghidra: `FUN_800aa6a0` at `0x800AA6A0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa6a0_FUN_800aa6a0.c`
/// - observed: `cmpi cr0,4,r4,0` / `bc 12,2` guard, `lwz r12,0x60(r3)` then
///   slots `+0x484` and `+0x4E4`, `addi r3,r1,8` / `mr r4,r30` before the
///   second call
/// - observed: `stfs` to `+0x774`, `+0x778`, `+0x77C`, then `d03f00ac` from
///   the scratch, `d01f00b0`/`d01f00b4` from the cache
///
/// # Arguments
/// - `this`: the actor; the cache lives at `+0x774..+0x77C`.
/// - `target`: the actor receiving the placement, or `0` for a cache-only
///   pass (in which case the whole body is skipped, not just the writes).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` must have live `+0x484`/`+0x4E4` virtual slots; `target`, when
/// non-zero, must be writable at `+0xAC..+0xB4`.
///
/// # Confidence
/// high - both virtual slots, the scratch address and all six stores are
/// literal.
pub unsafe fn d_en_toride_kokoopa_blitz_move(this: usize, target: usize) {
    if target != 0 {
        let tower = DEnTorideKokoopa::at(this);
        platform::call1(actor_method(this, slot::BLITZ_PREPARE_484), this as u32);
        let mut hand = crate::platform::GuestLocal::new([0f32; 3]);
        platform::call2(
            actor_method(this, slot::BLITZ_HAND_POS),
            hand.as_mut_ptr() as u32,
            this as u32,
        );
        let cache = tower.blitz_pos();
        cache.set_x(hand[0]);
        cache.set_y(hand[1]);
        cache.set_z(hand[2]);
        let target_pos = DBaseActor::at(target).pos();
        target_pos.set_x(hand[0]);
        target_pos.set_y(cache.y());
        target_pos.set_z(cache.z());
    }
}

// ---------------------------------------------------------------------------
// 0x800AA7B0
// ---------------------------------------------------------------------------

/// `calcShellJntPos`: the world position of the shell joint, with `z` forced to 5500.
///
/// `0x80168230(this + 0x6D8, [this+0xAD4], this + 0xAE4)` runs first, then the
/// float at `+0xAEC` is set from `r2 - 0x6C44` ([`W224B_F_5500`], `5500.0f`).
/// The `+0xAEC` field is therefore a height/plane value, not a zeroed timer:
/// the image word at `0x8042C43C` is `0x45ABE000`, not `0x00000000`.
///
/// # Original
/// - Ghidra: `FUN_800aa7b0` at `0x800AA7B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa7b0_FUN_800aa7b0.c`
/// - observed: `addi r5,r3,2788` (`0xAE4`), `lwz r4,0xad4(r3)`,
///   `addi r3,r3,1752` (`0x6D8`), `bl 0x80168230`
/// - observed: `lfs r0,0xffff93bc(r2)` (`r2 - 0x6C44`) then
///   `stfs r0,0xaec(r31)`
///
/// # Arguments
/// - `this`: the actor; `+0x6D8` is the motion node, `+0xAD4` the argument
///   word, `+0xAE4` the destination block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One rebind and one float store.
///
/// # Safety
/// `this + 0x6D8 .. this + 0xAEC` must be writable and the argument word at
/// `+0xAD4` must be acceptable to `0x80168230`.
///
/// # Confidence
/// high - three argument registers, one callee and one constant are literal.
pub unsafe fn d_en_toride_kokoopa_calc_shell_jnt_pos(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    let out = tower.shell_joint_pos();
    platform::call3(call::NODE_WORLD_POS, tower.shell_model_addr(), tower.shell_node(), out.addr);
    out.set_z(read_f32(EFFECT_Z));
}

// ---------------------------------------------------------------------------
// 0x800A9440
// ---------------------------------------------------------------------------

/// `setFireDamage`: a fireball that does not finish the fight: scores it and changes to the
/// hurt state.
///
/// Order, all literal:
///
/// 1. `+0x84C = 60`.
/// 2. The object at `+0x5F8` is asked through its own slot `+0x18`; a zero
///    answer returns immediately.
/// 3. When the object at `+0x6A4` has a non-zero `+0x3C`,
///    `0x801662F0(0.0f, this + 0x67C, 1)` runs. The `0.0f` is
///    `0x8042C414` passed in `f1`, the sub-object pointer in `r3` and `1` in
///    `r4`.
/// 4. `this` is asked through its `+0x60` vtable slot `+0x98`.
/// 5. `0x8008C380(this + 0x79C)` - the collision-area unregister.
/// 6. `other`'s `+0x60` vtable slot `+0x6C` returns a pointer to a kind byte;
///    when `(signed byte) <= 3` the two-float/two-pointer notice spawner
///    `0x800E20A0` is called with `5` as its last word.
/// 7. The `+0x770` handle, when non-zero, is resolved through `0x80162D00`
///    and the result tested against `0x80162510`.
/// 8. `this`'s `+0x60` vtable slot `+0xD4` is called with
///    `DAT_80358404`.
///
/// # Original
/// - Ghidra: `FUN_800a9440` at `0x800A9440` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a9440_FUN_800a9440.c`
/// - observed: `*(undefined4 *)(param_1 + 0x84c) = 0x3c;`,
///   `iVar1 = (**(code **)(**(int **)(param_1 + 0x5f8) + 0x18))();`,
///   `FUN_801662f0((double)*(float *)(unaff_r2 + -0x6c6c),param_1 + 0x67c,1);`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1);`,
///   `FUN_8008c380(param_1 + 0x79c);`,
///   `pbVar2 = (byte *)(**(code **)(*(int *)(param_2 + 0x60) + 0x6c))(param_2);`,
///   `if (*pbVar2 < 4) { FUN_800e20a0(...,param_1,5); }`,
///   the `+0x770` `FUN_80162d00`/`FUN_80162510` pair and
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0xd4))(param_1,&DAT_80358404);`.
/// - extent: `stwu r1,-0x10` at `0x800A9440` through `bclr` at `0x800A954C` =
///   272 bytes, exactly the `functions.tsv` size.
/// - observed: `lbz` / `extsb` / `cmpli r6,3` (`0x800A94D0..0x800A94D8`): the
///   sign-extended byte is compared unsigned.
///
/// # Arguments
/// - `this`: stage actor being ended.
/// - `other`: object whose `+0x60` vtable `+0x6C` slot yields the kind byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `u32` write, four virtual calls, one collision-area unregister, up to two
/// notice calls and one float helper call.
///
/// # Safety
/// `this` must be a live actor with readable `+0x5F8`, `+0x6A4`, `+0x60`,
/// `+0x770`; `other` must expose a callable `+0x60` vtable.
///
/// # Confidence
/// medium - every call, slot and offset is literal; the field roles and the
/// meaning of `DAT_80358404` are inferred.
pub unsafe fn d_en_toride_kokoopa_set_fire_damage(this: usize, other: usize) {
    tower_timer(this);
    let record = DEnBoss::at(this).hit_points() as usize;
    if platform::call1(object_method(record, 0x18), record as u32) == 0 {
        return;
    }
    rewind_mat_clr(this);
    platform::call1(actor_method(this, slot::SLOT_98), this as u32);
    platform::call1(call::COLLISION_RELEASE, DEnTorideKokoopa::at(this).collision().addr);
    // The byte is sign-extended, then compared unsigned.
    let killer = player_no(other) as i8 as i32 as u32;
    if killer <= LAST_PLAYER {
        let score_set = crate::platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f64, f64));
        score_set(
            read_u32(W69_G_NOTICE_OWNER),
            this as u32,
            5,
            killer,
            read_f32(W92_F_SAMPLE_X) as f64,
            read_f32(W69_F_SAMPLE_Y) as f64,
        );
    }
    delete_linked_base(this);
    platform::call2(actor_method(this, slot::CHANGE_STATE), this as u32, state::AFTER_FIRE);
}

// ---------------------------------------------------------------------------
// 0x800AA090
// ---------------------------------------------------------------------------

/// `movelimitCheck`: whether a point `scale` ahead of the Koopaling is beyond the move limit on
/// the side it faces.
///
/// The variant byte at `+0x348` indexes the signed direction table
/// `0x8042C1A0`; that signed byte is converted to `f32` with the
/// `0x43300000`/`2^52 + 2^31` idiom (`lfd` at `0x800AA0BC`, `fsubs` at
/// `0x800AA0DC`), multiplied by the incoming scale in `f1` and added to the
/// actor's `+0xAC` float:
/// `sample = *(+0xAC) + (i8)table[variant] * scale`.
///
/// The limit is `*(this + variant * 4 + 0x840) + camera_x`, where `camera_x` is
/// the `0x800B30C0` helper's float. The comparison direction depends on the
/// variant:
///
/// * `variant == 0`: `1` when `sample >= limit` (`cror 2,1,2` at
///   `0x800AA110` folds GT into EQ).
/// * otherwise: `1` when `sample <= limit` (`cror 2,0,2` at
///   `0x800AA124` folds LT into EQ).
///
/// # Original
/// - Ghidra: `FUN_800aa090` at `0x800AA090` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa090_FUN_800aa090.c`
/// - observed: `dVar3 = (double)(*(float *)(param_2 + 0xac) + (float)((double)
///   (float)((double)CONCAT44(0x43300000,...) - *...-0x6c50) * param_1));`,
///   `dVar2 = (double)(float)((double)*(float *)(param_2 + (uint)*(byte *)
///   (param_2 + 0x348) * 4 + 0x840) + dVar2);` and the `+0x348 == 0` split.
/// - extent: `stwu r1,-0x30` at `0x800AA090` through `bclr` at `0x800AA148` =
///   188 bytes, exactly the `functions.tsv` size.
/// - observed constants: `0x8042C430 = 4503601774854144.0` (`2^52 + 2^31`) and
///   the table `0x8042C1A0`, whose first entries are `1,-1,0,0,32,...`.
///
/// # Arguments
/// - `scale`: distance multiplier, arriving in `f1` (Ghidra's `param_1`).
/// - `this`: actor whose `+0x348` variant, `+0xAC` position and `+0x840`
///   per-variant limits are read.
///
/// # Returns
/// `1` when the reach test passes, `0` otherwise.
///
/// # Side effects
/// None; reads only, plus the `0x800B30C0` helper.
///
/// # Safety
/// `this` must be readable through `+0x840 + 4 * variant`.
///
/// # Confidence
/// high - the conversion idiom, the table, the per-variant limit and both
/// comparison directions are literal.
pub unsafe fn d_en_toride_kokoopa_movelimit_check(scale: f32, this: usize) -> u32 {
    let facing = DActor::at(this).facing() as usize;
    let sign = read_u8(SIDE_SIGN_TABLE + facing) as i8;
    // `(double)sign`, built the way the original converts a signed integer.
    let biased = 0x4330_0000u64 << 32 | ((sign as i32 as u32) ^ 0x8000_0000) as u64;
    let sign = (f64::from_bits(biased) - read_f64(W224B_D_2P52_2P31)) as f32;
    let sample = DBaseActor::at(this).pos().x() + sign * scale;
    let limit = read_f32(move_limit_at(this, facing)) + d_game_com_get_disp_center_x() as f32;
    if facing == 0 {
        (sample >= limit) as u32
    } else {
        (sample <= limit) as u32
    }
}

// ---------------------------------------------------------------------------
// 0x800AA770
// ---------------------------------------------------------------------------

/// `calcRootJntPos`: the world position of the root joint, with `z` forced to 5500.
///
/// `0x80168230` receives `this + 0x604`, the `+0xAD0` word and `this + 0xAD8`;
/// the `+0xAE0` float is then set to the constant `5500.0f`
/// (`0x8042C43C`).
///
/// # Original
/// - Ghidra: `FUN_800aa770` at `0x800AA770` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa770_FUN_800aa770.c`
/// - observed: `FUN_80168230(param_1 + 0x604,*(undefined4 *)(param_1 + 0xad0),
///   param_1 + 0xad8);` and
///   `*(undefined4 *)(param_1 + 0xae0) = *(undefined4 *)(unaff_r2 + -0x6c44);`.
/// - extent: `stwu r1,-0x10` at `0x800AA770` through `bclr` at `0x800AA7AC` =
///   64 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `this`: stage object holding the three fields.
///
/// # Side effects
/// One three-pointer call and one `f32` write at `+0xAE0`.
///
/// # Safety
/// `this` must be readable through `+0xAD8` and writable at `+0xAE0`.
///
/// # Confidence
/// high - both statements are literal, including the `5500.0f` image word
/// `0x45ABE000`.
pub unsafe fn d_en_toride_kokoopa_calc_root_jnt_pos(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    let out = tower.root_joint_pos();
    platform::call3(call::NODE_WORLD_POS, tower.model_addr(), tower.root_node(), out.addr);
    out.set_z(read_f32(EFFECT_Z));
}

// ---------------------------------------------------------------------------
// 0x800A9FC0
// ---------------------------------------------------------------------------

/// `calcJumpRate`: how far to scale a jump so it stays inside the move limit (1.0 when it already
/// does).
///
/// The vtable slot `+0x4E0` yields the scale kept in `f31`. The 0x800AA090
/// height test is run with `4.0f + scale`; when it fails the function returns
/// the default `1.0f` (the initialised result). When it succeeds the gap is
/// `|this[0x840 + variant * 4] + clock() - this[0xAC]|` and is either divided
/// by the vtable scale when it is `>= 16.0f` or replaced by the `-1.0f`
/// fallback otherwise.
///
/// # Original
/// - Ghidra: `FUN_800a9fc0` at `0x800A9FC0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a9fc0_FUN_800a9fc0.c`
/// - observed: `dVar3 = (double)(**(code **)(*(int *)(param_1 + 0x60) + 0x4e0))();`,
///   `iVar2 = FUN_800aa090((double)(float)((double)*(float *)(unaff_r2 + -0x6c60) + dVar3),param_1);`,
///   `dVar4 = (double)FUN_800b30c0();`, the `+0x348`-selected `+0x840` float,
///   `dVar4 = (double)(float)(dVar4 / dVar3);` and the `-1.0f`/`1.0f` arms.
/// - correction: every arithmetic instruction in the body is single precision
///   (`fadds`, `fsubs`, `fabs`, `frsp`, `fdivs`) and the result leaves in `f1`
///   via `fmr f1,f30`, so the function returns `f32` and the export's `double`
///   is the `psq` spill artifact. All four `psq` words are `qr0` f30/f31
///   save/restore pairs (`psq_st f31,0x28(r1),0,0` at `0x800A9FD0`), i.e. plain
///   float movement, not GQR quantisation.
/// - extent: `stwu` at `0x800A9FC0` through `bclr 20,0` at `0x800AA078` = 188
///   bytes, exactly the `functions.tsv` size; the four bytes at `0x800AA07C`
///   are padding before the eight-byte `0x800AA080` getter.
///
/// # Arguments
/// - `this`: actor/stage record with a vtable at `+0x60`, a variant byte at
///   `+0x348`, a reference float at `+0xAC` and the per-variant floats at
///   `+0x840`.
///
/// # Returns
/// The gap divided by the vtable scale, `-1.0f` when the gap is below `16.0f`,
/// or `1.0f` when the `0x800AA090` test fails.
///
/// # Side effects
/// Calls vtable slot `+0x4E0`, then `0x800AA090` (which runs its own
/// `0x800B30C0` probe), and `0x800B30C0` again when that test succeeds.
///
/// # Safety
/// `this` must be a live record whose vtable slot `+0x4E0` returns a non-zero
/// scale and whose `+0x348` byte indexes the `+0x840` table.
///
/// # Confidence
/// high - the branch sense (`bc 4,0` = "not less than") and all five `r2`
/// constants were read from `work/dol/main.elf` (`4.0f`, `1.0f`, `16.0f`,
/// `-1.0f`); the only inferred part is the `f32` return, which the `fmr f1,f30`
/// tail and the single-precision arithmetic settle.
pub unsafe fn d_en_toride_kokoopa_calc_jump_rate(this: usize) -> f32 {
    let reach = call1_f32(actor_method(this, slot::JUMP_REACH), this as u32);
    let mut rate = read_f32(W224_F_RESULT_DEFAULT_C);
    let beyond = w224c_call_f32_u32(
        FN_800AA090_C,
        this as u32,
        read_f32(W224_F_PROBE_BIAS_C) + reach,
    );
    if beyond != 0 {
        let centre = call0_f32(FN_800B30C0_C);
        let facing = DActor::at(this).facing() as usize;
        let gap = (read_f32(move_limit_at(this, facing)) + centre - DBaseActor::at(this).pos().x()).abs();
        // The division runs unless the gap is under 16.0 (unordered counts as not under).
        if !(gap < read_f32(W224_F_RESULT_LIMIT_C)) {
            rate = gap / reach;
        } else {
            rate = read_f32(W224_F_RESULT_FALLBACK_C);
        }
    }
    rate
}

// ---------------------------------------------------------------------------
// 0x800AA220
// ---------------------------------------------------------------------------

/// `wandCcCallback`: what the wand does when it touches a player: asks the player whether it can
/// be hit and hits it if so.
///
/// `record + 4` is the actor. Only when the actor's `+0x38C` byte is exactly
/// `1` and vtable slot `+0x3F0` answers `0` does the function call vtable slot
/// `+0x3F4` with `(actor, this + 4, 0)`. Both slots are re-loaded from `+0x60`
/// in the original, so the body does the same.
///
/// # Original
/// - Ghidra: `FUN_800aa220` at `0x800AA220` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa220_FUN_800aa220.c`
/// - observed: `iVar2 = *(int *)(param_2 + 4);`,
///   `if ((*(char *)(iVar2 + 0x38c) == '\x01') && (iVar1 = (**(code **)(*(int *)(iVar2 + 0x60) + 0x3f0))(iVar2), iVar1 == 0))`
///   and `(**(code **)(*(int *)(iVar2 + 0x60) + 0x3f4))(iVar2,*(undefined4 *)(param_1 + 4),0);`.
/// - extent: `stwu` at `0x800AA220` through `bclr 20,0` at `0x800AA294` = 120
///   bytes, exactly the `functions.tsv` size; eight padding bytes follow before
///   the next entry at `0x800AA2A0`.
///
/// # Arguments
/// - `this`: holder whose `+4` word is forwarded to the actor.
/// - `record`: record whose `+4` word points at the actor.
///
/// # Side effects
/// Calls up to two actor vtable slots.
///
/// # Safety
/// `record + 4` must point at a live actor with a readable vtable at `+0x60`;
/// `this + 4` must be readable.
///
/// # Confidence
/// high - the `lbz`/`cmpli`/`bc` guard, the two slot offsets and the argument
/// list are literal in the raw listing.
pub unsafe fn d_en_toride_kokoopa_wand_cc_callback(this: usize, record: usize) {
    let other = read_u32(record + 4) as usize;
    // Kind 1 is a player.
    if DActor::at(other).kind() == 1
        && platform::call1(actor_method(other, slot::WAND_CHECK_3F0), other as u32) == 0
    {
        platform::call3(
            actor_method(other, slot::WAND_HIT_3F4),
            other as u32,
            read_u32(this + 4),
            0,
        );
    }
}

// ---------------------------------------------------------------------------
// 0x800AA4F0
// ---------------------------------------------------------------------------

/// `changeKokoopa`: leaves the shell.
///
/// The `+0x100` store is a `sth` of zero, so the field is a 16-bit id/flags word
/// and not the byte a naive read of the export's `*(undefined2 *)` might
/// suggest.
///
/// # Original
/// - Ghidra: `FUN_800aa4f0` at `0x800AA4F0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa4f0_FUN_800aa4f0.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x60) + 0x4d8))();` then
///   `*(undefined2 *)(param_1 + 0x100) = 0;`.
/// - extent: `stwu` at `0x800AA4F0` through `bclr 20,0` at `0x800AA52C` = 64
///   bytes, exactly the `functions.tsv` size; the four-byte `bclr` body at
///   `0x800AA530` is a separate untracked stub.
///
/// # Arguments
/// - `this`: record whose `+0x60` vtable slot `+0x4D8` is the release call.
///
/// # Side effects
/// One vtable call (receiver `this`, no other arguments) and the `+0x100`
/// clear.
///
/// # Safety
/// `this` must be a live record with a readable vtable at `+0x60` and a
/// writable `+0x100` word.
///
/// # Confidence
/// high - the `lwz r12,0x60(r3)` / `lwz r12,0x4d8(r12)` / `bcctr` chain keeps
/// `r3 = this`, and the `li r0,0` / `sth r0,0x100(r31)` pair is literal.
pub unsafe fn d_en_toride_kokoopa_change_kokoopa(this: usize) {
    platform::call1(actor_method(this, slot::BECOME_KOKOOPA), this as u32);
    DBaseActor::at(this).angle().set_x(0);
}

// ---------------------------------------------------------------------------
// 0x800A99D0
// ---------------------------------------------------------------------------

/// `setQuakeDamage`: hurt by a quake: scores it and changes to the hurt state.
///
/// Order of operations, all of it guarded only where the original guards:
///
/// 1. When `[[this + 0x6A4] + 0x3C] != 0`, the track at `this + 0x67C` is
///    stopped through `0x801662F0` with index `1`. The `f1 = 0.0f` load in the
///    original is dead: `0x801662F0` only reads `r3`/`r4` (it computes
///    `[r3 + 0x28] + r4 * 0x38`), but the register is still set as in the
///    original.
/// 2. Virtual slot `0x98` of the `+0x60` vtable runs on `this`.
/// 3. The collision area at `this + 0x79C` is unlinked by `0x8008C380`.
/// 4. `0x800E23C0(0.0f, 24.0f, owner, this, 5)` submits the kind-`5` notice;
///    `owner` is the `r13 - 0x5630` pointer.
/// 5. When `[this + 0x770]` is non-zero it is looked up through `0x80162D00`,
///    and a non-zero answer is passed on to `0x80162510` (the destroy walk).
/// 6. Virtual slot `0xD4` of the `+0x60` vtable runs on `this` with the
///    `0x803584C4` record.
///
/// # Original
/// - Ghidra: `FUN_800a99d0` at `0x800A99D0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800a99d0_FUN_800a99d0.c`
/// - observed: `if (*(int *)(*(int *)(param_1 + 0x6a4) + 0x3c) != 0)`,
///   `FUN_801662f0((double)*(float *)(unaff_r2 + -0x6c6c),param_1 + 0x67c,1);`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1);`,
///   `FUN_8008c380(param_1 + 0x79c);`,
///   `FUN_800e23c0(0.0f,24.0f,*(undefined4 *)(unaff_r13 + -0x5630),param_1,5);`,
///   `iVar1 = FUN_80162d00();` when `[this+0x770] != 0`,
///   `if (iVar1 != 0) FUN_80162510();` and
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0xd4))(param_1,&DAT_803584c4);`.
/// - extent: `stwu r1,-0x10` at `0x800A99D0` through `bclr` at `0x800A9A88` =
///   188 bytes, exactly the `functions.tsv` size.
/// - correction: the export prints `FUN_80162d00()` with no argument and
///   `FUN_80162510()` with no argument, but `r3` still holds `[this + 0x770]`
///   at the first `bl` and the *lookup result* at the second (`0x800A9A38`
///   `lwz r3,0x770(r31)` ... `0x800A9A58` `bl 0x80162510` with `r3` untouched
///   after the compare). Both are passed here.
/// - correction: `unaff_r2`/`unaff_r13` are the small-data bases; the two
///   float literals are `0x8042C414 = 0.0f` and `0x8042C41C = 24.0f`.
///
/// # Arguments
/// - `this`: the actor being torn down.
///
/// # Side effects
/// One track stop, three virtual calls, one notice submission, one collision
/// unlink and, when `+0x770` resolves, one destroy walk.
///
/// # Safety
/// `this` must be a live actor with the `+0x60` vtable (slots `0x98` and
/// `0xD4`), a `+0x6A4` record with a readable `+0x3C`, and a linked collision
/// area at `+0x79C`.
///
/// # Confidence
/// high - every branch, slot, offset and argument is literal; the two argument
/// corrections come straight from the `lwz r3` / `bl` pairs.
pub unsafe fn d_en_toride_kokoopa_set_quake_damage(this: usize) {
    rewind_mat_clr(this);
    platform::call1(actor_method(this, slot::SLOT_98), this as u32);
    platform::call1(call::COLLISION_RELEASE, DEnTorideKokoopa::at(this).collision().addr);
    w224d_call2_f64_ptr3_D(
        call::QUAKE_SCORE_SET,
        read_f32(ZERO) as f64,
        read_f32(W224D_F_24) as f64,
        read_u32(W69_G_NOTICE_OWNER),
        this as u32,
        5,
    );
    delete_linked_base(this);
    platform::call2(actor_method(this, slot::CHANGE_STATE), this as u32, state::AFTER_QUAKE);
}

// ---------------------------------------------------------------------------
// 0x800AA150
// ---------------------------------------------------------------------------

/// `moveRevise`: puts the Koopaling back inside its move limit after it has crossed it.
///
/// The height at `+0xE8` selects a sign (`+1.0f` when it is above `0.0f`,
/// `-1.0f` at or below) and, through `0.9f - sign`, a truncation index: the
/// positive side gives `0.9 - 1 = -0.1` (index `0`), the negative side gives
/// `0.9 + 1 = 1.9` (index `1`), and a height of exactly `0.0f` forces index
/// `0`. The candidate is
/// `this[0x840 + index*4] + 0x800B30C0()` - the camera x of the scroll
/// snapshot. Then:
///
/// * height below zero: the candidate gains `+1.0f` and `+0xAC` rises to it
///   when `+0xAC` was smaller;
/// * otherwise: the candidate loses `1.0f` and `+0xAC` drops to it when it was
///   larger.
///
/// The two comparisons use a fresh read of `+0xE8` (the original reloads it at
/// `0x800AA1B4`, after the `0x800B30C0` call); the index selection uses the
/// value read before that call (`0x800AA16C`/`0x800AA190`).
///
/// # Original
/// - Ghidra: `FUN_800aa150` at `0x800AA150` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa150_FUN_800aa150.c`
/// - observed: `if (*(float *)(param_1 + 0xe8) <= *(float *)(unaff_r2 + -0x6c6c))`
///   choosing `-0x6c5c` / `-0x6c70`; `uVar2 = (uint)(*(float *)(unaff_r2 +
///   -0x6c48) - fVar1);`; `if (0.0f == *(float *)(param_1 + 0xe8)) uVar2 = 0;`;
///   `dVar3 = (double)FUN_800b30c0();`;
///   `fVar1 = (float)((double)*(float *)(param_1 + (uVar2 & 0xff) * 4 + 0x840)
///   + dVar3);`; then the two `+1.0f`/`-1.0f` branches on `+0xAC`.
/// - extent: `stwu r1,-0x20` at `0x800AA150` through `bclr` at `0x800AA21C` =
///   208 bytes, exactly the `functions.tsv` size.
/// - correction: the export widens the sum to `double`; the instruction is
///   `fadds f2,f3,f1` (`0x800AA1C8`), so the addition is single precision.
///   `0x800B30C0` likewise returns an `f32` in `f1` (its own body ends in
///   `fadds`), which [`d_game_com_get_disp_center_x`] widens to `f64` exactly; narrowing it
///   back reproduces the original single-precision addend.
/// - observed constants: `0x8042C414 = 0.0f`, `0x8042C410 = 1.0f`,
///   `0x8042C424 = -1.0f`, `0x8042C438 = 0.9f`.
///
/// # Arguments
/// - `this`: object with an `f32` height at `+0xE8`, two `f32` coefficients at
///   `+0x840`/`+0x844` and the steered offset at `+0xAC`.
///
/// # Side effects
/// At most one `+0xAC` write; reads only otherwise.
///
/// # Safety
/// `this + 0x840` must cover both coefficient slots and the camera object
/// behind `0x800B30C0` must be live.
///
/// # Confidence
/// high - the sign split, the `0.9f` bias, the truncation, the two coefficient
/// slots and both comparisons are literal; `fctiwz` truncation is reproduced
/// with `as i32` (the only reachable inputs are `-0.1` and `1.9`).
pub unsafe fn d_en_toride_kokoopa_move_revise(this: usize) {
    let base = DBaseActor::at(this);
    let speed_x = base.speed().x();
    let sign = if speed_x <= read_f32(ZERO) {
        read_f32(MINUS_ONE)
    } else {
        read_f32(ONE)
    };
    // 0 moving right, 1 moving left (0.9 - sign, truncated), and 0 when still.
    let mut side = (read_f32(W224D_F_09) - sign) as i32;
    if speed_x == read_f32(ZERO) {
        side = 0;
    }
    let centre = d_game_com_get_disp_center_x() as f32;
    let bound = read_f32(move_limit_at(this, (side as u32 & 0xFF) as usize)) + centre;
    if base.speed().x() < read_f32(ZERO) {
        let left = read_f32(ONE) + bound;
        if base.pos().x() < left {
            base.pos().set_x(left);
        }
    } else {
        let right = bound - read_f32(ONE);
        if right < base.pos().x() {
            base.pos().set_x(right);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800AA620
// ---------------------------------------------------------------------------

/// `calcDirAngle`: turns `angle.y` towards the facing side at the rate `step`.
///
/// Virtual slot `0x520` of the `+0x60` vtable supplies the speed. The
/// `+0x348` variant byte indexes the signed direction table at
/// `0x8042C1A0` (`r2 - 0x6EE0`), the byte is sign-extended (`extsb`), the
/// product is truncated to `short` (`extsh`) and handed to the `s16` approach
/// helper `0x8015F4F0` together with `this + 0x102` and the caller's step.
///
/// # Original
/// - Ghidra: `FUN_800aa620` at `0x800AA620` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa620_FUN_800aa620.c`
/// - observed: `sVar1 = (**(code **)(*(int *)(param_1 + 0x60) + 0x520))();`,
///   `FUN_8015f4f0(param_1 + 0x102,(int)(short)((char)(&DAT_8042c1a0)
///   [*(byte *)(param_1 + 0x348)] * sVar1),param_2);`.
/// - extent: `stwu r1,-0x10` at `0x800AA620` through `bclr` at `0x800AA688` =
///   108 bytes, exactly the `functions.tsv` size.
/// - correction: the multiply is `mullw r0,r0,r3` on the full return word,
///   not on a sign-extended `short`; the product is the thing that is
///   truncated by `extsh` (`0x800AA66C`). The `lbzx` byte is signed
///   (`extsb`, `0x800AA660`).
/// - observed table: `0x8042C1A0 = {1, -1, 0, 0, 32, 0, -32, 0, 4, 0, -4,
///   0, ...}`, the same direction table other `stage.rs` bodies use as
///   [`W69_SIDE_TABLE`].
///
/// # Arguments
/// - `this`: actor whose `+0x102` angle is approached.
/// - `step`: forwarded unchanged in `r5`.
///
/// # Side effects
/// One virtual call and one `s16` write at `+0x102`.
///
/// # Safety
/// `this + 0x60` must hold a live vtable with the `0x520` slot, and `+0x348`
/// must be a variant index below `128`.
///
/// # Confidence
/// high - slot, table, sign extensions and the helper call are literal.
pub unsafe fn d_en_toride_kokoopa_calc_dir_angle(this: usize, step: u32) -> u32 {
    let turn = platform::call1(actor_method(this, slot::FACING_ANGLE), this as u32) as i32;
    let sign = read_u8(SIDE_SIGN_TABLE + DActor::at(this).facing() as usize) as i8 as i32;
    let target = (sign * turn) as i16 as i32;
    platform::call3(
        call::CHASE_ANGLE,
        (this + DBaseActor::OFFSET_ANGLE + 2) as u32,
        target as u32,
        step,
    )
}

// ---------------------------------------------------------------------------
// 0x800AA2A0
// ---------------------------------------------------------------------------

/// `calcAttackTarget`: the active player slot nearest in x (slot 0 unless one of 1..3 beats it).
///
/// The body walks slots `1..3` against a running best (seeded with slot `0`).
/// For each slot the actor pointer is resolved twice through `0x8005F900`
/// (once for the best slot, once for the candidate), the candidate must be
/// non-null and set in the `r13 - 0x59D8` active-player bit set; the best slot
/// is then replaced when it is null, when its bit is clear, or when
/// `|this[+0xAC] - candidate[+0xAC]|` is strictly below
/// `|this[+0xAC] - best[+0xAC]|`. The winner index is returned in `r3`.
///
/// # Original
/// - Ghidra: `FUN_800aa2a0` at `0x800AA2A0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa2a0_FUN_800aa2a0.c`
/// - observed: `FUN_802dcd74()` / `FUN_802dcdc0()` are the `_savegpr_27` /
///   `_restgpr_27` stubs (the `stwu`/`addi r11`/`bl` prologue pair), so they
///   carry no behaviour and are elided; they keep `r3` so the incoming object
///   survives, which is why Ghidra prints the function as argument-less.
/// - observed: `iVar2 = FUN_8005f900(uVar5)` then `iVar3 = FUN_8005f900(uVar4)`
///   (best looked up before the candidate), the `lbz r4,0xffffa628(r13)`
///   active-player byte reused by both `slw`/`and` tests, the
///   `lfs 0xac(r27)` / `lfs 0xac(r30)` / `lfs 0xac(r3)` triplet, the two
///   `fsubs`/`fabs`/`frsp` pairs, `fcmpo cr0,f1,f0` and the
///   `addi r28,r28,1` / `cmpi cr0,28,r28,4` bound.
/// - observed: `mr r3,r29` and `bl 0x802dcdc0` before the `bclr`, so the chosen
///   index is the return value even though Ghidra declares the function void.
///
/// # Arguments
/// - `this`: object whose `+0xAC` is the reference x coordinate.
///
/// # Returns
/// The winning slot, `0..3`.
///
/// # Side effects
/// Only the six `0x8005F900` lookups (best and candidate for slots 1, 2, 3).
///
/// # Safety
/// `this + 0xAC` and the `+0xAC` word of every non-null player returned by
/// `0x8005F900` must be readable.
///
/// # Confidence
/// high - the loop, both bit tests, the vacuous best slot, the two absolute
/// differences and the strict `<` are all literal in the disassembly.
pub unsafe fn d_en_toride_kokoopa_calc_attack_target(this: usize) -> u32 {
    let mut best = 0u32;
    for slot_no in 1..4u32 {
        let best_player = platform::call1(call::GET_PLAYER, best) as usize;
        let candidate = platform::call1(call::GET_PLAYER, slot_no) as usize;
        if candidate == 0 {
            continue;
        }
        let active = read_u8(W105_G_ACTIVE_PLAYERS);
        if active & (1u64 << (slot_no & 63)) as u8 == 0 {
            continue;
        }
        if best_player == 0 || active & (1u64 << (best & 63)) as u8 == 0 {
            best = slot_no;
        } else {
            let here = DBaseActor::at(this).pos().x();
            let best_distance = (here - DBaseActor::at(best_player).pos().x()).abs();
            let distance = (here - DBaseActor::at(candidate).pos().x()).abs();
            if distance < best_distance {
                best = slot_no;
            }
        }
    }
    best
}

// ---------------------------------------------------------------------------
// 0x800AA480
// ---------------------------------------------------------------------------

/// `changeShell`: retreats into the shell.
///
/// The vtable is fetched from `this + 0x60` twice (once per call, exactly as
/// the original reloads `r12`); slot `+0x4DC` is called with `this` still in
/// `r3`, slot `+0x540` is called after an explicit `mr r3,r31`. The trailing
/// `li r0,0` / `sth r0,0x100(r31)` then zeroes the 16-bit flag at `+0x100`.
///
/// # Original
/// - Ghidra: `FUN_800aa480` at `0x800AA480` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa480_FUN_800aa480.c`
/// - observed: `lwz r12,0x60(r3)` / `lwz r12,0x4dc(r12)` / `mtspr 288,r12` /
///   `bcctr 20,0`, then the `lwz r12,0x60(r31)` / `mr r3,r31` /
///   `lwz r12,0x540(r12)` / `bcctr 20,0` pair, then
///   `li r0,0` / `sth r0,0x100(r31)`.
///
/// # Arguments
/// - `this`: object with a vtable pointer at `+0x60` and a flag at `+0x100`.
///
/// # Side effects
/// Two virtual calls and one 16-bit store.
///
/// # Safety
/// `this + 0x60` must hold a readable vtable whose `+0x4DC` and `+0x540`
/// entries are callable with the object in `r3`, and `this + 0x100` must be a
/// writable `u16`.
///
/// # Confidence
/// high - two indirections and one store, all literal.
pub unsafe fn d_en_toride_kokoopa_change_shell(this: usize) {
    platform::call1(actor_method(this, slot::BECOME_SHELL), this as u32);
    platform::call1(actor_method(this, slot::SHELL_540), this as u32);
    DBaseActor::at(this).angle().set_x(0);
}

// ---------------------------------------------------------------------------
// 0x800AA7F0
// ---------------------------------------------------------------------------

/// `isTorideBoss`: whether the profile ID is one of the tower bosses (`0xF1..0xF7`, `0xC3`).
///
/// Only two ranges answer `1`: the single value `0x00C3` (taken from the
/// `u < 0xF1` arm) and `0x00F1..=0x00F7` (the `u >= 0xF1` arm, which rejects
/// `0x00F8` and above). Everything else answers `0`: `0x00FC` returns at the
/// first test, `0x00FD..=0x00FF` and `0x0100` and above all fall through the
/// third arm's three comparisons into `li r3,0`.
///
/// # Original
/// - Ghidra: `FUN_800aa7f0` at `0x800AA7F0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa7f0_FUN_800aa7f0.c`
/// - observed: `lhz r0,0x8(r3)`, then the `cmpi` ladder
///   `0xFC` / `0xF1` / `0xC3` / `0xF8` / `0x100` / `0xFF` with the
///   `bc 12,2` (`beq`) and `bc 4,0` (`bf 0`, i.e. signed `>=`) branches, and
///   the three return sites `li r3,1` / `li r3,0` / `li r3,0`.
/// - correction: Ghidra collapses the two upper arms into
///   `if ((uVar1 == 0x100) || ((uVar1 < 0x100 && (uVar1 < 0xff)))) return 0;`
///   followed by `return 0`; the disassembly simply answers `0` on every path
///   above `0x00FC`, so the structure here follows the branch ladder.
/// - note: the `0xF1` test is `bf 0` (`>=`), so `0x00F1` itself reaches the
///   `0xF8` arm and answers `1`; Ghidra's `0xf7 < uVar1` describes the same
///   set.
///
/// # Arguments
/// - `this`: object whose `+8` word is classified.
///
/// # Returns
/// `1` for `0x00C3` and `0x00F1..=0x00F7`, `0` otherwise.
///
/// # Confidence
/// high - a 26-instruction leaf with no memory writes; every branch target was
/// resolved against the raw words.
pub unsafe fn d_en_toride_kokoopa_is_toride_boss(this: usize) -> u32 {
    let profile = read_u16(this + PROFILE_ID);
    match profile {
        0x00F1..=0x00F7 | 0x00C3 => 1,
        _ => 0,
    }
}

// ===========================================================================
// Wave 225, lane A - the last two `game::stage` bodies,
// `0x800AA850` and `0x800AA920`.
//
// Both are vtable slots of the object behind the `0x80314534` vtable (slots
// 21 and 23; slot 22 is the `0x800AA8B0` variant that adds a `+0xAF4` virtual
// call). They are byte-identical effect submits: take the effect handle that
// the actor's `+0xAF0` handle set keeps in its `+0x04` slot, build the
// three-float position record `{+0xAC, +0xB0, 5500.0f}` and hand it to the
// effect submitter `0x8016C890` with a null scale vector.
//
// With these two bodies `game::stage` is complete once the other wave-225
// lanes merge: every remaining entry of the `main.dol` ledger for this module
// is owned by another lane of the same wave.
// ===========================================================================

// ---------------------------------------------------------------------------
// 0x800AA850
// ---------------------------------------------------------------------------

/// `jumpEffect`: the effect of leaving the ground.
///
/// The handle set is the pointer at `+0xAF0`; only its `+0x04` slot is read
/// here (the sibling body `0x800AA8B0` uses `+0x1C`, and `0x800AADE0` the
/// `+0x20`/`+0x24` pair, so the set is an array of resolved effect handles).
/// The body returns immediately when that slot is zero. Otherwise it builds
/// the position record on the stack in `x`, `y`, `z` order and emits
/// `0x8016C890(handle, 0, &record, 0, 0)` - the fifth argument is a null scale
/// vector, which is what the original passes in `r7`.
///
/// # Original
/// - Ghidra: `FUN_800aa850` at `0x800AA850` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa850_FUN_800aa850.c`
/// - observed: `if (*(int *)(*(int *)(param_1 + 0xaf0) + 4) != 0) {`,
///   `local_14 = *(undefined4 *)(param_1 + 0xb0);`,
///   `local_18 = *(undefined4 *)(param_1 + 0xac);`,
///   `local_10 = *(undefined4 *)(unaff_r2 + -0x6c44);` and
///   `FUN_8016c890(*(undefined4 *)(*(int *)(param_1 + 0xaf0) + 4),0,&local_18,0,0);`.
/// - extent: `stwu r1,-0x20` at `0x800AA850` through `bclr 20,0` at
///   `0x800AA8A8` = 92 bytes, exactly the `functions.tsv` size. The four zero
///   bytes at `0x800AA8AC` are alignment padding before `0x800AA8B0`.
/// - raw words: `lwz r8,0xaf0(r3)` / `lwz r0,0x4(r8)` / `cmpi cr0,0,r0,0` /
///   `beq`; the three `stfs` to `0x8`/`0xC`/`0x10(r1)`; `li r4,0`,
///   `li r6,0`, `li r7,0`; `lwz r3,0x4(r8)`; `bl 0x8016C890`.
/// - `r2 - 0x6C44` -> `0x8042C43C`: image word `0x45ABE000` = `5500.0f`
///   (read back from `main.elf`), the existing [`W224B_F_5500`] constant.
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`/`+0xB0` and the `+0xAF0` effect
///   handle set with its handle at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8016C890` effect submission when the `+0x04` handle is non-zero.
///
/// # Safety
/// `this` and `*(this + 0xAF0)` must be readable, the handle set must be
/// initialised, and the handle must be live for `0x8016C890`.
///
/// # Confidence
/// high - the guard, the three-record layout, the four zero arguments and the
/// `5500.0f` constant are literal in the disassembly; no register is
/// reconstructed.
pub unsafe fn d_en_toride_kokoopa_jump_effect(this: usize) {
    create_jump_effect(this);
}

// ---------------------------------------------------------------------------
// 0x800AA920
// ---------------------------------------------------------------------------

/// `landonEffect`: the effect of landing.
///
/// The two entries sit two vtable slots apart (21 and 23) in the
/// `0x80314534` table, with the `+0xAF4` virtual variant `0x800AA8B0` between
/// them; the compiler emitted the same 92-byte body twice rather than sharing
/// it, and the raw words were compared instruction by instruction.
///
/// # Original
/// - Ghidra: `FUN_800aa920` at `0x800AA920` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aa920_FUN_800aa920.c`
/// - observed: the export is textually identical to
///   `800aa850_FUN_800aa850.c`, including
///   `FUN_8016c890(*(undefined4 *)(*(int *)(param_1 + 0xaf0) + 4),0,&local_18,0,0);`.
/// - extent: `stwu r1,-0x20` at `0x800AA920` through `bclr 20,0` at
///   `0x800AA978` = 92 bytes, exactly the `functions.tsv` size. The four zero
///   bytes at `0x800AA97C` are alignment padding before `0x800AA980`.
/// - raw words: `lwz r8,0xaf0(r3)` / `lwz r0,0x4(r8)` / `cmpi cr0,0,r0,0` /
///   `beq 0x800AA96C`; the three `stfs` to `0x8`/`0xC`/`0x10(r1)`;
///   `lfs r0,0xffff93bc(r2)`; `li r4,0`, `li r6,0`, `li r7,0`;
///   `bl 0x8016C890` (`0x480C1F29`, target `0x8016C890`).
/// - `r2 - 0x6C44` is the same `5500.0f` slot (`0x8042C43C`, word
///   `0x45ABE000`), i.e. the existing [`W224B_F_5500`].
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`/`+0xB0` and the `+0xAF0` effect
///   handle set with its handle at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8016C890` effect submission when the `+0x04` handle is non-zero.
///
/// # Safety
/// Same contract as [`d_en_toride_kokoopa_jump_effect`]: `this` and `*(this + 0xAF0)` readable and
/// the resolved handle live for `0x8016C890`.
///
/// # Confidence
/// high - identical instruction sequence to [`d_en_toride_kokoopa_jump_effect`], re-read from
/// `main.elf` at `0x800AA920..0x800AA978`.
pub unsafe fn d_en_toride_kokoopa_landon_effect(this: usize) {
    create_jump_effect(this);
}

// ---------------------------------------------------------------------------
// 0x800AADE0
// ---------------------------------------------------------------------------

/// `downLandOnEffect`: the two effects of a heavy landing, scaled by `factor`.
///
/// The actor's backing object at `+0xAF0` carries two effect-resource handles.
/// For each non-null handle the function submits one five-argument effect
/// request: handle, `0`, a three-float position at `r1+0x14`, `0`, and a
/// three-float factor block at `r1+0x8`. The position is the actor's own
/// `+0xAC`/`+0xB0` pair with a literal `5500.0f` third component; the factor
/// block is the incoming single-precision argument repeated three times.
///
/// # Original
/// - Ghidra: `FUN_800aade0` at `0x800AADE0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800aade0_FUN_800aade0.c`
/// - observed: `local_1c = *(undefined4 *)(param_2 + 0xac);`,
///   `local_18 = *(undefined4 *)(param_2 + 0xb0);`,
///   `local_14 = *(undefined4 *)(unaff_r2 + -0x6c44);`,
///   `local_28 = local_24 = local_20 = (float)param_1;`, then
///   `iVar1 = *(int *)(*(int *)(param_2 + 0xaf0) + 0x20); if (iVar1 != 0)
///   FUN_8016c890(iVar1,0,&local_1c,0,&local_28);` and the identical block
///   reading `+0x24`.
/// - extent: `stwu r1,-0x30` at `0x800AADE0` through `bclr 20,0` at
///   `0x800AAE70` = 148 bytes, exactly the `functions.tsv` size.
/// - correction: the export declares `param_1` as `double` because of the
///   `psq_st` frame slots, but the three `stfs f1,...` stores at
///   `0x800AAE0C..0x800AAE14` copy a single-precision register, so the
///   argument is one `f32` in `f1`. The `unaff_r2` reference is the
///   `r2 - 0x6C44` sdata2 slot `0x8042C43C` (`0x45ABE000` = `5500.0f`).
///   The five-argument call order is `r3 = handle`, `r4 = 0`,
///   `r5 = r1+0x14`, `r6 = 0`, `r7 = r1+0x8`.
///
/// # Arguments
/// - `this`: actor whose `+0xAC`/`+0xB0` position and `+0xAF0` handle block
///   are read.
/// - `factor`: single-precision value stored into all three components of the
///   factor block.
///
/// # Returns
/// Nothing; `r3` is never set before the epilogue.
///
/// # Side effects
/// Up to two `0x8016C890` effect submissions.
///
/// # Safety
/// `this` must be a live actor with a readable `+0xAF0` object, and
/// `read_u32(this + 0xAF0)` must name a live effect resource.
///
/// # Confidence
/// high - the two guard-and-submit blocks, the stack layout and the three
/// `stfs f1` stores are literal; only the gameplay meaning of the factor
/// block is inferred.
pub unsafe fn d_en_toride_kokoopa_down_land_on_effect(this: usize, factor: f32) {
    let base = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new([0u32; 3]);
    let mut scale = crate::platform::GuestLocal::new([0u32; 3]);
    position[0] = base.pos().x().to_bits();
    position[1] = base.pos().y().to_bits();
    position[2] = read_u32(EFFECT_Z);
    scale[0] = factor.to_bits();
    scale[1] = factor.to_bits();
    scale[2] = factor.to_bits();
    let names = DEnTorideKokoopa::at(this).effect_names() as usize;
    for offset in [0x20, 0x24] {
        let effect = read_u32(names + offset);
        if effect != 0 {
            platform::call5(call::CREATE_EFFECT, effect, 0, position.as_ptr() as u32, 0, scale.as_ptr() as u32);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800AB590
// ---------------------------------------------------------------------------

/// `checkDownJump`: whether there is floor at the two tiles under the Koopaling to jump down to.
///
/// The actor's `+0xAC` is the probe `x`; the probe `z` starts at
/// `+0xB0 - 8.0f` and is stepped by `+16.0f` per iteration, so the two samples
/// sit `8.0f` and `24.0f` above the origin. Each sample goes through the map
/// cell probe `0x80070BA0` with the actor's `+0x38F` byte as its third
/// argument. The loop returns `1` as soon as a probe yields exactly `1` or
/// exactly `0x8000`, and `0` once two samples have missed.
///
/// # Original
/// - Ghidra: `FUN_800ab590` at `0x800AB590` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ab590_FUN_800ab590.c`
/// - observed: `iVar5 = 0;`, `dVar7 = (double)*(float *)(param_1 + 0xac);`,
///   `fVar1 = *(float *)(param_1 + 0xb0) - *(float *)(unaff_r2 + -0x6c34);`,
///   then `iVar3 = FUN_80070ba0(dVar7,dVar6,*(undefined1 *)(param_1 + 0x38f));`,
///   `if ((iVar3 == 1) || (iVar3 == 0x8000)) break;`, `iVar5 = iVar5 + 1;`,
///   `fVar1 = (float)(dVar6 - dVar8);`, `if (1 < iVar5) { uVar4 = 0; ... }`
///   and `uVar4 = 1;` on the hit path.
/// - extent: `stwu r1,-0x40` at `0x800AB590` through `bclr 20,0` at
///   `0x800AB640` = 180 bytes, exactly the `functions.tsv` size.
/// - correction: the export's `unaff_GQR0`/`ldexpf` blocks and the three
///   "removing unreachable block" warnings at `0x800AB618..0x800AB628` are
///   the `psq_l`/`psq_st` spill slots of `f29`/`f30`/`f31`; the raw words show
///   plain `lfs`/`stfs`/`fsubs`. The two sdata2 floats are `r2 - 0x6C34`
///   (`0x8042C44C`, `8.0f`) and `r2 - 0x6C58` (`0x8042C428`, `16.0f`); the
///   counter test is `cmpi cr0,31,r31,2` / `bc 12,0` at `0x800AB608`/
///   `0x800AB60C`, i.e. loop while the counter is `0` or `1`.
///
/// # Arguments
/// - `this`: actor whose `+0xAC`/`+0xB0` position and `+0x38F` layer byte are
///   read.
///
/// # Returns
/// `1` when either sample's attribute word is `1` or `0x8000`, `0` otherwise.
///
/// # Side effects
/// At most two `0x80070BA0` map-cell probes.
///
/// # Safety
/// `this` must be a live actor and the stage map tables the probe reads must
/// be initialised.
///
/// # Confidence
/// medium - the probe count, both offsets, the `+0x38F` argument and the two
/// compared attribute words are literal; the meaning of the `1` and `0x8000`
/// attribute codes and of the `+0x38F` selector is not recoverable from this
/// body.
pub unsafe fn d_en_toride_kokoopa_check_down_jump(this: usize) -> u32 {
    let base = DBaseActor::at(this);
    let x = base.pos().x();
    let mut y = base.pos().y() - read_f32(W225_F_PROBE_GAP_B);
    let step = read_f32(W224_F_RESULT_LIMIT_C);
    let layer = DActor::at(this).layer() as u32;
    // Two probes, 16 units apart.
    for _ in 0..2 {
        let unit = call_f32x2_u32x2(call::GET_UNIT_TYPE, x, y, layer, 0);
        if unit == 1 || unit == 0x8000 {
            return 1;
        }
        y -= step;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800AB650
// ---------------------------------------------------------------------------

/// `isCreateBlitz`: whether the blitz-creating animation has reached the frame at which the blitz
/// appears.
///
/// The interface lookup is the one this file already uses for the actor's
/// `+0x394` sub-object: vtable slot `+0x28` yields the state object, and that
/// object's `+0x14` slot answers the descriptor query. A zero answer skips the
/// whole tail and returns `0`.
///
/// The scalar handed to `0x801690E0` is *not* loaded by this function: the
/// `+0x510` callback runs with `r3 = this`, and whatever it leaves in `f1` is
/// the value the range test receives. That is modelled by returning the slot's
/// `f1` result from [`call_vtable_slot1_f32_C`] rather than by inventing a
/// field read.
///
/// # Original
/// - Ghidra: `FUN_800ab650` at `0x800AB650` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ab650_FUN_800ab650.c`
/// - observed: `piVar1 = (int *)(**(code **)(*(int *)(param_1 + 0x394) + 0x28))
///   (param_1 + 0x394);`, `uVar2 = (**(code **)(*piVar1 + 0x14))(piVar1,
///   &DAT_80358304);`, `if ((int)(-uVar2 | uVar2) < 0)`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x510))(param_1);`,
///   `iVar3 = FUN_801690e0(param_1 + 0x644);`, `if (iVar3 != 0) return 1;`
///   and `return 0;`.
/// - extent: `stwu r1,-0x10` at `0x800AB650` through `bclr 20,0` at
///   `0x800AB6E0` = 148 bytes, exactly the `functions.tsv` size. The 12 zero
///   bytes at `0x800AB6E4..0x800AB6EF` are the gap before the 8-byte float
///   getter at `0x800AB6F0` and are not part of this body.
/// - correction: `(int)(-uVar2 | uVar2) < 0` is the compiler's "not zero" test
///   (`neg r0,r3` / `or r0,r0,r3` / `rlwinm. r0,r0,0,1,31` at
///   `0x800AB690..0x800AB698`), i.e. `uVar2 != 0`, not "positive". The export
///   drops the `f1` argument of the `0x801690E0` call because the function
///   never writes it: `0x800AB6B4..0x800AB6B8` only sets `r3 = this + 0x644`
///   before the `bl`, so the value is the `+0x510` callback's `f1` result.
///
/// # Arguments
/// - `this`: actor; `+0x394` is the interface sub-object, `+0x60` its vtable
///   and `+0x644` the animation element tested by `0x801690E0`.
///
/// # Returns
/// `1` when the interface answered, the callback ran and the range test
/// succeeded; `0` otherwise.
///
/// # Side effects
/// Two virtual calls (interface `+0x28`, interface state `+0x14`), one `+0x510`
/// callback on the actor and, when all of them pass, one `0x801690E0` query.
///
/// # Safety
/// `this + 0x394` must hold a sub-object whose vtable has a `+0x28` slot, that
/// result a live object with a `+0x14` slot, `+0x60` a vtable with a `+0x510`
/// slot, and `this + 0x644` the animation element layout `0x801690E0` reads
/// (a `+0x04` object, a `+0x30` float bound and a `+0x34` flag byte).
///
/// # Confidence
/// high - both slots, the descriptor, the `!= 0` test and the range-test call
/// are literal in the listing; `medium` only for the *role* of the `f1` scalar
/// and the two opaque descriptors, whose meaning lives in the callees.
pub unsafe fn d_en_toride_kokoopa_is_create_blitz(this: usize) -> u32 {
    let state_manager = this + DActorMultiState::OFFSET_STATE_MGR;
    let current = platform::call1(object_method(state_manager, 0x28), state_manager as u32) as usize;
    let matches = platform::call2(
        object_method(current, 0x14),
        current as u32,
        state::BLITZ_CREATE,
    );
    if matches == 0 {
        return 0;
    }
    let frame = call1_f32(actor_method(this, slot::BLITZ_CREATE_FRAME), this as u32);
    let anim = DEnTorideKokoopa::at(this).anim_addr();
    u32::from(call_f32_u32_C(call::CHECK_FRAME, frame, anim) != 0)
}

// ---------------------------------------------------------------------------
// 0x800AB700
// ---------------------------------------------------------------------------

/// `isShootBlitz`: whether the blitz-shooting animation has reached the release frame.
///
/// The interface lookup is byte-for-byte the shape of [`d_en_toride_kokoopa_is_create_blitz`]; only the
/// descriptor, the vtable slot (`+0x514` instead of `+0x510`) and the clamp
/// differ. The clamp is a single conditional move: the `+0x66C` float replaces
/// the callback result only when it is strictly smaller, so the value passed on
/// is `min(callback, +0x66C)` and an unordered compare keeps the callback's
/// value.
///
/// # Original
/// - Ghidra: `FUN_800ab700` at `0x800AB700` (164 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ab700_FUN_800ab700.c`
/// - observed: `piVar1 = (int *)(**(code **)(*(int *)(param_1 + 0x394) + 0x28))
///   (param_1 + 0x394);`, `uVar2 = (**(code **)(*piVar1 + 0x14))(piVar1,
///   &DAT_80358344);`, `if ((int)(-uVar2 | uVar2) < 0)`, `dVar4 = (double)
///   (**(code **)(*(int *)(param_1 + 0x60) + 0x514))(param_1);`,
///   `if ((double)*(float *)(param_1 + 0x66c) < dVar4) { dVar4 = (double)
///   *(float *)(param_1 + 0x66c); }`, `iVar3 = FUN_801690e0(dVar4, param_1 +
///   0x644);`, `if (iVar3 != 0) return 1;` and `return 0;`.
/// - extent: `stwu r1,-0x10` at `0x800AB700` through `bclr 20,0` at
///   `0x800AB7A0` = 164 bytes, exactly the `functions.tsv` size. The 12 zero
///   bytes at `0x800AB7A4..0x800AB7AF` are the gap before the 8-byte float
///   getter at `0x800AB7B0`.
/// - correction: as in [`d_en_toride_kokoopa_is_create_blitz`], `(int)(-uVar2 | uVar2) < 0` is
///   `uVar2 != 0` (`neg r0,r3` / `or r0,r0,r3` / `rlwinm. r0,r0,0,1,31` at
///   `0x800AB740..0x800AB748`). The clamp is `lfs r0,0x66c(r31)` /
///   `fcmpu` / `bc 4,1` / `fmr f1,f0` at `0x800AB764..0x800AB770`: the branch
///   skips the move unless `+0x66C < callback`, so the exported argument order
///   of `FUN_801690e0` is reversed relative to the ABI (the pointer is `r3`,
///   the scalar `f1`), which is why the call reads `FUN_801690e0(dVar4,
///   param_1 + 0x644)`.
///
/// # Arguments
/// - `this`: actor; `+0x394` is the interface sub-object, `+0x60` its vtable,
///   `+0x644` the animation element and `+0x66C` the clamping float.
///
/// # Returns
/// `1` when the interface answered, the clamped value lies in the animation
/// range; `0` otherwise.
///
/// # Side effects
/// Two virtual calls (interface `+0x28`, interface state `+0x14`), one `+0x514`
/// callback on the actor, one float read at `+0x66C` and, when the interface
/// answered, one `0x801690E0` query.
///
/// # Safety
/// Same requirements as [`d_en_toride_kokoopa_is_create_blitz`]; additionally `this + 0x66C` must be a
/// readable float.
///
/// # Confidence
/// high - the descriptor, the `!= 0` test, the `+0x514` slot and the strict
/// `min` clamp are literal; `medium` only for the *role* of the clamped scalar
/// and the `+0x66C` bound, which the surrounding band does not name.
pub unsafe fn d_en_toride_kokoopa_is_shoot_blitz(this: usize) -> u32 {
    let state_manager = this + DActorMultiState::OFFSET_STATE_MGR;
    let current = platform::call1(object_method(state_manager, 0x28), state_manager as u32) as usize;
    let matches = platform::call2(
        object_method(current, 0x14),
        current as u32,
        state::BLITZ_SHOOT,
    );
    if matches == 0 {
        return 0;
    }
    let tower = DEnTorideKokoopa::at(this);
    let shoot_frame = call1_f32(actor_method(this, slot::BLITZ_SHOOT_FRAME), this as u32);
    // The `+0x66C` value caps the frame, and only when strictly smaller.
    let cap = tower.unk_66c();
    let frame = if cap < shoot_frame { cap } else { shoot_frame };
    u32::from(call_f32_u32_C(call::CHECK_FRAME, frame, tower.anim_addr()) != 0)
}

// ===========================================================================
// Wave 225 lane D - `game::stage`, `0x800ABC30` and `0x800ABFD0`
// ===========================================================================
//
// Both bodies are the same "rebuild one model's animation" pass for two
// different model handles of the actor's `+0x754` table. They reuse, unchanged:
// `FN_8023A0B0_A223` (`0x8023_A0B0`), `FN_801651F0_A223` (`0x8016_51F0`),
// `FN_80169F80_A223` (`0x8016_9F80`), `FN_801680E0_A223` (`0x8016_80E0`),
// the `f32`-exact shims `w223b_call_f32_ptr`/`w223b_call_f32_ptr2`,
// `W224D_F_ZERO` (`r2 - 0x6C6C` = `0x8042_C414`, `0.0f`) and
// [`d_en_get_pl_l_rflag`]. No new constant or helper is introduced by this lane.

// ---------------------------------------------------------------------------
// 0x800ABC30
// ---------------------------------------------------------------------------

/// `initializeState_BigJump_St`: starts the big-jump animation, stops, and faces the player.
///
/// `this + 0x754` points at a two-handle model table: its `+8` word is the
/// first model handle. When that handle is non-zero the actor's `+0x600`
/// animation set resolves it through `0x8023A0B0`, the resulting one-word
/// entry is bound into the `+0x644` channel from the `+0x604` node, and the two
/// rate calls run with `0.0f` and the actor's `+0xACC` scale. Regardless of the
/// guard the three floats at `+0xE8`/`+0xEC`/`+0xF0` are set to the
/// `r2 - 0x6C6C` zero, and the `+0x348` facing/variant byte is refreshed from
/// the ground probe `0x80096240` over the actor's `+0xAC` position.
///
/// # Original
/// - Ghidra: `FUN_800abc30` at `0x800A_BC30` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800abc30_FUN_800abc30.c`
/// - observed: `lwz r4,0x754(r3)` / `lwz r4,0x8(r4)` / `cmpi cr0,4,r4,0` /
///   `bc 12,2,0x800abc90` at `0x800A_BC44..0x800A_BC50`, so the guard tests the
///   handle field and the same word stays in `r4` for the first call.
/// - observed: `addi r3,r3,1536` (`this + 0x600`) then `bl 0x8023a0b0` at
///   `0x800A_BC54`/`0x800A_BC58`; `stw r3,0x8(r1)` keeps the resolved entry.
/// - observed: `addi r3,r31,1604` (`+0x644`), `addi r4,r31,1540` (`+0x604`),
///   `addi r5,r1,8`, `li r6,1`, `bl 0x801651f0` at
///   `0x800A_BC60..0x800A_BC70`.
/// - observed: `lfs f1,0xffff9394(r2)` (`r2 - 0x6C6C` = `0.0f`),
///   `addi r3,r31,1540`, `addi r4,r31,1604`, `bl 0x80169f80` at
///   `0x800A_BC74..0x800A_BC80`; then `lfs f1,0xacc(r31)`,
///   `addi r3,r31,1604`, `bl 0x801680e0` at `0x800A_BC84..0x800A_BC8C`.
/// - observed: `lfs r0,0xffff9394(r2)` at `0x800A_BC90`, the three
///   `stfs r0,0xe8/0xec/0xf0(r31)` at `0x800A_BC98..0x800A_BCA4`,
///   `mr r3,r31` / `addi r4,r31,172` (`+0xAC`) / `bl 0x80096240` at
///   `0x800A_BC94..0x800A_BCA8`, and `stb r3,0x348(r31)` at `0x800A_BCAC`.
/// - extent: `stwu r1,-0x20` at `0x800A_BC30` through `bclr 20,0` at
///   `0x800A_BCC0` = 148 bytes, exactly the `functions.tsv` size; the three
///   `0x00000000` words that follow are alignment padding before the 4-byte
///   stub at `0x800A_BCD0`.
/// - correction: the export prints `local_18[0] = FUN_8023a0b0(param_1 + 0x600);`
///   with one argument, but the raw stream leaves the loaded handle in `r4` and
///   `0x8023A0B0` reads `r4` (`mr r31,r4` at `0x8023A0D0`, forwarded to
///   `0x80239C40`), so the handle is passed explicitly here.
/// - observed constants: `0x8042_C414` = `0x00000000` (`0.0f`), read from
///   `work/dol/main.elf` with `r2 = 0x80433080`.
///
/// # Arguments
/// - `this`: actor whose `+0x754` model table, `+0x600` animation set,
///   `+0x604`/`+0x644` channels and `+0xAC` position feed the pass.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five resource calls (resolve, bind, two rates), three float stores,
/// one `u8` store and the `0x80096240` ground probe.
///
/// # Safety
/// `this` must be a live actor: `+0x754` must hold a readable table whose `+8`
/// word is a valid animation handle, `+0x600`, `+0x604` and `+0x644` must be the
/// channel objects `0x8023A0B0`/`0x801651F0`/`0x80169F80`/`0x801680E0` expect,
/// and `this + 0xAC` must be readable for eight bytes.
///
/// # Confidence
/// high - the guard, all four call sites, the three float stores, the probe and
/// the `+0x348` store are literal in the disassembly; only the role of the
/// `+0x754` table (body model vs. face model) is inferred from the `+8` /
/// `+0x10` split between this body and [`d_en_toride_kokoopa_initialize_state_land_on`].
pub unsafe fn d_en_toride_kokoopa_initialize_state_big_jump_st(this: usize) {
    let names = DEnTorideKokoopa::at(this).unk_754() as usize;
    let name = read_u32(names + 8);
    if name != 0 {
        start_anim(this, name, 1, this + DEnTorideKokoopa::OFFSET_ANIM_RATE);
    }
    let zero = read_f32(ZERO);
    let speed = DBaseActor::at(this).speed();
    speed.set_x(zero);
    speed.set_y(zero);
    speed.set_z(zero);
    let facing = platform::in_frame(0x8009_6240u32, || {
        d_en_get_pl_l_rflag(this as u32, this + DBaseActor::OFFSET_POS)
    });
    DActor::at(this).set_facing(u8::from(facing));
}

// ---------------------------------------------------------------------------
// 0x800ABFD0
// ---------------------------------------------------------------------------

/// `initializeState_LandOn`: starts the landing animation, stops, and makes the landing effects.
///
/// Structurally the twin of [`d_en_toride_kokoopa_initialize_state_big_jump_st`]: the guard reads the `+0x10` word of
/// the `this + 0x754` table instead of `+8`, the same four animation calls
/// follow (resolve through `0x8023A0B0`, bind through `0x801651F0`, rates
/// `0.0f` and `+0xACC` through `0x80169F80`/`0x801680E0`), and the three floats
/// at `+0xE8`/`+0xEC`/`+0xF0` are cleared to the `r2 - 0x6C6C` zero. Instead of
/// the `0x80096240` facing probe the body then dispatches the actor's vtable
/// slots `+0x530` and `+0x560` with `this`; the vtable pointer is re-read from
/// `+0x60` for the second call because the first one may replace it.
///
/// # Original
/// - Ghidra: `FUN_800abfd0` at `0x800A_BFD0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800abfd0_FUN_800abfd0.c`
/// - observed: `lwz r4,0x754(r3)` / `lwz r4,0x10(r4)` / `cmpi cr0,4,r4,0` /
///   `bc 12,2,0x800ac030` at `0x800A_BFE4..0x800A_BFF0`.
/// - observed: `addi r3,r3,1536` then `bl 0x8023a0b0` at
///   `0x800A_BFF4`/`0x800A_BFF8`; the `0x801651f0` bind with
///   `r3 = +0x644`, `r4 = +0x604`, `r5 = &entry`, `r6 = 1` at
///   `0x800A_C000..0x800A_C010`; `lfs f1,0xffff9394(r2)` (`0.0f`) with
///   `r3 = +0x604`, `r4 = +0x644`, `bl 0x80169f80` at
///   `0x800A_C014..0x800A_C020`; `lfs f1,0xacc(r31)`, `r3 = +0x644`,
///   `bl 0x801680e0` at `0x800A_C024..0x800A_C02C`.
/// - observed: `lfs r0,0xffff9394(r2)` at `0x800A_C030` and the three
///   `stfs r0,0xe8/0xec/0xf0(r31)` at `0x800A_C038..0x800A_C040`.
/// - observed: `lwz r12,0x60(r31)` / `lwz r12,0x530(r12)` / `mtspr 288,r12` /
///   `bcctr 20,0` at `0x800A_C044..0x800A_C050`, then
///   `lwz r12,0x60(r31)` / `mr r3,r31` / `lwz r12,0x560(r12)` /
///   `bcctr 20,0` at `0x800A_C054..0x800A_C064`.
/// - extent: `stwu r1,-0x20` at `0x800A_BFD0` through `bclr 20,0` at
///   `0x800A_C078` = 172 bytes, exactly the `functions.tsv` size; the single
///   `0x00000000` word after it is padding before the function at
///   `0x800A_C080`.
/// - correction: as in [`d_en_toride_kokoopa_initialize_state_big_jump_st`], the export prints the resolver with one
///   argument while the raw stream leaves the `+0x10` handle in `r4`, which
///   `0x8023A0B0` consumes.
/// - observed constants: `0x8042_C414` = `0x00000000` (`0.0f`).
///
/// # Arguments
/// - `this`: actor whose `+0x754` model table, `+0x600` animation set,
///   `+0x604`/`+0x644` channels, `+0xACC` scale and `+0x60` vtable feed the pass.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to five resource calls and two virtual calls (`+0x530`, `+0x560`), plus
/// three float stores.
///
/// # Safety
/// `this` must be a live actor: `+0x754` must hold a readable table whose `+0x10`
/// word is a valid animation handle, `+0x600`/`+0x604`/`+0x644` must be the
/// channel objects the four `0x8016_*` helpers expect, and `+0x60` must carry a
/// vtable with callable `+0x530` and `+0x560` slots that accept `this`.
///
/// # Confidence
/// high - the guard offset, all four animation calls, the three float stores and
/// the two virtual dispatches are literal; only the body/face split between this
/// body and [`d_en_toride_kokoopa_initialize_state_big_jump_st`] is inferred.
pub unsafe fn d_en_toride_kokoopa_initialize_state_land_on(this: usize) {
    let names = DEnTorideKokoopa::at(this).unk_754() as usize;
    let name = RecDEnTorideKokoopaUnk754::at(names).unk_10();
    if name != 0 {
        start_anim(this, name, 1, this + DEnTorideKokoopa::OFFSET_ANIM_RATE);
    }
    let zero = read_f32(ZERO);
    let speed = DBaseActor::at(this).speed();
    speed.set_x(zero);
    speed.set_y(zero);
    speed.set_z(zero);
    platform::call1(actor_method(this, slot::LAND_ON_EFFECT), this as u32);
    platform::call1(actor_method(this, slot::AFTER_LAND_560), this as u32);
}

// ---------------------------------------------------------------------------
// 0x800AC310
// ---------------------------------------------------------------------------

/// `initializeState_AttackBegin`: starts the attack wind-up animation.
///
/// `0x8023A0B0` is asked for the handle of `[this + 0x600]` under the key
/// `[[this + 0x758]]` - the key is the same word the guard reads, and the
/// register still holds it at the `bl` (`0x800AC328` loads it into `r4`, and
/// only `r3` is rewritten before the call at `0x800AC338`). The handle goes
/// into the five-word stack entry, `0x801651F0` binds it into `+0x644` from
/// `+0x604` with flag `1`, `0x80169F80` sets the `+0x604` block's rate to
/// `0.0f`, and `0x801680E0` sets the `+0x644` node's rate to `[this + 0xACC]`.
///
/// # Original
/// - Ghidra: `FUN_800ac310` at `0x800AC310` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ac310_FUN_800ac310.c`
/// - observed: `if (**(int **)(param_1 + 0x758) != 0)`,
///   `local_18[0] = FUN_8023a0b0(param_1 + 0x600);`,
///   `FUN_801651f0(param_1 + 0x644,param_1 + 0x604,local_18,1);`,
///   `FUN_80169f80((double)*(float *)(unaff_r2 + -0x6c6c),param_1 + 0x604,
///   param_1 + 0x644);` and
///   `FUN_801680e0((double)*(float *)(param_1 + 0xacc),param_1 + 0x644);`.
/// - extent: `stwu r1,-0x20` at `0x800AC310` through `bclr` at `0x800AC380`
///   = 112 bytes of code; the `functions.tsv` value of 116 also counts the
///   four zero bytes at `0x800AC384`, which belong to the following 4-byte
///   slot function at `0x800AC390`.
/// - correction: the export drops the second `0x8023A0B0` argument, but `r4`
///   is loaded at `0x800AC328` from `[[this + 0x758] + 0]` and is not touched
///   before the call; `0x8023A0B0` is the two-argument
///   `(holder, key)` lookup (`work/ghidra/main-gb/export/8023a0b0_...c`), so
///   the key is passed here.
/// - observed: the guard reads `r4 = [this + 0x758]` then `r4 = [r4 + 0]`, so
///   `+0x758` is a pointer to a record whose first word is the entry handle.
///
/// # Arguments
/// - `this`: actor with the `+0x600`/`+0x604`/`+0x644` animation triple, a
///   readable `+0x758` record pointer and an `f32` rate at `+0xACC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One entry lookup, one bind of `+0x644` and two rate stores.
///
/// # Safety
/// `this + 0x600 .. this + 0x648`, `this + 0x758 .. this + 0x75C` and
/// `this + 0xACC` must be readable; the `+0x758` record must be readable and
/// its handle valid for the `0x8016xxxx` animation calls.
///
/// # Confidence
/// medium - offsets, calls and the `0.0f` rate are literal; the only inferred
/// part is the `r4` key restoration described above, which follows from the
/// two-argument callee.
pub unsafe fn d_en_toride_kokoopa_initialize_state_attack_begin(this: usize) {
    let name = read_u32(DEnTorideKokoopa::at(this).unk_758() as usize);
    if name != 0 {
        start_anim(this, name, 1, this + DEnTorideKokoopa::OFFSET_ANIM_RATE);
    }
}

// ---------------------------------------------------------------------------
// 0x800ACF20
// ---------------------------------------------------------------------------

/// `initializeState_FireHit`: knocked off by a fireball: hit animation, no collision, thrown up.
///
/// The guarded block is the sibling of [`d_en_toride_kokoopa_initialize_state_attack_begin`] with three
/// differences: the record is `+0x75C` and its validity word is at `+0x04`
/// (the handle stays at `+0x00`), `0x801651F0` gets flag `0`, and
/// `0x801680E0` uses the constant `1.0f` instead of `[this + 0xACC]`.
///
/// Then, unconditionally: virtual slot `0x98` of the `+0x60` vtable runs on
/// `this`; `0x8008C380` unlinks the collision area at `+0x79C`; the
/// `f32` fields `+0x114 = -0.275f`, `+0xE8 = 0.0f`, `+0xEC = 6.5f` and
/// `+0xF0 = 0.0f` are written; bit 3 of `+0x120` is cleared; and the `u16`
/// at `+0x100` is zeroed. The `r0` that holds `0` for that halfword store was
/// itself loaded with `li r0,0` at `0x800ACFA4`, after the `r3 = +0x120` load,
/// so the field mask and the zero store are independent.
///
/// # Original
/// - Ghidra: `FUN_800acf20` at `0x800ACF20` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800acf20_FUN_800acf20.c`
/// - observed: `if ((*(undefined4 **)(param_1 + 0x75c))[1] != 0)`,
///   `local_18[0] = FUN_8023a0b0(param_1 + 0x600,
///   **(undefined4 **)(param_1 + 0x75c));`,
///   `FUN_801651f0(param_1 + 0x644,param_1 + 0x604,local_18,0);`,
///   `FUN_80169f80((double)*(float *)(unaff_r2 + -0x6c6c),param_1 + 0x604,
///   param_1 + 0x644);`,
///   `FUN_801680e0((double)*(float *)(unaff_r2 + -0x6c70),param_1 + 0x644);`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1);`,
///   `FUN_8008c380(param_1 + 0x79c);`, the four `stfs` stores and
///   `*(uint *)(param_1 + 0x120) = *(uint *)(param_1 + 0x120) & 0xfffffff7;`,
///   `*(undefined2 *)(param_1 + 0x100) = 0;`.
/// - extent: `stwu r1,-0x20` at `0x800ACF20` through `bclr` at `0x800ACFE0`
///   = 192 bytes of code; the `functions.tsv` value of 196 also counts the
///   four zero bytes at `0x800ACFE4`, which belong to the following 4-byte
///   slot function at `0x800ACFF0`.
/// - correction: the export prints the two float sources as `unaff_r2` slots
///   because the disassembler folded `r2` away; the `lfs` displacements are
///   `0xFFFF9394` (`r2 - 0x6C6C` = `0.0f`) and `0xFFFF9390`
///   (`r2 - 0x6C70` = `1.0f`). `+0x114` is `r2 - 0x6C24` = `-0.275f` and
///   `+0xEC` is `r2 - 0x6C20` = `6.5f`.
///
/// # Arguments
/// - `this`: actor with the `+0x600`/`+0x604`/`+0x644` animation triple, the
///   `+0x60` vtable, a linked collision area at `+0x79C` and the
///   `+0xE8..+0x120` state block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One entry lookup/bind pair with two rates, one virtual call, one collision
/// unlink, four `f32` stores and two state-field resets.
///
/// # Safety
/// `this + 0x600 .. this + 0x648`, `this + 0x75C .. this + 0x760`,
/// `this + 0x79C .. this + 0x7A0` and `this + 0xE8 .. this + 0x124` must be
/// readable/writable; the `+0x60` vtable must have a readable word at `+0x98`.
///
/// # Confidence
/// high - every call, branch, offset and literal is printed, and both float
/// constants were read from the image at their `r2` displacements.
pub unsafe fn d_en_toride_kokoopa_initialize_state_fire_hit(this: usize) {
    start_knock_off(this);
    DBaseActor::at(this).angle().set_x(0);
}

// ---------------------------------------------------------------------------
// 0x800AD090
// ---------------------------------------------------------------------------

/// `initializeState_StarHit`: as [`d_en_toride_kokoopa_initialize_state_fire_hit`], for a star.
///
/// Order of operations, guarded exactly where the original guards:
///
/// 1. When `[[this + 0x75C] + 0x04] != 0` the name handle `[this + 0x75C][0]`
///    is resolved through `0x8023A0B0` against the animation owner at
///    `this + 0x600`; the 4-byte result is parked on the stack and
///    `0x801651F0(this + 0x644, this + 0x604, &handle, 0)` files it. Then
///    `0x80169F80(0.0f, this + 0x604, this + 0x644)` and
///    `0x801680E0(1.0f, this + 0x644)` detach it.
/// 2. Virtual slot `0x98` of the `+0x60` vtable runs on `this`.
/// 3. The collision area at `this + 0x79C` is unlinked by `0x8008C380`.
/// 4. `+0x114 = -0.275f`, `+0xE8 = +0xF0 = 0.0f`, `+0xEC = 6.5f` and bit 3 of
///    the `+0x120` flag word is cleared.
///
/// # Original
/// - Ghidra: `FUN_800ad090` at `0x800A_D090` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800ad090_FUN_800ad090.c`
/// - observed: `if ((*(undefined4 **)(param_1 + 0x75c))[1] != 0)`,
///   `local_18[0] = FUN_8023a0b0(param_1 + 0x600,**(undefined4 **)(param_1 + 0x75c));`,
///   `FUN_801651f0(param_1 + 0x644,param_1 + 0x604,local_18,0);`,
///   `FUN_80169f80((double)*(float *)(unaff_r2 + -0x6c6c),param_1 + 0x604,param_1 + 0x644);`,
///   `FUN_801680e0((double)*(float *)(unaff_r2 + -0x6c70),param_1 + 0x644);`,
///   `(**(code **)(*(int *)(param_1 + 0x60) + 0x98))(param_1);`,
///   `FUN_8008c380(param_1 + 0x79c);`, then the four stores and
///   `*(uint *)(param_1 + 0x120) = *(uint *)(param_1 + 0x120) & 0xfffffff7;`.
/// - extent: `stwu r1,-0x20` at `0x800A_D090` through `bclr 20,0` at
///   `0x800A_D148` = `0xBC` = 188 bytes, exactly the `functions.tsv` size. The
///   four zero bytes at `0x800A_D14C`, the bare `bclr` at `0x800A_D150` and the
///   next zeros are alignment padding with no `functions.tsv` entry, and the
///   following listed body starts at `0x800A_DB00`.
/// - correction: `unaff_r2` is the small-data-2 base; the four literals are
///   `0x8042C414 = 0.0f`, `0x8042C410 = 1.0f`, `0x8042C45C = -0.275f` and
///   `0x8042C460 = 6.5f`.
/// - correction: the export types the `0x80169F80`/`0x801680E0` scale arguments
///   as `double`; the loads are `lfs`, and both callees take a single-precision
///   value in `f1`, so the body widens the `f32` load to `f64` for the call.
///
/// # Arguments
/// - `this`: the actor being torn down.
///
/// # Side effects
/// One name resolution, one track bind, two track detaches, one virtual call,
/// one collision unlink and five field writes.
///
/// # Safety
/// `this` must be a live actor with a `+0x75C` array whose element `1` is
/// readable, a `+0x60` vtable with slot `0x98`, and a linked collision area at
/// `+0x79C`.
///
/// # Confidence
/// high - every branch, slot, offset and constant is literal; the four float
/// literals and both table entries were read out of the image.
pub unsafe fn d_en_toride_kokoopa_initialize_state_star_hit(this: usize) {
    start_knock_off(this);
}

// ---------------------------------------------------------------------------
// 0x800ADB00
// ---------------------------------------------------------------------------

/// `executeState_ShellAtk`: one frame of the sliding shell: moves, spins, and counts turns at
/// `shell_turn_x`; when none are left it stops, faces the player and leaves the state.
///
/// In order:
///
/// 1. `0x8006CD90(this)` approaches `+0xE8` towards `+0xF4` by the `+0x11C`
///    rate and `0x8006CDE0(this)` adds `+0x114` to `+0xEC` (clamped by
///    `+0xF8`). The current `+0xAC` is sampled *before* the rest of the frame
///    (`lfs f31,0xac(r31)` at `0x800A_DB28`) for the crossing test.
/// 2. [`d_en_pos_move`] ticks the actor; a non-zero `0x80072BC0(this + 0x1EC)`
///    zeroes `+0xEC`.
/// 3. `+0x348` becomes `1` when `+0xE8 < 0.0f` **or unordered**, else `0`
///    (`fcmpo` + `cror 2,1,2` + `bc 4,2` to the `1` store).
/// 4. `+0x102 += +0xAC0` with `s16` wrap (`lha`/`add`/`sth`).
/// 5. The `s16` approach step stays `0` unless `+0xAC8 > 1`; then it is
///    `-(s16)[0x8042C47C + flag*2]`, i.e. `-910` for the `0` direction and
///    `+910` for `1`. `0x8015F4F0(this + 0x104, step, 0x80)` applies it.
/// 6. Virtual slots `0x570`, `0x544` and `0x548` of the `+0x60` vtable run on
///    `this`.
/// 7. When the fresh `+0xAC` has crossed `+0xAC4` relative to the sampled
///    value - `(previous < t && current >= t) || (previous > t && current <= t)`
///    - `+0xAC8` is decremented. A still-positive counter just negates `+0xF4`
///    (the bounce); hitting `0` instead zeroes `+0xE8`, stores the
///    `0x80096240(this, this + 0xAC)` result byte at `+0x348`, takes the
///    `0x520` slot's speed, clears `+0x104`, writes
///    `+0x102 = (s8)0x8042C1A0[+0x348] * speed` and finally dispatches virtual
///    slot `0xD4` with `0x803585C4`.
///
/// # Original
/// - Ghidra: `FUN_800adb00` at `0x800A_DB00` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800adb00_FUN_800adb00.c`
/// - observed: `FUN_8006cd90(); FUN_8006cde0(param_1);`
///   `dVar5 = (double)*(float *)(param_1 + 0xac); FUN_800955f0(param_1);`
///   `iVar2 = FUN_80072bc0(param_1 + 0x1ec); if (iVar2 != 0) { +0xec = 0.0f; }`
///   `if (*(float *)(param_1 + 0xe8) < 0.0f) { +0x348 = 1; } else { = 0; }`
///   `*(short *)(param_1 + 0x102) = *(short *)(param_1 + 0x102) + *(short *)(param_1 + 0xac0);`
///   `if (1 < *(int *)(param_1 + 0xac8)) { iVar2 = (int)-*(short *)(unaff_r2 + -0x6c04 + (uint)*(byte *)(param_1 + 0x348) * 2); }`
///   `FUN_8015f4f0(param_1 + 0x104,iVar2,0x80);` the three virtual slots
///   `0x570`/`0x544`/`0x548`, the two-sided threshold test, then
///   `iVar2 = *(int *)(param_1 + 0xac8) + -1;` /
///   `*(float *)(param_1 + 0xf4) = -*(float *)(param_1 + 0xf4);` or the
///   zero-counter block ending in slot `0xD4` with `&DAT_803585c4`.
/// - extent: `stwu r1,-0x20` at `0x800A_DB00` through `bclr 20,0` at
///   `0x800A_DCD0` = `0x1D4` = 468 bytes, exactly the `functions.tsv` size, and
///   the next body starts at `0x800A_DCE0` after twelve zero bytes.
/// - correction: the `unaff_GQR0`/`ldexpf` garbage at both ends of the export
///   is the decompiler misreading the `stfd f31`/`psq_st f31` save and its
///   restore; no fixed-point maths is involved.
/// - correction: the export prints `FUN_8006cd90()` without arguments, but
///   `r3` still holds `this` at the `bl` and the callee's own export declares
///   `param_1`.
/// - correction: the export types the `0x520` slot result as `short` and writes
///   `cVar1 * sVar3`; the instructions are `extsb r0,r5` (`0x800A_DC98`),
///   `mullw r0,r0,r3` (`0x800A_DC9C`) on the *full* return word and
///   `sth r0,0x102` (`0x800A_DCA4`), so only the product is truncated.
/// - correction: `addic. r0,r3,-1` + `bc 4,1` (`0x800A_DC30`/`0x800A_DC38`)
///   means the negate branch runs only when the decremented counter is
///   strictly positive, not merely non-zero.
/// - observed: the two threshold comparisons are single-precision `fcmpo`
///   pairs (`0x800A_DBF8`/`0x800A_DC04`, `0x800A_DC14`/`0x800A_DC20`) with the
///   `cror 2,1,2` / `cror 2,0,2` complement, reproduced with `f32` compares.
/// - observed constants: `0x8042C414 = 0.0f` (both `lfs` at `0x800A_DB50` and
///   `0x800A_DC4C`), `0x8042C47C = {910, -910}` (`s16`) and the
///   `0x8042C1A0` byte table `{1, -1, 0, 0, 32, 0, -32, 0, 4, 0, -4, ...}`.
///
/// # Arguments
/// - `this`: the actor; `+0x60` is its vtable (slots `0x520`, `0x544`, `0x548`,
///   `0x570`, `0xD4`), `+0xE8`/`+0xEC`/`+0xF4`/`+0x114`/`+0x11C` its vertical
///   state and `+0xAC`/`+0xAC0`/`+0xAC4`/`+0xAC8` its horizontal motion state.
///
/// # Side effects
/// Two motion-helper calls, one [`d_en_pos_move`] tick, one probe, five virtual
/// calls and the `+0x102`/`+0x104`/`+0x348`/`+0xAC8`/`+0xE8`/`+0xEC`/`+0xF4`
/// writes.
///
/// # Safety
/// `this` must be a live actor with a `+0x60` vtable carrying all five slots,
/// a readable `+0x1EC` sub-object and a direction byte at `+0x348` that indexes
/// the byte table.
///
/// # Confidence
/// high - every branch, slot, offset, table and constant is literal; the
/// `-910`/`+910` steps, the `1`/`-1` direction bytes and the `6.5f`/`-0.275f`
/// literals were read out of the image, and the "crossing"/"counter" labels are
/// the only inferred names.
pub unsafe fn d_en_toride_kokoopa_execute_state_shell_atk(this: usize) {
    let tower = DEnTorideKokoopa::at(this);
    let base = DBaseActor::at(this);
    let actor = DActor::at(this);
    // `calcSpeedX`, `calcSpeedY`, then `posMove`.
    platform::call1(FN_8006CD90_F, this as u32);
    platform::call1(FN_8006CDE0_A223, this as u32);
    let previous_x = base.pos().x();
    platform::in_frame(0x8009_55F0u32, || d_en_pos_move(this));
    if platform::call1(call::CHECK_FOOT, (this + DActor::OFFSET_BC) as u32) != 0 {
        base.speed().set_y(read_f32(ZERO));
    }
    let moving_left = !(base.speed().x() >= read_f32(ZERO));
    actor.set_facing(moving_left as u8);
    let turns = tower.shell_turns_left();
    base.angle().set_y(base.angle().y().wrapping_add(tower.shell_spin()));
    let mut tilt = 0u32;
    if turns as i32 > 1 {
        let facing = actor.facing() as usize;
        let amount = read_u16(W225F_SIGN_STEP_F + facing * 2) as i16 as i32;
        tilt = (amount.wrapping_neg() as i16 as i32) as u32;
    }
    platform::call3(call::CHASE_ANGLE, (this + DBaseActor::OFFSET_ANGLE + 4) as u32, tilt, 0x80);
    platform::call1(actor_method(this, slot::SHELL_570), this as u32);
    platform::call1(actor_method(this, slot::SHELL_544), this as u32);
    platform::call1(actor_method(this, slot::SHELL_548), this as u32);

    let turn_x = tower.shell_turn_x();
    let x = base.pos().x();
    if (previous_x < turn_x && turn_x <= x) || (turn_x < previous_x && x <= turn_x) {
        let left = tower.shell_turns_left().wrapping_sub(1);
        write_u32(this + DEnTorideKokoopa::OFFSET_SHELL_TURNS_LEFT, left);
        if left as i32 > 0 {
            base.speed_target().set_x(-base.speed_target().x());
        } else {
            base.speed().set_x(read_f32(ZERO));
            let facing = platform::call2(FN_80096240_F, this as u32, (this + DBaseActor::OFFSET_POS) as u32);
            actor.set_facing(facing as u8);
            let turn = platform::call1(actor_method(this, slot::FACING_ANGLE), this as u32) as i32;
            let sign = read_u8(SIDE_SIGN_TABLE + actor.facing() as usize) as i8 as i32;
            base.angle().set_z(0);
            base.angle().set_y(sign.wrapping_mul(turn) as i16);
            platform::call2(actor_method(this, slot::CHANGE_STATE), this as u32, state::AFTER_SHELL);
        }
    }
}
