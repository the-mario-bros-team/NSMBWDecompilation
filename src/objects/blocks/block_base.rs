//! `daEnBlockMain_c : dEn_c` - the base class of the hittable blocks (`?`
//! blocks, brick blocks and friends), in `main.dol`.
//!
//! A block registers three collision callbacks, which the game names by the
//! side that was touched: **F** (foot: someone on top), **H** (head: someone
//! hitting from below) and **W** (wall: someone hitting from a side). They
//! record *which players* hit in per-player arrays on the block; the block's
//! update then reads them in [`obj_bg_hit_check`] (`ObjBgHitCheck`), moves the
//! block and creates its item ([`da_en_block_main_fun_80022810`]). Start at [`call_back_f_80020bf0`].
//!
//! Layout view: `crate::game::layouts::DaEnBlockMain`
//! (`layouts/objects/daEnBlockMain_c.json`). The actor that touched the block
//! is called `other` below. Players are numbered 0..3; `-1` means none.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnkCommonCallBackFEnemyOther, ActUnkCommonCallBackHRecord, ActUnkPlayerBigmarioCheckPlayer, ActUnkShellCallBackWOther, ActUnkYossyColorSearchOwner, DaEnBlockMainCOther};
use crate::game::layouts::{ActUnkObjBgHitCheck};
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnBlockMain, FBase};
use crate::platform;
use crate::ui::hud::*;
use crate::game::layouts::{BlockBaseCreated, BlockBaseModel, BlockBaseNode};

/// Vtable slot returning a pointer to an actor's player number.
const VT_PLAYER_NO: usize = 0x6C;
/// Vtable slot that answers true for an actor whose player number is found
/// through the player riding it.
const VT_HAS_RIDER: usize = 0xE0;

/// `dActor_c::kind` values.
const KIND_PLAYER: u8 = 1;
const KIND_YOSHI: u8 = 2;
const KIND_ENEMY: u8 = 3;

/// `daPlBase_c::isStatus` ids tested when an actor is on top of a block.
const STATUS_1C: u32 = 0x1C;
const STATUS_1E: u32 = 0x1E;
const STATUS_1F: u32 = 0x1F;

/// Offset of a player's power-up mode (`0` small, `3` mini).
const PLAYER_POWERUP: usize = 0x1090;
/// Offset of the `dEnCombo_c` score counter in an enemy.
const ENEMY_COMBO: usize = 0x510;
/// Offset of the flag word whose bit 0 marks a shell that hits blocks.
const SHELL_HIT_FLAGS: usize = 0x4FC;
/// Offset of the item actor's own state, compared by the block below.
const ITEM_FIELD_DCA: usize = 0xDCA;
/// Profile names of actors the block treats specially.
const PROFILE_ITEM: u16 = 0x3C;
const PROFILE_19B: u16 = 0x19B;
/// Flag bit in `dBaseActor_c` flags: this enemy already counted for the combo.
const FLAG_COUNTED: u32 = 4;
/// Longest score combo.
const COMBO_MAX: u32 = 8;

/// `+0x284`, inside the block's `dBc_c`: the player number of the last hit.
const BC_PLAYER_NO: usize = 0x284;

/// Values of `hit_type` (which side was touched).
const HIT_HEAD: u8 = 1;
const HIT_FOOT: u8 = 2;
const HIT_WALL: u8 = 3;
/// Values of `move_dir`.
const MOVE_UP: u8 = 2;
const MOVE_DOWN: u8 = 3;

/// Item requests of `ItemRequest::item_kind` after table lookup.
const ITEM_COIN: u32 = 5;
const ITEM_NONE_F: u32 = 0xF;
const ITEM_NONE_6: u32 = 6;
const ITEM_IVY: u32 = 0xA;
const ITEM_YOSHI_EGG: u32 = 0xC;
const ITEM_SPRING: u32 = 0xD;

/// Actor profile names the block constructs.
const PROFILE_YOSHI_EGG: u32 = 0x14A;
const PROFILE_SPRING: u32 = 0x1F1;
const PROFILE_IVY: u32 = 0x237;

/// Sound ids.
const SE_SPRING: u32 = 0x296;
const SE_YOSHI_EGG: u32 = 0x25C;
const SE_COIN: u32 = 0x238;
const SE_ITEM_REMOTE: u32 = 0x237;
const SE_ITEM_GHOST: u32 = 600;
const SE_ITEM_BIG: u32 = 0x25A;
const SE_ITEM: u32 = 599;
/// SDA word holding the pointer to the stage's `SndObjctCmnMap`.
const SOUND_MAP_SDA: usize = 0x5920;

/// Callees by their symbol names.
const PLAYER_CARRY_CHECK: usize = FN_800979B0; // dEn_c::PlayerCarryCheck(dActor_c*)
const SET_SCORE: usize = FN_8009F770; // dEnCombo_c::setScore
const TRG_TO_SRC_DIR: usize = FN_80064A30; // dActor_c::getTrgToSrcDir_Main
const IS_STATUS: usize = FN_80056CF0; // daPlBase_c::isStatus(int)
const GET_PLAYER: usize = FN_8005F900; // daPyMng_c::getPlayer(int)
const GET_RIDE_PLAYER: usize = FN_8013AAA0; // dAcPy_c::getRidePlayer()
const COMMON_CALLBACK_H: usize = FN_80020AA0;
const BC_SET: usize = FN_8006D090; // dBc_c::set
const BC_CHECK_HEAD: usize = FN_8006EF40; // dBc_c::checkHead(unsigned long)
const CREATE_EFFECT: usize = FN_8016C890; // mEf::createEffect
const CVT_SND_POS: usize = FN_8006A4B0; // dAudio::cvtSndObjctPos(const mVec3_c&)
const START_SOUND: usize = FN_80198C30; // SndObjctCmnMap::startSound
const CONSTRUCT: usize = FN_80064610; // dActor_c::construct
const GET_YOSHI: usize = FN_8005FB70; // daPyMng_c::getYoshiDirectP(int)
const GET_MODEL: usize = FN_80056E30; // daPlBase_c::getModel()
const GET_YOSHI_NUM: usize = FN_8005FB00; // daPyMng_c::getYoshiNum()

/// An item the block was asked to produce.
#[derive(Clone, Copy)]
struct ItemRequest(usize);

impl ItemRequest {
    unsafe fn pos_x(self) -> f32 {
        platform::read_f32(self.0)
    }
    unsafe fn pos_y(self) -> f32 {
        platform::read_f32(self.0 + 4)
    }
    /// The player who gets it (`0xFF` = none).
    unsafe fn player(self) -> u8 {
        platform::read_u8(self.0 + 0xC)
    }
    /// Index into the item tables.
    unsafe fn item(self) -> u32 {
        platform::read_u32(self.0 + 0x10)
    }
    /// Nonzero selects the second item table.
    unsafe fn alt_table(self) -> u8 {
        platform::read_u8(self.0 + 0x14)
    }
    unsafe fn role(self) -> u8 {
        platform::read_u8(self.0 + 0x15)
    }
    unsafe fn extra(self) -> u8 {
        platform::read_u8(self.0 + 0x16)
    }
}

/// Calls the player-number slot of `actor` and reads the number.
unsafe fn player_no_of(actor: usize) -> u8 {
    let slot = vtable_method(actor, 0x60, VT_PLAYER_NO);
    platform::read_u8(platform::call1(slot, actor as u32) as usize)
}

