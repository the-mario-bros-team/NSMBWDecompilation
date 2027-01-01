//! `daEnItem_c`: 86 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a83de0Holder, ActUnk80a85d60Hook, ActUnk80a85d60Object, ActUnk80a85d60ObjectVtable, ActUnk80a86470Holder, FBase};
use crate::game::layouts::{ActUnk80a86470};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DBaseActor, DEn, DaEnItem};
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DAcPy, DBg, DBgParameter, DaEnItemCurrent, DaEnItemOwner, DaEnItemParent, DaPlBase};

/// Sound ids.
const SE_ITEM_BURST: u32 = 0x259;
const SE_ITEM_POP: u32 = 0x25B;

// Callees and data used by the item, by their symbol names.
/// mEf::createEffect(name, flags, pos, rot, scale).
const CREATE_EFFECT: usize = FN_8016C890;
/// dAudio::cvtSndObjctPos(const mVec3_c&).
const CVT_SND_POS: usize = FN_8006A4B0;
/// SndObjctCmnMap::startSound.
const START_SOUND: usize = FN_80198C30;
/// SndObjctCmnMap::holdSound.
const HOLD_SOUND: usize = FN_80199390;
/// the `SndObjctCmnMap` instance.
const SOUND_MAP: usize = DAT_80429D60;
/// fManager_c::searchBaseByID(fBaseID_e).
const SEARCH_BASE_BY_ID: usize = FN_80162D00;
/// fBase_c::deleteRequest().
const DELETE_REQUEST: usize = FN_80162510;
/// daPyMng_c::getPlayer(int).
const GET_PLAYER: usize = FN_8005F900;
/// dActor_c::deleteActor(u8).
const DELETE_ACTOR: usize = FN_80064D10;
/// dCc_c::release().
const CC_RELEASE: usize = FN_8008C380;
/// collision probe (layer, x, y).
const PROBE_ITEM_HIT: usize = FN_80070B10;
/// dAcPy_c::cancelCarry(dActor_c*).
const CANCEL_CARRY: usize = FN_8012E510;
/// dEn_c::EnWaterFlagCheck(const mVec3_c&).
const WATER_FLAG_CHECK: usize = FN_80097700;
/// dEn_c::EnBgCheck().
const EN_BG_CHECK: usize = FN_80096E60;
/// dActor_c::HasamareBgCheck().
const HASAMARE_BG_CHECK: usize = FN_80065110;
/// EffectManager_c::SetQuickSandEffect(mVec3_c*).
const QUICKSAND_EFFECT: usize = FN_800943F0;
/// water motion helper.
const WATER_MOVE: usize = FN_80097170;
/// "Wm_ob_itemget".
const FX_ITEM_GET: usize = DAT_80B4E3A8;
/// "Wm_en_burst_s".
const FX_BURST: usize = DAT_80B4E3B8;
/// "Wm_ob_itemappear_ss".
const FX_APPEAR_SS: usize = DAT_80B4E3C8;
/// "Wm_ob_itemappear".
const FX_APPEAR: usize = DAT_80B4E3DC;
/// landing smoke names, by surface.
const FX_LAND_SMOKE_TABLE: usize = DAT_80B4E434;
/// "Wm_ob_startail".
const FX_STAR_TAIL: usize = DAT_80B4E440;
/// "Wm_ob_itempropeller".
const FX_PROPELLER: usize = DAT_80B4E450;
/// "Wm_ob_redcioinitem02".
const FX_RED_COIN_ITEM: usize = DAT_80B4E464;
/// "Wm_ob_itemfall".
const FX_ITEM_FALL: usize = DAT_80B4E47C;
/// animation names: out, out2, out3, wait, wait2.
const CLIP_NAME_TABLE: usize = DAT_80B4E4B0;


/// Spawns the `Wm_ob_itemget` sparkle at the actor position plus its offsets.
///
/// # Original
/// - Ghidra: `FUN_80a855a0` at `0x80A855A0` (104 bytes)
/// - Symbol: `daEnItem_c::playGetItemEffect()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a855a0_FUN_80a855a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` instance that was just collected.
///
/// # Side effects
/// Spawns one named effect; no actor field is written.
///
/// # Safety
/// The actor position and the three offset words must be readable.
///
/// # Confidence
/// high - the three additions, the name and the five call arguments are
/// explicit.
pub unsafe fn play_get_item_effect(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x());
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + DBaseActor::at(actor).center_offset().y());
    write_f32(base + 8, DBaseActor::at(actor).pos().z() + DBaseActor::at(actor).center_offset().z());
    call5(CREATE_EFFECT, crate::platform::rel(FX_ITEM_GET) as u32, 0, base as u32, 0, 0);
}

/// Spawns the burst effect and sound `0x259`, then requests the actor's deletion.
///
/// # Original
/// - Ghidra: `FUN_80a85a20` at `0x80A85A20` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85a20_FUN_80a85a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was collected.
///
/// # Side effects
/// Spawns `Wm_en_burst_s`, requests sound `0x259` and calls `fBase_c::deleteRequest`
/// `0x80162510`.
///
/// # Safety
/// The actor position, the sound map at `0x80429D60` and the actor's
/// child list must be valid.
///
/// # Confidence
/// high - the position, the two ids and the retire call are explicit.
pub unsafe fn spawn_item_burst_80a85a20(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(actor).pos().x().to_bits());
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E58C)));
    platform::write_u32(base + 8, platform::read_u32(crate::platform::rel(DAT_80B2E620)));
    call5(CREATE_EFFECT, crate::platform::rel(FX_BURST) as u32, 0, base as u32, 0, 0);

    let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        CVT_SND_POS,
        out.as_mut_ptr() as usize as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    call4(
        START_SOUND,
        platform::read_u32(SOUND_MAP),
        SE_ITEM_BURST,
        out.as_ptr() as usize as u32,
        0,
    );
    call1(DELETE_REQUEST, actor as u32);
}

/// Full collection: frees every rider, spawns the burst and retires the item.
///
/// The body first asks `0x80070B10` whether the collecting player is in the
/// carry state; when it is, the item releases up to four riders whose
/// `+0x2A78` handle resolves back to this actor.
///
/// # Original
/// - Ghidra: `FUN_80a85ad0` at `0x80A85AD0` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85ad0_FUN_80a85ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was collected.
///
/// # Side effects
/// Calls the embedded owner at `+0x148`, sets `+0x390 = 1`, detaches up to four
/// riders, spawns `Wm_en_burst_s`, requests sound `0x259` and retires the item
/// with mode `1`.
///
/// # Safety
/// The actor, its `+0x148` owner and every object returned by `0x8005F900`
/// must be valid.
///
/// # Confidence
/// high - the guard, the four-slot loop and the two ids are explicit.
pub unsafe fn destroy_item_on_probe_80a85ad0(actor: usize) {
    // observed: the original builds this triple before the guard and never
    // reads it; it is kept so the stack traffic matches the export.
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    write_f32(base, DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x());
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + DBaseActor::at(actor).center_offset().y());
    write_f32(base + 8, DBaseActor::at(actor).pos().z() + DBaseActor::at(actor).center_offset().z());

    // observed: f1/f2 are the x and y just stored to the triple.
    let probe = crate::platform::guest_fn!(PROBE_ITEM_HIT, fn(u32, f32, f32) -> u32);
    if probe(DActor::at(actor).layer() as u32, read_f32(base), read_f32(base + 4)) != 0 {
        call1(CC_RELEASE, (actor + DActor::OFFSET_CC) as u32);
        DActor::at(actor).set_unk_390(true);

        let mut index = 0u32;
        while index < 4 {
            let player = call1(GET_PLAYER, index) as usize;
            if player != 0 {
                let handle = DAcPy::at(player).unk_2a78();
                if call1(SEARCH_BASE_BY_ID, handle) as usize == actor {
                    call2(CANCEL_CARRY, player as u32, actor as u32);
                }
            }
            index += 1;
        }

        let mut burst = crate::platform::GuestLocal::new( [0u32; 3]);
        let burst_base = burst.as_mut_ptr() as usize;
        write_f32(burst_base, DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x());
        write_f32(
            burst_base + 4,
            DBaseActor::at(actor).pos().y() + DBaseActor::at(actor).center_offset().y(),
        );
        write_f32(
            burst_base + 8,
            DBaseActor::at(actor).pos().z() + DBaseActor::at(actor).center_offset().z(),
        );
        call5(CREATE_EFFECT, crate::platform::rel(FX_BURST) as u32, 0, burst_base as u32, 0, 0);

        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            CVT_SND_POS,
            out.as_mut_ptr() as usize as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            START_SOUND,
            platform::read_u32(SOUND_MAP),
            SE_ITEM_BURST,
            out.as_ptr() as usize as u32,
            0,
        );
        call2(DELETE_ACTOR, actor as u32, 1);
    }
}

/// Follows the parent lift down: subtracts the parent's `+0x83C` from y.
///
/// Both the live y `+0xB0` and the spawn y `+0xD50` are moved so the item
/// keeps its height offset on a moving lift.
///
/// # Original
/// - Ghidra: `FUN_80a85c70` at `0x80A85C70` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85c70_FUN_80a85c70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item riding the lift.
///
/// # Side effects
/// Writes `+0xB0` and `+0xD50`.
///
/// # Safety
/// `+0xBD0` must resolve to a live parent.
///
/// # Confidence
/// high - the handle resolution and both stores are explicit.
pub unsafe fn shift_item_by_parent_y_80a85c70(actor: usize) {
    let parent = call1(SEARCH_BASE_BY_ID, DaEnItem::at(actor).unk_bd0()) as usize;
    if parent != 0 {
        // 0x80A85C9C: `fneg` then `fadds`; the negation is kept opaque so a
        // NaN lift keeps its flipped sign as on Broadway.
        let neg_lift = core::hint::black_box(-DaEnItemParent::at(parent).unk_83c());
        DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y() + neg_lift);
        DaEnItem::at(actor).set_spawn_y(DaEnItem::at(actor).spawn_y() + neg_lift);
    }
}

/// Follows the parent lift sideways: adds the parent's `+0x838` to x.
///
/// # Original
/// - Ghidra: `FUN_80a85cd0` at `0x80A85CD0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85cd0_FUN_80a85cd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item riding the lift.
///
/// # Side effects
/// Writes `+0xAC`.
///
/// # Safety
/// `+0xBD0` must resolve to a live parent.
///
/// # Confidence
/// high - the handle resolution and the addition are explicit.
pub unsafe fn shift_item_by_parent_x_80a85cd0(actor: usize) {
    let parent = call1(SEARCH_BASE_BY_ID, DaEnItem::at(actor).unk_bd0()) as usize;
    if parent != 0 {
        DBaseActor::at(actor).pos().set_x(DBaseActor::at(actor).pos().x() + DaEnItemParent::at(parent).unk_838());
    }
}

/// Chooses the y used when the item leaves the play field.
///
/// Three cases: a carried item (`+0x38F == 1`) uses `-2600.0`, an item of type
/// `0xB` uses `4000.0`, everything else uses `600.0`.
///
/// # Original
/// - Ghidra: `FUN_80a85d20` at `0x80A85D20` (56 bytes)
/// - Symbol: `daEnItem_c::calcZPos()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85d20_FUN_80a85d20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being moved.
///
/// # Returns
/// The y value as `f32`; Ghidra prints a `double` only because it promoted the
/// loaded float.
///
/// # Side effects
/// None; both tests are reads.
///
/// # Safety
/// `actor` must be readable at `+0x38F` and `+0xDCA`.
///
/// # Confidence
/// high - the two guards and the three constants are explicit.
pub unsafe fn calc_z_pos(actor: usize) -> f32 {
    if DActor::at(actor).layer() == 1 {
        return read_f32(crate::platform::rel(DAT_80B2E580));
    }
    if DaEnItem::at(actor).item_type() == 0xB {
        return read_f32(crate::platform::rel(DAT_80B2E5C8));
    }
    read_f32(crate::platform::rel(DAT_80B2E5B8))
}

/// Sets the release speed and switches to the landing or idle state.
///
/// The state record is `0x80B737F8` for item type `2`, `0x80B73778` for every
/// other type, and `0x80B737B8` when `0x80A89430` reports a high item type.
///
/// # Original
/// - Ghidra: `FUN_80a85d60` at `0x80A85D60` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85d60_FUN_80a85d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - falling item.
///
/// # Side effects
/// Writes `+0x114 = -0.1875` and changes state through vtable slot `+0xD4`.
///
/// # Safety
/// The class vtable at `+0x60` must be valid and the target state record live.
///
/// # Confidence
/// high - the guard, the three record addresses and the store are explicit.
pub unsafe fn set_item_gravity_state_80a85d60(actor: usize) {
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    if call1(crate::platform::rel(0x80A8_9430), actor as u32) == 0 {
        let state = if DaEnItem::at(actor).item_type() == 2 {
            crate::platform::rel(0x80B7_37F8)
        } else {
            crate::platform::rel(0x80B7_3778)
        };
        switch_state(actor, state);
    } else {
        switch_state(actor, crate::platform::rel(0x80B7_37B8));
    }
}

/// Resets every motion field and switches to the same landing/idle state.
///
/// This is the "item appears and drops" reset: speeds are cleared, the depth
/// (`pos.z`) comes from [`calc_z_pos`] (`calcZPos`), and the state change is the
/// one made by [`set_item_gravity_state_80a85d60`].
///
/// # Original
/// - Ghidra: `FUN_80a85e10` at `0x80A85E10` (216 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85e10_FUN_80a85e10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Writes `+0xF4`, `+0xF8`, `+0xFC`, `+0x114`, `+0xEC`, `+0xB4` and changes
/// state through vtable slot `+0xD4`.
///
/// # Safety
/// The class vtable at `+0x60` must be valid.
///
/// # Confidence
/// high - five constant stores, the height call and the state change are
/// explicit.
pub unsafe fn reset_item_motion_80a85e10(actor: usize) {
    DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));

    if call1(crate::platform::rel(0x80A8_9430), actor as u32) == 0 {
        let state = if DaEnItem::at(actor).item_type() == 2 {
            crate::platform::rel(0x80B7_37F8)
        } else {
            crate::platform::rel(0x80B7_3778)
        };
        switch_state(actor, state);
    } else {
        switch_state(actor, crate::platform::rel(0x80B7_37B8));
    }
}

/// Runs the `Wm_ob_itemappear` phase machine.
///
/// `+0xD78` counts the phase: `0` starts the appear effect, `1` waits for the
/// effect hook `+0xABC` slot `+0xB0`, `2` stops. The effect position is the
/// actor position raised by `8.0` (or `4.0` for item type `0xD`) and the
/// request is delayed by the byte counter at `+0xE02`.
///
/// # Original
/// - Ghidra: `FUN_80a85f10` at `0x80A85F10` (340 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85f10_FUN_80a85f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that is appearing.
///
/// # Side effects
/// Decrements `+0xE02`, writes `+0xD78` and starts one effect through the
/// `+0xABC` hook.
///
/// # Safety
/// The hook at `+0xABC` must be a live object with slots `+0xA0`/`+0xB0`.
///
/// # Confidence
/// high - the countdown, both phases and the six-argument effect call are
/// explicit.
pub unsafe fn run_item_appear_phase_80a85f10(actor: usize) {
    if DaEnItem::at(actor).appear_phase() == 2 {
        return;
    }

    let mut delay = DaEnItem::at(actor).appear_delay();
    if delay != 0 {
        delay -= 1;
        DaEnItem::at(actor).set_appear_delay(delay);
    }
    if delay != 0 {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(actor).pos().x().to_bits());
    let height = if DaEnItem::at(actor).item_type() == 0xD {
        read_f32(crate::platform::rel(DAT_80B2E5C0))
    } else {
        read_f32(crate::platform::rel(DAT_80B2E58C))
    };
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + height);
    platform::write_u32(base + 8, DBaseActor::at(actor).pos().z().to_bits());

    let phase = DaEnItem::at(actor).appear_phase();
    if phase == 0 {
        DaEnItem::at(actor).set_appear_phase(1);
        let hook = DaEnItem::at(actor).unk_abc() as usize;
        let name = if DaEnItem::at(actor).item_type() == 0xD {
            crate::platform::rel(FX_APPEAR_SS)
        } else {
            crate::platform::rel(FX_APPEAR)
        };
        call6(
            ActUnk80a85d60Hook::at(hook).unk_a0() as usize,
            (actor + DaEnItem::OFFSET_UNK_ABC) as u32,
            name as u32,
            0,
            base as u32,
            0,
            (actor + DBaseActor::OFFSET_SCALE) as u32,
        );
    } else if phase == 1 {
        let hook = DaEnItem::at(actor).unk_abc() as usize;
        let finished = call4(
            ActUnk80a85d60Hook::at(hook).unk_b0() as usize,
            (actor + DaEnItem::OFFSET_UNK_ABC) as u32,
            base as u32,
            0,
            (actor + DBaseActor::OFFSET_SCALE) as u32,
        );
        if finished == 0 {
            DaEnItem::at(actor).set_appear_phase(2);
        }
    }
}

/// Spawns the landing smoke that matches the surface and the collecting player.
///
/// The effect is chosen from the three-name table at [`DAT_80B4E434`]:
/// `0` = `Wm_ob_itemlandsmoke`, `1` = `Wm_ob_itemsndlandsmk` (surfaces `3`,
/// `0xC`, `0xF`), `2` = `Wm_ob_itemsealandsmk` (player in water).
///
/// # Original
/// - Ghidra: `FUN_80a86070` at `0x80A86070` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86070_FUN_80a86070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that landed.
///
/// # Side effects
/// Spawns one of three named effects `80.0` above the actor.
///
/// # Safety
/// The actor position and the collision block at `+0x1EC` must be valid.
///
/// # Confidence
/// high - the surface list, the player query and the three-entry table are
/// explicit; the table contents come from the REL relocations.
pub unsafe fn spawn_item_landing_smoke_80a86070(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(actor).pos().x().to_bits());
    platform::write_u32(base + 4, DBaseActor::at(actor).pos().y().to_bits());
    write_f32(base + 8, DBaseActor::at(actor).pos().z() + read_f32(crate::platform::rel(DAT_80B2E628)));

    let mut kind = 0usize;
    let surface = call1(FN_80070720, (actor + DActor::OFFSET_BC) as u32) as u16;
    if surface == 3 || surface == 0xC || surface == 0xF {
        kind = 1;
    }
    // observed: f1 = x + centre x, f2 = y + centre y (also stored at r1+8/+0xC).
    let probe = crate::platform::guest_fn!(FN_80075270, fn(u32, u32, f32, f32) -> u32);
    let in_water = probe(
        DActor::at(actor).layer() as u32,
        0,
        DBaseActor::at(actor).pos().x() + DBaseActor::at(actor).center_offset().x(),
        DBaseActor::at(actor).pos().y() + DBaseActor::at(actor).center_offset().y(),
    );
    // observed: 0x80075270 saves this function's `r30`/`r31` (the actor and
    // `kind`) at its `r1+0x38`/`+0x3C`, this frame's `r1-0x48`. They stay there
    // as stack leftovers that `mEf::createEffect` builds its effect over.
    let spill = crate::platform::GuestLocal::at_frame(0xFFFF_FFB8, [actor as u32, kind as u32]);
    let _ = spill.as_ptr();
    if in_water != 0 {
        kind = 2;
    }
    call5(
        CREATE_EFFECT,
        crate::game::layouts::FxLandSmokeTableRecord::at(crate::platform::rel(FX_LAND_SMOKE_TABLE)).entry(kind),
        0,
        base as u32,
        0,
        0,
    );
}

/// Splashes when the item lands in water.
///
/// The body reads the world x/z of the actor with `0x8006CED0`, probes the
/// surface twice (`0x80070BA0`/`0x80070BF0`) with the player id byte `+0x38F`,
/// and requests the quicksand effect (`0x800943F0`) when the surface is `3` and the probe
/// reports bit `0x8000`.
///
/// # Original
/// - Ghidra: `FUN_80a86160` at `0x80A86160` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86160_FUN_80a86160.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that reached the water.
///
/// # Side effects
/// May request one quicksand effect; no actor field is written.
///
/// # Safety
/// The actor and the stage collision data must be valid.
///
/// # Confidence
/// high - both probes, the two masks and the effect call are explicit.
pub unsafe fn spawn_item_quicksand_splash_80a86160(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [0u32; 2]);
    let base = point.as_mut_ptr() as usize;
    call2(FN_8006CED0, base as u32, actor as u32);

    let direction = DActor::at(actor).layer() as u32;
    let x = read_f32(base);
    let z = read_f32(base + 4);
    let kind = call3_f64_f64(FN_80070BA0, x as f64, z as f64, direction);
    let surface = call3_f64_f64(FN_80070BF0, x as f64, z as f64, direction);
    if ((surface >> 0x10) & 0xFF) == 3 && (kind & 0x8000) != 0 {
        call1(QUICKSAND_EFFECT, base as u32);
    }
}

