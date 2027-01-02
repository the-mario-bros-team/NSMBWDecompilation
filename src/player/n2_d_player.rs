//! `da2DPlayer_c`: 29 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80758310VtableView};
use crate::game::layouts::{PlUnk80429f50Item, PlUnk8042a480, PlUnk8042a488, PlUnk80759860};
use crate::game::layouts::{Da2DPlayer, FBase};
use crate::game::bases::*;


/// Constructs the actor whose class vtable is `0x80813C60`.
///
/// Runs `0x8006C6D0`, builds an interface group at `+0x12C`, a `0x80197300`
/// animation object at `+0x168`, a `0x802DC9A0` callback table at `+0x1DC`,
/// and a `0x802D7AA0` tag block at `+0x26C`.
///
/// # Original
/// `FUN_80757AB0`, `0x80757AB0`, 372 bytes,
/// `work/ghidra/rel-d_basesNP/export/80757ab0_FUN_80757ab0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C6D0`, `0x8015FC90`, `0x80197300`, `0x802DC9A0`,
/// `0x80275570`, `0x802D7AA0`; reads main.dol `0x8042A488` and REL data
/// `0x807CEA58`/`0x807CEA5C`.
///
/// # Safety
/// `actor` must be writable, the main.dol pointer at `0x8042A488` valid, and
/// the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
///
/// Symbol: `da2DPlayer_c::da2DPlayer_c()`
pub unsafe fn da2_d_player_ctor(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C6D0.
    abi_call1!(0x8006_C6D0, actor);
    platform::write_u32(actor + Da2DPlayer::OFFSET_VPTR, crate::platform::rel(0x8081_3C60));
    Da2DPlayer::at(actor).set_unk_12c(crate::platform::rel(0x8081_3CF0));
    Da2DPlayer::at(actor).set_unk_130(crate::platform::rel(0x807D_1018));
    Da2DPlayer::at(actor).set_unk_134(crate::platform::rel(0x8081_3D20));
    Da2DPlayer::at(actor).set_unk_138(crate::platform::rel(0x8081_3D38));
    Da2DPlayer::at(actor).set_unk_13c(actor as u32);
    Da2DPlayer::at(actor).set_unk_140(0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x144,
        actor + 0x130,
        actor + 0x134,
        crate::platform::rel(0x8083_22C0u32)
    );
    Da2DPlayer::at(actor).set_unk_12c(crate::platform::rel(0x8081_3CC0));

    // observed: 0x8042A488 is a main.dol pointer whose +0x5BC word feeds
    // 0x80197300; the exact owner of that field is `// unknown:`.
    let owner = platform::read_u32(0x8042_A488) as usize;
    abi_call3!(
        0x8019_7300,
        actor + 0x168,
        0,
        PlUnk8042a488::at(owner).unk_5bc()
    );
    let first = platform::read_u32(crate::platform::rel(0x807C_EA58));
    let second = platform::read_u32(crate::platform::rel(0x807C_EA5C));
    Da2DPlayer::at(actor).set_unk_168(crate::platform::rel(0x807F_4308));
    Da2DPlayer::at(actor).set_unk_1cc(first);
    Da2DPlayer::at(actor).set_unk_1d0(0);
    Da2DPlayer::at(actor).set_unk_1d4(first);
    Da2DPlayer::at(actor).set_unk_1d8(second);
    abi_call5!(
        0x802D_C9A0,
        actor + 0x1DC,
        crate::platform::rel(0x806A_B8C0u32),
        crate::platform::rel(0x806A_B8E0u32),
        8,
        6
    );
    abi_call3!(0x8027_5570, actor + 0x168, 0, 4);
    Da2DPlayer::at(actor).set_unk_1bc(6);
    Da2DPlayer::at(actor).set_unk_1c0(1);
    Da2DPlayer::at(actor).set_unk_214(5);
    Da2DPlayer::at(actor).set_unk_218(6);
    Da2DPlayer::at(actor).set_unk_21c(0);
    Da2DPlayer::at(actor).set_unk_168(crate::platform::rel(0x8081_3D50));
    abi_call1!(0x802D_7AA0, actor + 0x26C);
    Da2DPlayer::at(actor).set_unk_260(0);
    Da2DPlayer::at(actor).set_unk_26c(crate::platform::rel(0x807E_2740));
    actor
}

// ---------------------------------------------------------------------------
// Wave 132, second cluster: the `Wm_mr_` runner family from the `0x8075`
// planner bucket (0x80758A70..0x80759860)
//
// The thirteen bodies at `0x80758A70..0x80759860` are the state, transform
// and effect methods of one class. They all drive a shared model through
// `*(*(this + 0x128) + 4)` (slot `+0x5C` with three floats and one selector),
// post pane messages through slot `+0x18` of `this + 0x12C`, and read the
// `Wm_mr_` effect strings at `0x80813C1C`/`0x80813C58`. The class name is
// `// inferred:` from those strings; every offset and call is literal.
// ---------------------------------------------------------------------------

/// Snaps the actor onto its recorded `+0x22C` lane and plays the stop effect.
///
/// The two entry guards compare `+0xAC` against `+0x22C` with opposite
/// polarities for state `1` and every other state, so the body only runs when the
/// actor is already on the far side of the stop line.
///
/// # Original
/// - Ghidra: `FUN_80758a70` at `0x80758A70` (192 bytes)
/// - Symbol: `da2DPlayer_c::executeState_TargetPlaceMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758a70_FUN_80758a70.c`
///
/// # Arguments
/// * `this` - actor: state `+0x240`, stop line `+0x22C`, position `+0xAC`,
///   model `+0x128`, pane group `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two flag bytes and the position, runs the model's `+0x5C` slot and
/// posts message `0x808323C0`.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x128` model and `+0x12C` group.
///
/// # Confidence
/// medium - every comparison, store and call is literal; the three floats are
/// read from the shared `0x807CEA58..0x807CEA90` pool whose roles are inferred.
pub unsafe fn da2_d_player_execute_state_target_place_move(this: usize) {
    abi_call1!(0x8006_CD40, this);

    if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_240() as i32) == 1 {
        if crate::game::layouts::Da2DPlayer::at(this as usize).unk_22c() < crate::game::layouts::DBaseActor::at(this as usize).pos().x() {
            return;
        }
    } else if crate::game::layouts::DBaseActor::at(this as usize).pos().x() < crate::game::layouts::Da2DPlayer::at(this as usize).unk_22c() {
        return;
    }

    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_263(1);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::Da2DPlayer::at(this as usize).unk_22c());
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_262(0);

    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    let pace = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    vmethod_f32x3_u32(
        model,
        0x5C,
        platform::read_f32(crate::platform::rel(0x807C_EA90)),
        pace,
        pace,
        0,
    );
    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_23C0));
}