/// The block's position as a guest temporary.
unsafe fn pos_words(block: usize) -> [f32; 3] {
    let pos = DBaseActor::at(block).pos();
    [pos.x(), pos.y(), pos.z()]
}

/// An enemy standing on a block that was just hit from below is knocked: it
/// takes a combo score and is told which way it flies.
///
/// For an enemy (`kind` 3) that nobody is carrying, on a block that has been
/// hit from below (`head_hit`) and is not busy (`unk_689 == 0`): record the
/// block's player number on it, count it once into the combo, mark its
/// `block_hit_pending`, and set its knock direction. For the actor with
/// profile `0x19B` it only records the player number and marks the hit.
///
/// # Original
/// - `daEnBlockMain_c::common_callBackF_enemy(dActor_c*, dActor_c*)`,
///   `0x80020910` (396 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020910_FUN_80020910.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor on it.
///
/// # Side effects
/// Writes the other actor's player number, flags, combo count, hit flag and
/// direction, may set the block's `unk_667`, calls `dEnCombo_c::setScore`.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// high - every guard, offset, clamp and store is literal in the listing.
pub unsafe fn common_call_back_f_enemy(this: usize, other: usize) {
    let block = DaEnBlockMain::at(this);
    if DActor::at(other).kind() == KIND_ENEMY {
        let idle = platform::call1(PLAYER_CARRY_CHECK, other as u32) == 0;
        let not_busy = block.unk_689() == 0;
        let head_hit = block.head_hit() != 0;
        if idle && not_busy && head_hit {
            let player_no = player_no_of(this);
            DActor::at(other).set_owner_player(player_no as i8);

            let flags = DBaseActor::at(other).flags_120();
            if flags & FLAG_COUNTED == 0 {
                DBaseActor::at(other).set_flags_120(flags | FLAG_COUNTED);
                let actor = DActor::at(other);
                let next = actor.unk_134().wrapping_add(1);
                actor.set_unk_134(next);
                if next > COMBO_MAX - 1 {
                    actor.set_unk_134(COMBO_MAX);
                }
                let combo = actor.unk_134();
                // The number is signed (`extsb r6,r0`): -1 stays -1.
                let played = player_no_of(other) as i8;
                platform::call4(
                    SET_SCORE,
                    (other + ENEMY_COMBO) as u32,
                    other as u32,
                    combo,
                    played as i32 as u32,
                );
            }

            DActor::at(other).set_block_hit_pending(true);
            // observed: the original promotes the two `fadds` sums to `double`
            // for the call; the integer argument registers are unused.
            let other_x = DBaseActor::at(other).pos().x() + DBaseActor::at(other).center_offset().x();
            let block_x = DBaseActor::at(this).pos().x() + DBaseActor::at(this).center_offset().x();
            let dir = call_2f_2u(TRG_TO_SRC_DIR, other_x, block_x, 0, 0);
            DEn::at(other).set_unk_458(dir as u8);

            if FBase::at(other).profile_name() == PROFILE_ITEM {
                let state = ActUnkCommonCallBackFEnemyOther::at(other).unk_dca();
                if state == 0xE || state == 0xB || state == 1 {
                    block.set_unk_667(1);
                }
            }
        }
    } else if FBase::at(other).profile_name() == PROFILE_19B
        && block.unk_689() == 0
        && block.head_hit() != 0
    {
        let player_no = player_no_of(this);
        DActor::at(other).set_owner_player(player_no as i8);
        DActor::at(other).set_block_hit_pending(true);
    }
}

/// Head callback shared by all blocks: notes the player who hit from below.
///
/// Only for a player or Yoshi, and only if the block's `hit_mask` accepts it
/// (bit 3 also sets `unk_64c`). The player number is taken from the actor, or
/// from its rider when it has one.
///
/// # Original
/// - `daEnBlockMain_c::common_callBackH(dActor_c*, dActor_c*)`, `0x80020AA0`
///   (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020aa0_FUN_80020aa0.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor that hit it.
///
/// # Returns
/// `this` when the hit was accepted, `0` when it was rejected.
///
/// # Side effects
/// Sets `head_players[n]`, `hit_type`, the actor's `owner_player` on the block
/// and possibly `unk_64c` and `foot_flags`; up to five indirect calls.
///
/// # Safety
/// `other` must be a live actor.
///
/// # Confidence
/// high - the two hit bits, the rider fallback and every store are literal.
pub unsafe fn common_call_back_h(this: usize, other: usize) -> usize {
    let block = DaEnBlockMain::at(this);
    let kind = DActor::at(other).kind();
    if kind != KIND_PLAYER && kind != KIND_YOSHI {
        return 0;
    }

    let hit_mask = block.hit_mask();
    let primary = hit_mask & 8 != 0;
    let secondary = hit_mask & 0x20 != 0;
    if !primary && !secondary {
        return 0;
    }

    if primary {
        block.set_unk_64c(1);
    }
    if block.unk_660() != 0 && block.unk_689() == 1 {
        let flags = block.foot_flags();
        block.set_foot_flags(flags | 2);
    }

    let mut player_no = player_no_of(other) as i8;
    if player_no == -1 {
        return this;
    }

    if other != 0 {
        let has_rider = vtable_method(other, 0x60, VT_HAS_RIDER);
        if platform::call1(has_rider, other as u32) != 0 {
            // observed: the number is sign-extended into `r3` (`extsb`).
            let mount = platform::call1(GET_PLAYER, player_no as i32 as u32);
            if mount != 0 {
                // observed: the player is still in r3 for getRidePlayer.
                let rider = platform::call1(GET_RIDE_PLAYER, mount) as usize;
                if rider != 0 {
                    player_no = player_no_of(rider) as i8;
                }
            }
        }
    }

    // observed: `add` with the sign-extended number, then the fixup stores.
    let record = (block.head_players_addr() as usize).wrapping_add(player_no as i32 as isize as usize);
    ActUnkCommonCallBackHRecord::at(record as usize).set_unk_0(player_no as u8);
    block.set_hit_type(HIT_HEAD);
    DActor::at(this).set_owner_player(player_no);
    this
}

/// Foot callback: notes a player on top of the block, then runs the enemy
/// check.
///
/// While the block is not busy and `unk_660` is set, a hip-attack status
/// (`isStatus` `0x1C` or `0x1F`) marks `foot_flags`. The player is recorded in
/// `foot_players`/`foot_seen`. `isStatus(0x1F)` marks a foot hit; then `0x1C`
/// (or `0x1E` for a big player on a block with `unk_68b == 1`) does too. It
/// always ends in [`common_call_back_f_enemy`].
///
/// # Original
/// - `daEnBlockMain_c::callBackF(dActor_c*, dActor_c*)`, `0x80020BF0`
///   (364 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020bf0_FUN_80020bf0.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor on top.
///
/// # Side effects
/// Status tests, `foot_*` and `hit_type` stores, and everything
/// [`common_call_back_f_enemy`] does.
///
/// # Safety
/// `other` must be a live actor.
///
/// # Confidence
/// high - the status ids, the branch order and the tail call are literal.
pub unsafe fn call_back_f_80020bf0(this: usize, other: usize) {
    let block = DaEnBlockMain::at(this);
    let kind = DActor::at(other).kind();
    if (kind == KIND_PLAYER || kind == KIND_YOSHI) && other != 0 {
        if block.unk_689() == 0 && block.unk_660() != 0 {
            let attacking = if platform::call2(IS_STATUS, other as u32, STATUS_1C) != 0 {
                true
            } else {
                platform::call2(IS_STATUS, other as u32, STATUS_1F) != 0
            };
            if attacking {
                let flags = block.foot_flags();
                block.set_foot_flags(flags | 1);
            }
        }

        let player_no = player_no_of(other) as i8;
        if player_no != -1 {
            let index = player_no as i32 as isize as usize;
            platform::write_u8((block.foot_players_addr() as usize).wrapping_add(index), player_no as u8);
            platform::write_u8((block.foot_seen_addr() as usize).wrapping_add(index), 1);
        }

        let powerup = DaEnBlockMainCOther::at(other).unk_1090();
        let small = powerup == 0 || powerup == 3;
        if platform::call2(IS_STATUS, other as u32, STATUS_1F) != 0 {
            block.set_hit_type(HIT_FOOT);
        }
        if block.unk_68b() != 1 || small {
            if platform::call2(IS_STATUS, other as u32, STATUS_1C) != 0 {
                block.set_hit_type(HIT_FOOT);
            }
        } else if platform::call2(IS_STATUS, other as u32, STATUS_1E) != 0 {
            block.set_hit_type(HIT_FOOT);
        }
    }

    crate::platform::in_frame(0x8002_0910, || common_call_back_f_enemy(this, other));
}