/// Spawns the `Wm_ob_startail` trail while item type `2` is active.
///
/// The body asks the model root `+0x394` for its current object (slot `+0x28`),
/// compares that object against `0x803580C4` with slot `+0x14`, and starts the
/// trail through the `+0x86C` effect hook when the comparison returns zero.
///
/// # Original
/// - Ghidra: `FUN_80a861e0` at `0x80A861E0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a861e0_FUN_80a861e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item of type `2` (star).
///
/// # Side effects
/// May start one effect through the `+0x86C` hook.
///
/// # Safety
/// The vtable at `+0x394` and the hook at `+0x86C` must be live.
///
/// # Confidence
/// medium - the two vtable receivers are inferred from the register setup
/// because Ghidra prints the first call without arguments.
pub unsafe fn spawn_item_star_trail_80a861e0(actor: usize) {
    if DaEnItem::at(actor).item_type() != 2 {
        return;
    }

    let root = (actor + DActorMultiState::OFFSET_STATE_MGR) as u32;
    let vtable = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let object = call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_GET_FIELD_1C) as usize, root) as usize;
    let object_vtable = ActUnk80a85d60Object::at(object).unk_0() as usize;
    let result = call2(
        ActUnk80a85d60ObjectVtable::at(object_vtable).unk_14() as usize,
        object as u32,
        0x8035_80C4,
    );
    // observed: Ghidra prints `-1 < (int)(-u | u)`, the `u == 0` test.
    if result == 0 {
        let hook = DaEnItem::at(actor).unk_86c() as usize;
        call6(
            ActUnk80a85d60Hook::at(hook).unk_a0() as usize,
            (actor + DaEnItem::OFFSET_UNK_86C) as u32,
            crate::platform::rel(FX_STAR_TAIL) as u32,
            0,
            (actor + 0xC0C) as u32,
            0,
            0,
        );
    }
}

/// Spawns the `Wm_ob_itempropeller` effect for item type `0xB`.
///
/// The structure is the same as [`spawn_item_star_trail_80a861e0`] with one more guard: the
/// wobble byte `+0xE00` must be zero.
///
/// # Original
/// - Ghidra: `FUN_80a86280` at `0x80A86280` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86280_FUN_80a86280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - propeller item.
///
/// # Side effects
/// May start one effect through the `+0x86C` hook.
///
/// # Safety
/// The vtable at `+0x394` and the hook at `+0x86C` must be live.
///
/// # Confidence
/// medium - the two vtable receivers are inferred from the register setup.
pub unsafe fn spawn_item_propeller_effect_80a86280(actor: usize) {
    if DaEnItem::at(actor).item_type() != 0xB || DaEnItem::at(actor).flash_visible() != 0 {
        return;
    }

    let root = (actor + DActorMultiState::OFFSET_STATE_MGR) as u32;
    let vtable = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let object = call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_GET_FIELD_1C) as usize, root) as usize;
    let object_vtable = ActUnk80a85d60Object::at(object).unk_0() as usize;
    let result = call2(
        ActUnk80a85d60ObjectVtable::at(object_vtable).unk_14() as usize,
        object as u32,
        0x8035_80C4,
    );
    // observed: Ghidra prints `-1 < (int)(-u | u)`, the `u == 0` test.
    if result == 0 {
        let hook = DaEnItem::at(actor).unk_86c() as usize;
        call6(
            ActUnk80a85d60Hook::at(hook).unk_a0() as usize,
            (actor + DaEnItem::OFFSET_UNK_86C) as u32,
            crate::platform::rel(FX_PROPELLER) as u32,
            0,
            (actor + 0xC18) as u32,
            0,
            0,
        );
    }
}

/// Spawns the falling-item effect: red-coin variant or plain fall.
///
/// `+0xDB0` selects `Wm_ob_redcioinitem02` (`0x80B4E464`) when non-zero and
/// `Wm_ob_itemfall` (`0x80B4E47C`) otherwise. The effect is emitted through the
/// `+0x994` hook, `8.0` above the actor.
///
/// # Original
/// - Ghidra: `FUN_80a86330` at `0x80A86330` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86330_FUN_80a86330.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts falling.
///
/// # Side effects
/// Starts one effect through the `+0x994` hook.
///
/// # Safety
/// The hook at `+0x994` must be live.
///
/// # Confidence
/// high - the guard, both names and the six arguments are explicit.
pub unsafe fn spawn_item_fall_effect_80a86330(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = position.as_mut_ptr() as usize;
    platform::write_u32(base, DBaseActor::at(actor).pos().x().to_bits());
    write_f32(base + 4, DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E58C)));
    platform::write_u32(base + 8, DBaseActor::at(actor).pos().z().to_bits());

    let hook = DaEnItem::at(actor).unk_994() as usize;
    let name = if DaEnItem::at(actor).red_coin_item() == 0 {
        crate::platform::rel(FX_ITEM_FALL)
    } else {
        crate::platform::rel(FX_RED_COIN_ITEM)
    };
    call6(
        ActUnk80a85d60Hook::at(hook).unk_a0() as usize,
        (actor + DaEnItem::OFFSET_UNK_994) as u32,
        name as u32,
        0,
        base as u32,
        0,
        0,
    );
}

/// `daEnItem_c::checkWater`: runs `dEn_c::EnWaterFlagCheck` and marks the item
/// as `in_water` when it finds water.
///
/// # Original
/// - Ghidra: `FUN_80a86420` at `0x80A86420` (76 bytes)
/// - Symbol: `daEnItem_c::checkWater()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86420_FUN_80a86420.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being tested.
///
/// # Returns
/// `true` when the contact test reported a hit.
///
/// # Side effects
/// Writes `+0x45D = 1` on a hit.
///
/// # Safety
/// The actor position and the contact data must be valid.
///
/// # Confidence
/// high - the single call, the store and the return value are explicit.
pub unsafe fn check_water(actor: usize) -> bool {
    let hit = call2(WATER_FLAG_CHECK, actor as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    if hit != 0 {
        DEn::at(actor).set_in_water(true);
    }
    hit != 0
}

/// Updates the item's motion for water.
///
/// Runs `0x80097170(1.0, actor, &pos)`. Out of water the speed target is `-8.0`
/// with gravity `-0.1875`; on entering water the speed target halves and the
/// gravity becomes `0.5 * DAT_8042C1B8` (`-0.03125`).
///
/// # Original
/// - Ghidra: `FUN_80a86470` at `0x80A86470` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86470_FUN_80a86470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being carried or dropped.
///
/// # Side effects
/// Writes `+0xF8` and `+0x114`; `0x80097170` may write `+0x45D`.
///
/// # Safety
/// The actor and the object at `0x8042C1B8` must be valid.
///
/// # Confidence
/// medium - the `0x8042C1B8` multiplier has no owner in this REL.
pub unsafe fn update_item_water_motion_80a86470(actor: usize) {
    let was_in_water = DEn::at(actor).in_water();
    call3_f64(
        WATER_MOVE,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );

    if !DEn::at(actor).in_water() {
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    } else if !was_in_water {
        let half = read_f32(crate::platform::rel(DAT_80B2E59C));
        let scaled = half * read_f32(DAT_8042C1B8);
        DBaseActor::at(actor).speed_target().set_y(DBaseActor::at(actor).speed_target().y() * half);
        DBaseActor::at(actor).set_gravity(scaled);
    }
}

/// Selects one switch clip and binds it to the `+0x804` animation block.
///
/// The clip name comes from `(&DAT_80B4E4B0)[index]` (`out`, `out2`, `out3`,
/// `wait`, `wait2`); the loop/attach flag comes from
/// `(&DAT_80B2E62C)[index]`. The selected clip is bound through `0x801651F0`,
/// the blend through `0x80169F80` and the rate through `0x801680E0`, then the
/// index is stored at `+0xD88`.
///
/// # Original
/// - Ghidra: `FUN_80a86540` at `0x80A86540` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86540_FUN_80a86540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item actor.
/// * `clip_index` - zero-based entry in the name/flag tables (`0..4`).
///
/// # Side effects
/// Rebinds `+0x804` and writes `+0xD88`.
///
/// # Safety
/// The model at `+0x540` and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - both table indirections and all four calls are explicit.
pub unsafe fn select_item_clip_80a86540(actor: usize, clip_index: i32) {
    let name = platform::read_u32(crate::platform::rel(CLIP_NAME_TABLE) + clip_index as usize * 4);
    let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (actor + DaEnItem::OFFSET_UNK_540) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0x804) as u32,
        (actor + DaEnItem::OFFSET_UNK_544) as u32,
        clip.as_mut_ptr() as usize as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2E62C) + clip_index as usize * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        (actor + DaEnItem::OFFSET_UNK_544) as u32,
        (actor + 0x804) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        (actor + 0x804) as u32,
    );
    DaEnItem::at(actor).set_clip_index(clip_index as u32);
}

/// Ensures the `wait` clip is selected.
///
/// No-op when `+0xD88` already holds `3` (`wait`); otherwise delegates to
/// [`select_item_clip_80a86540`].
///
/// # Original
/// - Ghidra: `FUN_80a865e0` at `0x80A865E0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a865e0_FUN_80a865e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item actor.
///
/// # Side effects
/// May rebind `+0x804` and write `+0xD88`.
///
/// # Safety
/// Same as [`select_item_clip_80a86540`].
///
/// # Confidence
/// high - the guard, the index and the call are explicit.
pub unsafe fn select_wait_clip_80a865e0(actor: usize) {
    if DaEnItem::at(actor).clip_index() == 3 {
        return;
    }
    select_item_clip_80a86540(actor, 3);
}

/// Steps `+0xEC` toward `+0xF8` by the `+0x114` step.
///
/// Returns `1` once the target is reached (and clamps to it), `0` otherwise.
/// This is the small linear interpolator used by the pop frames.
///
/// # Original
/// - Ghidra: `FUN_80a86610` at `0x80A86610` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86610_FUN_80a86610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose value is stepping.
///
/// # Returns
/// `1` when the value reached the goal, `0` while it is still moving.
///
/// # Side effects
/// Writes the stepped value back to `+0xEC`.
///
/// # Safety
/// `actor` must be readable/writable at `+0xEC`, `+0xF8`, `+0x114`.
///
/// # Confidence
/// high - all three branches and the clamp are explicit.
pub unsafe fn step_item_toward_target_80a86610(actor: usize) -> u32 {
    let mut current = DBaseActor::at(actor).speed().y();
    let step = DBaseActor::at(actor).gravity();
    let goal = DBaseActor::at(actor).speed_target().y();
    let mut reached = 0u32;

    // 0x80A8661C/0x80A86640: `fcmpo` + `bge`/`ble`, so an unordered compare
    // (NaN) falls to the equality test and leaves `current` unchanged.
    if current < goal {
        current += step;
        if goal < current {
            reached = 1;
            current = goal;
        }
    } else if current > goal {
        current -= step;
        // 0x80A86650 `bge`: a NaN keeps the stepped value.
        if current < goal {
            reached = 1;
            current = goal;
        }
    } else if current == goal {
        reached = 1;
    }

    DBaseActor::at(actor).speed().set_y(current);
    reached
}

/// Opens the pop sequence: clears the motion fields and chooses the twirl rate.
///
/// Sets `pop_phase` to `5` and clears `pop_frame`. The horizontal speed target
/// is `+/-0.7` with at most one player (`0x80A86510` is
/// `daPyMng_c::getNumInGame() - 1`), else `+/-0.5`; `go_left` picks the sign.
///
/// # Original
/// - Ghidra: `FUN_80a86680` at `0x80A86680` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86680_FUN_80a86680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that was hit.
///
/// # Side effects
/// Writes nine actor fields, including `pop_phase` and `pop_frame`.
///
/// # Safety
/// `actor` must be writable; `0x80A86510` must be callable with no arguments
/// (its export takes none).
///
/// # Confidence
/// high - every store and both rate constants are explicit.
pub unsafe fn start_item_pop_80a86680(actor: usize) {
    DaEnItem::at(actor).set_pop_phase(5);
    DaEnItem::at(actor).set_unk_dbc(1);
    DaEnItem::at(actor).set_pop_frame(0);
    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E640))));
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E658))));
    DBaseActor::at(actor).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5F8))));

    let side = DaEnItem::at(actor).go_left();
    if call0_ret_u32(crate::platform::rel(0x80A8_6510)) == 0 {
        let rate = if side == 0 {
            crate::platform::rel(DAT_80B2E678)
        } else {
            crate::platform::rel(DAT_80B2E674)
        };
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(rate)));
    } else {
        let rate = if side == 0 {
            crate::platform::rel(DAT_80B2E59C)
        } else {
            crate::platform::rel(DAT_80B2E670)
        };
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(rate)));
    }
}

/// The pop/twirl animation state machine (`+0xDC8` = phase 0..5).
///
/// Phase `0` chooses the first pop pose by item variant `+0xDAC` and arms the
/// `0x20`-frame timer `+0xD7C`. Phase `1` waits until the vertical speed
/// `+0xEC` turns negative, records the side in `+0xDF2`, and advances to `3`.
/// Phase `2` runs the base frame step and falls through to `3` once the tilt
/// `+0xE8` reaches zero. Phase `3` counts `+0xD7C` down and restarts the pop
/// through [`start_item_pop_80a86680`]. Any other phase steps the clip frame `+0xD80`
/// through the `+0xF8`/`+0x114` pair and emits sound `0x25B` until frame `6`.
///
/// # Original
/// - Ghidra: `FUN_80a86750` at `0x80A86750` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86750_FUN_80a86750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item in the pop sequence.
///
/// # Side effects
/// Writes the tilt/speed/frame fields, plays sound `0x25B`, and advances the
/// holder at `+0x544` through slot `+0x1C`.
///
/// # Safety
/// The actor, the sound map `0x80429D60` and the holder at `+0x544` must
/// be live.
///
/// # Confidence
/// high - every phase, both tables and the sound call are explicit. Ghidra
/// prints `FUN_80a85d20()` without the actor because it lost the parameter;
/// the call is modelled as [`calc_z_pos`] with the actor.
pub unsafe fn run_item_pop_phases_80a86750(actor: usize) {
    if DaEnItem::at(actor).pop_phase() == 0 {
        DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
        DaEnItem::at(actor).set_pop_timer(0x20);

        let rate_684 = platform::read_u32(crate::platform::rel(DAT_80B2E684));
        let scale_680 = platform::read_u32(crate::platform::rel(DAT_80B2E680));
        let rate_670 = platform::read_u32(crate::platform::rel(DAT_80B2E670));
        let scale_5e4 = platform::read_u32(crate::platform::rel(DAT_80B2E5E4));
        let speed_5c4 = platform::read_u32(crate::platform::rel(DAT_80B2E5C4));
        let rate_590 = platform::read_u32(crate::platform::rel(DAT_80B2E590));
        let zero = platform::read_u32(crate::platform::rel(DAT_80B2E4B4));

        if DaEnItem::at(actor).unk_dac() == 3 {
            DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E67C))));
            DBaseActor::at(actor).speed().set_x(f32::from_bits(scale_5e4));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(zero));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(zero));
            DBaseActor::at(actor).speed_target().set_x(f32::from_bits(zero));
            DBaseActor::at(actor).speed_target().set_y(f32::from_bits(scale_680));
            DBaseActor::at(actor).speed_target().set_z(f32::from_bits(zero));
            DBaseActor::at(actor).set_accel(f32::from_bits(rate_684));
            DaEnItem::at(actor).set_unk_dbc(1);
            DaEnItem::at(actor).set_pop_phase(2);
        } else {
            DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E688))));
            DBaseActor::at(actor).speed().set_x(f32::from_bits(zero));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(speed_5c4));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(zero));
            DBaseActor::at(actor).speed_target().set_x(f32::from_bits(rate_590));
            DBaseActor::at(actor).speed_target().set_y(f32::from_bits(rate_670));
            DBaseActor::at(actor).speed_target().set_z(f32::from_bits(zero));
            DaEnItem::at(actor).set_unk_dbc(0);
            DaEnItem::at(actor).set_pop_phase(1);
        }
    }

    let zero = read_f32(crate::platform::rel(DAT_80B2E4B4));
    let phase = DaEnItem::at(actor).pop_phase();
    if phase == 2 {
        call1(FN_8006CD90, actor as u32);
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        if DBaseActor::at(actor).speed().x() == zero {
            DaEnItem::at(actor).set_pop_phase(3);
            DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        }
    } else if phase == 1 {
        if DBaseActor::at(actor).speed().y() < zero {
            DaEnItem::at(actor).set_go_left(0);
            if DBaseActor::at(actor).speed().x() < zero {
                DaEnItem::at(actor).set_go_left(1);
            }
            DaEnItem::at(actor).set_unk_dbc(1);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DaEnItem::at(actor).set_pop_phase(3);
        }
    } else if phase == 3 {
        if DaEnItem::at(actor).pop_timer() != 0 {
            let count = DaEnItem::at(actor).pop_timer() - 1;
            DaEnItem::at(actor).set_pop_timer(count);
        }
        if DaEnItem::at(actor).pop_timer() == 0 {
            crate::platform::in_frame(crate::platform::rel(0x80A8_6680u32), || start_item_pop_80a86680(actor));
        }
    } else {
        if step_item_toward_target_80a86610(actor) != 0 {
            let frame = DaEnItem::at(actor).pop_frame() + 1;
            DaEnItem::at(actor).set_pop_frame(frame);
            if frame < 6 {
                DBaseActor::at(actor).speed_target().set_y(f32::from_bits(crate::game::layouts::Dat80b2e640Record::at(crate::platform::rel(DAT_80B2E640)).entry(frame as usize)));
                DBaseActor::at(actor).set_gravity(f32::from_bits(crate::game::layouts::Dat80b2e658Record::at(crate::platform::rel(DAT_80B2E658)).entry(frame as usize)));
            } else {
                DaEnItem::at(actor).set_pop_frame(6);
            }
        }
        if DaEnItem::at(actor).pop_frame() == 5 && zero <= DBaseActor::at(actor).speed().y() {
            DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E68C))));
            call2_f64(
                FN_801680E0,
                read_f32(crate::platform::rel(DAT_80B2E5E0)) as f64,
                (actor + 0x804) as u32,
            );
        }
        call1(FN_8006CD90, actor as u32);
        call1(FN_800955F0, actor as u32);

        let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(
            CVT_SND_POS,
            out.as_mut_ptr() as usize as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
        );
        call5(
            HOLD_SOUND,
            platform::read_u32(SOUND_MAP),
            SE_ITEM_POP,
            ActUnk80a86470::at(actor).unk_0(),
            out.as_ptr() as usize as u32,
            0,
        );
    }

    let holder = DaEnItem::at(actor).unk_544() as usize;
    call1(
        ActUnk80a86470Holder::at(holder).unk_1c() as usize,
        (actor + DaEnItem::OFFSET_UNK_544) as u32,
    );
}

/// Starts the `out` pop pose and resets the appear delay.
///
/// # Original
/// - Ghidra: `FUN_80a869f0` at `0x80A869F0` (72 bytes)
/// - Symbol: `daEnItem_c::initializeState_UpMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a869f0_FUN_80a869f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that enters the pop.
///
/// # Side effects
/// Rebinds the `out` clip, sets `+0xE02 = 0x1A`, `+0xD78 = 0` and copies the
/// spawn y `+0xD50` into `+0xB0`.
///
/// # Safety
/// Same as [`select_item_clip_80a86540`].
///
/// # Confidence
/// high - the clip index, the three stores and the copy are explicit.
pub unsafe fn initialize_state_up_move(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x80A8_6540u32), || select_item_clip_80a86540(actor, 0));
    DaEnItem::at(actor).set_appear_delay(0x1A);
    DaEnItem::at(actor).set_appear_phase(0);
    DBaseActor::at(actor).pos().set_y(f32::from_bits(DaEnItem::at(actor).spawn_y().to_bits()));
}