/// Starts the spin jump of the 2-D player model shown on the map and in menus.
///
/// The body seeds `+0xF4..+0xFC` with the shared rate, records the current
/// height at `+0x254`, lazily fills the eight-word cue table at `0x80832570`,
/// binds it through `0x807583D0`, and then raises the dust effect and the spin
/// sound.
///
/// # Original
/// - Ghidra: `FUN_80758c60` at `0x80758C60` (280 bytes)
/// - Symbol: `da2DPlayer_c::initializeState_SpinJump()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758c60_FUN_80758c60.c`
///
/// # Arguments
/// * `this` - actor: rates `+0xEC`/`+0x114`/`+0x118`, height `+0x254`, bytes
///   `+0x268`, model `+0x128`, cue source `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eight words of the `.bss` cue table once, then runs `0x807583D0`,
/// [`emit_effect_at_offset_scaled_by_state_80759790`] and [`da2_d_player_fun_808_c6_ee0`].
///
/// # Safety
/// `this` must be a live actor and the model/pane groups live.
///
/// # Confidence
/// medium - every store, the one-shot table fill and all callees are literal; the
/// model's `+0x5C` contract is inferred from the sibling bodies.
pub unsafe fn da2_d_player_initialize_state_spin_jump(this: usize) {
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EAD0))));
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_254(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EACC))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EAD4))));
    let pace = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(pace);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(pace);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(pace);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_268(1);

    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    vmethod_f32x3_u32(
        model,
        0x5C,
        platform::read_f32(crate::platform::rel(0x807C_EA58)),
        pace,
        pace,
        0x47,
    );

    if platform::read_u8(crate::platform::rel(0x8083_2590)) == 0 {
        // observed: the eight cue ids are filled once and guarded by +0x20.
        platform::write_u32(crate::platform::rel(0x8083_2570), 0x321);
        platform::write_u32(crate::platform::rel(0x8083_2574), 0x369);
        platform::write_u32(crate::platform::rel(0x8083_2578), 0x3B0);
        platform::write_u32(crate::platform::rel(0x8083_257C), 0x3F6);
        platform::write_u32(crate::platform::rel(0x8083_2580), 0x322);
        platform::write_u32(crate::platform::rel(0x8083_2584), 0x36A);
        platform::write_u32(crate::platform::rel(0x8083_2588), 0x3B1);
        platform::write_u32(crate::platform::rel(0x8083_258C), 0x3F7);
        platform::write_u8(crate::platform::rel(0x8083_2590), 1);
    }
    abi_call3!(crate::platform::rel(0x8075_83D0), this, crate::platform::rel(0x8083_2570u32), 0x90);
    // Called from Rust: the effect code below reads stack bytes nobody wrote, so keep the original depth.
    crate::platform::in_frame(crate::platform::rel(0x8075_9790u32), || emit_effect_at_offset_scaled_by_state_80759790(this));
    crate::platform::in_frame(crate::platform::rel(0x8075_9860u32), || da2_d_player_fun_808_c6_ee0(this, 1));
}

/// Advances the spin angle and clamps the height to the recorded floor.
///
/// # Original
/// - Ghidra: `FUN_80758d80` at `0x80758D80` (116 bytes)
/// - Symbol: `da2DPlayer_c::executeState_SpinJump()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758d80_FUN_80758d80.c`
///
/// # Arguments
/// * `this` - actor: angle `+0x102`, height `+0xB0`, floor `+0x254`, pane group
///   `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x3000` to the angle (16-bit wrap), runs `0x8006CC00`/`0x8006CD40`, and
/// may raise the height to the floor and post `0x80832440`.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - the angle add, both updates, the floor comparison and the message are
/// literal.
pub unsafe fn da2_d_player_execute_state_spin_jump(this: usize) {
    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(0x3000) as u16) as i16);
    abi_call1!(0x8006_CC00, this);
    abi_call1!(0x8006_CD40, this);
    let pos = crate::game::layouts::DBaseActor::at(this).pos();
    let floor = crate::game::layouts::Da2DPlayer::at(this).unk_254();
    // cror combines GT and EQ, so an unordered comparison also lands.
    if !(pos.y() >= floor) {
        pos.set_y(floor);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2440));
    }
}

/// Plays the `0x48` model sequence and then raises the landing smoke.
///
/// # Original
/// - Ghidra: `FUN_80758e00` at `0x80758E00` (96 bytes)
/// - Symbol: `da2DPlayer_c::finalizeState_SpinJump()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758e00_FUN_80758e00.c`
///
/// # Arguments
/// * `this` - actor: model `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One model virtual call and one `0x80759A20` emit.
///
/// # Safety
/// `this` must be a live actor with a valid model.
///
/// # Confidence
/// high - one virtual slot, three literal floats and one direct call.
pub unsafe fn da2_d_player_finalize_state_spin_jump(this: usize) {
    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    let pace = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    vmethod_f32x3_u32(
        model,
        0x5C,
        platform::read_f32(crate::platform::rel(0x807C_EA58)),
        pace,
        pace,
        0x48,
    );
    abi_call1!(crate::platform::rel(0x8075_9A20), this);
}

/// Per-frame state machine for the spin actor.
///
/// The body first finishes the `+0x268` angle sweep (step `0x3000`, clamped at
/// zero), then switches on the player's `+0x8C` hit byte, the `+0x266`/`+0x26A`
/// flags and the `+0x14` bit set (`8` = hit one side, `4` = hit the other), and
/// posts the matching `0x80832xxx` pane message.
///
/// # Original
/// - Ghidra: `FUN_80758e70` at `0x80758E70` (676 bytes)
/// - Symbol: `da2DPlayer_c::executeState_LandingAnimeEndWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758e70_FUN_80758e70.c`
///
/// # Arguments
/// * `this` - actor: flags `+0x265`/`+0x266`/`+0x26A`, state `+0x248`, angle
///   `+0x102`, saved state `+0x240`, direction `+0x244`, model `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May write the angle, the saved state pair, and posts one pane message through
/// virtual `+0x18`; may call `0x80169020` and `0x807583D0`.
///
/// # Safety
/// `this` must be a live actor and `[0x80429F50]` must hold the four player
/// records.
///
/// # Confidence
/// medium - every branch, store and message address is literal; the player
/// record's `+0x14`/`+0x1C` bit roles are inferred from the arms that consume
/// them.
pub unsafe fn da2_d_player_execute_state_landing_anime_end_wait(this: usize) {
    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_268() != 0 {
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
        if angle != 0 {
            if angle >= 0 {
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(0x3000) as u16) as i16);
                return;
            }
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(0x3000) as u16) as i16);
            if angle.wrapping_add(0x3000) < 0 {
                return;
            }
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
            return;
        }
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_265() != 0 {
        let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
        if abi_call1!(0x8016_9020, model + 0x28) != 0 {
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_265(0);
            vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2340));
        }
        return;
    }

    let state = crate::game::layouts::Da2DPlayer::at(this).unk_248() as u32;
    let slot = platform::read_u32(0x8042_9F50)
        .wrapping_add(state << 2)
        .wrapping_add(crate::game::layouts::PlUnk80429f50::OFFSET_UNK_4 as u32);
    let player = platform::read_u32(slot as usize) as usize;
    if PlUnk80429f50Item::at(player).unk_8c() != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2400));
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_266() != 0 && state == 0 {
        if (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) == 0 {
            vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2300));
        } else {
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_240(crate::game::layouts::Da2DPlayer::at(this as usize).unk_244());
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(0);
            vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_23C0));
        }
    }

    let player = platform::read_u32(slot as usize) as usize;
    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_26a() == 0 && (PlUnk80429f50Item::at(player).unk_1c() & 0x100) != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_24C0));
        return;
    }

    let flags = PlUnk80429f50Item::at(player).unk_14();
    if flags & 8 == 0 {
        if flags & 4 == 0 {
            let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
            if abi_call1!(0x8016_9020, model + 0x28) != 0 {
                if (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) == 0 {
                    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2300));
                } else {
                    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(0);
                    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2480));
                }
            }
        } else {
            if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 2 {
                abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
            }
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(2);
            vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2480));
        }
    } else {
        if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 1 {
            abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
        }
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(1);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2480));
    }
}