/// Head callback: [`common_call_back_h`], and on success marks `head_hit`.
///
/// # Original
/// - `daEnBlockMain_c::callBackH(dActor_c*, dActor_c*)`, `0x80020E70`
///   (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020e70_FUN_80020e70.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor that hit it.
///
/// # Side effects
/// Those of `common_callBackH`, plus `head_hit = 1`.
///
/// # Safety
/// As [`common_call_back_h`].
///
/// # Confidence
/// high - a two-instruction wrapper.
pub unsafe fn call_back_h(this: usize, other: usize) {
    let accepted = platform::call2(COMMON_CALLBACK_H, this as u32, other as u32) as usize;
    if accepted != 0 {
        DaEnBlockMain::at(accepted).set_head_hit(1);
    }
}

/// Head callback of the plain blocks: the same code as [`call_back_h`].
///
/// # Original
/// - `daEnBlockMain_c::nomal_callBackH(dActor_c*, dActor_c*)`, `0x80020EA0`
///   (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020ea0_FUN_80020ea0.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor that hit it.
///
/// # Side effects
/// Those of `common_callBackH`, plus `head_hit = 1`.
///
/// # Safety
/// As [`common_call_back_h`].
///
/// # Confidence
/// high - a two-instruction wrapper.
pub unsafe fn nomal_call_back_h(this: usize, other: usize) {
    let accepted = platform::call2(COMMON_CALLBACK_H, this as u32, other as u32) as usize;
    if accepted != 0 {
        DaEnBlockMain::at(accepted).set_head_hit(1);
    }
}

/// Records a side hit: who hit, and which way the block bounces.
///
/// # Original
/// - `daEnBlockMain_c::side_block_moveset(daEnBlockMain_c*, dActor_c*,
///   unsigned char)`, `0x80020ED0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020ed0_FUN_80020ed0.c`
///
/// # Arguments
/// - `this`: the block. `other`: the actor. `move_dir`: bounce direction.
///
/// # Side effects
/// `hit_type = 3`, `wall_players[n]`, `last_wall_player`, `move_dir`.
///
/// # Safety
/// `other` must be a live actor.
///
/// # Confidence
/// high - every store is literal.
pub unsafe fn side_block_moveset(this: usize, other: usize, move_dir: u8) {
    let block = DaEnBlockMain::at(this);
    block.set_hit_type(HIT_WALL);
    let player_no = player_no_of(other);
    if player_no != 0xFF {
        platform::write_u8(block.wall_players_addr().wrapping_add_signed(player_no as i8 as i32) as usize, player_no);
        block.set_last_wall_player(player_no);
    }
    block.set_move_dir(move_dir);
}

/// Wall callback for a kicked shell.
///
/// If `other` is an enemy whose shell flag is set and it is in the state at
/// `0x80353A64`, records a side hit ([`side_block_moveset`]).
///
/// # Original
/// - `daEnBlockMain_c::shell_callBackW(dActor_c*, dActor_c*, unsigned char)`,
///   `0x80020F40` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020f40_FUN_80020f40.c`
///
/// # Arguments
/// - `this`: the block. `other`: the enemy. `move_dir`: bounce direction.
///
/// # Returns
/// `1` if the shell hit, else `0`.
///
/// # Side effects
/// Virtual calls on the enemy's state manager, then [`side_block_moveset`].
///
/// # Safety
/// `other` must be a live `dActorMultiState_c`.
///
/// # Confidence
/// high - both guards and both slots are literal.
pub unsafe fn shell_call_back_w(this: usize, other: usize, move_dir: u8) -> u32 {
    if DActor::at(other).kind() != KIND_ENEMY {
        return 0;
    }
    if (ActUnkShellCallBackWOther::at(other).unk_4fc() & 1) == 0 {
        return 0;
    }
    let state_mgr = other + 0x394;
    let get_state = vtable_method(state_mgr, 0, 0x28);
    let state = platform::call1(get_state, state_mgr as u32) as usize;
    let is_state = vtable_method(state, 0, 0x14);
    if platform::call2(is_state, state as u32, DAT_80353A64 as u32) != 0 {
        crate::platform::in_frame(0x8002_0ED0, || side_block_moveset(this, other, move_dir));
        return 1;
    }
    0
}

/// Wall callback. The hitting actor is not checked; only the `hit_mask` decides.
///
/// With `hit_mask` bit 1 set, queues `wall_hit_pending` with `arg`; otherwise
/// bits 3 or 5 count as a hit from below.
///
/// # Original
/// - `daEnBlockMain_c::enemy_only_callBackW(dActor_c*, dActor_c*, unsigned
///   char)`, `0x80021100` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021100_FUN_80021100.c`
///
/// # Arguments
/// - `this`: the block. `_other`: unused. `arg`: stored with the pending hit.
///
/// # Side effects
/// `wall_hit_pending`/`wall_hit_arg` or `head_hit`.
///
/// # Safety
/// `this` must be `0` or a live block.
///
/// # Confidence
/// high - the two masks are literal.
pub unsafe fn enemy_only_call_back_w(this: usize, _other: u32, arg: u8) {
    if this == 0 {
        return;
    }
    let block = DaEnBlockMain::at(this);
    let hit_mask = block.hit_mask();
    if (hit_mask & 2) != 0 {
        block.set_wall_hit_pending(1);
        block.set_wall_hit_arg(arg);
        return;
    }
    if (hit_mask & 0x28) == 0 {
        return;
    }
    block.set_head_hit(1);
}