/// Per-frame follow + landing handler for items with a parent or a floor.
///
/// Follows the parent for modes `+0xDA4` `1`/`2`, advances the `+0x544`
/// holder, runs the appear machine, and switches to the landing branch when
/// the animation frame passes `26.0`. The `+0x804` animation block finishing
/// forces the `wait` clip and [`reset_item_motion_80a85e10`].
///
/// # Original
/// - Ghidra: `FUN_80a86a50` at `0x80A86A50` (176 bytes)
/// - Symbol: `daEnItem_c::executeState_UpMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86a50_FUN_80a86a50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs up to six helper calls, including two address-only callees
/// (`0x80A85EF0`, `0x80A85650`).
///
/// # Safety
/// Every holder and the `+0x804` animation block must be live.
///
/// # Confidence
/// high - the thresholds, the two modes and the four calls are explicit.
pub unsafe fn execute_state_up_move(actor: usize) {
    if (DaEnItem::at(actor).follow_mode() as u32) == 1 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5C70u32), || shift_item_by_parent_y_80a85c70(actor));
    } else if (DaEnItem::at(actor).follow_mode() as u32) == 2 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5CD0u32), || shift_item_by_parent_x_80a85cd0(actor));
    }

    let holder = DaEnItem::at(actor).unk_544() as usize;
    call1(
        FBase::at(holder).manager().connect_node().next() as usize,
        (actor + DaEnItem::OFFSET_UNK_544) as u32,
    );
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));

    let frame = call1_ret_f32(FN_80168080, (actor + 0x804) as u32);
    if read_f32(crate::platform::rel(DAT_80B2E690)) <= frame {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if call1(FN_80169020, (actor + 0x804) as u32) != 0 {
        select_wait_clip_80a865e0(actor);
        crate::platform::in_frame(crate::platform::rel(0x80A8_5E10u32), || reset_item_motion_80a85e10(actor));
    }
}

/// Per-frame variant that keeps the item in the `wait` clip while airborne.
///
/// Same follow modes as [`execute_state_up_move`], but [`call_indirect_80a85590`] is called directly
/// and the landing call is guarded by item state
/// `+0xD94 != 3`.
///
/// # Original
/// - Ghidra: `FUN_80a86b60` at `0x80A86B60` (132 bytes)
/// - Symbol: `daEnItem_c::executeState_DownMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86b60_FUN_80a86b60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs the follow step, the appear machine and up to three landing calls.
///
/// # Safety
/// Every holder and the `+0x804` animation block must be live.
///
/// # Confidence
/// high - the two modes, the state guard and the call order are explicit.
pub unsafe fn execute_state_down_move(actor: usize) {
    if (DaEnItem::at(actor).follow_mode() as u32) == 1 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5C70u32), || shift_item_by_parent_y_80a85c70(actor));
    } else if (DaEnItem::at(actor).follow_mode() as u32) == 2 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5CD0u32), || shift_item_by_parent_x_80a85cd0(actor));
    }

    call1(crate::platform::rel(0x80A8_5590), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));

    if call1(FN_80169020, (actor + 0x804) as u32) != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5E10u32), || reset_item_motion_80a85e10(actor));
        if (DaEnItem::at(actor).unk_d94() as u32) != 3 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        }
    }
}

/// Enters the drop or the "switch pops" state.
///
/// Item type `0xB` (propeller) takes the first branch: it records the side by
/// comparing x against the stage bounds, resets the pop pose and plays the
/// appear effect. Every other type records the spawn x `+0x238`, selects the
/// `out2` clip [`select_item_clip_80a86540`] and runs the contact test.
///
/// # Original
/// - Ghidra: `FUN_80a86bf0` at `0x80A86BF0` (360 bytes)
/// - Symbol: `daEnItem_c::initializeState_DropMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86bf0_FUN_80a86bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that just spawned.
///
/// # Side effects
/// Writes the motion fields, calls `0x80A85200(actor, 1)` (its export
/// truncates after eight stores) and `0x80A86600` (`out2` clip).
///
/// # Safety
/// The stage objects at `0x80429DD0`/`0x80429E00` must be live.
///
/// # Confidence
/// medium - the two stage globals and the truncated callee are address-only.
pub unsafe fn initialize_state_drop_move(actor: usize) {
    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));

    if DaEnItem::at(actor).item_type() == 0xB {
        let field = platform::read_u32(DAT_80429DD0) as usize;
        let mode = DBg::at(field).unk_90079();
        if mode == 1 || mode == 3 {
            let reference = platform::read_u32(DAT_80429E00) as usize;
            let limit = DBgParameter::at(reference).x()
                + DBgParameter::at(reference).width() * read_f32(crate::platform::rel(DAT_80B2E59C));
            if DBaseActor::at(actor).pos().x() <= limit {
                DaEnItem::at(actor).set_go_left(0);
            } else {
                DaEnItem::at(actor).set_go_left(1);
            }
        } else {
            DaEnItem::at(actor).set_go_left(0);
        }

        crate::platform::in_frame(crate::platform::rel(0x80A8_6680u32), || start_item_pop_80a86680(actor));
        DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C8))));
        if DaEnItem::at(actor).red_coin_item() == 0 {
            DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E698))));
        } else {
            DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E694))));
        }
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5F8))));
        DaEnItem::at(actor).set_appear_delay(2);
        DaEnItem::at(actor).set_appear_phase(0);
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    } else {
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E69C))));
        DaEnItem::at(actor).set_pop_phase(0);
        DaEnItem::at(actor).set_unk_dd0(0x40);
        DaEnItem::at(actor).set_unk_dd2(0);
        DaEnItem::at(actor).set_unk_dfa(1);
        DaEnItem::at(actor).set_unk_df4(0);
        // partial: 0x80A85200 writes eight render fields, then its export ends
        // in halt_baddata(); only the two stores are modelled by the callee.
        call2(crate::platform::rel(0x80A8_5200), actor as u32, 1);
        DActor::at(actor).bc().set_unk_4c(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor));
    }
}

/// Per-frame dispatch between the propeller and the normal item paths.
///
/// Type `0xB` runs the pop machine and the fall effect directly; every other
/// type arms the `+0xDC8` phase once, then runs the shared frame steps.
///
/// # Original
/// - Ghidra: `FUN_80a86d70` at `0x80A86D70` (200 bytes)
/// - Symbol: `daEnItem_c::executeState_DropMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86d70_FUN_80a86d70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Runs up to seven helper calls and may change state.
///
/// # Safety
/// All holders, the class vtable and the effect hooks must be live.
///
/// # Confidence
/// high - both branches and every call are explicit.
pub unsafe fn execute_state_drop_move(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6330u32), || spawn_item_fall_effect_80a86330(actor));
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A8_6330u32), || spawn_item_fall_effect_80a86330(actor));
        if DaEnItem::at(actor).pop_phase() == 0 {
            DBaseActor::at(actor).scale().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
            DBaseActor::at(actor).scale().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
            DaEnItem::at(actor).set_pop_phase(1);
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
            DaEnItem::at(actor).set_appear_delay(0);
            DaEnItem::at(actor).set_appear_phase(0);
        } else {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
            call1(FN_8006CDE0, actor as u32);
            call1(FN_800955F0, actor as u32);
            call2(crate::platform::rel(0x80A8_5260), actor as u32, 1);
            call1(crate::platform::rel(0x80A8_5470), actor as u32);
            call1(crate::platform::rel(0x80A8_5590), actor as u32);
            crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));
        }
    }
}

/// Drops the item onto the owner player from `48.0` above the stage floor.
///
/// # Original
/// - Ghidra: `FUN_80a86e40` at `0x80A86E40` (128 bytes)
/// - Symbol: `daEnItem_c::initializeState_RedCoinFlash()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86e40_FUN_80a86e40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts falling.
///
/// # Side effects
/// Clears the motion fields, selects the `wait2` clip [`select_item_clip_80a86540`], and
/// copies the owner position when `+0xD90` resolves.
///
/// # Safety
/// The stage object at `0x80429E00` must be live.
///
/// # Confidence
/// high - the clip index, the timer and the two position writes are explicit.
pub unsafe fn initialize_state_red_coin_flash(actor: usize) {
    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    crate::platform::in_frame(crate::platform::rel(0x80A8_6540u32), || select_item_clip_80a86540(actor, 4));
    DaEnItem::at(actor).set_flash_timer(0xE);

    let player = call1(GET_PLAYER, DaEnItem::at(actor).owner_player()) as usize;
    if player != 0 {
        DBaseActor::at(actor).pos().set_x(f32::from_bits(DBaseActor::at(player).pos().x().to_bits()));
        let reference = platform::read_u32(DAT_80429E00) as usize;
        DBaseActor::at(actor).pos().set_y(DBgParameter::at(reference).y() - read_f32(crate::platform::rel(DAT_80B2E6A0)));
    }
}

/// Per-frame fall and wobble handler.
///
/// Repeats the drop placement of [`initialize_state_red_coin_flash`], decrements the ring timer
/// `+0xE08`, and toggles the wobble byte `+0xE00` every `14` frames. After six
/// toggles it stores `pos.z = 600.0` and switches to the `0x80B73738` state.
///
/// # Original
/// - Ghidra: `FUN_80a86ed0` at `0x80A86ED0` (276 bytes)
/// - Symbol: `daEnItem_c::executeState_RedCoinFlash()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86ed0_FUN_80a86ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item falling to its owner.
///
/// # Side effects
/// Writes the position, `+0xE08`, `+0xE0C`, `+0xE00`, `+0xB4` and may change
/// state.
///
/// # Safety
/// The stage object and the holder at `+0x544` must be live.
///
/// # Confidence
/// high - the counter, the parity test and the state record are explicit.
pub unsafe fn execute_state_red_coin_flash(actor: usize) {
    let player = call1(GET_PLAYER, DaEnItem::at(actor).owner_player()) as usize;
    if player != 0 {
        DBaseActor::at(actor).pos().set_x(f32::from_bits(DBaseActor::at(player).pos().x().to_bits()));
        let reference = platform::read_u32(DAT_80429E00) as usize;
        DBaseActor::at(actor).pos().set_y(DBgParameter::at(reference).y() - read_f32(crate::platform::rel(DAT_80B2E6A0)));
    }

    if DaEnItem::at(actor).flash_timer() != 0 {
        let timer = DaEnItem::at(actor).flash_timer() - 1;
        DaEnItem::at(actor).set_flash_timer(timer);
    }
    if DaEnItem::at(actor).flash_timer() == 0 {
        DaEnItem::at(actor).set_flash_timer(0xE);
        let step = DaEnItem::at(actor).flash_count() + 1;
        DaEnItem::at(actor).set_flash_count(step);
        if (step as i32) < 6 {
            let wobble = if step & 1 == 0 { 0 } else { 1 };
            DaEnItem::at(actor).set_flash_visible(wobble);
        } else {
            DaEnItem::at(actor).set_flash_visible(0);
            DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B8))));
            switch_state(actor, crate::platform::rel(0x80B7_3738));
        }
    }

    if DaEnItem::at(actor).item_type() == 0xB {
        let holder = DaEnItem::at(actor).unk_544() as usize;
        call1(
            FBase::at(holder).manager().connect_node().next() as usize,
            (actor + DaEnItem::OFFSET_UNK_544) as u32,
        );
    } else {
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }
}

/// Enters the "rise" pose used when the item leaves a block.
///
/// The tilt `+0xE8` comes from `0x80A84ED0` unless the rise flag `+0xDFB` is
/// already set, in which case it is cleared. The input latch `+0xE04` and the
/// active byte `+0xE10` are armed, and a fresh contact halves the twirl.
///
/// # Original
/// - Ghidra: `FUN_80a87310` at `0x80A87310` (148 bytes)
/// - Symbol: `daEnItem_c::initializeState_KinokoMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87310_FUN_80a87310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item that starts rising.
///
/// # Side effects
/// Writes `+0xE8`, `+0xDF4`, `+0xE04`, `+0xE10`, and on a hit `+0xF8`/`+0x114`.
///
/// # Safety
/// The actor and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// medium - the `0x8042C1B8` multiplier is address-only.
pub unsafe fn initialize_state_kinoko_move(actor: usize) {
    if DaEnItem::at(actor).unk_dfb() == 0 {
        DBaseActor::at(actor).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
    } else {
        DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    DaEnItem::at(actor).set_unk_df4(1);
    DaEnItem::at(actor).set_unk_e04(1);

    if crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor)) {
        let half = read_f32(crate::platform::rel(DAT_80B2E59C));
        let scaled = half * read_f32(DAT_8042C1B8);
        DBaseActor::at(actor).speed_target().set_y(DBaseActor::at(actor).speed_target().y() * half);
        DBaseActor::at(actor).set_gravity(scaled);
    }
    DaEnItem::at(actor).set_on_floor(1);
}

/// Main per-frame input handler for the switch item.
///
/// Runs the base frame steps, the quicksand check and the appear machine, then
/// handles the four contact bits of `dEn_c::EnBgCheck` (`0x80096E60`):
/// bit `0` = active/pop, bit `1` = spin down, bit `2` = mirror and negate the
/// tilt. A successful collection (`0x80065110`) plays the burst and retires;
/// otherwise the item steps its y, may switch from state `3`, and updates the
/// fall effect.
///
/// # Original
/// - Ghidra: `FUN_80a873c0` at `0x80A873C0` (484 bytes)
/// - Symbol: `daEnItem_c::executeState_KinokoMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a873c0_FUN_80a873c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Many field writes, sound/effect calls and possible state changes. The
/// address-only callees are `0x80A85C30`, `0x80A86160`, `0x80A85AD0`,
/// `0x80A85520`, `0x80A85590`, `0x80A85650` and `0x80A85EF0`.
///
/// # Safety
/// The whole item actor and every embedded holder must be live.
///
/// # Confidence
/// high - every branch, mask and store is explicit.
pub unsafe fn execute_state_kinoko_move(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));

    let mut latch = 0u8;
    if DaEnItem::at(actor).unk_dd6() == 0 {
        let flags = call1(EN_BG_CHECK, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 == 0 {
            DaEnItem::at(actor).set_on_floor(0);
            latch = 0;
        } else {
            if (DaEnItem::at(actor).unk_d94() as u32) == 4 || (DaEnItem::at(actor).unk_d94() as u32) == 7 {
                DBaseActor::at(actor).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
            }
            if DaEnItem::at(actor).unk_dfb() == 1 {
                DBaseActor::at(actor).speed().set_x(call1_ret_f32(crate::platform::rel(0x80A8_4ED0), actor as u32));
                DaEnItem::at(actor).set_unk_dfb(2);
            }
            if DaEnItem::at(actor).unk_e04() != 0 || DaEnItem::at(actor).unk_df4() == 0 {
                crate::platform::in_frame(crate::platform::rel(0x80A8_6070u32), || spawn_item_landing_smoke_80a86070(actor));
                select_wait_clip_80a865e0(actor);
            }
            DaEnItem::at(actor).set_on_floor(1);
            latch = 1;
        }

        DaEnItem::at(actor).set_unk_e04(0);
        if flags & 4 != 0 {
            let side = DActor::at(actor).facing() ^ 1;
            DActor::at(actor).set_facing(side);
            DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        }
        if flags & 2 != 0 {
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E8))));
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));

        if call1(HASAMARE_BG_CHECK, actor as u32) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x80A8_5A20u32), || spawn_item_burst_80a85a20(actor));
            return;
        }
    }

    DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
    if (DaEnItem::at(actor).unk_d94() as u32) == 3
        && DBaseActor::at(actor).speed().y() <= read_f32(crate::platform::rel(DAT_80B2E4B4))
    {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        DaEnItem::at(actor).set_unk_d94((1) as i32);
    }
    if call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5AD0u32), || destroy_item_on_probe_80a85ad0(actor));
    }
    call1(crate::platform::rel(0x80A8_5520), actor as u32);
    call1(crate::platform::rel(0x80A8_5590), actor as u32);
    DaEnItem::at(actor).set_unk_df4(latch);
}

/// Arms the drop-speed pair for the current rise flag.
///
/// When `+0xDFB` is clear the actor gets `+0xEC = 4.0` and a side-selected
/// turn rate at `+0xE8`; when it is set both motion words are cleared. The
/// ground probe `0x80097170` then runs with scale `1.0`, followed by the
/// contact test.
///
/// # Original
/// - Ghidra: `FUN_80a875b0` at `0x80A875B0` (128 bytes)
/// - Symbol: `daEnItem_c::initializeState_StarMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a875b0_FUN_80a875b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Writes `+0xE8`/`+0xEC`, runs the ground probe and the contact test.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// high - both branches and the two calls are explicit.
pub unsafe fn initialize_state_star_move(actor: usize) {
    if DaEnItem::at(actor).unk_dfb() == 0 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
        let side = DActor::at(actor).facing() as usize;
        DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e4b8Record::at(crate::platform::rel(DAT_80B2E4B8)).entry(side)));
    } else {
        DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    call3_f64(
        WATER_MOVE,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor));
}

/// Per-frame update of the held-item state that plays the `0x264` sound.
///
/// Runs the three base steps and the appear machine. While the `+0xDD6`
/// guard is clear it reads the input mask from `0x80096E60`; bit `0` is the
/// release input, which picks `+0xEC` from `4.0`/`2.0`, refreshes the landing
/// smoke and emits the sound through `0x80198C30`. Bit `1` sets `+0xEC` to
/// `-2.0`; bit `2` mirrors `+0x348` and negates `+0xE8`. A successful
/// collection (`0x80065110`) retires the item, otherwise the y is stepped with
/// [`calc_z_pos`] and the fall handler runs.
///
/// # Original
/// - Ghidra: `FUN_80a87640` at `0x80A87640` (408 bytes)
/// - Symbol: `daEnItem_c::executeState_StarMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87640_FUN_80a87640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - held item being updated.
///
/// # Side effects
/// Field writes, one effect sound, the collection burst and up to two
/// address-only helpers (`0x80A85C30`, `0x80A85EF0`, `0x80A85650`,
/// `0x80A85590`, `0x80A86160`).
///
/// # Safety
/// The actor, its holder chain and the sound map at `0x80429D60` must be
/// live.
///
/// # Confidence
/// high - every branch, mask and call is explicit in the export.
pub unsafe fn execute_state_star_move(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));

    if DaEnItem::at(actor).unk_dd6() == 0 {
        let flags = call1(EN_BG_CHECK, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 != 0 {
            if !DEn::at(actor).unk_45c() {
                if !DEn::at(actor).in_water() {
                    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
                } else {
                    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E0))));
                }
                crate::platform::in_frame(crate::platform::rel(0x80A8_6070u32), || spawn_item_landing_smoke_80a86070(actor));
                select_wait_clip_80a865e0(actor);

                let mut out = crate::platform::GuestLocal::new( [0u32; 2]);
                let sound_object = platform::read_u32(SOUND_MAP);
                call2(
                    CVT_SND_POS,
                    out.as_mut_ptr() as usize as u32,
                    (actor + DBaseActor::OFFSET_POS) as u32,
                );
                call4(
                    START_SOUND,
                    sound_object,
                    0x264,
                    out.as_ptr() as usize as u32,
                    0,
                );
            }
            if DaEnItem::at(actor).unk_dfb() == 1 {
                DaEnItem::at(actor).set_unk_dfb(2);
                let side = DActor::at(actor).facing() as usize;
                DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e4b8Record::at(crate::platform::rel(DAT_80B2E4B8)).entry(side)));
            }
        }
        if flags & 2 != 0 {
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        }
        if flags & 4 != 0 {
            let side = DActor::at(actor).facing() ^ 1;
            DActor::at(actor).set_facing(side);
            DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));

        if call1(HASAMARE_BG_CHECK, actor as u32) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x80A8_5A20u32), || spawn_item_burst_80a85a20(actor));
            return;
        }
    }

    DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
    if call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5AD0u32), || destroy_item_on_probe_80a85ad0(actor));
    }
    call1(crate::platform::rel(0x80A8_5590), actor as u32);
}

/// Arms the drop or the launch variant selected by `+0xDC0`.
///
/// Phase `0` clears the pop phase `+0xDC8`, runs the pop machine, nudges
/// `+0xB0` by `16.0` away from the direction stored in `+0xDAC`, and arms the
/// `+0xD74` timer. Phases `1`/`2` set the side byte `+0xDF2`, take the y from
/// [`calc_z_pos`], arm the pop phase `3` and clear the two motion words.
///
/// # Original
/// - Ghidra: `FUN_80a877e0` at `0x80A877E0` (236 bytes)
/// - Symbol: `daEnItem_c::initializeState_PropellerMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a877e0_FUN_80a877e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop or the launch.
///
/// # Side effects
/// Writes `+0xDC8`, `+0xD74`, `+0xE02`, `+0xD78`, `+0xDF2`, `+0xB4`, `+0xD7C`,
/// `+0xDBC`, `+0xEC` and `+0xE8`, and runs the pop machine.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - all three phases and every store are explicit.
pub unsafe fn initialize_state_propeller_move(actor: usize) {
    if DaEnItem::at(actor).unk_dc0() == 0 {
        DaEnItem::at(actor).set_pop_phase(0);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
        if DaEnItem::at(actor).unk_dac() == 3 {
            DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(DAT_80B2E5AC)));
        } else {
            DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5AC)));
        }
        DaEnItem::at(actor).set_state_timer(0x10);
        DaEnItem::at(actor).set_appear_delay(2);
        DaEnItem::at(actor).set_appear_phase(0);
    } else {
        let side = if DaEnItem::at(actor).unk_dc0() == 1 {
            0
        } else {
            1
        };
        DaEnItem::at(actor).set_go_left(side);
        DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
        DaEnItem::at(actor).set_pop_phase(3);
        DaEnItem::at(actor).set_pop_timer(0x20);
        DaEnItem::at(actor).set_unk_dbc(1);
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
    }
}