/// Steers the spin angle towards the current `+0x244` direction each frame.
///
/// After the same player-record gates as [`da2_d_player_execute_state_landing_anime_end_wait`], the body maps the
/// direction word (`0` = level, `1` = right, `2` = left) onto a signed angle
/// ramp with the `0x8001`/`0x7FFF` saturations, then posts the matching pane
/// message.
///
/// # Original
/// - Ghidra: `FUN_80759180` at `0x80759180` (668 bytes)
/// - Symbol: `da2DPlayer_c::executeState_MuKiChangeAnime()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759180_FUN_80759180.c`
///
/// # Arguments
/// * `this` - actor: flags `+0x265`/`+0x266`/`+0x26A`, state `+0x248`, angle
///   `+0x102`, saved state `+0x240`, direction `+0x244`, model `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle and direction words and posts one pane message; may call
/// `0x807583D0`.
///
/// # Safety
/// `this` must be a live actor and `[0x80429F50]` must hold the player records.
///
/// # Confidence
/// medium - every comparison and store is literal; the three-way angle ramp is
/// transcribed with 16-bit wrapping, including the `0x8001`/`0x7FFF` clamps.
pub unsafe fn da2_d_player_execute_state_mu_ki_change_anime(this: usize) {
    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_265() != 0 {
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_265(0);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2340));
        return;
    }

    let state = crate::game::layouts::Da2DPlayer::at(this as usize).unk_248() as usize;
    let players = platform::read_u32(0x8042_9F50) as usize;
    let player = platform::read_u32(players + state * 4 + crate::game::layouts::PlUnk80429f50::OFFSET_UNK_4) as usize;

    if PlUnk80429f50Item::at(player).unk_8c() != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2400));
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_266() != 0
        && state == 0
        && (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) != 0
    {
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_240(crate::game::layouts::Da2DPlayer::at(this as usize).unk_244());
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(0);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_23C0));
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_26a() == 0 && (PlUnk80429f50Item::at(player).unk_1c() & 0x100) != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_24C0));
        return;
    }

    let flags = PlUnk80429f50Item::at(player).unk_14();
    if flags & 8 == 0 {
        if flags & 4 == 0 {
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(0);
        } else {
            if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 2 {
                abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
            }
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(2);
        }
    } else {
        if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 1 {
            abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
        }
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(1);
    }

    match crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32 {
        0 => {
            let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
            if angle < 1 {
                if angle < 0 {
                    let next = angle.wrapping_add(1000);
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                    if next > 0 {
                        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
                    }
                } else {
                    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2300));
                }
            } else {
                let next = angle.wrapping_sub(1000);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                if next < 0 {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
                }
            }
        }
        1 => {
            let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
            if angle < -0x7FFF {
                let next = angle.wrapping_add(1000);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                if next > -0x7FFF {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8001 as u16) as i16);
                }
            } else {
                let next = angle.wrapping_sub(1000);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                if next < -0x7FFF {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x8001 as u16) as i16);
                }
            }
        }
        2 => {
            let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
            // observed: `cmpi cr0,0,sVar1,0x7fff` can never be false for a
            // signed 16-bit value; kept as the sign-extended comparison.
            if (angle as i32) <= 0x7FFF {
                let next = angle.wrapping_add(1000);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                if (next as i32) > 0x7FFF {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x7FFF) as i16);
                }
            } else {
                let next = angle.wrapping_sub(1000);
                crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((next as u16) as i16);
                if (next as i32) < 0x7FFF {
                    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0x7FFF) as i16);
                }
            }
        }
        _ => {}
    }
}

/// Starts the first spin sequence with sound selector `5`.
///
/// # Original
/// - Ghidra: `FUN_80759430` at `0x80759430` (284 bytes)
/// - Symbol: `da2DPlayer_c::initializeState_JumpUp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759430_FUN_80759430.c`
///
/// # Arguments
/// * `this` - actor: rates `+0xEC`/`+0x114`/`+0x118`, height `+0x254`, model
///   `+0x128`, cue source `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the model through `0x800D5D10`, runs the model's `+0x5C` slot, fills
/// the eight-word cue table at `0x80832598` once, then calls `0x807583D0` and
/// [`emit_effect_at_offset_scaled_by_state_80759790`].
///
/// # Safety
/// `this` must be a live actor with a valid model.
///
/// # Confidence
/// medium - every store and call is literal; the `+0x5C` contract and the cue
/// ids' meaning are inferred from the sibling bodies.
pub unsafe fn da2_d_player_initialize_state_jump_up(this: usize) {
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_254(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits()));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EAE8))));
    crate::game::layouts::DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EACC))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_EAEC))));
    let pace = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(pace);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(pace);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(pace);

    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    abi_call2!(0x800D_5D10, model, 0);
    vmethod_f32x3_u32(
        model,
        0x5C,
        platform::read_f32(crate::platform::rel(0x807C_EA58)),
        pace,
        pace,
        5,
    );

    if platform::read_u8(crate::platform::rel(0x8083_25B8)) == 0 {
        platform::write_u32(crate::platform::rel(0x8083_2598), 799);
        platform::write_u32(crate::platform::rel(0x8083_259C), 0x367);
        platform::write_u32(crate::platform::rel(0x8083_25A0), 0x3AE);
        platform::write_u32(crate::platform::rel(0x8083_25A4), 0x3F4);
        platform::write_u32(crate::platform::rel(0x8083_25A8), 800);
        platform::write_u32(crate::platform::rel(0x8083_25AC), 0x368);
        platform::write_u32(crate::platform::rel(0x8083_25B0), 0x3AF);
        platform::write_u32(crate::platform::rel(0x8083_25B4), 0x3F5);
        platform::write_u8(crate::platform::rel(0x8083_25B8), 1);
    }
    abi_call3!(crate::platform::rel(0x8075_83D0), this, crate::platform::rel(0x8083_2598u32), 0x8F);
    // Called from Rust: the effect code below reads stack bytes nobody wrote, so keep the original depth.
    crate::platform::in_frame(crate::platform::rel(0x8075_9790u32), || emit_effect_at_offset_scaled_by_state_80759790(this));
}

/// Clamps the height to the recorded floor and posts `0x80832500`.
///
/// # Original
/// - Ghidra: `FUN_80759550` at `0x80759550` (104 bytes)
/// - Symbol: `da2DPlayer_c::executeState_JumpUp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759550_FUN_80759550.c`
///
/// # Arguments
/// * `this` - actor: height `+0xB0`, floor `+0x254`, pane group `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CC00`/`0x8006CD40`, and may raise the height and post the
/// message.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - one comparison, one store pair and two direct calls.
pub unsafe fn da2_d_player_execute_state_jump_up(this: usize) {
    abi_call1!(0x8006_CC00, this);
    abi_call1!(0x8006_CD40, this);
    let pos = crate::game::layouts::DBaseActor::at(this).pos();
    let floor = crate::game::layouts::Da2DPlayer::at(this).unk_254();
    // cror combines GT and EQ, so an unordered comparison also lands.
    if !(pos.y() >= floor) {
        pos.set_y(floor);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2500));
    }
}

/// Clamps the height to the recorded floor and posts `0x80832440`.
///
/// Identical to [`da2_d_player_execute_state_jump_up`] except for the pane message.
///
/// # Original
/// - Ghidra: `FUN_80759600` at `0x80759600` (104 bytes)
/// - Symbol: `da2DPlayer_c::executeState_JumpDown()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759600_FUN_80759600.c`
///
/// # Arguments
/// * `this` - actor: height `+0xB0`, floor `+0x254`, pane group `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8006CC00`/`0x8006CD40`, and may raise the height and post the
/// message.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - one comparison, one store pair and two direct calls.
pub unsafe fn da2_d_player_execute_state_jump_down(this: usize) {
    abi_call1!(0x8006_CC00, this);
    abi_call1!(0x8006_CD40, this);
    let pos = crate::game::layouts::DBaseActor::at(this).pos();
    let floor = crate::game::layouts::Da2DPlayer::at(this).unk_254();
    // cror combines GT and EQ, so an unordered comparison also lands.
    if !(pos.y() >= floor) {
        pos.set_y(floor);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2440));
    }
}