/// Reads the recorded hits once per update and decides what happened.
///
/// A hit from below (`head_hit`/`unk_64c`) picks the last player of
/// `head_players`, then `hit_type` 2 (top) or 3 (side) overrides it. Each case
/// writes `hit_player` and the bounce direction `move_dir`.
///
/// # Original
/// - `daEnBlockMain_c::ObjBgHitCheck()`, `0x800212C0` (556 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800212c0_FUN_800212c0.c`
///
/// # Returns
/// `0` no hit, `1` a hit from below or from a side, `2` a hit from above, `3`
/// the same as `1` with `unk_64c` set.
///
/// # Side effects
/// Writes `hit_player`, `move_dir` and the player number in the block's `dBc_c`.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the order of the three cases and every store are literal.
pub unsafe fn obj_bg_hit_check(this: usize) -> u32 {
    let block = DaEnBlockMain::at(this);
    let mut result: u32 = 0;

    if block.head_hit() != 0 || block.unk_64c() != 0 {
        block.set_hit_player(0);
        let head = block.head_players_addr() as usize;
        for index in 0..4usize {
            let player_no = platform::read_u8(head + index);
            if player_no != 0xFF {
                block.set_hit_player(player_no);
                ActUnkObjBgHitCheck::at(this).set_unk_284(player_no);
            }
        }
        block.set_move_dir(MOVE_UP);
        result = 1;
        if block.unk_64c() != 0 {
            result = 3;
        }
    }

    let hit_type = block.hit_type();
    if hit_type == HIT_FOOT {
        block.set_hit_player(0);
        let foot = block.foot_players_addr() as usize;
        for index in 0..4usize {
            let player_no = platform::read_u8(foot + index);
            if player_no != 0xFF {
                block.set_hit_player(player_no);
            }
        }
        block.set_move_dir(MOVE_DOWN);
        result = 2;
    } else if hit_type == HIT_WALL {
        block.set_hit_player(0);
        result = 1;
        if block.unk_64c() != 0 {
            result = 3;
        }
        block.set_move_dir(MOVE_UP);
        let wall = block.wall_players_addr() as usize;
        for index in 0..4usize {
            let player_no = platform::read_u8(wall + index);
            if player_no != 0xFF {
                block.set_hit_player(player_no);
                ActUnkObjBgHitCheck::at(this).set_unk_284(player_no);
            }
        }
    }

    result
}

/// Common body of the two "bounce pushes players off" checks.
///
/// While the block is moving up (`speed.y` above the constant) and is not
/// busy, calls `push` for every player recorded on top whose `foot_handled`
/// entry is clear.
unsafe fn for_each_player_on_top(this: usize, push: impl Fn(u8)) {
    let block = DaEnBlockMain::at(this);
    if read_f32(SDA2_BASE - 0x7DEC) < DBaseActor::at(this).speed().y() && block.unk_689() != 1 {
        for index in 0..4usize {
            if platform::read_u8(block.foot_handled_addr() as usize + index) == 0 {
                let player_no = platform::read_u8(block.foot_players_addr() as usize + index);
                if player_no != 0xFF {
                    push(player_no);
                }
            }
        }
    }
}

/// Pops the players standing on the bouncing block.
///
/// # Original
/// - `daEnBlockMain_c::ObjBg_PonCheck()`, `0x800214F0` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800214f0_FUN_800214f0.c`
///
/// # Side effects
/// [`hash_414_ea225_c5_ca88_d6`] for each player on top.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the gate and the loop are literal.
pub unsafe fn obj_bg_pon_check(this: usize) {
    for_each_player_on_top(this, |player_no| {
        crate::platform::in_frame(0x8002_1470, || hash_414_ea225_c5_ca88_d6(this, player_no));
    });
}

/// The same as [`obj_bg_pon_check`], calling the jump variant.
///
/// # Original
/// - `daEnBlockMain_c::ObjBg_PonCheck_jump()`, `0x80021600` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021600_FUN_80021600.c`
///
/// # Side effects
/// [`hash_4575_ca38_5_a92_e34_b`] for each player on top.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the gate and the loop are literal.
pub unsafe fn obj_bg_pon_check_jump(this: usize) {
    for_each_player_on_top(this, |player_no| {
        crate::platform::in_frame(0x8002_1580, || hash_4575_ca38_5_a92_e34_b(this, player_no));
    });
}

/// Sets up the head sensor the block uses to find coins above it.
///
/// # Original
/// - `daEnBlockMain_c::HopCoinBgcheckSet()`, `0x80021740` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021740_FUN_80021740.c`
///
/// # Side effects
/// Writes the sensor line and calls `dBc_c::set` with it as the head sensor.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - four literal words and one call.
pub unsafe fn hop_coin_bgcheck_set(this: usize) {
    let block = DaEnBlockMain::at(this);
    block.set_head_sensor_flags(0x8002_0001);
    block.set_head_sensor_left(-0x7000);
    block.set_head_sensor_right(0x7000);
    block.set_head_sensor_height(0x1_0000);
    platform::call5(
        BC_SET,
        DActor::at(this).bc().addr(),
        this as u32,
        0,
        block.addr() + DaEnBlockMain::OFFSET_HEAD_SENSOR_FLAGS as u32,
        0,
    );
}

/// Asks the head sensor whether anything is above the block.
///
/// # Original
/// - `daEnBlockMain_c::HopCoinBgcheck()`, `0x80021780` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021780_FUN_80021780.c`
///
/// # Returns
/// The result of `dBc_c::checkHead`, or `0` when the block has no sensor.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - one guard and one call.
pub unsafe fn hop_coin_bgcheck(this: usize) -> u32 {
    if DActor::at(this).bc().unk_c() == 0 {
        return 0;
    }
    platform::call2(BC_CHECK_HEAD, DActor::at(this).bc().addr(), 0)
}

/// Produces a spring (the jumping platform item): effect, sound and actor.
///
/// # Original
/// - `daEnBlockMain_c::jumpdai_set()`, `0x800217F0` (548 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800217f0_FUN_800217f0.c`
///
/// # Side effects
/// Creates the `Wm_en_burst_s` effect, plays a sound and constructs the actor
/// above or below the block according to `move_dir`.
///
/// # Safety
/// `this` must be a live block; the tables and SDA data must be readable.
///
/// # Confidence
/// high - the calls and the offset tables are literal.
pub unsafe fn jumpdai_set(this: usize) {
    let block = DaEnBlockMain::at(this);
    let mut row = block.move_dir().wrapping_sub(MOVE_UP) as i8;
    if row < 0 {
        row = 1;
    }
    let row = row as usize;

    let z = if (block.unk_690() as i32) == 2 || DActor::at(this).layer() != 0 {
        platform::read_f32(F32_SDA2_BURST_Z_ALT)
    } else {
        platform::read_f32(F32_SDA2_BURST_Z)
    };

    let x = DBaseActor::at(this).pos().x();
    let y = DBaseActor::at(this).pos().y();
    let mut effect_pos = crate::platform::GuestLocal::new([
        x,
        y + platform::read_f32(TABLE_BURST_SPAWN_LIFT + row * 4),
        platform::read_f32(F32_SDA2_BURST_SPAWN_Z),
    ]);
    let effect_pos_ptr = effect_pos.as_mut_ptr() as usize;
    platform::call5(CREATE_EFFECT, S_WM_EN_BURST_S as u32, 0, effect_pos_ptr as u32, 0, 0);

    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        x,
        y + platform::read_f32(TABLE_BURST_RECORD_LIFT + row * 4),
        z,
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let mut sound_pos = crate::platform::GuestLocal::new([0u32; 2]);
    let sound_pos_ptr = sound_pos.as_mut_ptr() as usize;
    platform::call2(CVT_SND_POS, sound_pos_ptr as u32, position_ptr as u32);
    platform::call4(
        START_SOUND,
        platform::read_u32(SDA_BASE - SOUND_MAP_SDA),
        SE_SPRING,
        sound_pos_ptr as u32,
        0,
    );
    platform::call5(
        CONSTRUCT,
        PROFILE_SPRING,
        0x1000_0000,
        position_ptr as u32,
        0,
        DActor::at(this).layer() as u32,
    );
}