/// Per-frame update of the arm-then-drop state.
///
/// Counts `+0xD74` down, calls `0x80A85EF0` on the last step and `0x80A85650`
/// at zero, runs the base steps while `+0xDBC` is clear, then the pop and
/// appear machines.
///
/// # Original
/// - Ghidra: `FUN_80a878e0` at `0x80A878E0` (160 bytes)
/// - Symbol: `daEnItem_c::executeState_PropellerMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a878e0_FUN_80a878e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xD74` and runs up to five helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the two countdown tests and every call are explicit.
pub unsafe fn execute_state_propeller_move(actor: usize) {
    if DaEnItem::at(actor).state_timer() != 0 {
        let timer = DaEnItem::at(actor).state_timer() - 1;
        DaEnItem::at(actor).set_state_timer(timer);
    }
    if DaEnItem::at(actor).state_timer() == 1 {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
    if DaEnItem::at(actor).state_timer() == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if DaEnItem::at(actor).unk_dbc() == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));
}

/// Enters the drop state, with a special path for item type `0xB`.
///
/// Type `0xB` sets the drop variant `+0xDAC = 2`, clears the pop phase, runs
/// the pop machine and uses `4000.0` as y. Every other type takes the y from
/// [`calc_z_pos`], clears the motion words and sets `+0xEC = 4.0`. Both paths
/// arm the `+0xDD4`/`+0xDD6` timers, the appear delay and the contact test;
/// the non-`0xB` path also arms the `out2` clip and halves a fresh contact.
///
/// # Original
/// - Ghidra: `FUN_80a87980` at `0x80A87980` (256 bytes)
/// - Symbol: `daEnItem_c::initializeState_EggCreateUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87980_FUN_80a87980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the drop.
///
/// # Side effects
/// Field writes, the pop machine, `0x80A85EF0`, `0x80A86600` and the contact
/// test; a hit halves `+0xF8`, `+0xEC` and sets `+0x114`.
///
/// # Safety
/// The actor and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// high - both type paths and the damped-contact block are explicit.
pub unsafe fn initialize_state_egg_create_up(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        DaEnItem::at(actor).set_unk_dac(2);
        DaEnItem::at(actor).set_pop_phase(0);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
        DBaseActor::at(actor).pos().set_z(read_f32(crate::platform::rel(DAT_80B2E5C8)));
    } else {
        DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
        DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    DaEnItem::at(actor).set_unk_dd4(8);
    DaEnItem::at(actor).set_unk_dd6(1);
    call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    DaEnItem::at(actor).set_appear_delay(2);
    DaEnItem::at(actor).set_appear_phase(0);
    DaEnItem::at(actor).set_unk_dbc(0);
    DaEnItem::at(actor).set_unk_d84(0);

    if DaEnItem::at(actor).item_type() != 0xB {
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
        if crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor)) {
            let half = read_f32(crate::platform::rel(DAT_80B2E59C));
            let scaled = half * read_f32(DAT_8042C1B8);
            let speed = DBaseActor::at(actor).speed().y() * half;
            DBaseActor::at(actor).speed_target().set_y(DBaseActor::at(actor).speed_target().y() * half);
            DBaseActor::at(actor).set_gravity(scaled);
            DBaseActor::at(actor).speed().set_y(speed);
        }
    }
}

/// Per-frame update of the drop state, split by item type.
///
/// Type `0xB` waits for `+0xDD6` and then runs the fall handler and the pop
/// machine. Every other type reads the input mask, runs the splash check and
/// on bit `0` arms `+0xDF4`, the landing smoke, the `wait` clip and the reset
/// helper; then damping, collection and the shared y step.
///
/// # Original
/// - Ghidra: `FUN_80a87a90` at `0x80A87A90` (276 bytes)
/// - Symbol: `daEnItem_c::executeState_EggCreateUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87a90_FUN_80a87a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Field writes, the splash check, the collection burst and up to six
/// address-only helpers.
///
/// # Safety
/// The actor, its holder chain and the sound map must be live.
///
/// # Confidence
/// high - both type paths, the input bit and the collection branch are
/// explicit.
pub unsafe fn execute_state_egg_create_up(actor: usize) {
    if DaEnItem::at(actor).unk_dbc() == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    call1(crate::platform::rel(0x80A8_5C30), actor as u32);
    crate::platform::call1(crate::platform::rel(0x80A8_5F10usize), actor as u32);

    if DaEnItem::at(actor).item_type() == 0xB {
        if DaEnItem::at(actor).unk_dd6() == 0 {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
            crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || {
                run_item_pop_phases_80a86750(actor)
            });
        }
    } else {
        let flags = call1(EN_BG_CHECK, actor as u32);
        call1(crate::platform::rel(0x80A8_6160), actor as u32);

        if flags & 1 != 0 {
            DaEnItem::at(actor).set_unk_df4(1);
            crate::platform::in_frame(crate::platform::rel(0x80A8_6070u32), || {
                spawn_item_landing_smoke_80a86070(actor)
            });
            select_wait_clip_80a865e0(actor);
            crate::platform::in_frame(crate::platform::rel(0x80A8_5E10u32), || {
                reset_item_motion_80a85e10(actor)
            });
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || {
            update_item_water_motion_80a86470(actor)
        });

        if call1(HASAMARE_BG_CHECK, actor as u32) == 0 {
            DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
            if DaEnItem::at(actor).unk_dd6() == 0
                && call1(crate::platform::rel(0x80A8_5650), actor as u32) == 0
            {
                crate::platform::in_frame(crate::platform::rel(0x80A8_5AD0u32), || {
                    destroy_item_on_probe_80a85ad0(actor)
                });
            }
        } else {
            crate::platform::in_frame(crate::platform::rel(0x80A8_5A20u32), || {
                spawn_item_burst_80a85a20(actor)
            });
        }
    }
}

/// Enters the ground-move state: side turn rate, then a speed of `4.0` or
/// `-4.0` depending on `+0xD94 == 5`.
///
/// Also arms the `+0xDD8` timer, ensures the `out2` clip and runs the contact
/// test.
///
/// # Original
/// - Ghidra: `FUN_80a87bb0` at `0x80A87BB0` (124 bytes)
/// - Symbol: `daEnItem_c::initializeState_ObliquelyMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87bb0_FUN_80a87bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the ground move.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC` and `+0xDD8`, then calls `0x80A86600` and the
/// contact test.
///
/// # Safety
/// The actor and the item state word must be live.
///
/// # Confidence
/// high - the two speed constants and the timer are explicit.
pub unsafe fn initialize_state_obliquely_move(actor: usize) {
    let side = DActor::at(actor).facing() as usize;
    DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e4b8Record::at(crate::platform::rel(DAT_80B2E4B8)).entry(side)));
    if (DaEnItem::at(actor).unk_d94() as u32) == 5 {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C0))));
    } else {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6AC))));
    }
    DaEnItem::at(actor).set_unk_dd8(8);
    call1(crate::platform::rel(0x80A8_6600), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor));
}

/// Per-frame update of the ground-move state.
///
/// Runs the base steps and the damping helper, advances the `+0xDD8` timer and
/// when it reaches zero calls the reset, `wait` clip and drop helpers.
///
/// # Original
/// - Ghidra: `FUN_80a87c40` at `0x80A87C40` (124 bytes)
/// - Symbol: `daEnItem_c::executeState_ObliquelyMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87c40_FUN_80a87c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xDD8` and runs up to six helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the countdown and the three exit calls are explicit.
pub unsafe fn execute_state_obliquely_move(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));
    call1(crate::platform::rel(0x80A8_5590), actor as u32);

    if DaEnItem::at(actor).unk_dd8() != 0 {
        let timer = DaEnItem::at(actor).unk_dd8() - 1;
        DaEnItem::at(actor).set_unk_dd8(timer);
    }
    if DaEnItem::at(actor).unk_dd8() == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5E10u32), || reset_item_motion_80a85e10(actor));
        select_wait_clip_80a865e0(actor);
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
}

/// Resets the motion words and re-arms the ground contact box.
///
/// Clears `+0xF4`/`+0xFC`, sets the release speed `-8.0`, the animation step
/// `-0.1875`, both timers `+0xDC8`/`+0xDD8`, `+0xDFA = 1`, `+0xDF4 = 0`, and
/// calls `0x80A85200` with mode `1` before caching the x position.
///
/// # Original
/// - Ghidra: `FUN_80a87cc0` at `0x80A87CC0` (116 bytes)
/// - Symbol: `daEnItem_c::initializeState_MeterDropMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87cc0_FUN_80a87cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being reset.
///
/// # Side effects
/// Several field writes, the address-only `0x80A85200` call and the `+0x238`
/// cache.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - every store is explicit.
pub unsafe fn initialize_state_meter_drop_move(actor: usize) {
    DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    DaEnItem::at(actor).set_pop_phase(0);
    DaEnItem::at(actor).set_unk_dd8(0);
    DaEnItem::at(actor).set_unk_dfa(1);
    DaEnItem::at(actor).set_unk_df4(0);
    call2(crate::platform::rel(0x80A8_5200), actor as u32, 1);
    DActor::at(actor).bc().set_unk_4c(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
}

/// Per-frame update of the reset state: waits for the fall to reach the floor.
///
/// While `+0xEC` is at or below `0.0` it stops the fall once, arms
/// `+0xDD8 = 1`, runs the stand helper with mode `1` and applies the damping.
///
/// # Original
/// - Ghidra: `FUN_80a87d50` at `0x80A87D50` (144 bytes)
/// - Symbol: `daEnItem_c::executeState_MeterDropMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87d50_FUN_80a87d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xEC` through the engine, writes `+0xDD8` and runs up to six
/// helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the float guard and the two timers are explicit.
pub unsafe fn execute_state_meter_drop_move(actor: usize) {
    if DaEnItem::at(actor).unk_dd8() == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    if DBaseActor::at(actor).speed().y() <= read_f32(crate::platform::rel(DAT_80B2E4B4)) {
        if DaEnItem::at(actor).unk_dd8() == 0 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
            DaEnItem::at(actor).set_unk_dd8(1);
        }
        call2(crate::platform::rel(0x80A8_5260), actor as u32, 1);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));
    }
}

/// Enters the hover or the launch variant selected by `+0xD98 == 3`.
///
/// The hover branch drops `+0xB0` by `32.0`, clears `+0xEC` and writes the
/// AABB `0/16/0/32` plus extents `272/272/96/96`. The other branch sets the
/// upward speed `3.0`, the `0x1C` timer, the release speed and the turn rate.
/// Both then run the contact test and [`calc_z_pos`]; the hover branch
/// finishes with the `-0.0625` animation step and the `-2.0` fall speed.
///
/// # Original
/// - Ghidra: `FUN_80a87de0` at `0x80A87DE0` (300 bytes)
/// - Symbol: `daEnItem_c::initializeState_CoinJump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87de0_FUN_80a87de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the state.
///
/// # Side effects
/// Many field writes; the contact test and the y selector are called.
///
/// # Safety
/// The actor and its motion words must be live.
///
/// # Confidence
/// high - both variants and every constant are explicit.
pub unsafe fn initialize_state_coin_jump(actor: usize) {
    if DaEnItem::at(actor).unk_d98() == 3 {
        let y = DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(DAT_80B2E6B0));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).pos().set_y(y);
        DActor::at(actor).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8))));
        DActor::at(actor).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 4)));
        DActor::at(actor).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 8)));
        DActor::at(actor).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4D8) + 12)));
        DActor::at(actor).set_unk_338(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        DActor::at(actor).set_unk_33c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        DActor::at(actor).set_unk_340(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
        DActor::at(actor).set_unk_344(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
    } else {
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5A8))));
        DaEnItem::at(actor).set_unk_dcc(0x1C);
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }

    crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor));
    DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
    DEn::at(actor).set_in_water(false);

    if DaEnItem::at(actor).unk_d98() == 3 {
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6BC))));
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DaEnItem::at(actor).set_unk_dcc(0x1C);
    }
}

/// Retires the hover state after its timer expires and awards the score.
///
/// Advances the yaw by `0x1000`, bubbles `+0xB0` by `12.0` while the hover
/// variant counts down, and on expiry selects `0x80060250` or `0x800B5180`
/// through the global byte `0x8042A21F`, requests the score effect through
/// `0x800E20A0` and retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a87f20` at `0x80A87F20` (252 bytes)
/// - Symbol: `daEnItem_c::executeState_CoinJump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87f20_FUN_80a87f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin-like item being retired.
///
/// # Side effects
/// Writes `+0x102`, `+0xB0`, `+0xDCC`, calls the score helpers and
/// `0x80162510`.
///
/// # Safety
/// The actor, the player array at `0x8042A1C8` and the effect manager must be
/// live.
///
/// # Confidence
/// high - the timer, the two score paths and the retire call are explicit.
pub unsafe fn execute_state_coin_jump(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let mut retire = false;
    let yaw = (DBaseActor::at(actor).angle().y() as u16).wrapping_add(0x1000);
    DBaseActor::at(actor).angle().set_y((yaw) as i16);

    if DaEnItem::at(actor).unk_d98() == 3 {
        if DaEnItem::at(actor).unk_dcc() == 0 {
            retire = true;
            DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5D0)));
        } else {
            let timer = DaEnItem::at(actor).unk_dcc() - 1;
            DaEnItem::at(actor).set_unk_dcc(timer);
        }
    } else if DaEnItem::at(actor).unk_dcc() == 0 {
        retire = true;
    } else {
        let timer = DaEnItem::at(actor).unk_dcc() - 1;
        DaEnItem::at(actor).set_unk_dcc(timer);
    }

    if retire {
        if platform::read_u8(DAT_8042A21F) == 0 {
            // observed: the export reads the word and narrows it to `char`.
            call1(FN_80060250, (DaEnItem::at(actor).owner_player() as u8) as u32);
        } else {
            call1(FN_800B5180, DaEnItem::at(actor).owner_player());
        }
        call6_f64x2(
            FN_800E20A0,
            read_f32(crate::platform::rel(DAT_80B2E4B4)) as f64,
            read_f32(crate::platform::rel(DAT_80B2E4B4)) as f64,
            platform::read_u32(DAT_8042A050),
            actor as u32,
            0,
            DaEnItem::at(actor).owner_player(),
        );
        call1(DELETE_REQUEST, actor as u32);
    }
}

/// Re-arms the drop when the `+0xDFE` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80a88040` at `0x80A88040` (72 bytes)
/// - Symbol: `daEnItem_c::executeState_ControlMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88040_FUN_80a88040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being re-armed.
///
/// # Side effects
/// Calls the `wait` clip, the reset helper and `0x80A85EF0`.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the single guard and the three calls are explicit.
pub unsafe fn execute_state_control_move(actor: usize) {
    if DaEnItem::at(actor).unk_dfe() != 0 {
        select_wait_clip_80a865e0(actor);
        crate::platform::in_frame(crate::platform::rel(0x80A8_5E10u32), || reset_item_motion_80a85e10(actor));
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }
}

/// Resets the motion words and installs the ground trigger box.
///
/// Clears `+0xF4`/`+0xFC`/`+0xE8`/`+0xEC`/`+0xF0`, sets the release speed and
/// the `-0.1875` animation step, `+0xDFA = 3`, `+0xDF4 = 0`, then builds the
/// trigger descriptor `+0xBD4` (`0x800, 0, 0`) and passes it to `0x8006D090`
/// with the read-only words `0x80B2E518`/`0x80B2E530`.
///
/// # Original
/// - Ghidra: `FUN_80a88090` at `0x80A88090` (164 bytes)
/// - Symbol: `daEnItem_c::initializeState_FreeDrop()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88090_FUN_80a88090.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being placed.
///
/// # Side effects
/// Many field writes, one trigger registration and the `+0x238` cache.
///
/// # Safety
/// The collision probe at `+0x1EC` and the two descriptor words must be
/// valid.
///
/// # Confidence
/// high - every store and the five call arguments are explicit.
pub unsafe fn initialize_state_free_drop(actor: usize) {
    DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
    DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
    DaEnItem::at(actor).set_unk_dfa(3);
    DaEnItem::at(actor).set_unk_df4(0);
    DaEnItem::at(actor).set_unk_bd4(0x800);
    DaEnItem::at(actor).set_unk_bd8(0);
    DaEnItem::at(actor).set_unk_bdc(0);
    call5(
        FN_8006D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        (actor + DaEnItem::OFFSET_UNK_BD4) as u32,
        crate::platform::rel(DAT_80B2E518) as u32,
        crate::platform::rel(DAT_80B2E530) as u32,
    );
    DActor::at(actor).bc().set_unk_4c(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
    DaEnItem::at(actor).set_state_timer(0);
}

/// Per-frame update of the placed state.
///
/// Counts `+0xD74` down; at zero it runs the fall helper, the base steps, the
/// stand helper with mode `0` and the damping.
///
/// # Original
/// - Ghidra: `FUN_80a88150` at `0x80A88150` (116 bytes)
/// - Symbol: `daEnItem_c::executeState_FreeDrop()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88150_FUN_80a88150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Decrements `+0xD74` and runs five helpers.
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the countdown and all five calls are explicit.
pub unsafe fn execute_state_free_drop(actor: usize) {
    if DaEnItem::at(actor).state_timer() != 0 {
        let timer = DaEnItem::at(actor).state_timer() - 1;
        DaEnItem::at(actor).set_state_timer(timer);
    }
    if DaEnItem::at(actor).state_timer() == 0 {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
        call2(crate::platform::rel(0x80A8_5260), actor as u32, 0);
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));
    }
}

/// Enters the placed state, split by item type `0xB`.
///
/// Type `0xB` sets the release speed, the turn rate, the pop phase `1`, the
/// `0x1E8` trigger (which carries no box words) and the `0x20` pop instead of
/// the `0x40` pop. Other types install the full trigger box and the `out2`
/// clip. Both share the `+0xD74 = 8` timer and the appear delay.
///
/// # Original
/// - Ghidra: `FUN_80a881d0` at `0x80A881D0` (288 bytes)
/// - Symbol: `daEnItem_c::initializeState_ObliquelyJumpMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a881d0_FUN_80a881d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the placed state.
///
/// # Side effects
/// Field writes, up to two trigger registrations and one `0x80A86600` call.
///
/// # Safety
/// The collision probe at `+0x1EC` and the class vtable must be live.
///
/// # Confidence
/// high - both type paths and every store are explicit.
pub unsafe fn initialize_state_obliquely_jump_move(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DaEnItem::at(actor).set_pop_phase(1);
        call5(
            FN_8006D090,
            (actor + DActor::OFFSET_BC) as u32,
            actor as u32,
            0,
            crate::platform::rel(DAT_80B2E524) as u32,
            0,
        );
        DActor::at(actor).bc().set_unk_4c(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E688))));
        DaEnItem::at(actor).set_pop_timer(0x20);
        DBaseActor::at(actor).pos().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5C8))));
    } else {
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DaEnItem::at(actor).set_unk_df4(0);
        DaEnItem::at(actor).set_unk_bd4(0x800);
        DaEnItem::at(actor).set_unk_bd8(0);
        DaEnItem::at(actor).set_unk_bdc(0);
        call5(
            FN_8006D090,
            (actor + DActor::OFFSET_BC) as u32,
            actor as u32,
            (actor + DaEnItem::OFFSET_UNK_BD4) as u32,
            crate::platform::rel(DAT_80B2E524) as u32,
            crate::platform::rel(DAT_80B2E530) as u32,
        );
        DActor::at(actor).bc().set_unk_4c(f32::from_bits(DBaseActor::at(actor).pos().x().to_bits()));
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        call1(crate::platform::rel(0x80A8_6600), actor as u32);
    }
    DaEnItem::at(actor).set_state_timer(8);
    DaEnItem::at(actor).set_appear_delay(2);
    DaEnItem::at(actor).set_appear_phase(0);
    DaEnItem::at(actor).set_unk_dac(2);
    DaEnItem::at(actor).set_unk_dbc(0);
}