/// Clears the spin actor's flags and restarts it from the `+0x20` cue.
///
/// # Original
/// - Ghidra: `FUN_807596b0` at `0x807596B0` (168 bytes)
/// - Symbol: `da2DPlayer_c::executeState_EndSetup()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807596b0_FUN_807596b0.c`
///
/// # Arguments
/// * `this` - actor: angle `+0x102`, height `+0xB0`, flag bytes
///   `+0x261..+0x269`, state pair `+0x240`/`+0x244`, model `+0x128`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, height and seven flag bytes, zeroes the two state words,
/// runs the model's `+0x5C` slot and posts `0x808322C0`.
///
/// # Safety
/// `this` must be a live actor with a valid model and pane group.
///
/// # Confidence
/// medium - every store and both calls are literal; the shared constants' roles
/// are inferred.
pub unsafe fn da2_d_player_execute_state_end_setup(this: usize) {
    let pace = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((0) as i16);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(crate::platform::rel(0x807C_EA60)));
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_261(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_263(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_262(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_268(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_269(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_266(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_267(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_240(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(0);

    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    vmethod_f32x3_u32(
        model,
        0x5C,
        platform::read_f32(crate::platform::rel(0x807C_EA90)),
        pace,
        pace,
        0,
    );
    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_22C0));
}

/// Stores the state word and tail-calls the model's `+0x30` virtual.
///
/// # Original
/// - Ghidra: `FUN_80759770` at `0x80759770` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759770_FUN_80759770.c`
///
/// # Arguments
/// * `this` - actor: state `+0x238`, model `+0x128`.
/// * `state` - new state word, forwarded to the tail call in `r4`.
///
/// # Returns
/// Nothing (the callee's result is returned through the tail call).
///
/// # Side effects
/// Writes `+0x238` and calls virtual `+0x30` on the model.
///
/// # Safety
/// `this` must be a live actor with a valid model.
///
/// # Confidence
/// high - the store and the `bctr` tail call are literal; the export's missing
/// argument list is a decompiler artefact of the tail call, not a missing `r4`.
pub unsafe fn set_state_and_forward_to_model_80759770(this: usize, state: u32) {
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_238(state);
    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    vmethod1(model, 0x30, state);
}

/// Emits the `Wm_mr_2dlandsmoke` effect at the actor's offset height.
///
/// The per-state scale from `0x807CEAF0` multiplies the three `+0xDC` size lanes,
/// and the emission point is `+0xB0 + 0x25C` between the `+0xAC`/`+0xB4` lanes.
///
/// # Original
/// - Ghidra: `FUN_80759790` at `0x80759790` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759790_FUN_80759790.c`
///
/// # Arguments
/// * `this` - actor: state `+0x238`, position `+0xAC`/`+0xB0`/`+0xB4`, smoke
///   offset `+0x25C`, size lanes `+0xDC`/`+0xE0`/`+0xE4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8008FB60` effect with the player byte from `*(u32*)(this+4) & 0xF` and
/// the string at `0x80813C1C`.
///
/// # Safety
/// `this` must be a live actor and the effect singleton for `0x8008FB60` live.
///
/// # Confidence
/// high - the three-way state map, the scale table and the six call arguments
/// are literal.
pub unsafe fn emit_effect_at_offset_scaled_by_state_80759790(this: usize) {
    let state = crate::game::layouts::Da2DPlayer::at(this as usize).unk_238() as i32;
    let index = if state == 3 {
        0
    } else if state == 0 {
        1
    } else {
        2
    };
    let scale = platform::read_f32(crate::platform::rel(0x807C_EAF0) + index * 4);
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::Da2DPlayer::at(this as usize).unk_25c(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let colour = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).scale().x() * scale,
        crate::game::layouts::DBaseActor::at(this as usize).scale().y() * scale,
        crate::game::layouts::DBaseActor::at(this as usize).scale().z() * scale,
    ]);
    abi_call6!(
        0x8008_FB60,
        FBase::at(this).params() & 0xF,
        crate::platform::rel(0x8081_3C1Cu32), // "Wm_mr_2dlandsmoke"
        0,
        position.as_ptr() as usize,
        0,
        colour.as_ptr() as usize
    );
}

/// Starts or renews the `Wm_mr_normalspin` effect on the `+0x26C` pane.
///
/// Two `0x800D5790` samples (`0xB` and `0xE`) provide the height offset
/// `(a + b) * 0.0001 + table[state]`; a per-player scale then multiplies the
/// three `+0xDC` lanes. On the first frame the body starts the effect with the
/// string from `0x80813C58` (state `5` picks the second entry); afterwards it
/// asks the pane's `+0xB0` virtual to renew and clears `+0x380` when it reports
/// completion.
///
/// # Original
/// - Ghidra: `FUN_80759860` at `0x80759860` (444 bytes)
/// - Symbol: `da2DPlayer_c::FUN_808C6EE0(int)`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759860_FUN_80759860.c`
///
/// # Arguments
/// * `this` - actor: state `+0x238`, position `+0xAC`, pane `+0x26C`, frame
///   latch `+0x380`, size lanes `+0xDC`.
/// * `first` - `1` starts the effect, `0` renews it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D5790` twice, `0x8008FBF0` once on the first frame (seven
/// arguments) or the pane's `+0xB0` virtual afterwards, and writes `+0x380`.
///
/// # Safety
/// `this` must be a live actor, the model live, and both `0x800D5790` sample
/// buffers writable.
///
/// # Confidence
/// medium - every operand and store is literal; the two animation sample records
/// are only read at `+4`, so their layout is opaque, and the height table's lane
/// meaning is inferred.
pub unsafe fn da2_d_player_fun_808_c6_ee0(this: usize, first: u32) {
    let state = match crate::game::layouts::Da2DPlayer::at(this as usize).unk_238() as i32 {
        3 => 0usize,
        0 => 1,
        _ => 2,
    };
    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;

    // unknown: the 0x800D5790 sample layout; only `+4` of each record is read.
    let mut sample_b = crate::platform::GuestLocal::new( [0u32; 3]);
    let mut sample_e = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call3!(0x800D_5790, model, sample_b.as_mut_ptr() as usize, 0x0B);
    abi_call3!(0x800D_5790, model, sample_e.as_mut_ptr() as usize, 0x0E);

    let middle = (platform::read_f32(sample_b.as_ptr() as usize + 4)
        + platform::read_f32(sample_e.as_ptr() as usize + 4))
        * platform::read_f32(crate::platform::rel(0x807C_EA9C))
        + platform::read_f32(crate::platform::rel(0x807C_EAFC) + state * 4);
    let position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        middle,
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);

    let player = FBase::at(this).params() & 0xF;
    let weight = if player < 2 || player > 3 {
        platform::read_f32(crate::platform::rel(0x807C_EB08) + state * 4)
    } else {
        platform::read_f32(crate::platform::rel(0x807C_EB14) + state * 4)
    };
    let scale = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).scale().x() * weight,
        crate::game::layouts::DBaseActor::at(this as usize).scale().y() * weight,
        crate::game::layouts::DBaseActor::at(this as usize).scale().z() * weight,
    ]);

    if first == 1 {
        let variant = ((crate::game::layouts::Da2DPlayer::at(this as usize).unk_238() as i32) == 5) as usize;
        let effect = platform::read_u32(crate::platform::rel(0x8081_3C58) + variant * 4);
        platform::call7(
            0x8008_FBF0,
            player,
            (this + 0x26C) as u32,
            effect,
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_380(1);
    } else if crate::game::layouts::Da2DPlayer::at(this as usize).unk_380() != 0 {
        let pane = crate::game::layouts::Da2DPlayer::at(this as usize).unk_26c() as usize;
        let function = PlUnk80759860::at(pane).unk_b0() as usize;
        if abi_call4!(
            function,
            this + 0x26C,
            position.as_ptr() as usize,
            0,
            scale.as_ptr() as usize
        ) == 0
        {
            crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_380(0);
        }
    }
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80757d30` at `0x80757D30` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757d30_FUN_80757d30.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - the same two-guard body as `0x80606A10`.
pub unsafe fn destroy_free_if_count_positive_80757d30(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: optionally frees `this` and returns it.
///
/// # Original
/// - Ghidra: `FUN_80757d70` at `0x80757D70` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757d70_FUN_80757d70.c`
///
/// # Arguments
/// * `this` - object to release; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// May free the block.
///
/// # Safety
/// A non-null `this` must be a live allocation of this class.
///
/// # Confidence
/// high - byte-identical to `0x80757D30`.
pub unsafe fn destroy_free_if_count_positive_alt_80757d70(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Destructor wrapper: destroys the `+0x18` member, optionally frees, returns.
///
/// # Original
/// - Ghidra: `FUN_80757db0` at `0x80757DB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757db0_FUN_80757db0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted.
/// * `count` - `> 0` releases the storage.
///
/// # Returns
/// `this`, always.
///
/// # Side effects
/// Calls the `+0x18` destructor and may free.
///
/// # Safety
/// A non-null `this` must hold a live `+0x18` member.
///
/// # Confidence
/// high - the same body as `0x80606A90`.
pub unsafe fn destroy_member_18_then_free_80757db0(this: usize, count: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if count > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Scales the `+0x220..+0x228` size, then pushes position, scale and angles
/// to the `+0x128` render node.
///
/// # Original
/// - Ghidra: `FUN_80758010` at `0x80758010` (316 bytes)
/// - Symbol: `da2DPlayer_c::calcPlayer()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758010_FUN_80758010.c`
///
/// # Arguments
/// * `this` - actor with the `+0x128` node and the `+0x24C`/`+0x25C`/`+0x258`
///   offsets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, calls `0x800D6F40` and then `0x80759860`.
///
/// # Safety
/// The `+0x128` node must be live.
///
/// # Confidence
/// high - the `4.1` and `0.95` scales, the `{2, 3}` type check and the three
/// offset sums are literal.
pub unsafe fn da2_d_player_calc_player(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_EA64));
    let x = scale * crate::game::layouts::Da2DPlayer::at(this as usize).unk_220();
    let y = scale * crate::game::layouts::Da2DPlayer::at(this as usize).unk_224();
    let z = scale * crate::game::layouts::Da2DPlayer::at(this as usize).unk_228();
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(x);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(y);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(z);
    let manager = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize);
    let kind = crate::game::layouts::DPyMdlBase::at(manager.model() as usize).unk_151();
    if kind.wrapping_sub(2) < 2 {
        let shrink = platform::read_f32(crate::platform::rel(0x807C_EA68));
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(x * shrink);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(y * shrink);
        crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(z * shrink);
    }

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    position[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + crate::game::layouts::Da2DPlayer::at(this as usize).unk_25c();
    position[2] = (crate::game::layouts::DBaseActor::at(this as usize).pos().z() - crate::game::layouts::Da2DPlayer::at(this as usize).unk_24c())
        + crate::game::layouts::Da2DPlayer::at(this as usize).unk_258();
    let mut size = crate::platform::GuestLocal::new( [0f32; 3]);
    size[0] = crate::game::layouts::DBaseActor::at(this as usize).scale().x();
    size[1] = crate::game::layouts::DBaseActor::at(this as usize).scale().y();
    size[2] = crate::game::layouts::DBaseActor::at(this as usize).scale().z();
    let angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    abi_call4!(
        0x800D_6F40,
        crate::game::layouts::Da2DPlayer::at(this as usize).unk_128(),
        position.as_ptr() as u32,
        angles.as_ptr() as u32,
        size.as_ptr() as u32
    );
    abi_call2!(crate::platform::rel(0x8075_9860), this, 0);
}

/// `StandbyWait` state of the 2-D player model shown on the map and in menus.
///
/// Clears and re-posts the idle message when `+0x265` is set. Otherwise, unless
/// `+0x267` blocks the update, it reads the player record
/// (`[0x8042_9F50][index*4+4]`, index from `+0x248`) and maps the record's
/// `+0x8C` hit byte, the actor's `+0x266`/`+0x26A` flags and the record's `+0x14`
/// bit set (`8` = one side, `4` = the other) onto the direction word `+0x244`,
/// posting one `0x80832xxx` pane message each time.
///
/// # Original
/// - Ghidra: `FUN_807586d0` at `0x807586D0` (400 bytes)
/// - Symbol: `da2DPlayer_c::executeState_StandbyWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807586d0_FUN_807586d0.c`
///
/// # Arguments
/// * `this` - 2-D player model; flags `+0x265`/`+0x266`/`+0x267`/`+0x26A`, state
///   `+0x248`, direction `+0x244`, pane interface pointer `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0x265`, write `+0x244`, call `0x8075_83D0` and post one pane
/// message through vtable slot `+0x18`.
///
/// # Safety
/// `this` must be live and `[0x8042_9F50]` must hold the four player records.
///
/// # Confidence
/// high - every guard, store and message address is explicit and identical in
/// shape to [`da2_d_player_execute_state_landing_anime_end_wait`]/[`da2_d_player_execute_state_mu_ki_change_anime`], which share the same player lookup
/// and pane vtable.
pub unsafe fn da2_d_player_execute_state_standby_wait(this: usize) {
    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_265() != 0 {
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_265(0);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2340));
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_267() != 0 {
        return;
    }

    let index = crate::game::layouts::Da2DPlayer::at(this as usize).unk_248() as usize;
    let players = platform::read_u32(0x8042_9F50) as usize;
    let player = platform::read_u32(players + index * 4 + crate::game::layouts::PlUnk80429f50::OFFSET_UNK_4) as usize;

    if PlUnk80429f50Item::at(player).unk_8c() != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2400));
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_266() != 0 && index == 0 {
        return;
    }

    if crate::game::layouts::Da2DPlayer::at(this as usize).unk_26a() == 0 && (PlUnk80429f50Item::at(player).unk_1c() & 0x100) != 0 {
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_24C0));
        return;
    }

    let flags = PlUnk80429f50Item::at(player).unk_14();
    if flags & 8 != 0 {
        if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 1 {
            abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
        }
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(1);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2480));
    } else if flags & 4 != 0 {
        if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_244() as i32) != 2 {
            abi_call3!(crate::platform::rel(0x8075_83D0), this, 0, 0x8E);
        }
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_244(2);
        vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2480));
    }
}