/// Produces a vine from the block.
///
/// # Original
/// - `daEnBlockMain_c::item_ivy_set(unsigned char, unsigned char)`,
///   `0x80021A20` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021a20_FUN_80021a20.c`
///
/// # Arguments
/// - `flag`: nonzero keeps the vine slightly behind the block's depth.
/// - `move_dir`: `2` raises the start position.
///
/// # Side effects
/// Constructs the vine actor with `flag` and `move_dir` in its parameter word.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - both branches and the parameter word are literal.
pub unsafe fn item_ivy_set(this: usize, flag: u32, move_dir: u32) {
    let mut position = crate::platform::GuestLocal::at_frame(8, pos_words(this));
    if move_dir == MOVE_UP as u32 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    if flag == 0 {
        position[2] = platform::read_f32(F32_SDA2_TRIGGER_Z);
    } else {
        position[2] -= platform::read_f32(F32_SDA2_TRIGGER_DELTA);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    platform::call5(
        CONSTRUCT,
        PROFILE_IVY,
        ((flag & 0xFF) << 8) | ((move_dir & 0xFF) << 4),
        position_ptr as u32,
        0,
        DActor::at(this).layer() as u32,
    );
}

/// Whether some Yoshi on the field already has the colour of `slot`.
///
/// # Original
/// - `daEnBlockMain_c::isYossyColor(unsigned short)`, `0x80021AB0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021ab0_FUN_80021ab0.c`
///
/// # Returns
/// `true` if one of the four Yoshi slots has the wanted model colour.
///
/// # Safety
/// The colour table must be readable.
///
/// # Confidence
/// high - the loop and the compare are literal.
pub unsafe fn is_yossy_color(this: usize, slot: u32) -> bool {
    let _ = this;
    let wanted = platform::read_u32(TABLE_SLOT_IDS + (slot & 0xFFFF) as usize * 4);
    for index in 0..4u32 {
        let yoshi = platform::call1(GET_YOSHI, index) as usize;
        if yoshi != 0 {
            let model = platform::call1(GET_MODEL, yoshi as u32) as usize;
            if wanted == BlockBaseModel::at(model).unk_24c() {
                return true;
            }
        }
    }
    false
}

/// Picks the next Yoshi colour nobody has and advances the round-robin cursor.
///
/// # Original
/// - `daEnBlockMain_c::yossy_color_search()`, `0x80021B30` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021b30_FUN_80021b30.c`
///
/// # Returns
/// The colour slot `0..3`, or `0xFFFF` when all four are taken.
///
/// # Side effects
/// Advances the cursor at `+0xBC8` of the global colour owner.
///
/// # Safety
/// The global at `G_SDA_SLOT_OWNER` must be valid.
///
/// # Confidence
/// high - the loop, the mask and the two cursor stores are literal.
pub unsafe fn yossy_color_search(this: usize) -> u32 {
    const CURSOR: usize = 0xBC8;
    let mut tries = 0usize;
    let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
    let mut slot = ActUnkYossyColorSearchOwner::at(owner).unk_bc8() as u32;
    loop {
        if !crate::platform::in_frame(0x8002_1AB0, || is_yossy_color(this, slot)) {
            let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
            ActUnkYossyColorSearchOwner::at(owner).set_unk_bc8(slot as u16);
            let owner = platform::read_u32(G_SDA_SLOT_OWNER) as usize;
            let advanced = ActUnkYossyColorSearchOwner::at(owner).unk_bc8().wrapping_add(1) & 3;
            ActUnkYossyColorSearchOwner::at(owner).set_unk_bc8(advanced);
            return slot;
        }
        tries += 1;
        slot = slot.wrapping_add(1) & 3;
        if tries >= 4 {
            return 0xFFFF;
        }
    }
}

/// Plays the egg sound at `position`.
///
/// `sound_slot` is the caller's frame offset of the converted sound position
/// (`addi r3,r1,..` before `bl 0x8006A4B0`).
unsafe fn play_yoshi_egg_sound(position_ptr: usize, sound_slot: u32) {
    // The game loads the sound object before the conversion (0x80021D48).
    let sound = platform::read_u32(SDA_BASE - SOUND_MAP_SDA);
    let mut sound_pos = crate::platform::GuestLocal::at_frame_unwritten(sound_slot, [0u32; 2]);
    let sound_pos_ptr = sound_pos.as_mut_ptr() as usize;
    platform::call2(CVT_SND_POS, sound_pos_ptr as u32, position_ptr as u32);
    platform::call4(
        START_SOUND,
        sound,
        SE_YOSHI_EGG,
        sound_pos_ptr as u32,
        0,
    );
}

/// Produces one Yoshi egg of the next free colour.
///
/// # Original
/// - `daEnBlockMain_c::yossy_set(unsigned long)`, `0x80021BD0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021bd0_FUN_80021bd0.c`
///
/// # Arguments
/// - `mode`: `2` raises the egg; also stored in its parameter word.
///
/// # Side effects
/// Sound and egg actor.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the calls are literal.
pub unsafe fn yossy_set(this: usize, mode: u32) {
    let slot = crate::platform::call1(0x8002_1B30usize, this as u32);
    let mut position = crate::platform::GuestLocal::at_frame(0x10, pos_words(this));
    if mode == 2 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    play_yoshi_egg_sound(position_ptr, 8);
    platform::call5(
        CONSTRUCT,
        PROFILE_YOSHI_EGG,
        (slot & 0xFFFF) | (mode << 4),
        position_ptr as u32,
        0,
        0,
    );
}

/// The two parameter bits each egg of a multiplayer block gets, by its index.
unsafe fn egg_table_bits(index: usize) -> u32 {
    (crate::game::layouts::TableBurstBit31Record::at(TABLE_BURST_BIT_31).entry(index) << 31)
        | ((crate::game::layouts::TableBurstBit28Record::at(TABLE_BURST_BIT_28).entry(index) << 28) & 0xF000_0000)
}

/// Multiplayer block: one egg for every player without a Yoshi, then one more
/// for each player who already rides one.
///
/// # Original
/// - `daEnBlockMain_c::multi_yossy_set(unsigned long)`, `0x80021C80`
///   (540 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021c80_FUN_80021c80.c`
///
/// # Arguments
/// - `mode`: `2` raises the eggs; also in their parameter words.
///
/// # Side effects
/// A sound and an egg actor per egg.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the loop bounds and parameter words are literal.
pub unsafe fn multi_yossy_set(this: usize, mode: u32) {
    multi_yossy_set_from(this, mode, 0);
}

/// [`multi_yossy_set`] entered with the caller's registers: the second loop's
/// slot counter starts from the incoming r26 when the first loop never runs.
///
/// # Original
/// Host-side adapter for `0x80021C80`'s callee-saved r26.
///
/// # Safety
/// As [`multi_yossy_set`].
pub unsafe fn multi_yossy_set_with_gprs(gprs: &[u32; 32]) {
    multi_yossy_set_from(gprs[3] as usize, gprs[4], gprs[26]);
}

unsafe fn multi_yossy_set_from(this: usize, mode: u32, entry_r26: u32) {
    let players = (platform::call1(FN_80022390, this as u32) as i32).wrapping_add(1);
    let yoshis_first = platform::call1(GET_YOSHI_NUM, 0) as i32;
    if players.wrapping_sub(yoshis_first) <= 0 {
        return;
    }
    // observed: `subf r27,r3,r21` takes the loop count from the second
    // `0x8005FB00` call, not the first.
    let yoshis = platform::call1(GET_YOSHI_NUM, 0) as i32;
    let missing = players.wrapping_sub(yoshis);
    let lift = platform::read_f32(F32_SDA2_MODE_LIFT);
    let mut index = 0usize;
    // observed: r21 holds each egg's parameter word only until the constructor
    // call; `mr r21,r25` then leaves the loop index there, and `+1` of it is the
    // second loop's first table index.
    let mut last = 0usize;
    // observed: r26 holds the slot; it is set only by the first loop, so when
    // that loop runs no pass the second one starts from the caller's r26.
    let mut slot = entry_r26;
    while (index as i32) < missing {
        slot = platform::call1(0x8002_1B30, this as u32); // `bl 0x80021B30` by address.
        if slot & 0xFFFF == 0xFFFF {
            return;
        }
        let mut position = crate::platform::GuestLocal::at_frame(0x24, pos_words(this));
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        let params = egg_table_bits(index)
            | (slot & 0xFFFF)
            | (mode << 4)
            | 0x0100_0000;
        play_yoshi_egg_sound(position_ptr, 0x10);
        platform::call5(CONSTRUCT, PROFILE_YOSHI_EGG, params, position_ptr as u32, 0, 0);
        last = index;
        index += 1;
    }

    if platform::call1(GET_YOSHI_NUM, 0) == 0 {
        return;
    }
    if yoshis <= 0 {
        return;
    }
    let base = last + 1;
    let mut index = 0usize;
    while (index as i32) < yoshis {
        slot = slot.wrapping_add(1) & 3;
        let mut position = crate::platform::GuestLocal::at_frame(0x18, pos_words(this));
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        let params = egg_table_bits(base + index)
            | slot
            | (mode << 4)
            | 0x0100_2000;
        play_yoshi_egg_sound(position_ptr, 8);
        platform::call5(CONSTRUCT, PROFILE_YOSHI_EGG, params, position_ptr as u32, 0, 0);
        index += 1;
    }
}

/// Produces one egg that holds an item instead of a Yoshi.
///
/// # Original
/// - `daEnBlockMain_c::eggitem_set(unsigned long)`, `0x80021EA0` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021ea0_FUN_80021ea0.c`
///
/// # Arguments
/// - `mode`: as [`yossy_set`].
///
/// # Side effects
/// Sound and egg actor, with parameter bit `0x2000` set.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the calls are literal.
pub unsafe fn eggitem_set(this: usize, mode: u32) {
    let slot = crate::platform::in_frame(0x8002_1B30, || yossy_color_search(this));
    let mut position = crate::platform::GuestLocal::at_frame(0x10, pos_words(this));
    if mode == 2 {
        position[1] += platform::read_f32(F32_SDA2_MODE_LIFT);
    }
    let position_ptr = position.as_mut_ptr() as usize;
    play_yoshi_egg_sound(position_ptr, 8);
    platform::call5(
        CONSTRUCT,
        PROFILE_YOSHI_EGG,
        (slot & 0xFFFF) | (mode << 4) | 0x2000,
        position_ptr as u32,
        0,
        0,
    );
}

/// Multiplayer version of [`eggitem_set`]: one item egg per player.
///
/// # Original
/// - `daEnBlockMain_c::multi_eggitem_set(unsigned long)`, `0x80021F50`
///   (368 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80021f50_FUN_80021f50.c`
///
/// # Arguments
/// - `mode`: as [`yossy_set`].
///
/// # Side effects
/// A sound and an egg actor per player.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the loop and parameter words are literal.
pub unsafe fn multi_eggitem_set(this: usize, mode: u32) {
    let players = (platform::call1(FN_80022390, this as u32) as i32).wrapping_add(1);
    let mut slot = crate::platform::call1(0x8002_1B30usize, this as u32);
    if players <= 0 {
        return;
    }
    let lift = platform::read_f32(F32_SDA2_MODE_LIFT);
    let mut index = 0usize;
    while (index as i32) < players {
        slot = slot.wrapping_add(1) & 3;
        let mut position = crate::platform::GuestLocal::at_frame(0x10, pos_words(this));
        if mode == 2 {
            position[1] += lift;
        }
        let position_ptr = position.as_mut_ptr() as usize;
        let params = egg_table_bits(index) | slot | (mode << 4) | 0x0100_2000;
        play_yoshi_egg_sound(position_ptr, 8);
        platform::call5(
            CONSTRUCT,
            PROFILE_YOSHI_EGG,
            params,
            position_ptr as u32,
            0,
            0,
        );
        index += 1;
    }
}

/// Whether player `player_no` has a power-up (not small and not mini).
///
/// # Original
/// - `daEnBlockMain_c::player_bigmario_check(signed char)`, `0x80022180`
///   (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022180_FUN_80022180.c`
///
/// # Returns
/// `true` for power-up modes `1, 2, 4, 5, 6`, `false` for no player.
///
/// # Safety
/// The player manager must be valid.
///
/// # Confidence
/// high - the two range tests are literal.
pub unsafe fn player_bigmario_check(this: usize, player_no: i8) -> bool {
    let _ = this;
    let player = platform::call1(GET_PLAYER, player_no as i32 as u32) as usize;
    if player == 0 {
        return false;
    }
    let powerup = ActUnkPlayerBigmarioCheckPlayer::at(player).unk_1090() as i8 as u8;
    powerup.wrapping_sub(4) <= 2 || powerup.wrapping_sub(1) <= 1
}

/// Fills `player_item_mode` from the block's item kind, counting how many
/// players qualify for a power-up.
///
/// Every player slot gets `mode` for the kinds `1`, `0x1B` and `7`, else `8`;
/// otherwise the first `n` slots get `mode` (`0` becomes `9` when there are two or
/// more players), where `n` is the number of powered-up players; slot 0 always gets it.
///
/// # Original
/// - `0x800221E0` (400 bytes), `daEnBlockMain_c`
/// - Evidence: `work/ghidra/main-gb/export/800221e0_FUN_800221e0.c`
///
/// # Arguments
/// - `mode`: the item kind.
///
/// # Side effects
/// Writes `player_item_mode`.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - every store and both loops are literal.
pub unsafe fn player_item_set(this: usize, mode: i32) {
    let block = DaEnBlockMain::at(this);
    let modes = block.player_item_mode_addr() as usize;
    let special = mode == 1 || mode == 0x1B || mode == 7;
    let default_mode = if special { mode } else { 8 };
    for index in 0..4usize {
        crate::game::layouts::FBase::at(modes).set_entry(index, default_mode);
    }
    if special {
        return;
    }
    let players = platform::call1(FN_80022390, this as u32) as i32 + 1;
    if players == 1 {
        FBase::at(modes).set_id(mode as u32);
        return;
    }

    let mut ready = 0usize;
    let mut index = 0i32;
    while index < players {
        if crate::platform::in_frame(0x8002_2180, || player_bigmario_check(this, index as i8)) {
            ready += 1;
        }
        index += 1;
    }
    let mode = if mode == 0 { 9 } else { mode };
    if ready == 0 {
        FBase::at(modes).set_id(mode as u32);
        return;
    }
    let mut written = 0usize;
    while written < ready {
        crate::game::layouts::FBase::at(modes).set_entry(written, mode);
        written += 1;
    }
}

/// For item kind `4` (propeller mushroom), [`player_bigmario_check`] for `player_no`.
///
/// # Original
/// - `daEnBlockMain_c::propeller_kinoko_check(int, signed char)`,
///   `0x80022370` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022370_FUN_80022370.c`
///
/// # Returns
/// The check's answer for kind `4`, else `0`.
///
/// # Safety
/// As [`player_bigmario_check`].
///
/// # Confidence
/// high - one compare and a tail call.
pub unsafe fn propeller_kinoko_check(this: usize, kind: i32, player_no: u8) -> u32 {
    if kind == 4 {
        return platform::call2(W203_FN_80022180, this as u32, player_no as i8 as u32);
    }
    0
}

/// The highest player number in play (`0` when none).
///
/// # Original
/// - `daEnBlockMain_c::playernumber_set()`, `0x80022390` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022390_FUN_80022390.c`
///
/// # Returns
/// `daPyMng_c::getNumInGame()`, at least `1`, minus `1`.
///
/// # Safety
/// The player manager must be valid.
///
/// # Confidence
/// high - one call and two adjustments.
pub unsafe fn playernumber_set() -> i32 {
    let mut count = call0_r(W203_FN_8005FEF0) as i32;
    if count == 0 {
        count = 1;
    }
    count - 1
}

/// Decides between Yoshi eggs and item eggs, and produces them.
///
/// When no more Yoshis fit (single player: the off-screen Yoshi could not be
/// removed; multiplayer: there are already as many as players), item eggs are
/// made instead.
///
/// # Original
/// - `daEnBlockMain_c::YoshiEggCreateCheck(int)`, `0x800223C0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800223c0_FUN_800223c0.c`
///
/// # Arguments
/// - `multi`: nonzero for the multiplayer block.
///
/// # Returns
/// `0` for item eggs, `1` for Yoshi eggs.
///
/// # Side effects
/// One of the four egg functions, mode `2`.
///
/// # Safety
/// `this` must be a live block.
///
/// # Confidence
/// high - the branches and calls are literal.
pub unsafe fn yoshi_egg_create_check(this: usize, multi: u32) -> u32 {
    let mut no_room = false;
    if multi == 0 {
        if call0_r(W203_FN_80060AB0) == 0 {
            no_room = true;
        }
    } else {
        let block_mng = platform::read_u32(W203_PLAYER_STATE);
        let players = call0_r(W203_FN_8005FEF0) as i32;
        let yoshis_out = platform::call1(W203_FN_80088270, block_mng) as i32;
        if yoshis_out >= players {
            no_room = true;
        }
    }

    if no_room {
        if multi == 0 {
            platform::call2(W203_FN_80021EA0, this as u32, 2);
        } else {
            platform::call2(W203_FN_80021F50, this as u32, 2);
        }
        0
    } else {
        if multi == 0 {
            platform::call2(W203_FN_80021BD0, this as u32, 2);
        } else {
            platform::call2(W203_FN_80021C80, this as u32, 2);
        }
        1
    }
}

/// Plays the sound of an item coming out of a block.
///
/// Kinds `2` and `4` play only for a remote controller (`player_no` not
/// `-1`); otherwise the ghost-house sound, the big-item sound (kind `0x15` for
/// a powered-up player or `forced`), or the usual one.
///
/// # Original
/// - `daEnBlockMain_c::item_sound_set(mVec3_c&, int, signed char, unsigned
///   char, unsigned char)`, `0x80022490` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80022490_FUN_80022490.c`
///
/// # Arguments
/// - `position`: where the sound is. `kind`: item kind. `player_no`: the
///   player. `forced`: play the big sound. `ghost_check`: test for a ghost
///   house first.
///
/// # Side effects
/// One `startSound`.
///
/// # Safety
/// The sound managers must be valid.
///
/// # Confidence
/// high - the guards and ids are literal.
pub unsafe fn item_sound_set(
    this: usize,
    position: usize,
    kind: u32,
    player_no: u8,
    forced: u32,
    ghost_check: u32,
) {
    let mut sound_pos = crate::platform::GuestLocal::new([0u32; 2]);
    let sound_pos_ptr = sound_pos.as_mut_ptr() as usize;

    if kind == 2 || kind == 4 {
        if player_no != 0xFF {
            let remote = platform::call1(W203_FN_80069530, player_no as i8 as i32 as u32);
            let sound_map = platform::read_u32(W203_SOUND_MANAGER);
            platform::call2(W203_FN_8006A4B0, sound_pos_ptr as u32, position as u32);
            call4(W203_FN_80198C30, sound_map, SE_ITEM_REMOTE, sound_pos_ptr as u32, remote);
        }
        return;
    }

    if ghost_check != 0
        && platform::call1(W203_FN_80066570, platform::read_u32(W203_SFX_INPUT)) != 0
    {
        let sound_map = platform::read_u32(W203_SOUND_MANAGER);
        platform::call2(W203_FN_8006A4B0, sound_pos_ptr as u32, position as u32);
        call4(W203_FN_80198C30, sound_map, SE_ITEM_GHOST, sound_pos_ptr as u32, 0);
        return;
    }

    let sound = if kind == 0x15
        && (forced != 0
            || platform::call2(W203_FN_80022180, this as u32, player_no as i8 as u32) != 0)
    {
        SE_ITEM_BIG
    } else {
        SE_ITEM
    };
    let sound_map = platform::read_u32(W203_SOUND_MANAGER);
    platform::call2(W203_FN_8006A4B0, sound_pos_ptr as u32, position as u32);
    call4(W203_FN_80198C30, sound_map, sound, sound_pos_ptr as u32, 0);
}

/// Creates the item the block holds (the dispatcher for every block).
///
/// Looks the item up in one of two tables, then handles Yoshi eggs, springs,
/// coins and vines itself and builds any other item actor with its parameter
/// word and sound.
///
/// # Original
/// - `0x80022810` (no symbol name), `daEnBlockMain_c`
/// - Evidence: `work/ghidra/main-gb/export/80022810_FUN_80022810.c`
///
/// # Arguments
/// - `this`: the block.
/// - `request`: position, player, item index and table flags
///   ([`ItemRequest`]).
/// - `force`: create it even for the one-player checks of item `0xE`.
///
/// # Side effects
/// Constructs actors, plays sounds, sets `item_created`.
///
/// # Safety
/// `request` must be readable to `+0x16`.
///
/// # Confidence
/// medium - transcribed from the listing; not re-checked line by line in this
/// pass.
pub unsafe fn da_en_block_main_fun_80022810(this: usize, request: usize, force: u32) {
    let block = DaEnBlockMain::at(this);
    if block.item_created() != 0 {
        return;
    }
    let request = ItemRequest(request);
    let mut table_bit = 0u32;
    let index = request.item() as usize;
    let mut item = if request.alt_table() == 0 {
        crate::game::layouts::W203TableStateRecord::at(W203_TABLE_STATE).entry(index)
    } else {
        table_bit = 0x1000;
        crate::game::layouts::W203TableStateAltRecord::at(W203_TABLE_STATE_ALT).entry(index)
    };
    if item == ITEM_NONE_F || item == ITEM_NONE_6 {
        return;
    }

    if request.item() == 0xE {
        if request.player() == 0xFF {
            return;
        }
        let players = crate::platform::in_frame(0x8002_2390, || playernumber_set());
        if players == 0 {
            if force == 0 {
                if platform::call2(W203_FN_80022180, this as u32, request.player() as i8 as u32) == 0 {
                    return;
                }
                item = 2;
            }
        } else if force == 0 {
            return;
        }
    }

    match item {
        ITEM_YOSHI_EGG => {
            platform::in_frame(0x8002_23C0, || yoshi_egg_create_check(this, 0));
            block.set_item_created(1);
        }
        ITEM_SPRING => {
            platform::call1(W203_FN_800217F0, this as u32);
            block.set_item_created(1);
        }
        ITEM_COIN => {
            let mut position = crate::platform::GuestLocal::at_frame(0x1C, pos_words(this));
            let position_ptr = position.as_mut_ptr() as usize;
            let mut sound_pos = crate::platform::GuestLocal::at_frame(8, [0u32; 2]);
            let sound_pos_ptr = sound_pos.as_mut_ptr() as usize;
            if block.move_dir() == MOVE_UP {
                platform::write_f32(
                    position_ptr + 4,
                    DBaseActor::at(this).pos().y() + platform::read_f32(W203_F32_RAISE),
                );
                call4(
                    W203_FN_80066740, // dActorMng_c::createJumpCoin
                    platform::read_u32(W203_SFX_INPUT),
                    position_ptr as u32,
                    5,
                    0,
                );
                let sound_map = platform::read_u32(W203_SOUND_MANAGER);
                platform::call2(W203_FN_8006A4B0, sound_pos_ptr as u32, request.0 as u32);
                call4(W203_FN_80198C30, sound_map, SE_COIN, sound_pos_ptr as u32, 0);
            } else {
                platform::write_f32(
                    position_ptr + 4,
                    DBaseActor::at(this).pos().y() - platform::read_f32(W203_F32_LOWER),
                );
                call4(
                    W203_FN_800667B0, // dActorMng_c::createBlockDownCoin
                    platform::read_u32(W203_SFX_INPUT),
                    position_ptr as u32,
                    5,
                    0,
                );
            }
            block.set_item_created(1);
        }
        ITEM_IVY => {
            platform::call3(W203_FN_80021A20, this as u32, 1, block.move_dir() as u32);
            block.set_item_created(1);
        }
        _ => {
            let mut role = request.role();
            if item == 2 || item == 4 {
                role = 0;
            }
            let mut position = crate::platform::GuestLocal::at_frame(0x10, [
                request.pos_x(),
                request.pos_y(),
                platform::read_f32(W203_F32_ZERO),
            ]);
            let position_ptr = position.as_mut_ptr() as usize;
            if block.unk_690() == 2 || DActor::at(this).layer() != 0 {
                platform::write_f32(position_ptr + 8, platform::read_f32(W203_F32_DEPTH));
            }
            let player_no = request.player() as i8;
            if player_no == -1 {
                return;
            }
            let player_bits = (player_no as i32 as u32) << 16;
            let mut params = if role == 0 {
                ((block.move_dir() as u32) << 18) | player_bits | item | table_bit | 0x8_0000
            } else {
                player_bits | item | table_bit | 0xA00_0000
            };
            let extra = request.extra() as u32;
            if role == 0 && extra != 0 {
                params |= extra << 20;
            }
            let created = platform::call5(
                W203_FN_80064610,
                PROFILE_ITEM as u32,
                params | 0x800,
                position_ptr as u32,
                0,
                DActor::at(this).layer() as u32,
            );
            if created != 0 && extra != 0 {
                BlockBaseCreated::at(created as usize).set_unk_bd0(FBase::at(this).id());
            }
            let player_byte = request.player();
            platform::in_frame(0x8002_2490, || {
                item_sound_set(this, position_ptr, item, player_byte, 0, 0)
            });
            if item != 4 {
                block.set_item_created(1);
            }
        }
    }
}

/// Destructor of the block's `sFStateID_c`.
///
/// # Original
/// - `sFStateID_c<daEnBlockMain_c>` destructor, `0x800238C0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800238c0_FUN_800238c0.c`
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Strips the object, and deletes it when `free > 0`.
///
/// # Safety
/// `object` must be `0` or a live state ID.
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn dt_800238c0(object: usize, free: i32) -> usize {
    if object != 0 {
        let _ = platform::call2(W203_FN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(W203_FN_802B9280, object as u32);
        }
    }
    object
}

/// Destructor of the block's `sFStateVirtualID_c`; same code as
/// [`dt_800238c0`].
///
/// # Original
/// - `sFStateVirtualID_c<daEnBlockMain_c>` destructor, `0x80023920`
///   (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023920_FUN_80023920.c`
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Strips the object, and deletes it when `free > 0`.
///
/// # Safety
/// `object` must be `0` or a live state ID.
///
/// # Confidence
/// high - both calls are literal.
pub unsafe fn dt_80023920(object: usize, free: i32) -> usize {
    if object != 0 {
        let _ = platform::call2(W203_FN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(W203_FN_802B9280, object as u32);
        }
    }
    object
}

/// `superID()` of the virtual state ID: the last ID in the override chain.
///
/// # Original
/// - `sFStateVirtualID_c<daEnBlockMain_c>::superID() const`, `0x80023A60`
///   (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023a60_FUN_80023a60.c`
///
/// # Returns
/// The last node whose successor accepts the query.
///
/// # Safety
/// The chain at `+0x30` must be readable.
///
/// # Confidence
/// high - the loop and recursion are literal.
pub unsafe fn super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let next = BlockBaseNode::at(node as usize).unk_30() as usize;
        let method = vtable_method(next, 0, 0xC);
        if platform::call1(method, next as u32) != 0 {
            return node;
        }
        // observed: `+0x30` is loaded again after each probe.
        node = BlockBaseNode::at(node as usize).unk_30() as usize;
    }
    crate::platform::in_frame(0x8002_3A60, || super_id(node))
}