/// Per-frame update of the moving item, split by item type.
///
/// Type `0xB` counts `+0xD74` down and runs the base, appear and pop steps.
/// Every other type applies the stand helper and reads three engine queries,
/// builds a four-bit mask and, when only bit `0` survives, arms the `wait`
/// clip and the landing/idle switch.
///
/// # Original
/// - Ghidra: `FUN_80a88300` at `0x80A88300` (384 bytes)
/// - Symbol: `daEnItem_c::executeState_ObliquelyJumpMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88300_FUN_80a88300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// Field writes and up to nine calls, including the address-only
/// `0x80A85260`, `0x80A85650` and `0x80A85590`.
///
/// # Safety
/// The actor, its ground probe `+0x1EC` and its class vtable must be live.
///
/// # Confidence
/// high - both paths and the four-bit mask are explicit.
pub unsafe fn execute_state_obliquely_jump_move(actor: usize) {
    if DaEnItem::at(actor).state_timer() != 0 {
        let timer = DaEnItem::at(actor).state_timer() - 1;
        DaEnItem::at(actor).set_state_timer(timer);
    }
    if DaEnItem::at(actor).state_timer() == 1 {
        call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
    }

    let ready = if DaEnItem::at(actor).item_type() == 0xB {
        DaEnItem::at(actor).state_timer() == 0
    } else {
        true
    };
    if ready {
        call1(crate::platform::rel(0x80A8_5650), actor as u32);
    }
    if DaEnItem::at(actor).unk_dbc() == 0 {
        call1(FN_8006CDE0, actor as u32);
        call1(FN_800955F0, actor as u32);
    }
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));

    if DaEnItem::at(actor).item_type() == 0xB {
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
    } else {
        let mut flags = 0u32;
        let mut carry = 0u32;
        if DaEnItem::at(actor).state_timer() == 0 {
            call2(crate::platform::rel(0x80A8_5260), actor as u32, 0);
            carry = call1(FN_80096F60, actor as u32);
            if call1(FN_80070CB0, (actor + DActor::OFFSET_BC) as u32) != 0 {
                flags = 1;
                DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            }
        }
        if call2(FN_8006EF40, (actor + DActor::OFFSET_BC) as u32, carry) != 0 {
            flags |= 2;
        }
        if call1(FN_80097050, actor as u32) != 0 {
            flags |= 4;
            DBaseActor::at(actor).speed().set_x(-DBaseActor::at(actor).speed().x());
        }
        if flags == 1 {
            select_wait_clip_80a865e0(actor);
            crate::platform::in_frame(crate::platform::rel(0x80A8_5D60u32), || set_item_gravity_state_80a85d60(actor));
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(actor));
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }
}

/// Chooses the launch velocity for item type `0xB` or for the bounce state.
///
/// Type `0xB` takes the y from [`calc_z_pos`] and either a randomised
/// horizontal/vertical pair (`0.5 + rand(0.5)`, `3.5 + rand(1.1) - 1.0`) when
/// `+0xDA8 == 0`, or the side-symmetric `1.8` tilt with `2.5` at `+0xEC`.
/// Other types use `0.3 + rand(0.7)` with `2.5 + rand(2.1)` on the randomised
/// path, or the `1.8` tilt with `3.4` on the fixed path. The chosen state is
/// then armed through [`initialize_state_obliquely_jump_move`].
///
/// # Original
/// - Ghidra: `FUN_80a88480` at `0x80A88480` (360 bytes)
/// - Symbol: `daEnItem_c::initializeState_BlockAppearMultiJumpUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88480_FUN_80a88480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose launch is chosen.
///
/// # Side effects
/// Writes `+0xB4`, `+0xE8`, `+0xEC`, `+0xF0`, `+0xD7C` and calls
/// [`initialize_state_obliquely_jump_move`]. The Ghidra GQR save/restore pseudo-ops are not real calls
/// and are omitted.
///
/// # Safety
/// The actor and its side byte `+0x348` must be readable.
///
/// # Confidence
/// medium - the flow is explicit, but the `0x800B2F10` jitter helper is
/// modelled from its call shape only.
pub unsafe fn initialize_state_block_appear_multi_jump_up(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
        let speed = read_f32(crate::platform::rel(DAT_80B2E5E4));
        if DaEnItem::at(actor).unk_da8() == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E59C)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E59C)) as f64 + jitter;
            if DActor::at(actor).facing() != 0 {
                x = -x;
            }
            let jitter2 = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E6D0)) as f64) as f64;
            DBaseActor::at(actor).speed().set_x(x as f32);
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed().set_y((read_f32(crate::platform::rel(DAT_80B2E5C4)) as f64 + jitter2) as f32 - read_f32(crate::platform::rel(DAT_80B2E590)));
            crate::platform::in_frame(crate::platform::rel(0x80A8_81D0u32), || initialize_state_obliquely_jump_move(actor));
            DaEnItem::at(actor).set_pop_timer(0x40);
            return;
        }
        let side = DActor::at(actor).facing() as usize;
        DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e6c0Record::at(crate::platform::rel(DAT_80B2E6C0)).entry(side)));
        DBaseActor::at(actor).speed().set_y(speed);
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    } else if DaEnItem::at(actor).unk_da8() == 0 {
        let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E678)) as f64) as f64;
        let mut x = read_f32(crate::platform::rel(DAT_80B2E6D4)) as f64 + jitter;
        if DActor::at(actor).facing() != 0 {
            x = -x;
        }
        let jitter2 = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E6D8)) as f64) as f64;
        DBaseActor::at(actor).speed().set_x(x as f32);
        DBaseActor::at(actor).speed().set_y((read_f32(crate::platform::rel(DAT_80B2E5E4)) as f64 + jitter2) as f32);
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    } else {
        let side = DActor::at(actor).facing() as usize;
        DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e6c8Record::at(crate::platform::rel(DAT_80B2E6C8)).entry(side)));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6DC))));
        DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
    }
    crate::platform::in_frame(crate::platform::rel(0x80A8_81D0u32), || initialize_state_obliquely_jump_move(actor));
}

/// Enters the bounce state, with a special path for item type `0xB`.
///
/// Type `0xB` drops `+0xB0` by `8.0`, sets the pop phase `2`, the twirl rate
/// `0.0625`, the `-0.046875` step, `+0xDF2` from the side byte and the `0x10`
/// timer. The other types use `0.3 + rand(0.7)` on the randomised path or the
/// side-symmetric `2.0` tilt, then run the state entry and the damped contact.
///
/// # Original
/// - Ghidra: `FUN_80a88610` at `0x80A88610` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88610_FUN_80a88610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the bounce.
///
/// # Side effects
/// Many field writes, the `0x800B2F10` jitter calls, [`initialize_state_obliquely_jump_move`] and the
/// contact test.
///
/// # Safety
/// The actor, its side byte and the `0x8042C1B8` multiplier must be valid.
///
/// # Confidence
/// medium - the flow is explicit, but the jitter helper is modelled from its
/// call shape only.
pub unsafe fn initialize_state_block_appear_multi_jump_down(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        DBaseActor::at(actor).pos().set_y(DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(DAT_80B2E58C)));
        DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
        DaEnItem::at(actor).set_unk_dac(3);
        DaEnItem::at(actor).set_pop_phase(2);
        DaEnItem::at(actor).set_appear_delay(2);
        DaEnItem::at(actor).set_appear_phase(0);
        DaEnItem::at(actor).set_unk_dbc(1);
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E67C))));
        DBaseActor::at(actor).set_accel(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E684))));
        DaEnItem::at(actor).set_go_left(DActor::at(actor).facing());
        DaEnItem::at(actor).set_state_timer(0x10);

        let tilt = read_f32(crate::platform::rel(DAT_80B2E680));
        if DaEnItem::at(actor).unk_da8() == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E59C)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E680)) as f64 + jitter;
            if DActor::at(actor).facing() != 0 {
                x = -x;
            }
            DBaseActor::at(actor).speed().set_x(x as f32);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5E0))));
            DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DaEnItem::at(actor).set_pop_timer(0x40);
        } else {
            let side = DActor::at(actor).facing() as usize;
            DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e6e0Record::at(crate::platform::rel(DAT_80B2E6E0)).entry(side)));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DBaseActor::at(actor).speed_target().set_y(tilt);
            DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
            DaEnItem::at(actor).set_pop_timer(0x20);
        }
    } else {
        if DaEnItem::at(actor).unk_da8() == 0 {
            let jitter = call1_f64_ret_f32(0x800B_2F10, read_f32(crate::platform::rel(DAT_80B2E678)) as f64) as f64;
            let mut x = read_f32(crate::platform::rel(DAT_80B2E6D4)) as f64 + jitter;
            if DActor::at(actor).facing() != 0 {
                x = -x;
            }
            DBaseActor::at(actor).speed().set_x(x as f32);
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        } else {
            let side = DActor::at(actor).facing() as usize;
            DBaseActor::at(actor).speed().set_x(f32::from_bits(crate::game::layouts::Dat80b2e6e8Record::at(crate::platform::rel(DAT_80B2E6E8)).entry(side)));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E670))));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_81D0u32), || initialize_state_obliquely_jump_move(actor));
        if crate::platform::in_frame(crate::platform::rel(0x80A8_6420u32), || check_water(actor)) {
            let half = read_f32(crate::platform::rel(DAT_80B2E59C));
            let scaled = half * read_f32(DAT_8042C1B8);
            let speed = DBaseActor::at(actor).speed().y() * half;
            DBaseActor::at(actor).speed_target().set_y(DBaseActor::at(actor).speed_target().y() * half);
            DBaseActor::at(actor).set_gravity(scaled);
            DBaseActor::at(actor).speed().set_y(speed);
        }
        DaEnItem::at(actor).set_unk_dac(3);
    }
}

/// Dispatches the per-frame update between the `0xB` and the generic paths.
///
/// Type `0xB` runs the timer, base, appear and pop steps directly; every other
/// type forwards to [`execute_state_obliquely_jump_move`] with the same actor.
///
/// # Original
/// - Ghidra: `FUN_80a88810` at `0x80A88810` (164 bytes)
/// - Symbol: `daEnItem_c::executeState_BlockAppearMultiJumpDown()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88810_FUN_80a88810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item being updated.
///
/// # Side effects
/// The `0xB` path runs five helpers; the other path forwards to
/// [`execute_state_obliquely_jump_move`].
///
/// # Safety
/// The actor and its class vtable must be live.
///
/// # Confidence
/// high - the type guard and both paths are explicit.
pub unsafe fn execute_state_block_appear_multi_jump_down(actor: usize) {
    if DaEnItem::at(actor).item_type() == 0xB {
        if DaEnItem::at(actor).state_timer() != 0 {
            let timer = DaEnItem::at(actor).state_timer() - 1;
            DaEnItem::at(actor).set_state_timer(timer);
        }
        if DaEnItem::at(actor).state_timer() == 1 {
            call1(crate::platform::rel(0x80A8_5EF0), actor as u32);
        }
        if DaEnItem::at(actor).state_timer() == 0 {
            call1(crate::platform::rel(0x80A8_5650), actor as u32);
        }
        if DaEnItem::at(actor).unk_dbc() == 0 {
            call1(FN_8006CDE0, actor as u32);
            call1(FN_800955F0, actor as u32);
        }
        crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(actor));
        crate::platform::in_frame(crate::platform::rel(0x80A8_6750u32), || run_item_pop_phases_80a86750(actor));
    } else {
        crate::platform::in_frame(crate::platform::rel(0x80A8_8300u32), || execute_state_obliquely_jump_move(actor));
    }
}

/// Enters the hover variant that keeps the actor above the owner.
///
/// The `+0xD98 == 3` branch drops `+0xB0` by `80.0`, writes the AABB
/// `0/16/0/32` and extents `272/272/96/96`, then runs the ground probe with
/// scale `1.0` and the y selector. The other branch rises by `16.0`, sets the
/// upward speed `3.0`, the `0x1C` timer and the release speed. Both finish
/// with the `-0.0625` step and the `-2.0` fall speed when the hover variant is
/// active.
///
/// # Original
/// - Ghidra: `FUN_80a888c0` at `0x80A888C0` (324 bytes)
/// - Symbol: `daEnItem_c::initializeState_BigCoinJump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a888c0_FUN_80a888c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item entering the state.
///
/// # Side effects
/// Many field writes, the ground probe and the y selector.
///
/// # Safety
/// The actor and its motion words must be live.
///
/// # Confidence
/// high - both variants and every constant are explicit.
pub unsafe fn initialize_state_big_coin_jump(actor: usize) {
    if DaEnItem::at(actor).unk_d98() == 3 {
        let y = DBaseActor::at(actor).pos().y() - read_f32(crate::platform::rel(DAT_80B2E628));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).pos().set_y(y);
        DActor::at(actor).visible_offset().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8))));
        DActor::at(actor).visible_offset().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 4)));
        DActor::at(actor).visible_size().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 8)));
        DActor::at(actor).visible_size().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4E8) + 12)));
        DActor::at(actor).set_unk_338(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        DActor::at(actor).set_unk_33c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B4))));
        DActor::at(actor).set_unk_340(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
        DActor::at(actor).set_unk_344(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6B8))));
    } else {
        let y = DBaseActor::at(actor).pos().y() + read_f32(crate::platform::rel(DAT_80B2E5AC));
        DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5A8))));
        DaEnItem::at(actor).set_unk_dcc(0x1C);
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B4))));
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E5B0))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DBaseActor::at(actor).pos().set_y(y);
    }

    call3_f64(
        WATER_MOVE,
        read_f32(crate::platform::rel(DAT_80B2E590)) as f64,
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    DBaseActor::at(actor).pos().set_z(calc_z_pos(actor));
    DEn::at(actor).set_in_water(false);

    if DaEnItem::at(actor).unk_d98() == 3 {
        DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6BC))));
        DBaseActor::at(actor).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E590))));
        DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E6A8))));
        DBaseActor::at(actor).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2E4B4))));
        DaEnItem::at(actor).set_unk_dcc(0x1C);
    }
}

/// Advances the yaw and adds ten to the player counter when the timer expires.
///
/// The counter lives at `0x80354EA0`; the player index at `+0xD90` selects a
/// word in the table at `0x80354E60`, which in turn selects the counter slot.
/// The state then switches to the BSS record `0x80B73AF8`.
///
/// # Original
/// - Ghidra: `FUN_80a88a20` at `0x80A88A20` (160 bytes)
/// - Symbol: `daEnItem_c::executeState_BigCoinJump()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88a20_FUN_80a88a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - coin-like item being updated.
///
/// # Side effects
/// Advances `+0x102`, decrements `+0xDCC`, adds ten to a `main.dol` counter and
/// changes state.
///
/// # Safety
/// The player table at `0x80354E60` and the class vtable must be valid.
///
/// # Confidence
/// medium - the two `main.dol` tables are address-only; their element types are
/// `// unknown:`.
pub unsafe fn execute_state_big_coin_jump(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let yaw = (DBaseActor::at(actor).angle().y() as u16).wrapping_add(0x1000);
    DBaseActor::at(actor).angle().set_y((yaw) as i16);

    if DaEnItem::at(actor).unk_dcc() == 0 {
        let player = DaEnItem::at(actor).owner_player() as i32;
        let slot = platform::read_i32(player as usize * 4 + DAT_80354E60);
        let counter = platform::read_i32(slot as usize * 4 + DAT_80354EA0);
        platform::write_i32(slot as usize * 4 + DAT_80354EA0, counter + 10);
        switch_state(actor, crate::platform::rel(STATE_80B73AF8));
    } else {
        let timer = DaEnItem::at(actor).unk_dcc() - 1;
        DaEnItem::at(actor).set_unk_dcc(timer);
    }
}

/// Copies the owner position and velocity, then updates the item height.
///
/// When the player query `0x80162590` resolves, the actor position
/// `+0xAC..+0xB4` is overwritten from owner `+0x8E0..+0x8E8` and the three
/// velocity words `+0xDC/+0xE0/+0xE4` from owner `+0x8F8`. If the item is
/// still attached (`0x80A85650` non-zero), the `0x800B1100` effect/score
/// request runs with the two words at `+0xC00`/`+0xC04`. The tail takes the y
/// from [`calc_z_pos`], adding `80.0` when no player carries the item.
///
/// # Original
/// - Ghidra: `FUN_80a88d50` at `0x80A88D50` (204 bytes)
/// - Symbol: `daEnItem_c::executeState_AkoyaLinkWait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88d50_FUN_80a88d50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item following the owner.
///
/// # Side effects
/// Copies eight words, may run `0x800B1100`, `0x80A85520` and `0x80A85590`,
/// and writes `+0xB4`.
///
/// # Safety
/// The owner object and the `main.dol` player array must be live.
///
/// # Confidence
/// medium - the `0x800B1100` argument roles are inferred from the call shape.
pub unsafe fn execute_state_akoya_link_wait(actor: usize) {
    // observed: `0x80A88D64 bl 0x80162590` runs with r3 still holding the actor
    // (the prologue only does `mr r31,r3`), and the callee's first instruction
    // is `lwz r3,0x10(r3)`; the query therefore takes `this`.
    let owner = call1(FN_80162590, actor as u32) as usize;
    if owner != 0 {
        DBaseActor::at(actor).pos().set_x(f32::from_bits(DaEnItemOwner::at(owner).unk_8e0()));
        DBaseActor::at(actor).pos().set_y(f32::from_bits(DaEnItemOwner::at(owner).unk_8e4()));
        DBaseActor::at(actor).pos().set_z(f32::from_bits(DaEnItemOwner::at(owner).unk_8e8()));
        let velocity = DaEnItemOwner::at(owner).unk_8f8();
        DBaseActor::at(actor).scale().set_x(f32::from_bits(velocity));
        DBaseActor::at(actor).scale().set_y(f32::from_bits(velocity));
        DBaseActor::at(actor).scale().set_z(f32::from_bits(velocity));

        if call1(crate::platform::rel(0x80A8_5650), actor as u32) != 0 {
            call5_f64x2(
                FN_800B1100,
                DaEnItem::at(actor).unk_c00() as f64,
                DaEnItem::at(actor).unk_c04() as f64,
                platform::read_u32(DAT_80429F30),
                platform::read_u8(platform::read_u32(DAT_8042A1C8) as usize + 0x120E) as u32,
                1,
            );
        }
        call1(crate::platform::rel(0x80A8_5520), actor as u32);
        call1(crate::platform::rel(0x80A8_5590), actor as u32);
    }

    let release_y = calc_z_pos(actor);
    DBaseActor::at(actor).pos().set_z(release_y);
    if DActor::at(actor).layer() == 0 {
        DBaseActor::at(actor).pos().set_z(release_y + read_f32(crate::platform::rel(DAT_80B2E628)));
    }
}

// ---------------------------------------------------------------------------
// 29. Wave 26: two `daEnItem_c` helpers next to the wave-25 run
// ---------------------------------------------------------------------------
//
// These two addresses sit between the wave-24 and wave-25 blocks and were the
// only complete, untranslated exports in that range. They reuse
// [`select_item_clip_80a86540`], which wave 25 already translated.

/// Binds the `out2` clip (`index 1`) through [`select_item_clip_80a86540`].
///
/// # Original
/// - Ghidra: `FUN_80a86600` at `0x80A86600` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86600_FUN_80a86600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` actor.
///
/// # Side effects
/// Rebinds `+0x804` and writes `+0xD88`.
///
/// # Safety
/// The clip tables and the animation block must be valid.
///
/// # Confidence
/// high - a single tail call with a literal index.
pub unsafe fn call_select_item_clip_80a86600(actor: usize) {
    select_item_clip_80a86540(actor, 1);
}

/// Binds the `out3` clip (`index 2`), raises the "held" byte and clears the
/// fall timer.
///
/// `+0xE02 = 0x1A`, `+0xD78 = 0`, then the position height `+0xB0` is copied
/// from `+0xD50`.
///
/// # Original
/// - Ghidra: `FUN_80a86b00` at `0x80A86B00` (72 bytes)
/// - Symbol: `daEnItem_c::initializeState_DownMove()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86b00_FUN_80a86b00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnItem_c` actor.
///
/// # Side effects
/// Rebinds `+0x804`, writes `+0xD88`, `+0xE02`, `+0xD78` and `+0xB0`.
///
/// # Safety
/// The clip tables, `+0xD50` and the animation block must be valid.
///
/// # Confidence
/// high - the call, the two constants and the copied height are explicit.
pub unsafe fn initialize_state_down_move(actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x80A8_6540u32), || select_item_clip_80a86540(actor, 2));
    DaEnItem::at(actor).set_appear_delay(0x1A);
    DaEnItem::at(actor).set_appear_phase(0);
    DBaseActor::at(actor).pos().set_y(DaEnItem::at(actor).spawn_y());
}

