//! `daObjPipeUpNg_c : daObjPipeUp_c` - an upward pipe that pulls in the
//! player who stands on it.
//!
//! [`note_player_on_top`] notes the player on the pipe's collision;
//! [`enter_noted_player`] then moves that player in. REL `d_basesNP`, synthetic base
//! `0x80600000` (not a runtime address).

use crate::game::layouts::{ActUnk80718960PlayerNo};
use crate::game::bases::actor_method0;
use crate::game::layouts::{DActor, DBaseActor, DaObjPipeBase};
use crate::platform::{self, GuestLocal};

/// `dActor_c::kind` values that may use the pipe.
const KIND_PLAYER: u8 = 1;
const KIND_YOSHI: u8 = 2;
/// Offset of the flag word inside the pipe's `dBg_ctr_c` collision.
const BG_CTR_FLAGS: usize = 0xD8;
/// Bit of [`BG_CTR_FLAGS`] that must be set before a player is noted.
const BG_CTR_ON_TOP: u32 = 0x10;
/// Virtual slot returning a pointer to an actor's player number.
const ACTOR_VTABLE_PLAYER_NO: usize = 0x6C;
/// `daPyMng_c::getPlayer(int)`.
const GET_PLAYER: usize = 0x8005_F900;
/// `daPlBase_c::setObjDokanIn(dBg_ctr_c*, mVec3_c&, int)`.
const SET_OBJ_DOKAN_IN: usize = 0x8005_0D40;
/// REL constant: height above the pipe of its mouth.
const MOUTH_HEIGHT: usize = 0x807C_CDE0;
/// Number of players.
const PLAYER_COUNT: u8 = 4;

/// Collision callback: remembers which player or Yoshi rider is standing on
/// the pipe.
///
/// # Original
/// - `0x80718960` (100 bytes), `d_basesNP`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80718960_FUN_80718960.c`
///
/// # Arguments
/// - `this`: the pipe.
/// - `other`: the actor on the collision.
///
/// # Side effects
/// If `other` is a player or Yoshi and the collision flag is set, calls its
/// player-number slot and stores the number.
///
/// # Safety
/// Both actors must be live.
///
/// # Confidence
/// high - the constants, the mask and the offsets are read from the listing.
pub unsafe fn note_player_on_top(this: usize, other: usize) {
    let kind = DActor::at(other).kind();
    let pipe = DaObjPipeBase::at(this);
    if (kind == KIND_PLAYER || kind == KIND_YOSHI)
        && (platform::read_u32(pipe.bg_ctr().addr as usize + BG_CTR_FLAGS) & BG_CTR_ON_TOP) != 0
    {
        let player_no = actor_method0(other, ACTOR_VTABLE_PLAYER_NO) as usize;
        pipe.set_player_no(ActUnk80718960PlayerNo::at(player_no).unk_0());
    }
}

/// Moves the noted player into the pipe.
///
/// # Original
/// - `0x807189D0` (136 bytes), `d_basesNP`
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807189d0_FUN_807189d0.c`
///
/// # Arguments
/// - `this`: the pipe.
///
/// # Side effects
/// If a player was noted and still exists, calls
/// `daPlBase_c::setObjDokanIn` with the pipe's collision, the mouth position
/// (a temporary in guest memory) and the pipe's direction.
///
/// # Safety
/// `this` must be a live pipe.
///
/// # Confidence
/// high - the guard, the constant and both calls are read from the listing.
pub unsafe fn enter_noted_player(this: usize) {
    let pipe = DaObjPipeBase::at(this);
    let player_no = pipe.player_no();
    if player_no >= PLAYER_COUNT {
        return;
    }

    let pos = DBaseActor::at(this).pos();
    let mut mouth = GuestLocal::new([
        pos.x(),
        pos.y() + platform::read_f32(platform::rel(MOUTH_HEIGHT)) + pipe.length(),
        pos.z(),
    ]);

    let player = platform::call1(GET_PLAYER, player_no as u32);
    if player != 0 {
        platform::call4(
            SET_OBJ_DOKAN_IN,
            player,
            pipe.bg_ctr().addr,
            mouth.as_mut_ptr() as u32,
            pipe.dokan_dir() as u32,
        );
    }
}