/// `isSameName(name)` of the state ID: compares the part after `:`.
///
/// # Original
/// - `sFStateID_c<daEnBlockMain_c>::isSameName(const char*) const`,
///   `0x80023B40` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023b40_FUN_80023b40.c`
///
/// # Returns
/// `true` when the two names match.
///
/// # Safety
/// `name` must be a C string.
///
/// # Confidence
/// high - `strrchr`, the name slot and `strcmp`.
pub unsafe fn is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let colon = platform::call2(FN_802E1C40, key as u32, ':' as u32);
    if colon != 0 {
        key = colon as usize + 1;
    }
    let own_name = platform::call1(vtable_method(this, 0, 0x20), this as u32);
    let own_colon = platform::call2(FN_802E1C40, own_name, ':' as u32);
    platform::call2(FN_802E1AB4, own_colon.wrapping_add(1), key as u32) == 0
}

/// `executeState(block)`: calls the state's execute member function.
///
/// # Original
/// - `sFStateID_c<daEnBlockMain_c>::executeState(daEnBlockMain_c&) const`,
///   `0x80023C00` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023c00_FUN_80023c00.c`
///
/// # Safety
/// Both arguments must be live.
///
/// # Confidence
/// medium - a pointer-to-member call through the shared thunk.
pub unsafe fn execute_state_80023c00(state_id: u32, block: u32) {
    crate::game::bases::interface_call_thunk::<u32>(state_id as usize, block, 0x18);
}

/// `finalizeState(block)`: calls the state's finalize member function.
///
/// # Original
/// - `sFStateID_c<daEnBlockMain_c>::finalizeState(daEnBlockMain_c&) const`,
///   `0x80023C30` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80023c30_FUN_80023c30.c`
///
/// # Safety
/// Both arguments must be live.
///
/// # Confidence
/// medium - a pointer-to-member call through the shared thunk.
pub unsafe fn finalize_state(state_id: u32, block: u32) {
    crate::game::bases::interface_call_thunk::<u32>(state_id as usize, block, 0x24);
}