/// Reports whether the actor's fade byte differs from its recorded target.
///
/// # Original
/// - Ghidra: `FUN_80a85610` at `0x80A85610` (64 bytes)
/// - Extent: `0x80A85610..0x80A85650` (64 bytes), closing `blr` at `0x80A8564C`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85610_FUN_80a85610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Returns
/// `1` when the `+0xBEC` word is zero, when `+0xDFF` is `-1`, or when it
/// differs from `+0xE03`; `0` only when both bytes are valid and equal.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the two signed-byte loads and the `(a-b)|(b-a)` sign test are the
/// whole body. The extent in `functions.tsv` (100 bytes) includes the next
/// prologue; the reachable span ends at the second `blr` (64 bytes).
pub unsafe fn check_item_player_bytes_80a85610(actor: usize) -> u32 {
    if DaEnItem::at(actor).unk_bec() != 0 {
        let other = DaEnItem::at(actor).unk_dff() as i8 as i32;
        if other != -1 {
            let own = DaEnItem::at(actor).unk_e03() as i8 as i32;
            return (own.wrapping_sub(other) | other.wrapping_sub(own)) as u32 >> 0x1F;
        }
    }
    1
}

/// Counts down the `+0xDD4` hold while the `+0xDD6` latch is set.
///
/// # Original
/// - Ghidra: `FUN_80a85c30` at `0x80A85C30` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85c30_FUN_80a85c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Side effects
/// Decrements `+0xDD4` when it is non-zero; when it reaches zero it clears the
/// `+0xDD6` latch.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the three guards and the two stores are literal.
pub unsafe fn count_down_item_hold_80a85c30(actor: usize) {
    if DaEnItem::at(actor).unk_dd6() == 0 {
        return;
    }
    let count = DaEnItem::at(actor).unk_dd4();
    if count != 0 {
        DaEnItem::at(actor).set_unk_dd4(count - 1);
    }
    if DaEnItem::at(actor).unk_dd4() != 0 {
        return;
    }
    DaEnItem::at(actor).set_unk_dd6(0);
}

/// Turns a zero random stamp into `1` and returns the value minus one.
///
/// # Original
/// - Ghidra: `FUN_80a86510` at `0x80A86510` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86510_FUN_80a86510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x8005FEF0() - 1`, or `0` when the stamp is zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// The stamp helper must be callable.
///
/// # Confidence
/// high - the clamp and the subtraction are the whole body.
pub unsafe fn get_player_count_minus_one_80a86510() -> i32 {
    let value = call0_ret_u32(W124_FN_8005FEF0) as i32;
    let value = if value == 0 { 1 } else { value };
    value - 1
}

// --- 121b. `0x80A80000` bucket rows ----------------------------------------

/// Re-arms the `+0x17C` gate word and registers the `+0x148` collision area.
///
/// # Original
/// - Ghidra: `FUN_80a85ef0` at `0x80A85EF0` (20 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85ef0_FUN_80a85ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x17C` is the flag word and `+0x148` the collision
///   area.
///
/// # Side effects
/// Sets bit `0x8000` of `+0x17C`, then tail-branches to the `main.dol`
/// collision-area register `0x8008C330(this + 0x148)`.
///
/// # Safety
/// The actor and its collision area must be live.
///
/// # Confidence
/// high - the `ori r0,r0,0x8000` store and the tail branch are literal; the REL
/// import table names the callee as `0x8008C330`, the register counterpart of
/// the ledgered `0x8008C380`.
pub unsafe fn arm_item_collision_80a85ef0(this: usize) {
    DActor::at(this).cc().set_unk_34(DActor::at(this).cc().unk_34() | 0x8000);
    let _ = call1(W139_FN_8008C330, (this + DActor::OFFSET_CC) as u32);
}

/// Effect-band thunk with a signed player byte (`+0xDFF`).
///
/// # Original
/// - Ghidra: `FUN_80a863d0` at `0x80A863D0` (36 bytes)
/// - Symbol: `daEnItem_c::playGetItemQuake()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a863d0_FUN_80a863d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xDFF` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8B00` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0xDFF)`, `r5 = 7`, `r6 = 2`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// high - the nine words are decoded from the ELF and the tail branch is
/// confirmed by the REL import addend `0x800D8B00`.
pub unsafe fn play_get_item_quake(this: usize) {
    let player = DaEnItem::at(this).unk_dff() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    let _ = call6(W139_FN_800D8B00, object, player, 7, 2, 0, 0);
}

/// Effect-band thunk with row `0` and no band bits.
///
/// # Original
/// - Ghidra: `FUN_80a86400` at `0x80A86400` (32 bytes)
/// - Symbol: `daEnItem_c::startGetItemShock()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a86400_FUN_80a86400.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xDFF` is the player byte.
///
/// # Side effects
/// Tail-branches to `0x800D8D30` with `r3 = *(u32*)0x8042A008`,
/// `r4 = (i8)*(u8*)(this+0xDFF)` and `r5 = r6 = r7 = 0`.
///
/// # Safety
/// The shared display object must exist.
///
/// # Confidence
/// medium - the instruction sequence and the `0x800D8D30` tail target (REL
/// import addend) are exact, but the callee has no `main.dol` export, so its
/// role is inferred from its position after `FUN_800d8c60` and its identical
/// `extsb.` player test.
pub unsafe fn start_get_item_shock(this: usize) {
    let player = DaEnItem::at(this).unk_dff() as i8 as i32 as u32;
    let object = platform::read_u32(W139_DAT_8042A008);
    // observed: the callee saves only r3..r6, so the r7 fill is documented but
    // not read; it is kept to mirror the shared call shape.
    let _ = call5(W139_FN_800D8D30, object, player, 0, 0, 0);
}

// --- 127b.2 `0x80A85650` one-shot shot resolver ------------------------------

/// A player takes the item; when he cannot change just now the item stays.
///
/// The request is armed by `+0xBEC != 0` and a slot other than `-1` at
/// `+0xDFF`. After resolving the player with `0x8005F900`, a dead player
/// disarms the request. State `+0xDCA == 6` always consumes the shot and state
/// `2` consumes it through the player's `+0x3D8` slot; every other state maps
/// its id to the player kind that must match, selects a clip index and either
/// reports a direct hit (`2`) or asks `0x80145AC0` for a generic one (`1`).
///
/// # Original
/// - Ghidra: `FUN_80a85650` at `0x80A85650` (976 bytes)
/// - Symbol: `daEnItem_c::collectItem()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85650_FUN_80a85650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the shooter; `+0xBEC` the request word, `+0xDFF` the `s8` player
///   slot, `+0xDCA` the requesting state id.
///
/// # Returns
/// `1` when the request was consumed, `0` when it was disarmed or ignored.
///
/// # Side effects
/// May clear `+0xBEC` and `+0xDFF`, plays SE `0x116` through `0x80198C30`, and
/// calls `0x800E24B0`/`0x800A7860`/`0x80162510` plus [`play_get_item_quake`],
/// [`start_get_item_shock`] and [`play_get_item_effect`].
///
/// # Safety
/// `this`, the player object and the player's vtable must be valid.
///
/// # Confidence
/// high - the guard pair, the six state arms, the `kind`-to-clip table and both
/// hit values are literal; only the `0x8005F900` slot argument is inferred from
/// the `extsb` staged in `r3` at `0x80A85680`.
pub unsafe fn collect_item(this: usize) -> u32 {
    if DaEnItem::at(this).unk_bec() == 0 {
        return 0;
    }
    let slot = DaEnItem::at(this).unk_dff() as i8;
    if slot == -1 {
        return 0;
    }

    let player = call1(W145_FN_8005F900, slot as u32) as usize;
    if call1(W145_FN_8004DD00, player as u32) != 0 {
        DaEnItem::at(this).set_unk_bec(0);
        DaEnItem::at(this).set_unk_dff(0xFF);
        return 0;
    }

    let state = DaEnItem::at(this).item_type();
    if state == 6 {
        play_get_item_quake(this);
        w144_actor_vcall(player as u32, 0x418);
        call4(
            W145_FN_800E24B0,
            platform::read_u32(DAT_8042A050),
            8,
            slot as u32,
            1,
        );
        crate::platform::in_frame(crate::platform::rel(0x80A8_55A0u32), || play_get_item_effect(this));
        call1(DELETE_REQUEST, this as u32);
        return 1;
    }

    if w144_actor_vcall(player as u32, 0xE0) != 0 {
        DaEnItem::at(this).set_unk_bec(0);
        DaEnItem::at(this).set_unk_dff(0xFF);
        return 0;
    }

    if state == 2 {
        play_get_item_quake(this);
        let target = call1(W145_FN_8005FB90, slot as u32) as usize;
        if target != 0 {
            let vtable = platform::read_u32(target + DBase::OFFSET_VPTR) as usize;
            let slot_fn = platform::read_u32(vtable + 0x3D8) as usize;
            call3(slot_fn, target as u32, 0, 0x294);
        }
        call4(
            W145_FN_800E24B0,
            platform::read_u32(DAT_8042A050),
            4,
            slot as u32,
            1,
        );
        call2(
            W145_FN_800A7860,
            platform::read_u32(DAT_80429F10),
            slot as u32,
        );
        crate::platform::in_frame(crate::platform::rel(0x80A8_55A0u32), || play_get_item_effect(this));
        call1(DELETE_REQUEST, this as u32);
        return 1;
    }

    // observed: `lwz` of the word at `player+0x14E0`, then `extsb` of its low
    // byte; that byte is the player kind.
    let kind = (DAcPy::at(player).unk_14e0() as u8 as i8) as i32;
    let mut index: u32 = 6;
    let mut hit: u32 = 0;

    if state == 0xB {
        if kind == 4 {
            index = 2;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 4) != 0 {
            hit = 1;
        }
    } else if state == 0xE {
        if kind == 5 {
            index = 3;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 5) != 0 {
            hit = 1;
        }
    } else if state == 1 {
        if kind == 2 {
            index = 1;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 2) != 0 {
            hit = 1;
        }
    } else if state == 4 {
        if kind == 6 {
            index = 5;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 6) != 0 {
            hit = 1;
        }
    } else if state == 0 {
        if kind == 1 || kind == 2 || ((kind as u32).wrapping_sub(4) & 0xFF) < 3 {
            index = 0;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 1) != 0 {
            hit = 1;
        }
    } else if state == 0xD {
        if kind == 3 {
            index = 4;
            hit = 2;
        } else if call2(W145_FN_80145AC0, player as u32, 3) != 0 {
            hit = 1;
        }
    }

    if hit == 0 {
        return 0;
    }

    if hit == 2 && index != 6 {
        play_get_item_quake(this);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (this + DBaseActor::OFFSET_POS) as u32,
        );
        call4(
            0x8019_8C30,
            platform::read_u32(SOUND_MAP),
            0x116,
            position.as_mut_ptr() as u32,
            0,
        );
    }

    if hit == 1 {
        start_get_item_shock(this);
        call2(
            W145_FN_800A7860,
            platform::read_u32(DAT_80429F10),
            slot as u32,
        );
    }

    call4(
        W145_FN_800E24B0,
        platform::read_u32(DAT_8042A050),
        4,
        slot as u32,
        1,
    );
    crate::platform::in_frame(crate::platform::rel(0x80A8_55A0u32), || play_get_item_effect(this));
    call1(DELETE_REQUEST, this as u32);
    1
}

// --- 128c.3 `0x80A87030` item-actor swim bob --------------------------------

/// Bobs the floating item actor on the water surface with the one `qr3` read.
///
/// With the `+0xDD6` latch set the whole swim/ground section is skipped. On the
/// surface (`+0xDA0` non-zero) the body compares `water_level - 8.0` against
/// `+0xB0`, adds the global drift to x and writes
/// `level - 8.0 - 4.0 + 4.0 * sin16((f32)(u16)+0xDF0 / 256)`, advancing the
/// angle by `0x400` (1/16 turn). On the ground it consumes the `0x80096E60`
/// flags: bit 0 arms `+0xDF3`, zeroes the fall speeds and, when the previous
/// frame was airborne, runs the smoke and burst stages; bit 1 sets the sink
/// speed `-1.0`. The collected-actor probe `0x80065110` retires the actor.
///
/// # Original
/// - Ghidra: `FUN_80a87030` at `0x80A87030` (732 bytes)
/// - Symbol: `daEnItem_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a87030_FUN_80a87030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the item actor; `+0xAC`/`+0xB0`/`+0xB4` position, `+0xE8`/`+0xEC`
///   fall speeds, `+0xD94`/`+0xD9C`/`+0xDA0`/`+0xDA4` state words, `+0xD6C` the
///   burst timer, `+0xDCA` the state id, `+0xDCC` the splash timer, `+0xDD6` the
///   hold latch, `+0xDF0` the bob angle, `+0xDF3`/`+0xDF4` the ground latches and
///   `+0xE04` the input latch.
///
/// # Side effects
/// Writes the position and up to eight state words, may play the burst/splash
/// stages and may switch to `0x80B737B8` through the `+0xD4` slot.
///
/// # Safety
/// The actor, its class vtable and the two `main.dol` manager objects must be
/// live.
///
/// # Confidence
/// high - the single `qr3` site is the `(f32)(u16)` widen pinned by
/// `docs/REL_ELF_MAPPING.md`; every other branch, step and constant is literal.
/// The export's `+0xE04 != 0 || +0xDF4 == 0` test is kept (the specification's
/// "and" reading is wrong; `0x80A873C0` carries the identical branch).
pub unsafe fn execute_state_wait_80a87030(this: usize) {
    call1(FN_8006CDE0, this as u32);
    call1(FN_800955F0, this as u32);
    count_down_item_hold_80a85c30(this);
    crate::platform::in_frame(crate::platform::rel(0x80A8_5F10u32), || run_item_appear_phase_80a85f10(this));

    let zero = read_f32(crate::platform::rel(W146_F32_80B2E4B4));
    let mut armed = false;

    if DaEnItem::at(this).unk_dd6() == 0 {
        if DaEnItem::at(this).unk_da0() != 0 {
            let level = read_f32(platform::read_u32(DAT_80429DD0) as usize + 0x8FEC4)
                - read_f32(crate::platform::rel(W146_F32_80B2E58C));
            if level >= DBaseActor::at(this).pos().y() {
                DBaseActor::at(this).speed().set_y(zero);
                DBaseActor::at(this).speed().set_x(zero);
                DBaseActor::at(this).pos().set_x(DBaseActor::at(this).pos().x()
                        + read_f32(platform::read_u32(DAT_8042A100) as usize + 0x8C0));
                // observed: the `qr3` load at `0x80A870F8` is one unsigned
                // halfword (`GQR3 = 0x00050005`, `W = 1`, `I = 3`), so
                // `psq_l f1,0(r4),1,qr3` is `f1 = (f32)*(u16 *)r4`.
                let angle = DaEnItem::at(this).unk_df0();
                let phase = angle as f32 * read_f32(crate::platform::rel(W146_F32_80B2E6A4));
                let amplitude = read_f32(crate::platform::rel(W146_F32_80B2E5C0));
                DBaseActor::at(this).pos().set_y((level - amplitude) + amplitude * w141_sin16(phase));
                DaEnItem::at(this).set_unk_df0(angle.wrapping_add(0x400));
            }
        } else {
            let flags = call1(EN_BG_CHECK, this as u32);
            crate::platform::in_frame(crate::platform::rel(0x80A8_6160u32), || spawn_item_quicksand_splash_80a86160(this));
            if flags & 1 != 0 {
                armed = true;
                DaEnItem::at(this).set_unk_df3(1);
                DBaseActor::at(this).speed().set_y(zero);
                DBaseActor::at(this).speed().set_x(zero);
                if DaEnItem::at(this).unk_e04() != 0
                    || DaEnItem::at(this).unk_df4() == 0
                {
                    crate::platform::in_frame(crate::platform::rel(0x80A8_6070u32), || spawn_item_landing_smoke_80a86070(this));
                    select_wait_clip_80a865e0(this);
                }
            }
            DaEnItem::at(this).set_unk_e04(0);
            if flags & 2 != 0 {
                DBaseActor::at(this).speed().set_y(read_f32(crate::platform::rel(W146_F32_80B2E5E8)));
            }
            if (DaEnItem::at(this).item_type() as i16) == 14 && armed {
                if DaEnItem::at(this).unk_d6c() != 0 {
                    DaEnItem::at(this).set_unk_d6c(DaEnItem::at(this).unk_d6c() - 1);
                }
                if DaEnItem::at(this).unk_d6c() == 0 {
                    switch_state(this, crate::platform::rel(W146_STATE_80B737B8));
                }
            }
            crate::platform::in_frame(crate::platform::rel(0x80A8_6470u32), || update_item_water_motion_80a86470(this));
            if DaEnItem::at(this).unk_df3() == 0 && DaEnItem::at(this).follow_mode() == 2 {
                crate::platform::in_frame(crate::platform::rel(0x80A8_5CD0u32), || shift_item_by_parent_x_80a85cd0(this));
            }
        }

        if call1(HASAMARE_BG_CHECK, this as u32) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x80A8_5A20u32), || spawn_item_burst_80a85a20(this));
            return;
        }
    }

    if DaEnItem::at(this).unk_da0() == 0 {
        DBaseActor::at(this).pos().set_z(calc_z_pos(this));
    }

    if DaEnItem::at(this).unk_d94() == 3 {
        if DaEnItem::at(this).unk_d9c() == 0 {
            if DBaseActor::at(this).speed().y() <= zero {
                arm_item_collision_80a85ef0(this);
                DaEnItem::at(this).set_unk_d94(1);
            }
        } else {
            if DaEnItem::at(this).unk_dcc() != 0 {
                DaEnItem::at(this).set_unk_dcc(DaEnItem::at(this).unk_dcc().wrapping_sub(1));
            }
            if DaEnItem::at(this).unk_dcc() == 1 {
                arm_item_collision_80a85ef0(this);
                DaEnItem::at(this).set_unk_d94(1);
            }
        }
    }

    call_indirect_80a85590(this);
    crate::platform::in_frame(crate::platform::rel(0x80A8_5520u32), || boost_item_speed_80a85520(this));
    if crate::platform::in_frame(crate::platform::rel(0x80A8_5650u32), || collect_item(this)) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A8_5AD0u32), || destroy_item_on_probe_80a85ad0(this));
    }
    DaEnItem::at(this).set_unk_df4(armed as u8);
}

// --- 131b.12 `0x80A88BC0` 10-segment spiral position solver (`qr3`) ---------

/// Decays the scroll, advances the phase and solves the ten spiral positions.
///
/// `+0xD60` loses `0.25` per frame down to a `0.0` floor and is added to the
/// phase `+0xD5C`. Each of the ten `u16` angles at `+0xDDC + i*2` (two `qr3`
/// loads of the same halfword) is scaled by `1/256` and used as the radian
/// argument of the cosine/sine pair; the solved point is
/// `(this + phase*cos, this.y + phase*sin + 16.0, this.z + 20.0)` written to
/// `+0xC24 + i*0xC`, which is exactly the array [`update_item_ten_models_80a84a00`] renders. When
/// the scroll has stopped the `+0xDDA` countdown is decremented and the actor is
/// disposed at zero.
///
/// # Original
/// - Ghidra: `FUN_80a88bc0` at `0x80A88BC0` (368 bytes)
/// - Symbol: `daEnItem_c::executeState_BigCoinBreak()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a88bc0_FUN_80a88bc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spiral actor; `+0xAC..+0xB4` origin, `+0xD5C` phase, `+0xD60`
///   scroll, `+0xDDA` countdown, `+0xDDC` the ten `u16` angles, `+0xC24` the
///   solved positions.
///
/// # Side effects
/// Writes the scroll, the phase and ten position triples; may dispose the actor.
///
/// # Safety
/// `this` must be the allocated actor; the angle and position arrays must hold
/// ten entries.
///
/// # Confidence
/// high - both `psq_l ...,1,qr3` sites are the unsigned-halfword widen pinned by
/// `GQR3 = 0x00050005`, the `1/256`, `16.0` and `20.0` constants are literal,
/// and the `y` term adds `16.0` after the single-precision narrowing exactly as
/// the export shows.
pub unsafe fn execute_state_big_coin_break(this: usize) {
    let zero = read_f32(crate::platform::rel(0x80B2_E4B4));
    let scroll = DaEnItem::at(this).unk_d60() - read_f32(crate::platform::rel(0x80B2_E5DC));
    DaEnItem::at(this).set_unk_d60(scroll);
    if scroll < zero {
        DaEnItem::at(this).set_unk_d60(zero);
    }
    DaEnItem::at(this).set_unk_d5c(DaEnItem::at(this).unk_d5c() + DaEnItem::at(this).unk_d60());

    let unit = read_f32(crate::platform::rel(0x80B2_E6A4));
    let y_offset = read_f32(crate::platform::rel(0x80B2_E5AC));
    let z_offset = read_f32(crate::platform::rel(0x80B2_E6F0));
    let origin_x = DBaseActor::at(this).pos().x();
    let origin_y = DBaseActor::at(this).pos().y();
    let origin_z = DBaseActor::at(this).pos().z();

    for i in 0..10usize {
        // observed: the same halfword is staged twice (once per trig call).
        let angle = w142_qr3_u16(this + 0xDDC + i * 2) as f64;
        let radians = (unit as f64 * angle) as f32;
        let cosine = w147_cos16(radians);
        let sine = w147_sin16(radians);
        let phase = DaEnItem::at(this).unk_d5c();

        crate::game::layouts::DaEnItem::at(this).set_arr_c24(i, origin_x + (phase as f64 * cosine as f64) as f32);
        let inner = origin_y + (phase as f64 * sine as f64) as f32;
        crate::game::layouts::DaEnItem::at(this).set_arr_c28(i, (y_offset as f64 + inner as f64) as f32);
        crate::game::layouts::DaEnItem::at(this).set_arr_c2c(i, (z_offset as f64 + origin_z as f64) as f32);
    }

    if DaEnItem::at(this).unk_d60() == zero {
        let countdown = DaEnItem::at(this).unk_dda();
        if countdown != 0 {
            DaEnItem::at(this).set_unk_dda(countdown - 1);
        }
        if DaEnItem::at(this).unk_dda() == 0 {
            call1(0x8016_2510, this as u32);
        }
    }
}