/// Binds a screen-space cue record for the audio interface at `+0x168`.
///
/// The two floats placed at `+0x18`/`+0x1C` are the actor position offset by a
/// quarter of the screen extent: X loses `(width / (width/608.0)) * 0.5`, Y loses
/// `edge * 0.5` where `edge` is `0.5480769 * width` when `0x800B54B0(screen)` is
/// zero and the screen height otherwise. With a non-null `table`, slot
/// `(+0x4 & 0xF) (+4 when +0x238 == 3)` selects the cue word `table[slot]` and
/// `0x8019A490(this+0x168, cue, ...)` binds it; the `id` argument is then bound
/// the same way unconditionally.
///
/// # Original
/// - Ghidra: `FUN_807583d0` at `0x8075_83D0` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807583d0_FUN_807583d0.c`
///
/// # Arguments
/// * `this` - actor; X `+0xAC`, Y `+0xB0`, mode `+0x238`, parameter `+0x4`,
///   audio interface `+0x168`.
/// * `table` - eight-word cue table (`0x80832570`/`0x80832598` at the known
///   call sites), or `0` to skip the table bind.
/// * `id` - cue id bound unconditionally (`0x8E`/`0x8F`/`0x90` at the known
///   call sites).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two stack vectors, runs `0x8006A570` twice and `0x8019A490` one or
/// two times against the interface at `+0x168`.
///
/// # Safety
/// `this` must be live, `[0x8042A480]` must resolve twice to the screen record,
/// and `table` must hold at least `slot+1` words when non-null.
///
/// # Confidence
/// medium - every offset, the `rlwinm r31,r0,0,28,31` nibble, the `+4` mode
/// adjustment, the two float conversions from the `+4`/`+6` screen samples and
/// the constants at `0x807CEA98..0x807CEAA0` (`608.0`, `0.5`, `0.5480769`) are
/// literal; the cue-binding role of `0x8019A490` is inferred from its three
/// known callers, which fill the two eight-word tables. The exported `in_f31`
/// and `CONCAT13` blocks are the `psq_st`/`ldexpf` GQR0 save noise, not inputs.
pub unsafe fn start_cue_at_screen_position_807583d0(this: usize, table: usize, id: u32) {
    let screen = ptr_at(ptr_at(0x8042_A480));
    let width = PlUnk8042a480::at(screen as usize).unk_4() as f32;
    let height = PlUnk8042a480::at(screen as usize).unk_6() as f32;

    // observed: the same `+4` sample is divided twice, so the bracket reduces
    // to `608.0` (and to NaN when the sample is zero, as shipped).
    let ratio = width / platform::read_f32(crate::platform::rel(0x807C_EA98)); // 608.0
    let half_width = (width / ratio) * platform::read_f32(crate::platform::rel(0x807C_EA9C)); // 0.5

    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half_width;

    let query = abi_call1!(0x800B_54B0, screen as u32);
    let edge = if (query & 0xFF) != 0 {
        height / (height / height)
    } else {
        let extent = platform::read_f32(crate::platform::rel(0x807C_EAA0)) * width; // 0.5480769 * width
        height / (height / extent)
    };
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y()
        - edge * platform::read_f32(crate::platform::rel(0x807C_EA9C)); // * 0.5

    let position = crate::platform::GuestLocal::new( [x, y]);

    if table != 0 {
        let mut slot = (FBase::at(this).params() & 0xF) as usize;
        if crate::game::layouts::Da2DPlayer::at(this as usize).unk_238() == 3 {
            slot += 4;
        }
        let cue = platform::read_u32(table + slot * 4);
        let mut converted = crate::platform::GuestLocal::new( [0f32; 2]);
        abi_call2!(
            0x8006_A570,
            converted.as_mut_ptr() as u32,
            position.as_ptr() as u32
        );
        abi_call4!(
            0x8019_A490,
            (this + 0x168) as u32,
            cue,
            converted.as_ptr() as u32,
            0
        );
    }

    let mut converted = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(
        0x8006_A570,
        converted.as_mut_ptr() as u32,
        position.as_ptr() as u32
    );
    abi_call4!(
        0x8019_A490,
        (this + 0x168) as u32,
        id,
        converted.as_ptr() as u32,
        0
    );
}

/// Sweeps the cannon's aim angle toward the player, latches the clamped angle
/// and re-seats the barrel rotation.
///
/// The angle step is `+0x3000`, or `-0x3000` when `+0x240 == 1`. The new angle
/// `+0x102` is kept while it stays between `0` and the aim angle produced by
/// `0x801611C0`; otherwise it is clamped to that aim angle and the barrel is
/// updated: for state `2`/`3` the pitch at `+0x250` is set to `3.0`, the aim
/// angle is scaled by `1/256` into the `0x80237BD0`/`0x80237C40` pair and the
/// `8.0`-scaled results are stored at `+0xE8`/`+0xEC`, the `+0x24C` word is
/// selected from the four-entry `0x807CEAB0` table by the nibble at `+4`, and
/// the pane group posts `0x80832380`.
///
/// # Original
/// - Ghidra: `FUN_80758880` at `0x80758880` (464 bytes)
/// - Symbol: `da2DPlayer_c::executeState_MuKiChange()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758880_FUN_80758880.c`
///
/// # Arguments
/// * `this` - `Wm_mr_`-family actor: state `+0x240`, phase `+0x23C`, lane
///   `+0x22C`/`+0x230`, position `+0xAC`/`+0xB0`, angle `+0x102`, pitch
///   `+0x250`, model `+0x128`, pane group `+0x12C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x102`, `+0xE8..+0xF0`, `+0x24C`, `+0x250`, the two flag bytes
/// `+0x262`/`+0x263`, and calls the model's `+0x5C` slot and the pane group's
/// `+0x18` slot.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x128` model and `+0x12C` group.
///
/// # Confidence
/// medium - the angle sweep, both `bc` polarities, the clamp, the four store
/// offsets, the `3.0` (`0x807CEAC4`), `8.0` (`0x807CEAC0`), `1/256`
/// (`0x807CEAC8`), `0.0` (`0x807CEA5C`) and `[100,200,300,400]`
/// (`0x807CEAB0`) words are literal. The single-argument entry assumes
/// the usual scale when the caller does not supply f30.
pub unsafe fn da2_d_player_execute_state_mu_ki_change(this: usize) {
    da2_d_player_execute_state_mu_ki_change_with_f30(this, 8.0);
}

/// Executes the turn with the caller's nonvolatile f30. Only phases 2 and 3
/// load a replacement scale at 0x80758950 and 0x80758968.
///
/// # Safety
/// The actor, model and group must be live as in the single-argument entry.
pub unsafe fn da2_d_player_execute_state_mu_ki_change_with_f30(this: usize, mut scale: f64) {
    // observed: `li 0x3000` / `neg` + `extsh` for the negative arm.
    let step: i32 = if (crate::game::layouts::Da2DPlayer::at(this as usize).unk_240() as i32) == 1 {
        -0x3000
    } else {
        0x3000
    };

    // observed: the `0x807CEA5C` (0.0) third component of the `r1+0xC` scratch
    // vector is dead; only `f1 = dx` and `f2 = dz` reach 0x801611C0.
    let aim = call_f32x2(
        0x8016_11C0,
        crate::game::layouts::Da2DPlayer::at(this as usize).unk_22c() - crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::Da2DPlayer::at(this as usize).unk_230() - crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
    ) as i16 as i32;

    // observed: `lha` + `add` + `sth`, then `extsh` of the sum for the tests.
    let sum = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((sum as u16) as i16);
    let angle = sum as i16 as i32;
    let inside = if step < 0 {
        angle < 0 && angle > aim
    } else {
        angle >= 0 && angle < aim
    };
    if inside {
        return;
    }
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((aim as u16) as i16);

    let state = crate::game::layouts::Da2DPlayer::at(this as usize).unk_23c();
    if state == 2 || state == 3 {
        crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_250(platform::read_f32(crate::platform::rel(0x807C_EAC4))); // 3.0
        scale = platform::read_f32(crate::platform::rel(0x807C_EAC0)) as f64;
    }

    let model = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    let zero = platform::read_f32(crate::platform::rel(0x807C_EA5C));
    vmethod_f32x3_u32(
        model,
        0x5C,
        crate::game::layouts::Da2DPlayer::at(this as usize).unk_250(),
        zero,
        zero,
        state as u32,
    );

    // observed: `psq_l ...,1,3` dequantises the u16 angle (GQR3 = 0x00050005,
    // unsigned 16-bit samples) before the `1/256` scale. observed 0x80758994:
    // the sample is `r28`, the clamped aim, not the swept angle.
    let radians = aim as u16 as f32 *platform::read_f32(crate::platform::rel(0x807C_EAC8));
    // inferred: 0x80237BD0 / 0x80237C40 are the paired sine/cosine helpers.
    let first = f32_of_f32(0x8023_7BD0, radians);
    let second = f32_of_f32(0x8023_7C40, radians);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x((scale * first as f64) as f32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y((scale * second as f64) as f32);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_263(0);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_262(1);
    // observed: `rlwinm r0,r0,2,26,29` = `(word & 0xF) * 4`, then `lfsx`.
    let index = (FBase::at(this).params() & 0xF) as usize;
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_24c(platform::read_f32(crate::platform::rel(0x807C_EAB0) + index * 4));
    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2380));
}