/// Maps the player action state to a two-bit result.
///
/// Returns `0` when the owner player is gone, `1` for the action values
/// `1, 2, 4, 5, 6` and `2` for `3`. The action value is the byte at
/// player `+0x1090`.
///
/// # Original
/// - Ghidra: `FUN_80a891c0` at `0x80A891C0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a891c0_FUN_80a891c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose owner is queried through `+0xD90`.
///
/// # Returns
/// `0`, `1` or `2` as an unsigned word.
///
/// # Side effects
/// None; only the player query and memory reads.
///
/// # Safety
/// The actor and the player object must be readable.
///
/// # Confidence
/// high - the mask comparisons and the `3` case are explicit.
pub unsafe fn classify_item_player_state_80a891c0(actor: usize) -> u32 {
    let player = call1(GET_PLAYER, DaEnItem::at(actor).owner_player()) as usize;
    if player == 0 {
        return 0;
    }
    let action = DaPlBase::at(player).powerup() as u8 as i8 as i32;
    let masked = action as u32;
    if (masked.wrapping_sub(4) & 0xFF) < 3 || (masked.wrapping_sub(1) & 0xFF) < 2 {
        return 1;
    }
    if action == 3 {
        return 2;
    }
    0
}

/// Maps the move id at `+0xD8C` to the effective type at `+0xDCA`.
///
/// The `0xE`/`0x11`/`0x15` arms only set their type when `flag` is non-zero or
/// the `+0xD68` guard is non-zero; otherwise they ask [`classify_item_player_state_80a891c0`] first.
///
/// # Original
/// - Ghidra: `FUN_80a89240` at `0x80A89240` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a89240_FUN_80a89240.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose type is being chosen.
/// * `flag` - non-zero forces the `0xE`/`0x11`/`0x15` arms.
///
/// # Side effects
/// Writes `+0xDCA` and may call [`classify_item_player_state_80a891c0`].
///
/// # Safety
/// The actor and its player object must be readable.
///
/// # Confidence
/// high - every switch arm and the shared guard are explicit.
pub unsafe fn map_item_kind_to_type_80a89240(actor: usize, flag: i32) {
    DaEnItem::at(actor).set_item_type(0);
    match DaEnItem::at(actor).unk_d8c() as u32 {
        0 => {
            if crate::platform::in_frame(crate::platform::rel(0x80A8_91C0u32), || classify_item_player_state_80a891c0(actor)) == 1 {
                DaEnItem::at(actor).set_item_type(1);
            }
        }
        1 => DaEnItem::at(actor).set_item_type(2),
        2 | 4 => DaEnItem::at(actor).set_item_type(3),
        7 => DaEnItem::at(actor).set_item_type(6),
        9 => DaEnItem::at(actor).set_item_type(1),
        0xE => {
            if flag == 0 && DaEnItem::at(actor).unk_d68() == 0 {
                if crate::platform::in_frame(crate::platform::rel(0x80A8_91C0u32), || classify_item_player_state_80a891c0(actor)) == 1 {
                    DaEnItem::at(actor).set_item_type(4);
                }
            } else {
                DaEnItem::at(actor).set_item_type(4);
            }
        }
        0x11 => {
            if flag == 0 && DaEnItem::at(actor).unk_d68() == 0 {
                if crate::platform::in_frame(crate::platform::rel(0x80A8_91C0u32), || classify_item_player_state_80a891c0(actor)) == 1 {
                    DaEnItem::at(actor).set_item_type(0xE);
                }
            } else {
                DaEnItem::at(actor).set_item_type(0xE);
            }
        }
        0x15 => {
            if flag == 0 && DaEnItem::at(actor).unk_d68() == 0 {
                if crate::platform::in_frame(crate::platform::rel(0x80A8_91C0u32), || classify_item_player_state_80a891c0(actor)) == 1 {
                    DaEnItem::at(actor).set_item_type(0xB);
                }
            } else {
                DaEnItem::at(actor).set_item_type(0xB);
            }
        }
        0x19 => DaEnItem::at(actor).set_item_type(0xD),
        _ => {}
    }
}

/// Maps the move id at `+0xD8C` to the effective type without any player test.
///
/// This is the unconditional sibling of [`map_item_kind_to_type_80a89240`].
///
/// # Original
/// - Ghidra: `FUN_80a89390` at `0x80A89390` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a89390_FUN_80a89390.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose type is being chosen.
///
/// # Side effects
/// Writes `+0xDCA` only.
///
/// # Safety
/// The actor must be readable.
///
/// # Confidence
/// high - the six comparisons are explicit.
pub unsafe fn map_item_kind_to_type_80a89390(actor: usize) {
    let kind = DaEnItem::at(actor).unk_d8c();
    DaEnItem::at(actor).set_item_type(0);
    if kind == 9 {
        DaEnItem::at(actor).set_item_type(1);
        return;
    }
    if kind == 0xE {
        DaEnItem::at(actor).set_item_type(4);
        return;
    }
    if kind == 0x15 {
        DaEnItem::at(actor).set_item_type(0xB);
        return;
    }
    if kind == 0x11 {
        DaEnItem::at(actor).set_item_type(0xE);
        return;
    }
    if kind == 1 {
        DaEnItem::at(actor).set_item_type(2);
        return;
    }
    if kind == 7 {
        DaEnItem::at(actor).set_item_type(6);
        return;
    }
    if kind == 0x19 {
        DaEnItem::at(actor).set_item_type(0xD);
    }
}

/// Returns `1` for the idle item types `0`, `6` and `0xD`, otherwise `0`.
///
/// # Original
/// - Ghidra: `FUN_80a89430` at `0x80A89430` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a89430_FUN_80a89430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose type is queried.
///
/// # Returns
/// `1` when the type is one of `0`, `6`, `0xD`; otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The actor type at `+0xDCA` must be readable.
///
/// # Confidence
/// high - the three comparisons are explicit.
pub unsafe fn check_item_type_set_80a89430(actor: usize) -> u32 {
    let state = (DaEnItem::at(actor).item_type()) as i16;
    if state != 0 && state != 6 && state != 0xD {
        0
    } else {
        1
    }
}

/// Clears the `+0x36D` collision byte for the idle and landing states.
///
/// The clear applies to type `3` and to the neighbouring types `0xF`/`0x10`;
/// all other types return untouched. The unsigned subtraction in the export is
/// reproduced so types below `0xF` are skipped.
///
/// # Original
/// - Ghidra: `FUN_80a89460` at `0x80A89460` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a89460_FUN_80a89460.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - item whose collision byte is cleared.
///
/// # Side effects
/// Writes `+0x36D` when the type matches.
///
/// # Safety
/// The actor type at `+0xDCA` must be readable.
///
/// # Confidence
/// high - the mask comparison and the single store are explicit.
pub unsafe fn clear_item_flag_80a89460(actor: usize) {
    let state = DaEnItem::at(actor).item_type();
    if state != 3 && state.wrapping_sub(0xF) > 1 {
        return;
    }
    DActor::at(actor).set_unk_36d(0);
}

/// Common state-machine callback installed by the `block_tsuta` states.
///
/// Calls `0x8015F800(state, 0)`, then - only when `mode` is positive -
/// `0x802B9280(state)`, and returns `state` unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a8a5c0` at `0x80A8A5C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a5c0_FUN_80a8a5c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine calls; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - byte-for-byte the same shape as [`goomba_state_dtor_80ab4fc0`] and
/// [`state_init_or_teardown`]; both calls and the guard are explicit.
pub unsafe fn delete_tsuta_state_80a8a5c0(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Second copy of the `block_tsuta` state callback ([`delete_tsuta_state_80a8a5c0`]).
///
/// The REL stores the same body twice; this one is reached through the second
/// state vtable of the class. The behaviour is identical.
///
/// # Original
/// - Ghidra: `FUN_80a8a620` at `0x80A8A620` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a620_FUN_80a8a620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `mode` - positive values request the second call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Two engine calls; the second only for a positive `mode`.
///
/// # Safety
/// `state` must be a live state object or null.
///
/// # Confidence
/// high - identical control flow to [`delete_tsuta_state_80a8a5c0`].
pub unsafe fn delete_tsuta_state_80a8a620(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// Returns the `main.dol` pointer `0x80358104` unchanged.
///
/// The same 12-byte getter exists in the coin block at `0x80A41E90`; it is
/// probably the class's shared state-name object.
///
/// # Original
/// - Ghidra: `FUN_80a8a680` at `0x80A8A680` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a680_FUN_80a8a680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant address `0x80358104`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only materialises an address.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn get_dat_80a8a680() -> usize {
    DAT_80358104
}

/// Walks up to five `+0x30` owner links until one reports ready, then recurses
/// once on the fifth link.
///
/// Each step reads `owner = *(this + 0x30)`, calls virtual slot `+0x0C` on that
/// owner, and returns the *previous* object when the call is non-zero. After
/// five zero answers the function recurses on the fifth owner instead of
/// looping; the original nests five identical blocks. This is the same body as
/// [`find_ready_owner`] in the coin block.
///
/// # Original
/// - Ghidra: `FUN_80a8a770` at `0x80A8A770` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a770_FUN_80a8a770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object with an owner pointer at `+0x30`.
///
/// # Returns
/// The first object whose owner is ready, or the recursive result.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn find_parent_chain_stop_80a8a770(actor: usize) -> usize {
    let mut current = actor;
    for _ in 0..5 {
        let owner = DaEnItemCurrent::at(current as usize).unk_30() as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = DaEnItemCurrent::at(current as usize).unk_30() as usize;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A8_A770u32), || find_parent_chain_stop_80a8a770(current))
}

/// Compares the part of an actor name after the last `:` with a supplied name.
///
/// `0x802E1C40` finds `':'` and the code skips it. The same suffix is extracted
/// from virtual slot `+0x20` on the actor, then `0x802E1AB4` (string compare)
/// decides equality. This is [`actor_name_suffix_equals`] without the null guard on the
/// actor's own colon.
///
/// # Original
/// - Ghidra: `FUN_80a8a850` at `0x80A8A850` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a850_FUN_80a8a850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - object whose vtable `+0x20` returns a `char*` name.
/// * `name` - comparison string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// None; only string reads and virtual dispatch.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable valid.
///
/// # Confidence
/// medium - the helper roles are inferred from the `':'` argument and the
/// compare result; the export does not name either string function.
pub unsafe fn compare_item_name_suffix_80a8a850(actor: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(actor) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, actor as u32) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Allocates and constructs the `0xE68`-byte actor behind the
/// `0x80A83A30` skeleton.
///
/// # Original
/// - Ghidra: `FUN_80a83de0` at `0x80A83DE0` (420 bytes)
/// - Symbol: `daEnItem_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a83de0_FUN_80a83de0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The `mr r3,r28` before the
///   epilogue is the return of the freshly allocated actor.
///
/// # Returns
/// The constructed `0xE68`-byte actor (`r3` at the epilogue), or `0` when the
/// allocation fails.
///
/// # Side effects
/// Allocates `0xE68` bytes, runs the base constructors, installs vtable
/// `0x80B4E530`, builds the `0x40`-stride ten-element holder array at `+0x584`,
/// the holder block `+0x804..+0xABC`, the two `0xC`-stride ten-element arrays
/// at `+0xC24`/`+0xC9C`, and the sub-objects `+0x86C`, `+0x994`, `+0xABC`,
/// `+0xE2C` and `+0xE48`.
///
/// # Safety
/// The allocator, the base constructors and the element constructors must be
/// callable; the returned object is heap memory.
///
/// # Confidence
/// high - every size, vtable, offset and store value is literal.
pub unsafe fn class_init_80a83de0() -> usize {
    let base = call1(FN_801628C0, 0x0E68) as usize;
    if base != 0 {
        call1(FN_80094E80, base as u32);
        platform::write_u32(base + DBase::OFFSET_VPTR, crate::platform::rel(W128_VT_80B4E530));

        call1(FN_80069020, (base + 0x524) as u32);
        DaEnItem::at(base).set_unk_540(0);
        call1(FN_80169CD0, (base + DaEnItem::OFFSET_UNK_544) as u32);
        call5(
            FN_802DC9A0,
            (base + 0x584) as u32,
            FN_80169CD0 as u32,
            W128_FN_80169D20 as u32,
            0x40,
            10,
        );

        call1(FN_80168D10, (base + DaEnItem::OFFSET_UNK_804) as u32);
        DaEnItem::at(base).set_unk_804(crate::platform::rel(W128_VT_80B330E0));
        DaEnItem::at(base).set_unk_83c(0);
        DaEnItem::at(base).set_unk_840(W128_VT_803295D8);
        DaEnItem::at(base).set_unk_844(0);
        DaEnItem::at(base).set_unk_848(0);
        call1(FN_8016A5E0, (base + 0x84C) as u32);
        DaEnItem::at(base).set_unk_840(W128_VT_80329548);
        DaEnItem::at(base).set_unk_868(0);

        call1(FN_802D7AA0, (base + DaEnItem::OFFSET_UNK_86C) as u32);
        DaEnItem::at(base).set_unk_86c(W128_VT_80329958);
        DaEnItem::at(base).set_unk_980(0);
        DaEnItem::at(base).set_unk_984(0);
        DaEnItem::at(base).set_unk_988(0);
        DaEnItem::at(base).set_unk_989(0);
        DaEnItem::at(base).set_unk_98c(0);
        DaEnItem::at(base).set_unk_990(0);

        call1(FN_802D7AA0, (base + DaEnItem::OFFSET_UNK_994) as u32);
        DaEnItem::at(base).set_unk_994(W128_VT_80329958);
        DaEnItem::at(base).set_unk_aa8(0);
        DaEnItem::at(base).set_unk_aac(0);
        DaEnItem::at(base).set_unk_ab0(0);
        DaEnItem::at(base).set_unk_ab1(0);
        DaEnItem::at(base).set_unk_ab4(0);
        DaEnItem::at(base).set_unk_ab8(0);

        call1(FN_802D7AA0, (base + DaEnItem::OFFSET_UNK_ABC) as u32);
        DaEnItem::at(base).set_unk_abc(crate::platform::rel(W128_VT_80B4C310));

        call5(
            FN_802DC9A0,
            (base + DaEnItem::OFFSET_UNK_C24) as u32,
            crate::platform::rel(W128_VT_80A2FC50) as u32,
            crate::platform::rel(W128_FN_80A00200) as u32,
            0xC,
            10,
        );
        call5(
            FN_802DC9A0,
            (base + 0xC9C) as u32,
            crate::platform::rel(W128_VT_80A2FC50) as u32,
            crate::platform::rel(W128_FN_80A00200) as u32,
            0xC,
            10,
        );

        call1(FN_8016A740, (base + 0xE2C) as u32);
        DaEnItem::at(base).set_unk_e48(W128_VT_80317860);
        DaEnItem::at(base).set_unk_e58(platform::read_u32(crate::platform::rel(W128_DAT_80B2E4B4)));
        DaEnItem::at(base).set_unk_e5c(0);
        DaEnItem::at(base).set_unk_e60(0);
    }
    base
}

/// Returns the side-selected turn rate for the current state.
///
/// # Original
/// - Ghidra: `FUN_80a84ed0` at `0x80A84ED0` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a84ed0_FUN_80a84ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Returns
/// `0.15`/`-0.15` in state `0xE`, otherwise `1.0`/`-1.0`, both indexed by the
/// side byte at `+0x348`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - both table bases and the state test are literal.
pub unsafe fn select_item_speed_x_80a84ed0(actor: usize) -> f32 {
    let side = DActor::at(actor).facing() as usize;
    if DaEnItem::at(actor).item_type() == 0xE {
        crate::game::layouts::W128Dat80b2e4c0Record::at(crate::platform::rel(W128_DAT_80B2E4C0)).entry(side)
    } else {
        crate::game::layouts::W128Dat80b2e4b8Record::at(crate::platform::rel(W128_DAT_80B2E4B8)).entry(side)
    }
}

/// Raises the actor's speed when a damage bit is set and the event manager
/// accepts the query.
///
/// # Original
/// - Ghidra: `FUN_80a85520` at `0x80A85520` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85520_FUN_80a85520.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Side effects
/// When `+0x274 & 0x1FE000` is non-zero and `0x800665A0` accepts the manager at
/// `0x80429D40`, writes `+0xEC = 2.0` for a zero `+0x45D` byte and `1.0`
/// otherwise.
///
/// # Safety
/// The event manager must be live.
///
/// # Confidence
/// high - the mask, the manager read, the guard and both stores are literal.
pub unsafe fn boost_item_speed_80a85520(actor: usize) {
    if DaEnItem::at(actor).unk_274() & 0x001F_E000 != 0
        && call1(FN_800665A0, platform::read_u32(DAT_80429D40)) != 0
    {
        if !DEn::at(actor).in_water() {
            DBaseActor::at(actor).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E5E0)));
        } else {
            DBaseActor::at(actor).speed().set_y(read_f32(crate::platform::rel(W128_DAT_80B2E590)));
        }
    }
}

/// Tail call into slot `+0x1C` of the model holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80a85590` at `0x80A85590` (16 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85590_FUN_80a85590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the `0xE68`-byte actor.
///
/// # Side effects
/// Everything the `+0x1C` slot does.
///
/// # Safety
/// The holder at `+0x544` and its vtable must be valid.
///
/// # Confidence
/// high - the two `lwz`, the `mtctr` and the `bctr` are the whole body; the
/// receiver stays the actor because the tail call does not reload `r3`.
pub unsafe fn call_indirect_80a85590(actor: usize) {
    let holder = DaEnItem::at(actor).unk_544() as usize;
    // observed: `lwzu r12,0x544(r3)`: r3 = actor + 0x544 at the `bctr`.
    let _ = call1(ActUnk80a83de0Holder::at(holder).unk_1c() as usize, (actor + DaEnItem::OFFSET_UNK_544) as u32);
}

/// Clears the `+0xDFB` latch and switches to the item's landing/idle state.
///
/// When `check_item_type_set_80a89430` reports a high item type the latch is cleared and the
/// actor switches to `0x80B737B8`; otherwise the state is chosen from
/// `+0xDCA` (`2` -> `0x80B737F8`, `0xB` -> `0x80B73838`, else `0x80B73778`).
///
/// # Original
/// - Ghidra: `FUN_80a84db0` at `0x80A84DB0` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a84db0_FUN_80a84db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the item actor; `+0xDFB` is the latch and `+0xDCA` the item type
///   halfword.
///
/// # Side effects
/// May clear `+0xDFB` and always changes state through the `+0x60` vtable slot
/// `+0xD4`.
///
/// # Safety
/// The class vtable and the target state descriptors must be live.
///
/// # Confidence
/// high - the four state addresses, the latch store and the three-way
/// `+0xDCA` compare are literal; the state tokens are BSS descriptors at
/// `0x80B73778..0x80B7384C`.
pub unsafe fn switch_item_state_80a84db0(this: usize) {
    if check_item_type_set_80a89430(this) != 0 {
        DaEnItem::at(this).set_unk_dfb(0);
        switch_state(this, crate::platform::rel(W139_STATE_80B737B8));
        return;
    }

    let item = DaEnItem::at(this).item_type();
    if item == 2 {
        switch_state(this, crate::platform::rel(W139_STATE_80B737F8));
    } else if item == 0xB {
        switch_state(this, crate::platform::rel(W139_STATE_80B73838));
    } else {
        switch_state(this, crate::platform::rel(W139_STATE_80B73778));
    }
}

/// Arms the two `+0xBD4`/`+0xBE0` band words and binds the `+0x1EC` record.
///
/// # Original
/// - Ghidra: `FUN_80a85200` at `0x80A85200` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85200_FUN_80a85200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xBD4`/`+0xBE0` are the two band words and `+0x1EC`
///   the record.
/// - `mirror`: when zero the band words get `0x800`, otherwise `0x80000800`.
///
/// # Side effects
/// Writes `+0xBD4..+0xBE8`, then tail-branches to `0x8006D090` with
/// `r3 = this+0x1EC`, `r4 = this`, `r5 = this+0xBD4`, `r6 = this+0xBE0` and
/// `r7 = 0x80B2E530`.
///
/// # Safety
/// The actor must be live and the callee's vtable dispatch must be valid.
///
/// # Confidence
/// high - both paths, the six stores and the `0x00010000` literal are decoded
/// from the ELF and agree with the export.
pub unsafe fn set_item_collision_sensors_80a85200(this: usize, mirror: u32) {
    // observed: `cmpwi r4,0` + `beq` - the low pattern is the `mirror == 0` path.
    let value = if mirror == 0 { 0x800 } else { 0x8000_0800 };
    DaEnItem::at(this).set_unk_bd4(value);
    DaEnItem::at(this).set_unk_be0(value);
    DaEnItem::at(this).set_unk_bd8(0);
    DaEnItem::at(this).set_unk_bdc(0);
    DaEnItem::at(this).set_unk_be4(0);
    DaEnItem::at(this).set_unk_be8(0x0001_0000);

    let _ = call5(
        W139_FN_8006D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        (this + DaEnItem::OFFSET_UNK_BD4) as u32,
        (this + DaEnItem::OFFSET_UNK_BE0) as u32,
        crate::platform::rel(W139_DESC_80B2E530) as u32,
    );
}

/// Adds the collision-record masks to the `+0x274` flag word while `+0xDFA == 3`.
///
/// # Original
/// - Ghidra: `FUN_80a85470` at `0x80A85470` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85470_FUN_80a85470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the item actor; `+0xDFA` is the fall state, `+0x34A` the two-bit
///   side mask, `+0x274` the flag word and `+0x1EC` the record.
///
/// # Side effects
/// Calls `0x80072CB0(this + 0x1EC)` two or three times and ORs the first result
/// with the last one into `+0x274`; each call also copies the record's `+0x14`
/// float into `+0x4C`.
///
/// # Safety
/// The record's `+0x14` pointer must be readable.
///
/// # Confidence
/// high - the `cmplwi`/`beq` guard, the `rlwinm.` two-bit test and the three
/// calls are literal. The third call's result *replaces* the second (`mr r30,r3`
/// at `0x80A854E8`), so this is not a three-way OR. The `-1.0`/`1.0` floats the
/// original stages at `8(r1)` before each call are dead: the callee overwrites
/// `r4` and reads the value from `*(u32*)(record + 0x14)`.
pub unsafe fn add_item_collision_flags_80a85470(this: usize) {
    if DaEnItem::at(this).unk_dfa() != 3 {
        return;
    }

    let record = (this + DActor::OFFSET_BC) as u32;
    // observed: r4 = r1+8, a float slot set to `0x80B2E5E8` for the first
    // probe and `0x80B2E590` for the second (and kept for the third); the third
    // result is OR'd into the second (`or r30,r30,r3`).
    let mut probe = crate::platform::GuestLocal::at_frame(8, [platform::read_u32(crate::platform::rel(0x80B2_E5E8usize))]);
    let first = call2(W139_FN_80072CB0, record, probe.as_mut_ptr() as u32);
    probe[0] = platform::read_u32(crate::platform::rel(0x80B2_E590usize));
    let second = call2(W139_FN_80072CB0, record, probe.as_mut_ptr() as u32);
    let last = if DActor::at(this).unk_34a() & 3 != 0 {
        second | call2(W139_FN_80072CB0, record, probe.as_mut_ptr() as u32)
    } else {
        second
    };
    DActor::at(this).bc().set_unk_88(DActor::at(this).bc().unk_88() | first | last);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8a910` at `0x80A8A910` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a910_FUN_80a8a910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`; also the first two call arguments.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x18`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_18_80a8a910(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards to the `0x802DCBFC` state destructor with a `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a8a940` at `0x80A8A940` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a8a940_FUN_80a8a940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)` with `r12 = param_1 + 0x24`.
///
/// # Safety
/// The hidden `r12` this-adjustor must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn call_interface_slot_24_80a8a940(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

// --- 129b.1 `0x80A84F10` `I_kinoko` brres/clip binder -----------------------

/// Binds the `I_kinoko` model and one of the item actor's animation layouts.
///
/// The body constructs the 32-entry holder block at `+0x524`, resolves the
/// `g3d/I_kinoko.brres` model through the three parallel name/path/clip tables
/// at `0x80B4E218`/`0x80B4E2F4`/`0x80B4E34C`, binds the base clip at
/// `+0x540`, and then dispatches on the `+0xDCA` state word: the normal path
/// binds the `wait` clip into `+0x804`, optionally adds the
/// `I_kinoko_switch` clip at `+0x840`, and the `0x10` path binds ten model
/// holders from `+0x584` with stride `0x40`. The `+0x544` holder's own vtable
/// slot `+0x18` is called once with the `+0x840` holder as its argument.
///
/// # Original
/// - Ghidra: `FUN_80a84f10` at `0x80A84F10` (744 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a84f10_FUN_80a84f10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `0xE68`-byte item actor.
/// - `index`: the table entry, masked to 16 bits; entry 0 is `I_kinoko`.
///
/// # Side effects
/// Builds/tears down the `+0x524` holder, writes `+0x540`/`+0x544`/`+0x804`/
/// `+0x83C`/`+0x840`, and binds up to ten model holders.
///
/// # Safety
/// `this` must be the constructed item actor; its `+0x544` holder vtable and
/// the `main.dol` resource manager at `0x8042A038` must be live.
///
/// # Confidence
/// high - every table, clip name, state value and call is literal in the
/// export; the `psq_st f31` prologue is a register spill, not an argument.
pub unsafe fn bind_item_model_80a84f10(this: usize, index: u32) {
    call5(
        0x8006_90C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let idx = (index & 0xFFFF) as usize * 4;
    let name = platform::read_u32(crate::platform::rel(0x80B4_E218) + idx);
    let path = platform::read_u32(crate::platform::rel(0x80B4_E2F4) + idx);
    let clip_name = platform::read_u32(crate::platform::rel(0x80B4_E34C) + idx);
    let resource = call3(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        name,
        path,
    );
    DaEnItem::at(this).set_unk_540(resource);
    let clip = crate::platform::GuestLocal::new( call2(0x8023_9E30, (this + DaEnItem::OFFSET_UNK_540) as u32, clip_name));

    let state = DaEnItem::at(this).item_type() as i16;
    let kind = if state == 0 || state == 0xD || state == 6 {
        0x23
    } else {
        0x20
    };
    call6(
        0x8016_9D90,
        (this + DaEnItem::OFFSET_UNK_544) as u32,
        ((clip.as_ptr() as *const u32)) as u32,
        (this + 0x524) as u32,
        kind,
        1,
        0,
    );

    if (DaEnItem::at(this).item_type() as i16) == 3 || (DaEnItem::at(this).item_type() as i16) == 0x10 {
        call1(0x8006_4BF0, (this + DaEnItem::OFFSET_UNK_544) as u32);
    } else {
        call1(0x8006_4C10, (this + DaEnItem::OFFSET_UNK_544) as u32);
    }

    let state = DaEnItem::at(this).item_type();
    if state < 3
        || state.wrapping_sub(0xD) < 2
        || state == 6
        || state == 4
        || state == 0xB
    {
        let anim = crate::platform::GuestLocal::new( call2(0x8023_A0B0, (this + DaEnItem::OFFSET_UNK_540) as u32, crate::platform::rel(0x80B4_E390)));
        call5(
            0x8016_50D0,
            (this + 0x804) as u32,
            ((clip.as_ptr() as *const u32)) as u32,
            ((anim.as_ptr() as *const u32)) as u32,
            (this + 0x524) as u32,
            0,
        );
        call4(
            0x8016_51F0,
            (this + 0x804) as u32,
            (this + DaEnItem::OFFSET_UNK_544) as u32,
            ((anim.as_ptr() as *const u32)) as u32,
            0,
        );
        call3_f64(
            0x8016_9F80,
            read_f32(crate::platform::rel(0x80B2_E590)) as f64,
            (this + DaEnItem::OFFSET_UNK_544) as u32,
            (this + 0x804) as u32,
        );

        let switch_state_word = DaEnItem::at(this).item_type() as i16;
        if switch_state_word == 0 || switch_state_word == 0xD || switch_state_word == 6 {
            let clip2 = crate::platform::GuestLocal::new( call2(0x8023_A200, (this + DaEnItem::OFFSET_UNK_540) as u32, crate::platform::rel(0x80B4_E398)));
            DaEnItem::at(this).set_unk_83c(*clip2);
            call6(
                0x8016_6830,
                (this + 0x840) as u32,
                ((clip.as_ptr() as *const u32)) as u32,
                ((clip2.as_ptr() as *const u32)) as u32,
                (this + 0x524) as u32,
                0,
                1,
            );
            let mut rate = read_f32(crate::platform::rel(0x80B2_E4B4));
            if switch_state_word == 6 {
                rate = read_f32(crate::platform::rel(0x80B2_E590));
            } else if switch_state_word == 0xD {
                rate = read_f32(crate::platform::rel(0x80B2_E5E0));
            }
            call5(
                0x8016_6BD0,
                (this + 0x840) as u32,
                (this + DaEnItem::OFFSET_UNK_544) as u32,
                ((clip2.as_ptr() as *const u32)) as u32,
                0,
                1,
            );
            // observed: the one `bctr` at `0x80A85168` calls the `+0x544`
            // holder's own vtable slot `+0x18` with `this+0x840`.
            w141_vcall1((this + DaEnItem::OFFSET_UNK_544) as u32, 0x18, (this + 0x840) as u32);
            call3_f64(0x8016_6EF0, rate as f64, (this + 0x840) as u32, 0);
            call3_f64(
                0x8016_6F10,
                read_f32(crate::platform::rel(0x80B2_E4B4)) as f64,
                (this + 0x840) as u32,
                0,
            );
        }
    } else if state == 0x10 {
        for i in 0..10 {
            let handle = this + 0x584 + i * 0x40;
            call6(
                0x8016_9D90,
                handle as u32,
                ((clip.as_ptr() as *const u32)) as u32,
                (this + 0x524) as u32,
                0x20,
                1,
                0,
            );
            call1(0x8006_4BF0, handle as u32);
        }
    }

    call1(0x8006_90E0, (this + 0x524) as u32);
}

// --- 131b.8 `0x80A84A00` 10-link chain emitter ------------------------------

/// Renders the ten spiral links of the actor whose solver is [`execute_state_big_coin_break`].
///
/// The `+0xE00` done flag short-circuits to `1`; the `+0xDF7` release flag
/// selects either the release-only path (finalise `+0x544`, plus the `+0xE48`
/// `+0x10` slot when `+0xDCA == 2`) or the ten-link loop. Each link takes the
/// solved position at `+0xC24 + i*0xC`, the three `s16` angles at
/// `+0xD14 + i*6`, builds the frame with `0x80064AF0`, writes the matrix with
/// `0x801C0BD0`, applies the link's yaw to the actor node `+0x7C` and commits
/// the scene node at `+0x584 + i*0x40` with its own three calls and `+0x14`
/// slot.
///
/// # Original
/// - Ghidra: `FUN_80a84a00` at `0x80A84A00` (400 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a84a00_FUN_80a84a00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spiral actor; `+0xAC..+0xB4` world position, `+0xC24` solved
///   positions (stride `0xC`), `+0xD14` angle triples (stride 6), `+0xC9C`
///   scene points (stride `0xC`), `+0x584` scene nodes (stride `0x40`).
///
/// # Returns
/// Always `1`, matching the `0x802DCDB8(1)` return the prologue restores.
///
/// # Side effects
/// Builds and commits ten matrices, writes the actor node yaw and runs one
/// virtual method per node.
///
/// # Safety
/// The position/angle arrays, both holders and all ten scene nodes must live.
///
/// # Confidence
/// high - the ten-link loop, all three strides, the `+0xD16` yaw selection and
/// the two guard bytes are literal; the two `stfs`/`sth` groups the export
/// places before the loop are overwritten by the per-link values before either
/// is read, and are omitted.
pub unsafe fn update_item_ten_models_80a84a00(this: usize) -> u32 {
    if DaEnItem::at(this).flash_visible() != 0 {
        return 1;
    }

    if DaEnItem::at(this).unk_df7() == 0 {
        let vtable = DaEnItem::at(this).unk_544() as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, (this + DaEnItem::OFFSET_UNK_544) as u32);
        if DaEnItem::at(this).item_type() == 2 {
            let vtable = DaEnItem::at(this).unk_e48() as usize;
            call1(platform::read_u32(vtable + 0x10) as usize, (this + DaEnItem::OFFSET_UNK_E48) as u32);
        }
        return 1;
    }

    for i in 0..10usize {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        let base = position.as_mut_ptr() as usize;
        platform::write_u32(base, crate::game::layouts::DaEnItem::at(this).arr_c24_u32(i));
        platform::write_u32(base + 4, crate::game::layouts::DaEnItem::at(this).arr_c28_u32(i));
        platform::write_u32(base + 8, crate::game::layouts::DaEnItem::at(this).arr_c2c_u32(i));

        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        angles[0] = crate::game::layouts::DaEnItem::at(this).arr_d14(i);
        angles[1] = crate::game::layouts::DaEnItem::at(this).arr_d16(i);
        angles[2] = crate::game::layouts::DaEnItem::at(this).arr_d18(i);

        call3(
            0x8006_4AF0,
            base as u32,
            angles.as_ptr() as u32,
            1,
        );
        let mut matrix = crate::platform::GuestLocal::new( [0u32; 20]);
        call4_f64x3(
            0x801C_0BD0,
            read_f32(base) as f64,
            read_f32(base + 4) as f64,
            read_f32(base + 8) as f64,
            matrix.as_mut_ptr() as u32,
        );

        // observed: the node rotation uses the *second* angle of the triple.
        let mut yaw = crate::platform::GuestLocal::new( [angles[1]]);
        call2(0x8016_EDD0, (this + DBaseActor::OFFSET_MATRIX) as u32, yaw.as_mut_ptr() as u32);

        let node = this + DaEnItem::OFFSET_UNK_584 + i * 0x40;
        call2(0x8016_A170, node as u32, matrix.as_ptr() as u32);
        call2(0x8016_A150, node as u32, (this + DaEnItem::OFFSET_UNK_C9C + i * 0xC) as u32);
        call2(0x8016_A1A0, node as u32, 0);
        let vtable = platform::read_u32(node) as usize;
        call1(platform::read_u32(vtable + 0x14) as usize, node as u32);
    }
    1
}

// --- 137g.1 `0x80A85260` four-state countdown/impact handler ----------------

/// The `0xDFA` four-state handler of the `switch`-model block: waits for the
/// actor to fall `8.0` below its `+0xB0` spawn height, then either enters the
/// broken model or stays in the waiting arm.
///
/// State `0` arms on `y - 8.0 <= -(limit)` where `limit` is the word at
/// `*(u32*)0x80429E00 + 0x3C` (the engine's fall boundary, a runtime value).
/// States `1` and `2` poll `0x80072BC0(this+0x1EC)` and the `0x800976B0`
/// ground/contact query; a `0x8000` flag in the polled word, or a zero word
/// (`cntlzw(0) >> 5 == 1`), means "alive", and the optional `0x8006EF40`
/// second query can veto it. When alive, state `3` is entered with
/// `+0xBD4 = 0x800`, `+0xBE0 = 0x800` for the two-argument arm and `+0xDF4 = 0`;
/// otherwise state `1` falls through to state `2`. State `3` runs the one-shot
/// `0x80A86070` on the first live frame, zeroes `+0xEC` and calls the two
/// per-frame helpers.
///
/// # Original
/// - Ghidra: `FUN_80a85260` at `0x80A85260` (528 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a85260_FUN_80a85260.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xDFA` state byte, `+0xDF4` one-shot latch,
///   `+0xB0` y, `+0xF8`/`+0xEC` velocity slots, `+0xBD4`/`+0xBE0` timers.
/// - `param_2`: non-zero selects the two-argument arm (extra `+0xBE0` store
///   and the `0x8006EF40` veto).
///
/// # Side effects
/// Writes the state byte and the timer/latch words listed above; calls
/// `0x80072BC0`, `0x800976B0`, `0x8006EF40`, [`spawn_item_landing_smoke_80a86070`],
/// [`select_wait_clip_80a865e0`] and [`set_item_gravity_state_80a85d60`].
///
/// # Safety
/// The actor, its `+0x1EC` sub-object, the pointer at `0x80429E00` and the
/// three translated helpers must be live.
///
/// # Confidence
/// medium - every branch, store and literal is decoded from the 132 words;
/// `0x800976B0` and the `0x80429E00 + 0x3C` boundary are `main.dol` state whose
/// role is inferred from the guard shape.
pub unsafe fn update_item_fall_state_80a85260(this: usize, param_2: u32) {
    let state = DaEnItem::at(this).unk_dfa();
    if state == 0 {
        // observed: `lfs f1,0xB0(r3)` / `fsubs` / `fneg` / `fcmpo` with
        // `cror 2,0,2` (<=) and `bne` skipping the store.
        let limit = read_f32(platform::read_u32(W155_PTR_80429E00) as usize + 0x3C);
        if DBaseActor::at(this).pos().y() - read_f32(crate::platform::rel(W155_F32_80B2E58C)) <= -limit {
            DaEnItem::at(this).set_unk_dfa(1);
        }
    } else if state == 1 {
        let polled = call1(FN_80072BC0, (this + DActor::OFFSET_BC) as u32);
        if call2(W155_FN_800976B0, this as u32, (this + DBaseActor::OFFSET_POS) as u32) == 0 {
            DBaseActor::at(this).speed_target().set_y(read_f32(crate::platform::rel(W155_F32_80B2E5B0)));
        }
        // observed: `andi. r0,r30,0x8000` selects the constant zero; otherwise
        // `cntlzw r0,r30` / `rlwinm r29,r0,27,24,31` is `cntlzw >> 5 & 0xFF`.
        let mut alive = if polled & 0x8000 != 0 {
            0
        } else {
            (polled.leading_zeros() >> 5) & 0xFF
        };
        if param_2 != 0 && call2(FN_8006EF40, (this + DActor::OFFSET_BC) as u32, 0) != 0 {
            alive = 0;
        }
        if alive != 0 {
            DaEnItem::at(this).set_unk_dfa(3);
            DaEnItem::at(this).set_unk_bd4(0x800);
            if param_2 != 0 {
                DaEnItem::at(this).set_unk_be0(0x800);
            }
            DaEnItem::at(this).set_unk_df4(0);
        } else {
            DaEnItem::at(this).set_unk_dfa(2);
        }
    } else if state == 2 {
        let polled = call1(FN_80072BC0, (this + DActor::OFFSET_BC) as u32);
        if call2(W155_FN_800976B0, this as u32, (this + DBaseActor::OFFSET_POS) as u32) == 0 {
            DBaseActor::at(this).speed_target().set_y(read_f32(crate::platform::rel(W155_F32_80B2E5B0)));
        }
        // observed: the bit test and the `cmpwi r30,0` arm both set the flag.
        let mut alive = polled & 0x8000 != 0;
        if polled == 0 {
            alive = true;
        }
        if param_2 != 0 && call2(FN_8006EF40, (this + DActor::OFFSET_BC) as u32, 0) != 0 {
            alive = false;
        }
        if alive {
            DaEnItem::at(this).set_unk_dfa(3);
            DaEnItem::at(this).set_unk_bd4(0x800);
            if param_2 != 0 {
                DaEnItem::at(this).set_unk_be0(0x800);
            }
            DaEnItem::at(this).set_unk_df4(0);
        }
    } else if call1(FN_80072BC0, (this + DActor::OFFSET_BC) as u32) != 0 {
        if DaEnItem::at(this).unk_df4() == 0 {
            DaEnItem::at(this).set_unk_df4(1);
            crate::platform::in_frame(crate::platform::rel(0x80A8_6070u32), || spawn_item_landing_smoke_80a86070(this));
        }
        // observed: `lfs f0,0x94(r29)` with r29 = 0x80B2E420.
        DBaseActor::at(this).speed().set_y(read_f32(crate::platform::rel(W155_F32_80B2E4B4)));
        select_wait_clip_80a865e0(this);
        crate::platform::in_frame(crate::platform::rel(0x80A8_5D60u32), || set_item_gravity_state_80a85d60(this));
    }
}