/// Releases the interface sub-object and optionally the storage.
///
/// # Original
/// - Ghidra: `FUN_80757e10` at `0x80757E10` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757e10_FUN_80757e10.c`
///
/// # Arguments
/// * `this` - object with an interface sub-object at `+0x18`, or null.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015_F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B_9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - byte-for-byte the same deleting-destructor template as
/// [`destroy_member_then_free_when_flagged_806357e0`] and [`destroy_member_then_free_when_flagged_80635840`]; the duplicate `bc 12,2` at
/// `0x80757E34` is a dead repeat of the `r3` null test and collapses to the
/// single guard.
pub unsafe fn release_member_18_and_free_80757e10(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Installs the per-character HUD object selected by the low nibble at `+0x4`.
///
/// Looks up the two parallel tables at `0x807CEA70`/`0x807CEA80` with
/// `(word & 0xF) * 4`, resolves the value through the global array at
/// `0x80354E70`, stores it at `+0x238`, allocates a `0xC`-byte object, wraps it
/// through `0x800D6CC0`, configures it with `0x800D6DF0`, and finally calls the
/// object's virtual `+0x5C` with `(1.2, 10.0, 0.0)`.
///
/// # Original
/// - Ghidra: `FUN_80758310` at `0x80758310` (184 bytes)
/// - Symbol: `da2DPlayer_c::loadPlayer()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80758310_FUN_80758310.c`
///
/// # Arguments
/// * `this` - HUD owner; the selector word is at `+0x4`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact; `r3` survives.
///
/// # Side effects
/// Writes `+0x238` and `+0x128`, allocates via `0x802B9210`, and calls the new
/// object's virtual `+0x5C`.
///
/// # Safety
/// The data at `0x80354E70` must be loaded and the constructed object non-null
/// before the virtual call.
///
/// # Confidence
/// high - every table index, the `& 0xff` truncation and the three float
/// arguments (`0x807CEA90` = 1.2, `0x807CEA94` = 10.0, `0x807CEA5C` = 0.0) are
/// read from the words; `0x80354E70` lies outside the REL and stays a literal
/// runtime address.
pub unsafe fn da2_d_player_load_player(this: usize) {
    let mode = FBase::at(this).params();
    let selector = ((mode & 0xF) * 4) as usize;

    let slot = platform::read_u32(crate::platform::rel(0x807C_EA80) + selector) as usize;
    let value = platform::read_u32(0x8035_4E70 + slot * 4);
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_238(value);

    let allocation = abi_call1!(0x802B_9210, 0xCu32);
    let created = if allocation != 0 {
        abi_call2!(
            0x800D_6CC0,
            allocation,
            platform::read_u32(crate::platform::rel(0x807C_EA70) + selector)
        )
    } else {
        0
    };
    crate::game::layouts::Da2DPlayer::at(this as usize).set_unk_128(created);

    abi_call4!(
        0x800D_6DF0,
        created,
        mode & 0xF,
        value & 0xFF,
        2u32
    );

    // observed: the virtual slot lives in the vtable of the word at
    // `*(this + 0x128) + 4`, and the receiver is that same object.
    let inner = crate::game::layouts::DPyMdlMng::at(crate::game::layouts::Da2DPlayer::at(this as usize).unk_128() as usize).model() as usize;
    let vtable = platform::read_u32(inner) as usize;
    let method = ActUnk80758310VtableView::at(vtable).unk_5c() as usize;
    call_f32x3_u32x2(
        method,
        platform::read_f32(crate::platform::rel(0x807C_EA90)),
        platform::read_f32(crate::platform::rel(0x807C_EA94)),
        platform::read_f32(crate::platform::rel(0x807C_EA5C)),
        inner as u32,
        0u32,
    );
}

/// Allocates `0x384` bytes and runs the constructor at `0x80757AB0`.
///
/// # Original
/// - Ghidra: `FUN_80757a80` at `0x80757A80` (48 bytes)
/// - Symbol: `da2DPlayer_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80757a80_FUN_80757a80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x384)` and, when the result is non-null, calls
/// `0x80757AB0` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80757AB0` must accept the
/// `0x384`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn da2_d_player_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x384) as usize;
    if object == 0 {

        return 0;

    }

    abi_call1!(crate::platform::rel(0x8075_7AB0), object) as usize
}

/// Clears `+0x380` and dispatches slot `+0x18` of the `+0x26C` interface.
///
/// # Original
/// - Ghidra: `FUN_80759a20` at `0x80759A20` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759a20_FUN_80759a20.c`
///
/// # Arguments
/// * `this` - object with the latch at `+0x380` and interface at `+0x26C`.
///
/// # Returns
/// The slot's return value, or `this` on the early return.
///
/// # Side effects
/// When `+0x380` is non-zero: writes `0` and dispatches slot `+0x18`.
///
/// # Safety
/// The `+0x26C` vtable must be live when the latch is set.
///
/// # Confidence
/// high - `lwz`/`cmpi`/`bclr 12,2`, the zero store and the `lwzu`/`bctr` are
/// literal.
pub unsafe fn clear_latch_dispatch_slot18_80759a20(this: usize) -> u32 {
    if Da2DPlayer::at(this).unk_380() == 0 {
        return this as u32;
    }
    Da2DPlayer::at(this).set_unk_380(0);
    vmethod0(this + 0x26C, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80759c00` at `0x80759C00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c00_FUN_80759c00.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_80759c00(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80759c30` at `0x80759C30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80759c30_FUN_80759c30.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_80759c30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}

/// Registers the eleven `da2DPlayer_c` state descriptors.
///
/// Before the descriptors the function initialises a shared data block at
/// `0x80813BC0` from REL constants `0x807CEA10..0x807CEA4C`, guarded by the
/// byte at `0x808325B9`. Each descriptor uses vtable `0x80814260`, nine
/// parameter words from a 0x24-byte block, callback [`destroy_state_object_8075a5a0`], and a node
/// at `descriptor-0x10`.
///
/// # Original
/// `FUN_80759C60`, `0x80759C60`, 2,364 bytes,
/// `work/ghidra/rel-d_basesNP/export/80759c60_FUN_80759c60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the shared block at `0x80813BC0..0x80813C0A`, eleven descriptors and
/// eleven registry nodes, and the guard byte `0x808325B9`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all eleven state strings and descriptor fields are explicit. Ghidra
/// prints `unaff_GQR0`/`ldexpf` lines at the entry and exit because it misreads
/// the paired-single `psq_st` save/restore of `f30`/`f31`; those are compiler
/// save/restore only (`// observed:` 0x8075A578/0x8075A580 are inside the save
/// area) and have no Rust-visible effect.
pub unsafe fn register_eleven_state_descs_80759c60() {
    if platform::read_u8(crate::platform::rel(0x8083_25B9)) == 0 {
        // observed: fifteen words, with 0x80813BDC deliberately skipped.
        platform::write_u32(crate::platform::rel(0x8081_3BC0), platform::read_u32(crate::platform::rel(0x807C_EA10)));
        platform::write_u32(crate::platform::rel(0x8081_3BC4), platform::read_u32(crate::platform::rel(0x807C_EA14)));
        platform::write_u32(crate::platform::rel(0x8081_3BC8), platform::read_u32(crate::platform::rel(0x807C_EA18)));
        platform::write_u32(crate::platform::rel(0x8081_3BCC), platform::read_u32(crate::platform::rel(0x807C_EA1C)));
        platform::write_u32(crate::platform::rel(0x8081_3BD0), platform::read_u32(crate::platform::rel(0x807C_EA20)));
        platform::write_u32(crate::platform::rel(0x8081_3BD4), platform::read_u32(crate::platform::rel(0x807C_EA24)));
        platform::write_u32(crate::platform::rel(0x8081_3BD8), platform::read_u32(crate::platform::rel(0x807C_EA28)));
        platform::write_u32(crate::platform::rel(0x8081_3BE0), platform::read_u32(crate::platform::rel(0x807C_EA2C)));
        platform::write_u32(crate::platform::rel(0x8081_3BE4), platform::read_u32(crate::platform::rel(0x807C_EA30)));
        platform::write_u32(crate::platform::rel(0x8081_3BE8), platform::read_u32(crate::platform::rel(0x807C_EA34)));
        platform::write_u32(crate::platform::rel(0x8081_3BEC), platform::read_u32(crate::platform::rel(0x807C_EA38)));
        platform::write_u32(crate::platform::rel(0x8081_3BF0), platform::read_u32(crate::platform::rel(0x807C_EA3C)));
        platform::write_u32(crate::platform::rel(0x8081_3BF4), platform::read_u32(crate::platform::rel(0x807C_EA40)));
        platform::write_u32(crate::platform::rel(0x8081_3BF8), platform::read_u32(crate::platform::rel(0x807C_EA44)));
        platform::write_u32(crate::platform::rel(0x8081_3BFC), platform::read_u32(crate::platform::rel(0x807C_EA48)));
        // observed: four bytes copied from the literal at 0x807CEA4C.
        platform::write_u32(crate::platform::rel(0x8081_3C00), platform::read_u32(crate::platform::rel(0x807C_EA4C)));
        platform::write_u16(crate::platform::rel(0x8081_3C04), 0x3000);
        platform::write_u16(crate::platform::rel(0x8081_3C06), 0x7FFF);
        platform::write_u16(crate::platform::rel(0x8081_3C08), 1000);
        platform::write_u16(crate::platform::rel(0x8081_3C0A), 0x2000);
        platform::write_u8(crate::platform::rel(0x8083_25B9), 1);
    }

    register_state_desc(
        crate::platform::rel(0x8083_22C0),
        crate::platform::rel(0x8081_40D4),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F48),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_22B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2300),
        crate::platform::rel(0x8081_40F8),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F6C),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_22F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2340),
        crate::platform::rel(0x8081_411C),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3F90),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2330),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2380),
        crate::platform::rel(0x8081_4140),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FB4),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2370),
    );
    register_state_desc(
        crate::platform::rel(0x8083_23C0),
        crate::platform::rel(0x8081_4168),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FD8),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_23B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2400),
        crate::platform::rel(0x8081_418C),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_3FFC),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_23F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2440),
        crate::platform::rel(0x8081_41AC),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4020),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2430),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2480),
        crate::platform::rel(0x8081_41D8),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4044),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2470),
    );
    register_state_desc(
        crate::platform::rel(0x8083_24C0),
        crate::platform::rel(0x8081_4200),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_4068),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_24B0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2500),
        crate::platform::rel(0x8081_4220),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_408C),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_24F0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2540),
        crate::platform::rel(0x8081_4240),
        crate::platform::rel(0x8081_4260),
        crate::platform::rel(0x8081_40B0),
        crate::platform::rel(0x8075_A5A0),
        crate::platform::rel(0x8083_2530),
    );
}

/// Destroys a registered `da2DPlayer_c` state object.
///
/// # Original
/// `FUN_8075A5A0`, `0x8075A5A0`, 88 bytes,
/// `work/ghidra/rel-d-basesNP/export/8075a5a0_FUN_8075a5a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - standard registered destructor shape.
pub unsafe fn destroy_state_object_8075a5a0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// State `InitialSetup`, entry: does nothing.
///
/// # Original
/// - Address: `0x80758680` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da2_d_player_initialize_state_initial_setup(_this: usize) {
}

/// State `InitialSetup`, every frame: clears the byte `+0x269` and switches the
/// state manager at `+0x12C` to the state at `0x80832300`.
///
/// # Original
/// - Address: `0x80758690` (`d_basesNP`), 32 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da2_d_player_execute_state_initial_setup(this: usize) {
    crate::platform::write_u8(this + 0x269, 0);
    vmethod1(this + 0x12C, 0x18, crate::platform::rel(0x8083_2300));
}

/// State `InitialSetup`, leave: tail call of `0x80758580`.
///
/// # Original
/// - Address: `0x807586B0` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da2_d_player_finalize_state_initial_setup(this: usize) {
    reset_2d_player_model_80758580(this);
}

/// Restarts the model: calls slot `+0x5C` of the object at `[+0x128]+4`, loads
/// the three floats from `+0x24C`, reads the value for the kind in `+0x04` from
/// the table at `0x80354E70` into `+0x238` and passes it to slot `+0x30`. For
/// kinds flagged in the table at `0x80354E80` it also calls slots `+0x40` and
/// `+0x48`.
///
/// # Original
/// - Address: `0x80758580` (`d_basesNP`), 244 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// medium - calls, constants and offsets are literal; what the slots do is inferred. Not proven by a run.
pub unsafe fn reset_2d_player_model_80758580(this: usize) {
    let one = crate::platform::read_f32(crate::platform::rel(0x807C_EA58));
    let second = crate::platform::read_f32(crate::platform::rel(0x807C_EA90));
    let third = crate::platform::read_f32(crate::platform::rel(0x807C_EA94));
    let start = crate::platform::read_f32(crate::platform::rel(0x807C_EA5C));
    let holder = crate::platform::read_u32(this + 0x128) as usize;
    crate::platform::write_f32(this + 0x220, one);
    crate::platform::write_f32(this + 0x224, one);
    crate::platform::write_f32(this + 0x228, one);
    let object = crate::platform::read_u32(holder + 4) as usize;
    let method = crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x5C) as usize;
    crate::game::bases::call_f32x3_u32x2(method, second, third, start, object as u32, 0);

    let zero = crate::platform::read_f32(crate::platform::rel(0x807C_EA5C));
    let kind = (crate::platform::read_u32(this + 0x4) as usize & 0xF) * 4;
    crate::platform::write_f32(this + 0x24C, zero);
    let holder = crate::platform::read_u32(this + 0x128) as usize;
    crate::platform::write_f32(this + 0x258, zero);
    crate::platform::write_f32(this + 0x25C, zero);
    let value = crate::platform::read_u32(0x8035_4E70 + kind);
    crate::platform::write_u32(this + 0x238, value);
    let object = crate::platform::read_u32(holder + 4) as usize;
    crate::platform::call2(crate::platform::read_u32(crate::platform::read_u32(object) as usize + 0x30) as usize, object as u32, value);

    if crate::platform::read_u32(0x8035_4E80 + kind) & 1 != 0 {
        for slot in [0x40, 0x48] {
            let object = crate::platform::read_u32(crate::platform::read_u32(this + 0x128) as usize + 4) as usize;
            crate::platform::call1(crate::platform::read_u32(crate::platform::read_u32(object) as usize + slot) as usize, object as u32);
        }
    }
}
