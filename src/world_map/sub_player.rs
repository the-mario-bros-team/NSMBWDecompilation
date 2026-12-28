//! `daWmSubPlayer_c`: the other players' actor on the world map (`character_SV` model), 80 functions.
//!
//! Start at [`da_wm_sub_player_ctor`] (the constructor). The fields are typed by the
//! [`DaWmSubPlayer`] view of guest memory (`layouts/worldmap/daWmSubPlayer_c.json`); engine calls
//! are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::GlobTbl80354e60;
use crate::game::layouts::GlobTbl80354e70;
use crate::game::layouts::GlobTbl80354e80;
use crate::game::layouts::RecFitArcThroughThreePoints807813f0A;
use crate::game::layouts::RecFitArcThroughThreePoints807813f0B;
use crate::game::layouts::RecFitArcThroughThreePoints807813f0C;
use crate::game::layouts::RecAddRotatedOffsetOut;
use crate::game::layouts::RecDaWmSubPlayerCalcWalkSpeedFirst;
use crate::game::layouts::RecExecuteSubPlayerFrameEntry;
use crate::game::layouts::RecLoadNextTrailNodeLookup;
use crate::game::layouts::RecSampleRotatedSpreadOut;
use crate::game::layouts::RecAddRotatedOffsetVectorAsMutPtr;
use crate::game::layouts::RecAddRotatedOffsetVectorAsPtr;
use crate::game::layouts::RecDaWmSubPlayerGetDistanceToAheadPlayerPtrAt0x8042A1A0;
use crate::game::layouts::RecDaWmSubPlayerLoadModelArray;
use crate::game::layouts::RecEnterSpawnStateTransform;
use crate::game::layouts::RecFitArcThroughThreePointsPosition;
use crate::game::layouts::RecNodeTrailBaseAllocRing;
use crate::game::layouts::RecNodeTrailPopFirstRing;
use crate::game::layouts::RecNodeTrailPushNextRing;
use crate::game::layouts::RecPlaceActorOnPathPos;
use crate::game::layouts::RecSampleRotatedSpreadBase;
use crate::game::layouts::RecSampleRotatedSpreadFrom;
use crate::game::layouts::RecSelectRiderPosePtrAt0x80429F7C;
use crate::game::layouts::RecSetPositionAndListenerListener;
use crate::game::layouts::RecSetPositionAndListenerPosition;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::Rec807807e0Table;
use crate::game::layouts::WmHalfCell;
use crate::game::layouts::{ActorProf284, DBaseActor, DCsSeqMng, DWmDemoActor, DaWmPlayer, DaWmSubPlayer, FBase, Rec8077b450Manager, Rec8077b450Primary, Rec8077b450Sub, Rec8077c670Screen, Rec8077cd80Offset, Rec8077cd80Target, Rec8077ced0Record, Rec8077dc80Owner, Rec8077dc80This, Rec8077dc80Vertex, Rec8077e410Record, Rec8077ede0Target, Rec8077f4a0Spawned, Rec807807e0Model, Rec80780f50Slot, Rec807816b0Ctx, RecDaWmSubPlayerGetAheadPlayerNode, RecDaWmSubPlayerGetDistanceToAheadPlayerOther, RecDaWmSubPlayerGetPlayerOrderNode, SceneA18C, WmSubPlayerUnk1cc, WmSubPlayerUnk1ccUnk4, WmSubPlayerUnk294};
use super::engine::*;

/// Data table at `0x8035_4E60`, indexed by `da_wm_sub_player_load_model`.
const TBL_80354E60: usize = 0x8035_4E60;

/// Data table at `0x8035_4E70`, indexed by `da_wm_sub_player_load_model`.
const TBL_80354E70: usize = 0x8035_4E70;

/// Data table at `0x8035_4E80`, indexed by `da_wm_sub_player_is_player_star`.
const TBL_80354E80: usize = 0x8035_4E80;

/// Data table at `0x807C_F628`, indexed by `da_wm_sub_player_get_player_order_angle`.
const TBL_807CF628: usize = 0x807C_F628;

/// Data table at `0x807C_F63C`, indexed by `da_wm_sub_player_get_player_order_distance`.
const TBL_807CF63C: usize = 0x807C_F63C;

/// Data table at `0x807C_F770`, indexed by `da_wm_sub_player_load_model`.
const TBL_807CF770: usize = 0x807C_F770;

/// Data table at `0x807C_F7C4`, indexed by `start_sub_player_jump_to_position_80780d00`.
const TBL_807CF7C4: usize = 0x807C_F7C4;

/// Data table at `0x8081_84A0`, indexed by `execute_sub_player_frame_8077dc80`.
const TBL_808184A0: usize = 0x8081_84A0;

/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_84A8;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_84B8;
/// `"wrist_l1"`
const STR_WRIST_L1: usize = 0x8081_84FC;
/// `"wrist_r1"`
const STR_WRIST_R1: usize = 0x8081_8508;
/// `daWmSubPlayer_c`'s vtable.
const VTABLE: u32 = 0x8081_8518;


// ---------------------------------------------------------------------------
// `character_SV` player-model actor tail (0x80780510..0x80783CD0)
// ---------------------------------------------------------------------------
//
// The two clusters below share the `0x8078` bucket but not a class. The first
// is the tail of the actor that builds a `character_SV` / `g3d/model.brres`
// model for one player slot (`+0x200` is the player number, `+0x1CC` the
// player view, `+0x28C` a 21-entry animation-handle array). Ghidra has no
// symbol for it, so the roles are marked `// inferred:` where they come from
// call sites. The second cluster is `cobHatenaSwitch`: `da_wm_switch_create_model` (already
// translated in the neighbouring region) loads the `cobHatenaSwitch` strings
// and uses the sub-objects that `da_wm_switch_ctor` constructs.

/// Applies the per-player scale preset selected by `+0x200`.
///
/// # Original
/// - Ghidra: `FUN_80780510` at `0x80780510` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780510_FUN_80780510.c`
///
/// # Arguments
/// - `actor`: player-model actor; `+0x200` holds the player number.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scale at `+0xEC` and the three words at `+0x10C`, `+0x114` and
/// `+0x118` that the renderer reads as an animation scale/colour record.
///
/// # Safety
/// `actor` must be live for at least `0x11C` bytes.
///
/// # Confidence
/// high - the range guard, all four stores and the two multipliers are literal;
/// only the role of the `0x8042D0B0` triple is inferred.
pub unsafe fn apply_motion_preset_by_direction_80780510(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    // unknown: 0x8042D0B0/0B4/0B8 are the shared model unit-scale triple;
    // 0x807CF7B0 (0.5f) and 0x807CF7B4 (-0.5f) are the two presets.
    let unit = platform::read_f32(0x8042_D0B0);
    let state = sub_player.unk_200();
    if (state.wrapping_sub(2) as u32) < 4 {
        body.set_forward_speed(unit);
        body.set_gravity(f32::from_bits(platform::read_u32(0x8042_D0B4)));
        body.speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
        body.set_fall_speed_limit(f32::from_bits(platform::read_u32(0x8042_D0B8)));
        return;
    }
    if state != 0 {
        if state != 1 {
            return;
        }
        let scaled = platform::read_f32(crate::platform::rel(0x807C_F7B4)) * unit;
        body.set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
        body.set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
        body.speed().set_y(scaled);
        body.set_fall_speed_limit(scaled);
        return;
    }
    body.set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
    body.set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
    body.speed().set_y(platform::read_f32(crate::platform::rel(0x807C_F7B0)) * unit);
    body.set_fall_speed_limit(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_F698))));
}

/// Scales the preset written by [`apply_motion_preset_by_direction_80780510`] by an animation factor.
///
/// # Original
/// - Ghidra: `FUN_807805C0` at `0x807805C0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807805c0_FUN_807805c0.c`
///
/// # Arguments
/// - `factor`: animation scale factor (Ghidra prints `double`; every caller
///   loads it with `lfs`, so it is a single-precision value).
/// - `actor`: player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10C`, `+0x114`, `+0x118` and, in the `0`/`1` states, `+0xEC`.
///
/// # Safety
/// `actor` must be live for at least `0x2AC` bytes.
///
/// # Confidence
/// medium - control flow and stores are literal, but the `+0x2A8` mode match
/// and the float/double ABI are inferred from the call sites.
pub unsafe fn da_wm_sub_player_set_walk_speed(factor: f32, actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let zero = platform::read_u32(crate::platform::rel(0x807C_F698));
    let state = sub_player.unk_200();
    if (state.wrapping_sub(2) as u32) < 4 {
        let unit = platform::read_f32(0x8042_D0B0);
        let mode = sub_player.unk_2a8();
        let keep = (mode == 2 && factor == platform::read_f32(crate::platform::rel(0x807C_F668)))
            || (mode == 1 && factor == platform::read_f32(crate::platform::rel(0x807C_F66C)));
        let scale = if keep {
            unit
        } else {
            (unit as f64 * factor as f64) as f32
        };
        body.set_forward_speed(scale);
        body.set_gravity(f32::from_bits(platform::read_u32(0x8042_D0B4)));
        body.speed().set_y(f32::from_bits(zero));
        body.set_fall_speed_limit(f32::from_bits(platform::read_u32(0x8042_D0B8)));
        return;
    }
    if state != 0 {
        if state != 1 {
            return;
        }
        let scaled = (factor as f64 * body.speed().y() as f64) as f32;
        body.set_forward_speed(f32::from_bits(zero));
        body.set_gravity(f32::from_bits(zero));
        body.speed().set_y(scaled);
        body.set_fall_speed_limit(scaled);
        return;
    }
    body.set_forward_speed(f32::from_bits(zero));
    body.set_gravity(f32::from_bits(zero));
    body.speed().set_y((factor as f64 * body.speed().y() as f64) as f32);
    body.set_fall_speed_limit(f32::from_bits(zero));
}

/// Hands the offset between two anchor points to the shared position writer.
///
/// # Original
/// - Ghidra: `FUN_807806B0` at `0x807806B0` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807806b0_FUN_807806b0.c`
///
/// # Arguments
/// - `actor`: player-model actor with anchor handles at `+0x1F4` and `+0x1F8`
///   and an animation id at `+0x2D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves both anchor points and calls `0x800F6410` with either a fixed
/// one-axis offset (animations `0x15` / `0x16`) or the second minus the first.
///
/// # Safety
/// `actor` must be live and the scene at `0x8042A18C` initialised.
///
/// # Confidence
/// medium - every read, branch and call is literal; the meaning of the
/// `0x80100200` out-record and of the two animation ids is inferred.
pub unsafe fn face_toward_next_point_807806b0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let scene = platform::read_u32(0x8042_A18C);
    let mut first = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0.0f32; 3]);
    // 0x80100200 resolves a scene anchor handle into a world position.
    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as u32,
        scene,
        sub_player.unk_1f4()
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as u32,
        scene,
        sub_player.unk_1f8()
    );
    let animation = sub_player.unk_2d8();
    let offset = crate::platform::GuestLocal::new( if animation == 0x15 {
        // unknown: 0x807CF6C0 (-1.0f) as the x offset of this animation.
        [platform::read_f32(crate::platform::rel(0x807C_F6C0)), 0.0, 0.0]
    } else if animation == 0x16 {
        // unknown: 0x807CF69C (1.0f) as the x offset of this animation.
        [platform::read_f32(crate::platform::rel(0x807C_F69C)), 0.0, 0.0]
    } else {
        [
            second[0] - first[0],
            second[1] - first[1],
            second[2] - first[2],
        ]
    });
    abi_call2!(0x800F_6410, actor, offset.as_ptr() as u32);
}

/// Counts how many entries of the global actor chain are active.
///
/// # Original
/// - Ghidra: `FUN_80780A40` at `0x80780A40` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780a40_FUN_80780a40.c`
///
/// # Arguments
/// - `this`: object whose low nibble at `+4` is the number of links to scan.
///
/// # Returns
/// `1` plus the number of scanned nodes whose `+0x124` flag byte is set.
///
/// # Safety
/// The chain at `0x8042A1A0` `+0x184` must be a valid linked list.
///
/// # Confidence
/// high - the nibble mask, the loop count and the flag test are literal.
pub unsafe fn da_wm_sub_player_get_player_order(this: usize) -> i32 {
    let fbase = FBase::at(this);
    let mut count = 1;
    let links = fbase.params() & 0xF;
    if links < 2 {
        return count;
    }
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let mut node = wm_player.unk_184() as usize;
    let mut remaining = links - 1;
    loop {
        // inferred: `+0x124` is the "alive / visible" byte used by the chain
        // walkers in this region.
        if RecDaWmSubPlayerGetPlayerOrderNode::at(node).unk_124() != 0 {
            count += 1;
        }
        node = RecDaWmSubPlayerGetPlayerOrderNode::at(node).unk_184() as usize;
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    count
}

/// Finds the first chain node whose `+0x124` flag is set.
///
/// # Original
/// - Ghidra: `FUN_80780B80` at `0x80780B80` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780b80_FUN_80780b80.c`
///
/// # Arguments
/// - `this`: object whose `+0x188` word starts the chain.
///
/// # Returns
/// The matching node address, or `0` when the chain ends.
///
/// # Side effects
/// None; the walk is read-only.
///
/// # Safety
/// Every `+0x188` link must be `0` or a readable node.
///
/// # Confidence
/// medium - Ghidra declares the body `void`, but the caller `0x80780FA0`
/// immediately reads `+0x188` of `r3`, so the register return is real.
pub unsafe fn da_wm_sub_player_get_ahead_player(this: usize) -> usize {
    let sub_player = DaWmSubPlayer::at(this);
    let mut node = sub_player.unk_188() as usize;
    while node != 0 {
        if RecDaWmSubPlayerGetAheadPlayerNode::at(node).unk_124() != 0 {
            return node;
        }
        node = RecDaWmSubPlayerGetAheadPlayerNode::at(node).unk_188() as usize;
    }
    node
}

/// Builds a spawn record from the manager anchor at `0x8042A1A0 + 0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80780BB0` at `0x80780BB0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780bb0_FUN_80780bb0.c`
///
/// # Arguments
/// - `out`: 12-byte output record (position plus angle word).
/// - `actor`: player-model actor passed through to the writer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80780BD0` with the manager position and the manager angle.
///
/// # Safety
/// `out` must be writable for 12 bytes; the manager pointer must be live.
///
/// # Confidence
/// medium - the wrapper and its four arguments are literal, but `0x80780BD0`
/// itself is not reconstructed.
pub unsafe fn add_player_heading_offset_80780bb0(out: usize, actor: usize) {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(manager);
    let body = DBaseActor::at(manager);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        out,
        actor,
        body.pos().addr,
        demo.unk_102() as i16
    );
}

/// Writes two words into the next free slot of the `+0x214` ring.
///
/// # Original
/// - Ghidra: `FUN_80780F50` at `0x80780F50` (68 bytes)
/// - Extent: `0x80780F50..0x80780F94` (68 bytes), closing `blr` at `0x80780F90`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780f50_FUN_80780f50.c`
///
/// # Arguments
/// - `this`: owner of the ring at `+0x214`.
/// - `first`: first word of the record.
/// - `second`: second word of the record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the ring through [`node_trail_push_next`] and stores both words.
///
/// # Safety
/// The ring at `+0x214` must be initialised and not full.
///
/// # Confidence
/// high - the slot request and the two stores are literal.
pub unsafe fn push_ring_slot_words_80780f50(this: usize, first: u32, second: u32) {
    let slot = node_trail_push_next(this + 0x214);
    // observed: the C stores unconditionally, even when the ring is full and
    // node_trail_push_next returns 0.
    platform::write_u32(slot, first);
    Rec80780f50Slot::at(slot).set_unk_4(second);
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_807811B0` at `0x807811B0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811b0_FUN_807811b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a single `return` and the size is 4 bytes.
pub unsafe fn noop_807811b0() {
    // observed: the whole body is the `blr` instruction.
}

/// Re-checks the player swap pair for the current and previous player number.
///
/// # Original
/// - Ghidra: `FUN_807811C0` at `0x807811C0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811c0_FUN_807811c0.c`
///
/// # Arguments
/// - `this`: actor with the current player at `+0x200` and the previous one
///   at `+0x204`.
///
/// # Returns
/// Nothing; the pair test result is discarded, as in the C.
///
/// # Side effects
/// None beyond the pure test in [`da_wm_sub_player_is_wrong_direction`].
///
/// # Safety
/// `this` must be readable.
///
/// # Confidence
/// high - the two field reads and the call are literal.
pub unsafe fn check_direction_reversal_807811c0(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    da_wm_sub_player_is_wrong_direction(
        this,
        sub_player.unk_200() as u32,
        sub_player.unk_204(),
    )
}

/// Returns the animation-length entry selected for this actor.
///
/// # Original
/// - Ghidra: `FUN_807812E0` at `0x807812E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807812e0_FUN_807812e0.c`
///
/// # Arguments
/// - `this`: player-model actor.
///
/// # Returns
/// The `f32` at `0x807CF63C + index * 4`, where `index` comes from
/// [`da_wm_sub_player_get_player_order_table_index`].
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; the table at `0x807CF63C` must have at least
/// `index + 1` entries.
///
/// # Confidence
/// medium - the table read is literal, but Ghidra drops the `this` argument of
/// `0x80780A40`, so that call is reconstructed with `this`.
pub unsafe fn da_wm_sub_player_get_player_order_distance(this: usize) -> f32 {
    let level = da_wm_sub_player_get_player_order(this);
    let index = crate::platform::in_frame(crate::platform::rel(0x8078_1380u32), || da_wm_sub_player_get_player_order_table_index(this, level));
    platform::read_f32(crate::platform::rel(TBL_807CF63C) + index as usize * 4)
}

/// Returns the animation angle entry selected for this actor.
///
/// # Original
/// - Ghidra: `FUN_80781330` at `0x80781330` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781330_FUN_80781330.c`
///
/// # Arguments
/// - `this`: player-model actor.
///
/// # Returns
/// The sign-extended `i16` at `0x807CF628 + index * 2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live; the table at `0x807CF628` must have at least
/// `index + 1` entries.
///
/// # Confidence
/// medium - same dropped-argument reconstruction as [`da_wm_sub_player_get_player_order_distance`].
pub unsafe fn da_wm_sub_player_get_player_order_angle(this: usize) -> i32 {
    let level = da_wm_sub_player_get_player_order(this);
    let index = crate::platform::in_frame(crate::platform::rel(0x8078_1380u32), || da_wm_sub_player_get_player_order_table_index(this, level));
    platform::read_u16(crate::platform::rel(TBL_807CF628) + index as usize * 2) as i16 as i32
}

/// Adds the character-mode offset table entry to a base index.
///
/// # Original
/// - Ghidra: `FUN_80781380` at `0x80781380` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781380_FUN_80781380.c`
///
/// # Arguments
/// - `this`: unused by the body; kept to match the C prototype.
/// - `base`: starting index (`param_2` in the export).
///
/// # Returns
/// `0` when the mode getter returns `0`, otherwise `base` plus
/// `0x807CF7E4[mode - 1]`.
///
/// # Side effects
/// Calls the imported getter `0x80100940` (through the REL thunk at
/// `0x807812D0`).
///
/// # Safety
/// No pointer is dereferenced; `this` may be anything.
///
/// # Confidence
/// The three words are copied to r1+8 before the indexed load.
pub unsafe fn da_wm_sub_player_get_player_order_table_index(this: usize, base: i32) -> i32 {
    let _ = this;
    let mode = call0_ret(0x8010_0940) as i32;
    if mode == 0 {
        return 0;
    }
    let table = crate::platform::rel(0x807C_F7E4usize);
    let offsets = crate::platform::GuestLocal::at_frame(
        8,
        [
            platform::read_i32(table),
            platform::read_i32(table + 4),
            platform::read_i32(table + 8),
        ],
    );
    let index = mode.wrapping_sub(1) as u32;
    let offset = if index < 3 {
        offsets[index as usize]
    } else if cfg!(feature = "guest-memory") {
        platform::read_i32(offsets.as_ptr() as usize + index.wrapping_mul(4) as usize)
    } else {
        0
    };
    base.wrapping_add(offset)
}

/// Tests whether two player numbers form one of the three swap pairs.
///
/// # Original
/// - Ghidra: `FUN_80781880` at `0x80781880` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781880_FUN_80781880.c`
///
/// # Arguments
/// - `_this`: unused; kept to match the C prototype.
/// - `first`: first player number.
/// - `second`: second player number.
///
/// # Returns
/// `1` for `(0,1)`, `(1,0)`, `(4,5)`, `(5,4)`, `(2,3)` or `(3,2)`;
/// `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - all six comparisons are literal and the C has no other branch.
pub unsafe fn da_wm_sub_player_is_wrong_direction(_this: usize, first: u32, second: u32) -> u32 {
    let paired = matches!(
        (first, second),
        (0, 1) | (1, 0) | (4, 5) | (5, 4) | (2, 3) | (3, 2)
    );
    paired as u32
}

/// Probes the scene for the anchor at `+0x1F8` with mask `0x400`.
///
/// # Original
/// - Ghidra: `FUN_807818F0` at `0x807818F0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807818f0_FUN_807818f0.c`
///
/// # Arguments
/// - `this`: player-model actor with an anchor handle at `+0x1F8`.
///
/// # Returns
/// `1` when the probe result is non-zero, else `0` (the C's
/// `(-result | result) >> 31`).
///
/// # Side effects
/// Calls `0x800F57A0` on the current scene `0x8042A18C`.
///
/// # Safety
/// The scene at `0x8042A18C` and its per-course block must be initialised.
///
/// # Confidence
/// high - the scene arithmetic, the mask and the sign trick are literal.
pub unsafe fn da_wm_sub_player_is_sub_player_stop_point(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
    let hit = abi_call3!(0x800F_57A0, course, sub_player.unk_1f8(), 0x400);
    (hit.wrapping_neg() | hit) >> 31
}

/// Probes the scene for the anchor at `+0x1F8` with mask `0x800`.
///
/// # Original
/// - Ghidra: `FUN_80781950` at `0x80781950` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781950_FUN_80781950.c`
///
/// # Arguments
/// - `this`: player-model actor with an anchor handle at `+0x1F8`.
///
/// # Returns
/// `1` when the probe result is non-zero, else `0`.
///
/// # Side effects
/// Calls `0x800F57A0` on the current scene.
///
/// # Safety
/// Same as [`da_wm_sub_player_is_sub_player_stop_point`].
///
/// # Confidence
/// high - identical to [`da_wm_sub_player_is_sub_player_stop_point`] except for the mask.
pub unsafe fn probe_scene_anchor_80781950(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
    let hit = abi_call3!(0x800F_57A0, course, sub_player.unk_1f8(), 0x800);
    (hit.wrapping_neg() | hit) >> 31
}

/// Tests whether the manager's `+0x27C` word equals `5`.
///
/// # Original
/// - Ghidra: `FUN_80781B40` at `0x80781B40` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781b40_FUN_80781b40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when `*(0x8042A1A0) + 0x27C` is `5`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The manager pointer at `0x8042A1A0` must be live.
///
/// # Confidence
/// high - the load, the subtraction and the `cntlzw >> 5` idiom are literal.
pub unsafe fn test_manager_mode_is_five_80781b40() -> u32 {
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let value = (wm_player.unk_27c() as u32);
    value.wrapping_sub(5).leading_zeros() >> 5
}

/// Tests whether the character byte at `+0x151` equals `expected`.
///
/// # Original
/// - Ghidra: `FUN_80781C30` at `0x80781C30` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c30_FUN_80781c30.c`
///
/// # Arguments
/// - `this`: actor whose `+0x1CC` player view holds the character byte.
/// - `expected`: character id to compare against.
///
/// # Returns
/// `1` when the byte equals `expected`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player view pointer at `+0x1CC` must be live.
///
/// # Confidence
/// high - the two dereferences and the `cntlzw >> 5` idiom are literal.
pub unsafe fn da_wm_sub_player_is_player_type(this: usize, expected: u32) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let object = sub_member_1cc.unk_4() as usize;
    let object_obj = WmSubPlayerUnk1ccUnk4::at(object);
    let character = object_obj.unk_151() as u32;
    character.wrapping_sub(expected).leading_zeros() >> 5
}

/// Returns the `0x80354E80` attribute bit for the current character.
///
/// # Original
/// - Ghidra: `FUN_80781C50` at `0x80781C50` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c50_FUN_80781c50.c`
///
/// # Arguments
/// - `this`: actor whose `+0x1CC` player view holds the character byte.
///
/// # Returns
/// Bit `0` of the word at `0x80354E80 + character * 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The player view pointer at `+0x1CC` must be live.
///
/// # Confidence
/// high - the table address, the stride and the mask are literal.
pub unsafe fn da_wm_sub_player_is_player_star(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let object = sub_member_1cc.unk_4() as usize;
    let object_obj = WmSubPlayerUnk1ccUnk4::at(object);
    let character = object_obj.unk_151() as usize;
    GlobTbl80354e80::at(TBL_80354E80).unk_0(character) & 1
}

/// Switches the actor to a new anchor handle and copies its position.
///
/// # Original
/// - Ghidra: `FUN_80781CB0` at `0x80781CB0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781cb0_FUN_80781cb0.c`
///
/// # Arguments
/// - `this`: player-model actor; `+0x1F4` is the current anchor handle and
///   `+0x1FC` the previous one.
/// - `handle`: new anchor handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rotates the handle words and writes the resolved position to
/// `+0xAC..+0xB4`.
///
/// # Safety
/// `this` must be live and the scene at `0x8042A18C` initialised.
///
/// # Confidence
/// high - the two stores, the resolve call and the three writes are literal.
pub unsafe fn switch_anchor_handle_80781cb0(this: usize, handle: u32) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    sub_player.set_unk_1fc(sub_player.unk_1f4());
    sub_player.set_unk_1f4(handle);
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        point.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        handle
    );
    body.pos().set_x(point[0]);
    body.pos().set_y(point[1]);
    body.pos().set_z(point[2]);
}

/// Reserves the next record of an 8-byte ring buffer.
///
/// # Original
/// - Ghidra: `FUN_80782000` at `0x80782000` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782000_FUN_80782000.c`
///
/// # Arguments
/// - `ring`: record ring with capacity `+4`, base `+8`, live count `+0xC` and
///   tail index `+0x10`.
///
/// # Returns
/// Address of the new 8-byte slot, or `0` when the ring is full.
///
/// # Side effects
/// Increments the live count and advances the tail index with wrap.
///
/// # Safety
/// `ring` must be initialised and the base pointer valid for `capacity`
/// records.
///
/// # Confidence
/// high - the capacity test, wrap and stride are literal.
pub unsafe fn node_trail_push_next(ring: usize) -> usize {
    let count = RecNodeTrailPushNextRing::at(ring).unk_c();
    let capacity = RecNodeTrailPushNextRing::at(ring).unk_4();
    if capacity <= count {
        return 0;
    }
    RecNodeTrailPushNextRing::at(ring).set_unk_c(count + 1);
    let mut index = RecNodeTrailPushNextRing::at(ring).unk_10().wrapping_add(count as i32);
    if capacity as i32 <= index {
        index -= capacity as i32;
    }
    RecNodeTrailPushNextRing::at(ring).unk_8() as usize + index as usize * 8
}

/// Releases the oldest record of an 8-byte ring buffer.
///
/// # Original
/// - Ghidra: `FUN_80782050` at `0x80782050` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782050_FUN_80782050.c`
///
/// # Arguments
/// - `ring`: record ring with capacity `+4`, base `+8`, live count `+0xC` and
///   head index `+0x10`.
///
/// # Returns
/// Address of the released 8-byte slot, or `0` when the ring is empty.
///
/// # Side effects
/// Decrements the live count and advances the head index with wrap.
///
/// # Safety
/// `ring` must be initialised; the base pointer must be valid.
///
/// # Confidence
/// high - the empty test, the wrap and the stride are literal.
pub unsafe fn node_trail_pop_first(ring: usize) -> usize {
    if RecNodeTrailPopFirstRing::at(ring).unk_c() == 0 {
        return 0;
    }
    let head = RecNodeTrailPopFirstRing::at(ring).unk_10();
    let next = head + 1;
    RecNodeTrailPopFirstRing::at(ring).set_unk_10(next);
    if RecNodeTrailPopFirstRing::at(ring).unk_4() <= next {
        RecNodeTrailPopFirstRing::at(ring).set_unk_10(0);
    }
    RecNodeTrailPopFirstRing::at(ring).set_unk_c(RecNodeTrailPopFirstRing::at(ring).unk_c() - 1);
    RecNodeTrailPopFirstRing::at(ring).unk_8() as usize + head as usize * 8
}

/// Assigns the ring capacity and allocates its record storage.
///
/// # Original
/// - Ghidra: `FUN_80782100` at `0x80782100` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80782100_FUN_80782100.c`
///
/// # Arguments
/// - `ring`: record ring whose vtable drives the call at slot `+0x14`.
/// - `capacity`: number of 8-byte records.
/// - `heap`: allocator handle, or `0` for the default at `0x8042AE10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the capacity at `+4`, allocates `capacity * 8` bytes through
/// `0x802B9270`, stores the base at `+8` and calls vtable slot `+0x14`.
///
/// # Safety
/// `ring` must point to a live object whose vtable has a valid slot `+0x14`.
///
/// # Confidence
/// medium - the stores and the allocator call are literal; the vtable slot and
/// the allocator's `(size, heap, align)` argument order are inferred.
pub unsafe fn node_trail_base_alloc(ring: usize, capacity: u32, heap: u32) {
    RecNodeTrailBaseAllocRing::at(ring).set_unk_4(capacity);
    let arena = if heap == 0 {
        platform::read_u32(0x8042_AE10)
    } else {
        heap
    };
    let base = abi_call3!(NWA, capacity << 3, arena, 4);
    RecNodeTrailBaseAllocRing::at(ring).set_unk_8(base);
    vmethod1(ring, 0x14, arena);
}

/// Heap constructor of the `character_SV` player-model actor.
///
/// # Original
/// - Ghidra: `FUN_8077e150` at `0x8077E150` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e150_FUN_8077e150.c`
///
/// # Arguments
/// * `actor` - freshly allocated actor; `+4` carries the player slot in its low
///   nibble and the base class reads it as a bit field.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the player view (`+0x1CC`) through `0x802B9210`/`0x800D6CC0` and
/// configures it with `0x800D6DF0`; allocates the 21-entry animation-handle
/// array at `+0x28C` (`0x290` = `0x15`); registers the model with
/// `0x800F6710(actor, "character_SV", "g3d/model.brres", "character_SV", 1)`.
///
/// # Safety
/// `actor` must be a live allocation of the class size; the main.dol slot
/// tables and both allocators must be initialised.
///
/// # Confidence
/// medium - the two resource strings, the count `0x15` and the allocation sizes
/// are literal; `0x80354E60`/`0x80354E70` and the four-word `0x807CF770` table
/// are `// unknown:` and described only by their use as indices.
pub unsafe fn da_wm_sub_player_load_model(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let fbase = FBase::at(actor);
    let flags = fbase.params();
    let slot = (flags & 0xF) as usize;
    // unknown: 0x80354E60 maps the slot to an index into 0x80354E70; the byte
    // taken from the second table selects the view variant.
    let table_index = GlobTbl80354e60::at(TBL_80354E60).unk_0(slot) as usize;
    let variant = GlobTbl80354e70::at(TBL_80354E70).unk_0(table_index) & 0xFF;

    let storage = abi_call1!(0x802B_9210, 0xC);
    let mut view = 0u32;
    if storage != 0 {
        // unknown: the table at 0x807CF770 holds {0, 1, 3, 2}; the slot picks
        // one word, which 0x800D6CC0 stores in the new view record.
        view = abi_call2!(
            D_PY_MDL_MNG_CT,
            storage,
            platform::read_u32(crate::platform::rel(TBL_807CF770) + slot * 4)
        );
    }
    sub_player.set_unk_1cc(view);
    abi_call4!(D_PY_MDL_MNG_CREATE, view, flags & 0xF, variant, 1);

    sub_player.set_unk_290(0x15);
    let array = abi_call1!(0x802B_9250, 0x54) as usize;
    sub_player.set_unk_28c(array as u32);
    let count = sub_player.unk_290();
    let mut index = 0i32;
    let mut offset = 0usize;
    while index < count {
        let handle = abi_call1!(0x802B_9210, 0xC);
        WmWordCell::at(array + RecDaWmSubPlayerLoadModelArray::OFFSET_UNK_0 + offset).set_value(handle);
        offset += 4;
        index += 1;
    }

    abi_call5!(0x800F_6710, actor, crate::platform::rel(STR_CHARACTER_SV), crate::platform::rel(STR_G3D_MODEL_BRRES), crate::platform::rel(STR_CHARACTER_SV), 1);
}

/// Re-selects the idle animation and resets the model matrix.
///
/// # Original
/// - Ghidra: `FUN_8077e570` at `0x8077E570` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e570_FUN_8077e570.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animation selector `0x8077E410` with slot `0`, feeds the model
/// frame position through `0x800B2F10` and calls the model vtable slot `0x84`.
///
/// # Safety
/// `actor` must be live; `+0x1CC` must point to a valid player view.
///
/// # Confidence
/// medium - the three calls and the `- 1.0f` offset are literal; the role of
/// `+0x50` inside the model is `// inferred:` from its use as a frame index.
pub unsafe fn reset_idle_animation_8077e570(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 0, 0xFFFF_FFFF);
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    let frame = f32_of_f32(
        0x800B_2F10,
        model_obj.unk_50() - platform::read_f32(crate::platform::rel(0x807C_F69C)),
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    // observed: `0x800B2F10` leaves the random frame in `f1` for virtual `+0x84`.
    call_f32_u32(refresh, frame, model as u32);
}

/// Snaps the model to the per-player bone offset and clears the effect flag.
///
/// # Original
/// - Ghidra: `FUN_8077e5e0` at `0x8077E5E0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e5e0_FUN_8077e5e0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls model vtable slot `0x5C` with the three floats at `+0x29C..+0x2A4` of
/// the parameter block, refreshes the frame index through `0x800B2F10`, calls
/// vtable slot `0x84` and clears `+0x2F8`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - the three-float call and the flag store are literal; the meaning of
/// the `+0x298` fifth argument is `// inferred:` (a bone/motion index).
pub unsafe fn reapply_sub_player_animation_8077e5e0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        sub_member_294.unk_29c(),
        sub_member_294.unk_2a0(),
        0.0,
        model as u32,
        sub_member_294.unk_298(),
    );
    let frame = f32_of_f32(
        0x800B_2F10,
        model_obj.unk_50() - platform::read_f32(crate::platform::rel(0x807C_F69C)),
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    call_f32_u32(refresh, frame, model as u32);
    sub_player.set_unk_2f8(0);
}

/// Drops the actor back to the idle state `0`.
///
/// # Original
/// - Ghidra: `FUN_8077e680` at `0x8077E680` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e680_FUN_8077e680.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x20C`, `+0x18C`, `+0x2A4` and the state word `+0x1D0`, and calls
/// [`reset_idle_animation_8077e570`] plus `0x800FDC80`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the four stores, the state reset and both calls are literal.
pub unsafe fn reset_to_idle_state_8077e680(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_20c(0);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
    abi_call1!(0x800F_DC80, actor);
    sub_player.set_unk_18c(0);
    sub_player.set_unk_2a4(0);
    sub_player.set_unk_1d0(0);
}

/// Latches the spawn position and hands control to the next phase.
///
/// # Original
/// - Ghidra: `FUN_8077e6d0` at `0x8077E6D0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e6d0_FUN_8077e6d0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `+0x268` is clear it copies the manager-anchored position into
/// `+0xAC..+0xB4`; then, depending on `0x807811D0` and the `+0x220` word, calls
/// [`resolve_landing_8077e760`] or `0x80780010`.
///
/// # Safety
/// `actor` must be live and the manager global initialised.
///
/// # Confidence
/// medium - the latch, the guard and the two branches are literal; the
/// `+0x268` byte is `// inferred:` (a "position already latched" flag).
pub unsafe fn latch_spawn_position_8077e6d0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    if sub_player.unk_268() == 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        add_player_heading_offset_80780bb0(position.as_mut_ptr() as usize, actor);
        body.pos().set_x(position[0]);
        body.pos().set_y(position[1]);
        body.pos().set_z(position[2]);
    }
    if abi_call1!(crate::platform::rel(0x8078_11D0), actor) == 0 {
        if sub_player.unk_220() != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_E760u32), || resolve_landing_8077e760(actor));
        }
    } else {
        abi_call1!(crate::platform::rel(0x8078_0010), actor);
    }
}

/// Decides how the landing is resolved: rebound, respawn, or plain state `1`.
///
/// # Original
/// - Ghidra: `FUN_8077e760` at `0x8077E760` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e760_FUN_8077e760.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Refreshes the ring through `0x80780E20`, writes the 8-byte-per-member offset
/// `+0x210`, and branches on the `+0x20C`/`+0x2A4` flags and the `+0x26C`
/// selector to [`enter_sub_player_state_five_8077fb20`], [`start_respawn_sequence_8077e9d0`], `0x8077EDE0` or a position
/// snap through [`add_player_heading_offset_80780bb0`]; otherwise it sets state `1`.
///
/// # Safety
/// `actor` must be live; the ring at `+0x214` and the global manager must be
/// initialised.
///
/// # Confidence
/// medium - every store and branch is literal; `// observed:` `0x807811C0`
/// tail-calls `0x80781880`, so the value it leaves in `r3` is the predicate used
/// by the C and is called here as that pair directly.
pub unsafe fn resolve_landing_8077e760(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    abi_call1!(crate::platform::rel(0x8078_0E20), actor);
    sub_player.set_unk_18c(1);
    let members = da_wm_sub_player_get_player_order(actor);
    sub_player.set_unk_210((members - 1) * 8);
    if sub_player.unk_2a4() != 0 {
        sub_player.set_unk_210(0);
    }

    // observed: `bl 0x807811C0` (loads +0x200/+0x204, then `b 0x80781880`);
    // 0x80781180 is the tail of the previous function.
    // Called once at 0x8077E7C0 and again at 0x8077E7E8, each only when the
    // tests before it get there.
    let rebind = sub_player.unk_210() == 0
        && (sub_player.unk_20c() == 0 || abi_call1!(crate::platform::rel(0x8078_11C0), actor) != 0);
    if rebind {
        crate::platform::in_frame(crate::platform::rel(0x8077_FB20u32), || enter_sub_player_state_five_8077fb20(actor));
        return;
    }

    if sub_player.unk_20c() == 1 && abi_call1!(crate::platform::rel(0x8078_11C0), actor) == 0 {
        let branch = sub_player.unk_26c();
        if branch == 0 {
            crate::platform::in_frame(crate::platform::rel(0x8077_E9D0u32), || start_respawn_sequence_8077e9d0(actor));
        } else if branch == 1 {
            let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                target.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                sub_player.unk_1f8()
            );
            crate::platform::in_frame(crate::platform::rel(0x8077_EDE0u32), || start_jump_to_target_8077ede0(actor, target.as_ptr() as usize));
        } else if branch == 2 {
            sub_player.set_unk_1f4(sub_player.unk_1f8());
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            add_player_heading_offset_80780bb0(position.as_mut_ptr() as usize, actor);
            body.pos().set_x(position[0]);
            body.pos().set_y(position[1]);
            body.pos().set_z(position[2]);
        }
        return;
    }

    sub_player.set_unk_1d0(1);
}

/// Starts the respawn sequence at state `2`.
///
/// # Original
/// - Ghidra: `FUN_8077e9d0` at `0x8077E9D0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e9d0_FUN_8077e9d0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x807807E0`, [`face_toward_next_point_807806b0`], [`apply_motion_preset_by_direction_80780510`], sets `+0x2A4`, state
/// `2` and the `-1` sentinel at `+0x2D4`.
///
/// # Safety
/// `actor` must be live and the player tables initialised.
///
/// # Confidence
/// high - all three calls, the flag, the state and the sentinel are literal.
pub unsafe fn start_respawn_sequence_8077e9d0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    platform::call1(crate::platform::rel(0x8078_07E0), actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x8078_06B0u32), || face_toward_next_point_807806b0(actor));
    apply_motion_preset_by_direction_80780510(actor);
    sub_player.set_unk_2a4(1);
    sub_player.set_unk_1d0(2);
    sub_player.set_unk_2d4(-1);
}

/// Places the actor at a spawned target and plays the two respawn sounds.
///
/// # Original
/// - Ghidra: `FUN_8077ede0` at `0x8077EDE0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ede0_FUN_8077ede0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `target` - 12-byte target vector copied to `+0x2AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the vector, calls `0x80780D00` with the parameter block scale and
/// angle, plays sound `0` (stop) and `1` through `0x80105060`, then clears
/// `+0x20C`, resets `+0x2D4` to `-1` and sets state `3`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - the vector copy, the four call argument lists and the state writes
/// are literal; the sound ids are `// observed:` only.
pub unsafe fn start_jump_to_target_8077ede0(actor: usize, target: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_2ac(platform::read_u32(target));
    sub_player.set_unk_2b0(f32::from_bits(Rec8077ede0Target::at(target).unk_4()));
    sub_player.set_unk_2b4(Rec8077ede0Target::at(target).unk_8());

    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    call_f64_u32x4(
        crate::platform::rel(0x8078_0D00),
        sub_member_294.unk_14() as f64,
        actor as u32,
        0,
        (actor + 0x2AC) as u32,
        sub_member_294.unk_1e() as i16 as i32 as u32,
    );

    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        0,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32
    );
    call_f32_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        1,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32,
    );
    sub_player.set_unk_20c(0);
    sub_player.set_unk_2d4(-1);
    sub_player.set_unk_1d0(3);
}

/// Rebuilds the ring record and enters the climb state `8`.
///
/// # Original
/// - Ghidra: `FUN_8077f0c0` at `0x8077F0C0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f0c0_FUN_8077f0c0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two 24-byte records through `0x8077F7E0` and `0x80780BD0`, stores the
/// resulting target at `+0x2AC..+0x2B4`, writes the chain-member count to
/// `+0x2BC`, runs `0x800FDC80` twice, sets `+0x18C`, calls [`reset_idle_animation_8077e570`] and
/// zeroes `+0xEC`/`+0x10C`.
///
/// # Safety
/// `actor` must be live; the manager global and the ring must be initialised.
///
/// # Confidence
/// medium - the stores and the two calls are literal; the `+0x2B8` countdown
/// value `10` and the `+0x2BC` role are `// inferred:` from the surrounding
/// states.
pub unsafe fn enter_sub_player_state_eight_8077f0c0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let mut record = crate::platform::GuestLocal::new( [0u32; 6]);
    abi_call2!(crate::platform::rel(0x8077_F7E0), record.as_mut_ptr() as u32, actor);
    let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        target.as_mut_ptr() as u32,
        actor,
        record.as_ptr() as u32,
        platform::read_u16(platform::read_u32(0x8042_A1A0) as usize + 0x102) as i16 as i32 as u32
    );
    sub_player.set_unk_2ac(target[0]);
    sub_player.set_unk_2b0(f32::from_bits(target[1]));
    sub_player.set_unk_2b4(target[2]);
    sub_player.set_unk_2b8((0) as i32);
    if da_wm_sub_player_get_player_order(actor) == 1 {
        sub_player.set_unk_2b8((10) as i32);
    }
    abi_call1!(0x800F_DC80, actor);
    let members = da_wm_sub_player_get_player_order(actor);
    sub_player.set_unk_2bc(members as u32);
    sub_player.set_unk_1d0(8);
    abi_call1!(0x800F_DC80, actor);
    sub_player.set_unk_18c(1);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
    let zero = platform::read_u32(crate::platform::rel(0x807C_F698));
    body.speed().set_y(f32::from_bits(zero));
    body.set_forward_speed(f32::from_bits(zero));
}

/// Snaps to the current player parameter block and enters the fall state `9`.
///
/// # Original
/// - Ghidra: `FUN_8077f270` at `0x8077F270` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f270_FUN_8077f270.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`reset_idle_animation_8077e570`], stores the block angle `+0xB8` as the `+0x2B8`
/// countdown, copies the position into `+0x2AC..+0x2B4` with a main.dol height
/// offset, plays the animation and sound `7`, and sets state `9`.
///
/// # Safety
/// `actor` must be live; `+0x294` and `+0x1CC` must be valid pointers.
///
/// # Confidence
/// medium - all stores and calls are literal; `0x8042D0BC` is an unidentified
/// main.dol float (`// unknown:`).
pub unsafe fn enter_fall_state_8077f270(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    sub_player.set_unk_2b8(sub_member_294.unk_b8() as i16 as i32);
    sub_player.set_unk_2ac(body.pos().x().to_bits());
    sub_player.set_unk_2b4(body.pos().z().to_bits());
    sub_player.set_unk_2b0(body.pos().y() - platform::read_f32(0x8042_D0BC));

    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    abi_call4!(
        crate::platform::rel(0x8079_EE70),
        sub_player.unk_1f4(),
        body.pos().addr,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32
    );
    call_f32_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        7,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32,
    );
    sub_player.set_unk_1d0(9);
}

/// Swaps the animation pair and enters the throw state `10`.
///
/// # Original
/// - Ghidra: `FUN_8077f3c0` at `0x8077F3C0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f3c0_FUN_8077f3c0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `animation` - new animation id written to `+0x1F4`.
/// * `pending` - pending animation id written to `+0x1F8`.
/// * `branch` - selector written to `+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Saves `+0x1F4` into `+0x1FC`, writes the three arguments, clears `+0x2B8`,
/// sets state `10` and raises `+0x18C`.
///
/// # Safety
/// `actor` must be live for at least `0x2B9` bytes.
///
/// # Confidence
/// high - four stores, the state write and the flag are literal.
pub unsafe fn enter_throw_state_8077f3c0(actor: usize, animation: u32, pending: u32, branch: u32) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_1fc(sub_player.unk_1f4());
    sub_player.set_unk_1f4(animation);
    sub_player.set_unk_1f8(pending);
    sub_player.set_unk_26c((branch) as i32);
    sub_player.set_unk_2b8((0) as i32);
    sub_player.set_unk_1d0(10);
    sub_player.set_unk_18c(1);
}

/// Rises from the block scale to the player scale and enters state `11`.
///
/// # Original
/// - Ghidra: `FUN_8077f4a0` at `0x8077F4A0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f4a0_FUN_8077f4a0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`reset_idle_animation_8077e570`], plays sound `7`, saves `+0x200` into `+0x204`, selects
/// a new `+0x200` through `0x800F3330`, spawns/reads the `0x282` object, sets
/// the three scale words to `0.01f`, offsets the target by `60.0f` in `y`, sets
/// state `11` and stores the per-frame growth `(block - 0.01) / 30` at `+0x30C`.
///
/// # Safety
/// `actor` must be live; the scene manager at `0x8042A18C` must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the `0x3F08`-strided scene base
/// and the meaning of `0x282` are `// unknown:`.
pub unsafe fn enter_rise_state_8077f4a0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    sub_player.set_unk_18c(1);
    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    sub_player.set_unk_2b8(sub_member_294.unk_b8() as i16 as i32);

    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    call_f32_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        platform::read_u32(0x8042_A27C),
        7,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32,
    );
    sub_player.set_unk_204(sub_player.unk_200() as u32);

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = scene + world_scene.unk_338c() as usize * 0x3F08 + 0x5C7F4;
    let kind = abi_call3!(
        D_WM_CONNECT_GET_DIR,
        course,
        sub_player.unk_1f4(),
        sub_player.unk_1f8()
    );
    sub_player.set_unk_200((kind) as i32);

    let spawned =
        abi_call2!(0x800F_9BE0, 0x282, sub_player.unk_1f4()) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_F6B0));
    let x = Rec8077f4a0Spawned::at(spawned).unk_ac();
    let z = Rec8077f4a0Spawned::at(spawned).unk_b4();
    let mut y = Rec8077f4a0Spawned::at(spawned).unk_b0();
    body.scale().set_x(scale);
    body.scale().set_y(scale);
    body.scale().set_z(scale);
    let factor = platform::read_f32(crate::platform::rel(0x807C_F790));
    let block_scale = sub_member_294.unk_18();
    y += platform::read_f32(crate::platform::rel(0x807C_F78C));
    sub_player.set_unk_2ac(x);
    sub_player.set_unk_2b0(y);
    sub_player.set_unk_2b4(z);
    sub_player.set_unk_1d0(0xB);
    sub_player.set_unk_30c((block_scale - scale) / factor);
}

/// Grows the model each frame until it reaches the target anchor.
///
/// # Original
/// - Ghidra: `FUN_8077f5b0` at `0x8077F5B0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f5b0_FUN_8077f5b0.c`
///
/// # Arguments
/// * `actor` - player-model actor; `+0x30C` is the per-frame scale step.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the step to all three scale words; once `0x80160D10` reports the actor
/// inside the block, copies the manager scale into `+0xDC..+0xE4`, decrements
/// `+0x2B8`, and at `-1` pops the `+0x214` ring, rebuilds the vector through
/// [`build_offset_anchor_position_8077f830`] and re-enters [`start_jump_to_target_8077ede0`].
///
/// # Safety
/// `actor` must be live; `+0x294` and the ring must be valid.
///
/// # Confidence
/// medium - the three adds, the guard and the pop sequence are literal; the
/// `+0xC0` radius is `// inferred:` from its use as a distance limit.
pub unsafe fn grow_model_toward_anchor_8077f5b0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let step = sub_player.unk_30c();
    body.scale().set_z(body.scale().z() + step);
    body.scale().set_x(body.scale().x() + step);
    body.scale().set_y(body.scale().y() + step);

    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    if call_f32_u32x2(
        C_LIB_CHASE_POS,
        sub_member_294.unk_c0(),
        body.pos().addr,
        (actor + 0x2AC) as u32,
    ) != 0
    {
        let manager = platform::read_u32(0x8042_A1A0) as usize;
        let body_view = DBaseActor::at(manager);
        let count = sub_player.unk_2b8() - 1;
        body.scale().set_x(body_view.scale().x());
        body.scale().set_y(body_view.scale().y());
        body.scale().set_z(body_view.scale().z());
        sub_player.set_unk_2b8(count);
        if count < 0 {
            node_trail_pop_first(actor + 0x214);
            let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
            crate::platform::in_frame(crate::platform::rel(0x8077_F830u32), || build_offset_anchor_position_8077f830(record.as_mut_ptr() as usize, actor));
            crate::platform::in_frame(crate::platform::rel(0x8077_EDE0u32), || start_jump_to_target_8077ede0(actor, record.as_ptr() as usize));
        }
    }
}

/// Builds a proxy position from the pending anchor, offset per direction.
///
/// # Original
/// - Ghidra: `FUN_8077f670` at `0x8077F670` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f670_FUN_8077f670.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor; `+0x1F8` is the pending animation id and
///   `+0x200` the direction selector.
/// * `count` - chain-member count; each member adds `50.0f` of offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills `out` with the `0x80100200` anchor and shifts `z` (selectors `2`/`3`)
/// or `x` (selectors `4`/`5`) by `count * 50.0f`.
///
/// # Safety
/// `actor` must be live and the scene manager initialised; `out` must be
/// writable for 12 bytes.
///
/// # Confidence
/// medium - the four branches are literal; `// observed:` the
/// `0x43300000`/`2^52` pair is the integer-to-double conversion, so the exported
/// expression reduces to `count as f32 * 50.0f`, which is what is written here.
pub unsafe fn build_proxy_position_8077f670(out: usize, actor: usize, count: i32) {
    let sub_player = DaWmSubPlayer::at(actor);
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        sub_player.unk_1f8()
    );
    platform::write_f32(out, anchor[0]);
    platform::write_f32(out + 4, anchor[1]);
    platform::write_f32(out + 8, anchor[2]);

    let offset = count as f32 * platform::read_f32(crate::platform::rel(0x807C_F670));
    match sub_player.unk_200() {
        2 => platform::write_f32(out + 8, anchor[2] - offset),
        3 => platform::write_f32(out + 8, anchor[2] + offset),
        4 => platform::write_f32(out, anchor[0] + offset),
        5 => platform::write_f32(out, anchor[0] - offset),
        _ => {}
    }
}

/// [`build_proxy_position_8077f670`] with the chain-member count read from the actor.
///
/// # Original
/// - Ghidra: `FUN_8077f7e0` at `0x8077F7E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f7e0_FUN_8077f7e0.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_wm_sub_player_get_player_order`] and then [`build_proxy_position_8077f670`].
///
/// # Safety
/// Same as [`build_proxy_position_8077f670`].
///
/// # Confidence
/// high - the two calls are literal and the argument order is explicit.
pub unsafe fn forward_to_build_proxy_position_8077f7e0(out: usize, actor: usize) {
    let members = da_wm_sub_player_get_player_order(actor);
    crate::platform::in_frame(crate::platform::rel(0x8077_F670u32), || build_proxy_position_8077f670(out, actor, members));
}

/// Builds the respawn vector from the current anchor and block reach.
///
/// # Original
/// - Ghidra: `FUN_8077f830` at `0x8077F830` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f830_FUN_8077f830.c`
///
/// # Arguments
/// * `out` - 12-byte output vector.
/// * `actor` - player-model actor; `+0x200` is the direction selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills `out` with the `0x80100200` anchor for `+0x1F4` and shifts one axis by
/// the block reach `+0xBC` of the parameter block.
///
/// # Safety
/// `actor` must be live; `out` must be writable for 12 bytes.
///
/// # Confidence
/// high - the anchor call, the four branches and the reach reads are literal.
pub unsafe fn build_offset_anchor_position_8077f830(out: usize, actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let mut anchor = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        sub_player.unk_1f4()
    );
    platform::write_f32(out, anchor[0]);
    platform::write_f32(out + 4, anchor[1]);
    platform::write_f32(out + 8, anchor[2]);

    let direction = sub_player.unk_200();
    if !(2..=5).contains(&direction) {
        return;
    }
    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    let reach = sub_member_294.unk_bc();
    match direction {
        2 => platform::write_f32(out + 8, anchor[2] + reach),
        3 => platform::write_f32(out + 8, anchor[2] - reach),
        4 => platform::write_f32(out, anchor[0] - reach),
        5 => platform::write_f32(out, anchor[0] + reach),
        _ => {}
    }
}

/// Records the respawn anchor and enters state `4`.
///
/// # Original
/// - Ghidra: `FUN_8077f910` at `0x8077F910` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077f910_FUN_8077f910.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Picks the manager's `+0x230` slot when `0x800F57A0` accepts it, otherwise
/// `+0x22C`; converts that index through `0x80100200`, rotates it with
/// `0x80780BD0` and stores the result at `+0x298..+0x2A0`; clears `+0x2A4` and
/// `+0x20C`.
///
/// # Safety
/// `actor` must be live; the scene manager and its `0x16518`-strided table must
/// be initialised.
///
/// # Confidence
/// medium - the slot selection, the conversion and the three stores are
/// literal; the `0x16518`/`0x3394` scene base is `// unknown:`.
pub unsafe fn record_move_target_8077f910(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_1d0(4);
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let demo = DWmDemoActor::at(manager);
    let candidate = (wm_player.unk_230() as i32);
    let mut chosen = (wm_player.unk_22c() as i32);
    if candidate >= 0 {
        let scene = platform::read_u32(0x8042_A18C) as usize;
        let world_scene = SceneA18C::at(scene);
        let table = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
        if abi_call3!(0x800F_57A0, table, candidate as u32, 0x800) != 0 {
            chosen = candidate;
        }
    }

    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        chosen as u32
    );
    let mut target = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        target.as_mut_ptr() as u32,
        actor,
        anchor.as_ptr() as u32,
        demo.unk_102() as i16 as i32 as u32
    );
    sub_player.set_unk_298(f32::from_bits(target[0]));
    sub_player.set_unk_29c(f32::from_bits(target[1]));
    sub_player.set_unk_2a0(f32::from_bits(target[2]));
    sub_player.set_unk_2a4(0);
    sub_player.set_unk_20c(0);
}

/// Drives the state-`4` anchor: snap when aligned, else finish the respawn.
///
/// # Original
/// - Ghidra: `FUN_8077fa10` at `0x8077FA10` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fa10_FUN_8077fa10.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `0x807811D0` reports alignment it copies `+0x298..+0x2A0` into the
/// target, then either measures the distance with `0x80160AE0` and returns to
/// idle through [`reset_to_idle_state_8077e680`] (within `FLT_EPSILON`), or hands over to
/// [`resolve_landing_8077e760`] / `0x80780010`. Each path first shifts `+0x1F4` to `+0x1FC`.
///
/// # Safety
/// `actor` must be live; `+0x294` and the ring must be valid.
///
/// # Confidence
/// medium - the guard, the shifts and the three exits are literal; the
/// `0x80160AE0` argument list is `// observed:` (0.1f, 10.0f, 1.0f,
/// `actor+0xAC`, vector).
pub unsafe fn drive_move_to_target_8077fa10(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let mut target = crate::platform::GuestLocal::new( [0f32; 3]);
    target[0] = sub_player.unk_298();
    target[1] = sub_player.unk_29c();
    target[2] = sub_player.unk_2a0();

    if abi_call1!(crate::platform::rel(0x8078_11D0), actor) == 0 {
        sub_player.set_unk_1d8(target[0]);
        sub_player.set_unk_1dc(target[1]);
        sub_player.set_unk_1e0(target[2]);
        if sub_player.unk_220() == 0 {
            let distance = call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x807C_F7A0)),
                platform::read_f32(crate::platform::rel(0x807C_F7A4)),
                platform::read_f32(crate::platform::rel(0x807C_F69C)),
                body.pos().addr,
                target.as_mut_ptr() as u32,
            );
            if (distance.abs() as f32) <= platform::read_f32(crate::platform::rel(0x807C_F7A8)) {
                sub_player.set_unk_1fc(sub_player.unk_1f4());
                sub_player.set_unk_1f4(sub_player.unk_1f8());
                crate::platform::in_frame(crate::platform::rel(0x8077_E680u32), || reset_to_idle_state_8077e680(actor));
            }
        } else {
            sub_player.set_unk_1fc(sub_player.unk_1f4());
            sub_player.set_unk_1f4(sub_player.unk_1f8());
            crate::platform::in_frame(crate::platform::rel(0x8077_E760u32), || resolve_landing_8077e760(actor));
        }
    } else {
        sub_player.set_unk_1fc(sub_player.unk_1f4());
        sub_player.set_unk_1f4(sub_player.unk_1f8());
        abi_call1!(crate::platform::rel(0x8078_0010), actor);
    }
}

/// Opens the rebound window and enters state `5`.
///
/// # Original
/// - Ghidra: `FUN_8077fb20` at `0x8077FB20` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fb20_FUN_8077fb20.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x20C`, calls `0x807807E0` and writes state `5`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the flag, the call and the state store are literal.
pub unsafe fn enter_sub_player_state_five_8077fb20(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_20c(1);
    platform::call1(crate::platform::rel(0x8078_07E0), actor as u32);
    sub_player.set_unk_1d0(5);
}

/// Enters the dead state `12` and hides the model.
///
/// # Original
/// - Ghidra: `FUN_8077fd50` at `0x8077FD50` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fd50_FUN_8077fd50.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes state `12` and clears `+0x18C`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two stores are literal.
pub unsafe fn set_fields_1d0_18c_8077fd50(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_1d0(0xC);
    sub_player.set_unk_18c(0);
}

/// Re-applies the player scale and enters the land state `6`.
///
/// # Original
/// - Ghidra: `FUN_8077fd80` at `0x8077FD80` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077fd80_FUN_8077fd80.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`face_toward_next_point_807806b0`] and [`apply_motion_preset_by_direction_80780510`], writes state `6` and resets the
/// `-1` sentinel at `+0x2D4`.
///
/// # Safety
/// `actor` must be live and the player tables initialised.
///
/// # Confidence
/// high - both calls and both stores are literal.
pub unsafe fn start_motion_to_next_point_8077fd80(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8078_06B0u32), || face_toward_next_point_807806b0(actor));
    apply_motion_preset_by_direction_80780510(actor);
    sub_player.set_unk_1d0(6);
    sub_player.set_unk_2d4(-1);
}

/// Initialises the player-position record and the height scale.
///
/// # Original
/// - Ghidra: `FUN_8077E250` at `0x8077E250` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e250_FUN_8077e250.c`
///
/// # Arguments
/// * `this` - owner: follow flag at `+0x124`, position at `+0xAC`, scale at
///   `+0xDC`, message id at `+0x2D8`, `+0x18C` byte and `+0x2F8` byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the `0x80780BB0` position into `+0xAC`, mirrors the master fields at
/// `[0x8042A1A0]+0x102/0x240` and `+0xDC/E0/E4`, selects the scale from the
/// `[0x8042A1A0]+0x27C` mode, resolves the message id through `0x80775080`,
/// clears `+0x2F8` and calls `0x8077E680`.
///
/// # Safety
/// `this` must be a live owner and `[0x8042A1A0]` initialised.
///
/// # Confidence
/// high - the nine switch arms, the three scale constants and the two
/// indirections through `[0x8042A1A0]` are literal; the `unaff_GQR0` head/tail
/// is the documented spill noise.
pub unsafe fn init_player_position_record_8077e250(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    if body.draw_enabled() {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(crate::platform::rel(0x8078_0BB0), position.as_mut_ptr() as u32, this);
        body.pos().set_x(f32::from_bits(position[0]));
        body.pos().set_y(f32::from_bits(position[1]));
        body.pos().set_z(f32::from_bits(position[2]));
    }

    let master = platform::read_u32(0x8042_A1A0) as usize;
    let master_obj = DaWmPlayer::at(master);
    let master_demo = DWmDemoActor::at(master);
    let master_body = DBaseActor::at(master);
    sub_player.set_unk_200((master_obj.unk_240()) as i32);
    sub_player.set_unk_1e6(master_demo.unk_102());

    let mut scale = platform::read_f32(crate::platform::rel(0x807C_F69C));
    match (master_obj.unk_27c() as u32) {
        2 => {
            body.pos().set_x(master_demo.unk_ac());
            body.pos().set_y(master_demo.unk_b0());
            body.pos().set_z(master_demo.unk_b4());
            sub_player.set_unk_18c(1);
        }
        3 | 4 => {
            body.pos().set_x(master_demo.unk_ac());
            scale = platform::read_f32(crate::platform::rel(0x807C_F780));
            body.pos().set_y(master_demo.unk_b0());
            body.pos().set_z(master_demo.unk_b4());
        }
        5 | 6 | 7 | 9 => {
            body.pos().set_x(master_demo.unk_ac());
            body.pos().set_y(master_demo.unk_b0());
            body.pos().set_z(master_demo.unk_b4());
        }
        8 => {
            sub_player.set_unk_200(((master_obj.unk_23c() as u32)) as i32);
        }
        10 => {
            body.pos().set_x(master_demo.unk_ac());
            scale = platform::read_f32(crate::platform::rel(0x807C_F6B0));
            body.pos().set_y(master_demo.unk_b0());
            body.pos().set_z(master_demo.unk_b4());
        }
        0x0B | 0x0C => {
            body.pos().set_x(master_demo.unk_ac());
            body.pos().set_y(master_demo.unk_b0());
            body.pos().set_z(master_demo.unk_b4());
        }
        _ => {}
    }

    // unknown: 0x80775080 resolves the message id for the volume singleton.
    let message = abi_call2!(
        crate::platform::rel(0x8077_5080),
        platform::read_u32(0x8042_A18C),
        sub_player.unk_1f4()
    );
    sub_player.set_unk_2d8((message) as i32);

    let model = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(model);
    let value = sub_member_294.unk_18() * scale;
    body.scale().set_x(value);
    body.scale().set_y(value);
    body.scale().set_z(value);
    // observed: the export re-reads the master pointer after the 0x80775080 call.
    let master = platform::read_u32(0x8042_A1A0) as usize;
    let master_obj2 = DaWmPlayer::at(master);
    let master_demo2 = DWmDemoActor::at(master);
    let master_body2 = DBaseActor::at(master);
    body.scale().set_x(master_body2.scale().x());
    body.scale().set_y(master_body2.scale().y());
    body.scale().set_z(master_body2.scale().z());

    sub_player.set_unk_2f8(0);
    abi_call1!(crate::platform::rel(0x8077_E680), this);
}

/// Fits a sphere/arc through three points and writes the resulting positions.
///
/// # Original
/// - Ghidra: `FUN_807813f0` at `0x807813F0` (696 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807813f0_FUN_807813f0.c`
///
/// # Arguments
/// * `this` - owner: instance count `+0x290`, result pointer table `+0x28C`.
/// * `a`, `b`, `c` - three live three-`f32` vectors; `b` is the apex, `a` and
///   `c` the ends.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one three-float position per instance through
/// `0x807816B0` into `*(*(this+0x28C) + i*4)`.
///
/// # Safety
/// `a`, `b`, `c` must be readable three-float vectors; `this+0x28C` must hold a
/// pointer table with `this+0x290` entries.
///
/// # Confidence
/// high - the arc-cosine clamp to `[-1, 1]`, the `180/pi` conversion and the
/// `|angle - 180| >= 10` sign fix are literal. Two notes: only the
/// `u.z*v.x - u.x*v.z` cross component is tested (`0x8078155C`), and the
/// `0x807816B0` call site sets `r7 = i` with no eighth argument (the third
/// vector is dead by then - the counter overwrote `r28` at `0x807815F4`).
pub unsafe fn fit_arc_through_three_points_807813f0(this: usize, a: usize, b: usize, c: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let mut u = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut v = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut lane = 0usize;
    while lane < 3 {
        u[lane] = RecFitArcThroughThreePoints807813f0A::at(a).unk_0(lane) - RecFitArcThroughThreePoints807813f0B::at(b).unk_0(lane);
        v[lane] = RecFitArcThroughThreePoints807813f0C::at(c).unk_0(lane) - RecFitArcThroughThreePoints807813f0B::at(b).unk_0(lane);
        lane += 1;
    }

    let len_u = call_f32_1(0x801C_14C0, u.as_ptr() as u32);
    let dot = u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let len_v = call_f32_1(0x801C_14C0, v.as_ptr() as u32);

    let mut cosine = (dot / len_u) / len_v;
    let one = platform::read_f32(crate::platform::rel(0x807C_F69C));
    let minus_one = platform::read_f32(crate::platform::rel(0x807C_F6C0));
    if cosine > one {
        cosine = one;
    } else if cosine < minus_one {
        cosine = minus_one;
    }
    let angle = f32_of_f32(0x802E_8608, cosine);
    let mut degrees = (platform::read_f32(crate::platform::rel(0x807C_F7F0)) * angle) / platform::read_f32(crate::platform::rel(0x807C_F7F4));

    // observed: `fcmpo` + `cror 2,1,2` + `bne` - the sign fix runs unless the
    // angle is already within ten degrees of 180.
    let straight = (degrees.abs() - platform::read_f32(crate::platform::rel(0x807C_F7F0))).abs();
    if platform::read_f32(crate::platform::rel(0x807C_F7A4)) <= straight {
        let cross_x = u[2] * v[0] - u[0] * v[2];
        if cross_x < platform::read_f32(crate::platform::rel(0x807C_F698)) {
            degrees = -degrees;
        }
    }

    // observed: the two edges are rebuilt and re-measured, then their length
    // difference becomes the integer `delta` handed to 0x807816B0.
    let mut near = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut far = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut lane = 0usize;
    while lane < 3 {
        near[lane] = RecFitArcThroughThreePoints807813f0A::at(a).unk_0(lane) - RecFitArcThroughThreePoints807813f0B::at(b).unk_0(lane);
        far[lane] = RecFitArcThroughThreePoints807813f0C::at(c).unk_0(lane) - RecFitArcThroughThreePoints807813f0B::at(b).unk_0(lane);
        lane += 1;
    }
    let near_length = call_f32_1(0x801C_14C0, near.as_ptr() as u32);
    let far_length = call_f32_1(0x801C_14C0, far.as_ptr() as u32);
    let delta = (far_length - near_length) as i32;

    let count = sub_player.unk_290();
    let mut index: i32 = 0;
    while index < count {
        let mut result = crate::platform::GuestLocal::new( [0u32; 3]);
        // observed: `xoris 0x8000` + `lfd 0x807CF798` (2^52 + 2^31) - the
        // signed-int conversion of `delta`.
        let delta_value = f64::from_bits(
            0x4330_0000_0000_0000u64 | ((delta as u32 ^ 0x8000_0000) as u64),
        ) - read_f64(crate::platform::rel(0x807C_F798));
        call_f32x2_u32x5(
            crate::platform::rel(0x8078_16B0),
            delta_value as f32,
            degrees,
            result.as_mut_ptr() as u32,
            this as u32,
            a as u32,
            b as u32,
            index as u32,
        );
        let position = ptr_at(ptr_at(this + 0x28C) + index as usize * 4);
        platform::write_u32(position, result[0]);
        RecFitArcThroughThreePointsPosition::at(position).set_unk_4(result[1]);
        RecFitArcThroughThreePointsPosition::at(position).set_unk_8(result[2]);
        index += 1;
    }
}

/// Selects the rider pose and rebuilds the hand attachment.
///
/// # Original
/// - Ghidra: `FUN_807807e0` at `0x807807E0` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807807e0_FUN_807807e0.c`
///
/// # Arguments
/// * `this` - rider: pose table `+0x294`, model source `+0x1CC`, character
///   `+0x1F4`, variant `+0x1F8`, cached pose `+0x2D8`, attachment `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the pose index through `0x80775030`, compares the two candidate
/// heights, switches the model through `0x8077E410`, then attaches
/// `wrist_l1`/`wrist_r1` (index 6) or the generated attachment name through
/// `0x80103410`.
///
/// # Safety
/// `this` must be a live rider; `[0x8042A18C]`, `[0x8042A26C]`,
/// `[0x80429F7C]` and the `+0x294`/`+0x1CC` tables must be valid.
///
/// # Confidence
/// high - the two `0x80103410` argument shapes (index 6 versus the shifted
/// `0x80100970`/`0x80100A50` form) and the `0x16`/`0x8B` fallback are literal.
pub unsafe fn select_sub_player_animation_807807e0(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let manager = platform::read_u32(0x8042_A18C);
    let index = abi_call3!(
        crate::platform::rel(0x8077_5030),
        manager,
        sub_player.unk_1f4(),
        (sub_player.unk_200() as u32)
    ) as i32;
    let table = sub_player.unk_294() as usize;
    let mut value = WmWordCell::at(
        table + Rec807807e0Table::OFFSET_UNK_298 + index.wrapping_mul(12) as u32 as usize,
    )
    .value();

    if platform::call1(0x8010_0F70, index as u32) != 0 {
        let mut first = crate::platform::GuestLocal::at_frame_unwritten(0x14, [0f32; 3]);
        abi_call3!(
            0x8010_0200,
            first.as_mut_ptr() as u32,
            manager,
            sub_player.unk_1f4()
        );
        let mut second = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
        abi_call3!(
            0x8010_0200,
            second.as_mut_ptr() as u32,
            manager,
            sub_player.unk_1f8()
        );
        // observed: the stream tests the second vector's Y against the first's.
        if second[1] < first[1] {
            let model = ptr_at(ptr_at(this + 0x1CC) + 4);
            value = if Rec807807e0Model::at(model).unk_152() == 5 {
                0x8B
            } else {
                0x16
            };
        }
    } else if index == 0x0E {
        let mut slot = 4usize;
        if RecSelectRiderPosePtrAt0x80429F7C::at(ptr_at(0x8042_9F7C)).unk_380() != 0 {
            slot = 2;
        }
        value = WmWordCell::at(table + Rec807807e0Table::OFFSET_UNK_298 + slot * 12).value();
    }

    let model = ptr_at(ptr_at(this + 0x1CC) + 4);
    let current = Rec807807e0Model::at(model).unk_154();
    if value != current || {
        let rate = call_f32_1(BANM_GET_RATE, (model + 0x28) as u32);
        let table = sub_player.unk_294() as usize;
        let offset = current.wrapping_mul(12) as usize;
        rate != WmFloatCell::at(table + Rec807807e0Table::OFFSET_UNK_29C + offset).value()
    } {
        call_f32_u32x3(
            crate::platform::rel(0x8077_E410),
            platform::read_f32(crate::platform::rel(0x807C_F698)),
            this as u32,
            index as u32,
            value,
        );
    }

    abi_call1!(0x800F_DC80, this);

    let model = ptr_at(ptr_at(this + 0x1CC) + 4);
    if index == 6 {
        let pose = vmethod0(model, 0x28);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            10,
            pose,
            crate::platform::rel(STR_WRIST_L1),
            body.angle().addr,
            0
        );
        sub_player.set_unk_1ac((attachment) as i32);

        let pose = vmethod0(model, 0x28);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            10,
            pose,
            crate::platform::rel(STR_WRIST_R1),
            body.angle().addr,
            0
        );
        sub_player.set_unk_1b0((attachment) as i32);
    } else {
        let kind = Rec807807e0Model::at(model).unk_151();
        let pose = vmethod0(model, 0x28);
        let name = abi_call1!(0x8010_0A50, kind as u32);
        let selector = abi_call1!(0x8010_0970, index as u32);
        let attachment = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            selector,
            pose,
            name,
            0,
            (this + 0x2EC) as u32
        );
        sub_player.set_unk_1ac((attachment) as i32);
    }

    sub_player.set_unk_2d8((index as u32) as i32);
}

/// Returns the cosine between two horizontal position differences.
///
/// Both vectors are built from `0x80100200`'s output for the three position ids
/// at `+0x1F4`/`+0x1F8`/`+0x1FC`, with the middle lane zeroed by two explicit
/// stores, then normalised through `0x801C14C0`. Any zero vector or repeated id
/// returns 0.0.
///
/// # Original
/// - Ghidra: `FUN_80781db0` at `0x80781DB0` (564 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781db0_FUN_80781db0.c`
///
/// # Arguments
/// * `this` - owner: ids `+0x1F4`, `+0x1F8`, `+0x1FC`.
///
/// # Returns
/// The normalised dot product, or 0.0 when a guard rejects the pair.
///
/// # Side effects
/// None; `0x80100200` only writes its output vector.
///
/// # Safety
/// `this` must hold three valid position ids and `0x8042A18C` a live database.
///
/// # Confidence
/// high - the paired-single block is fully field-encoded (`qr0`, `W=0`/`W=1`),
/// and the `(x, 0, z)` shape comes from two literal zero stores.
pub unsafe fn compute_horizontal_cosine_80781db0(this: usize) -> f32 {
    let sub_player = DaWmSubPlayer::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_F698));
    let database = platform::read_u32(0x8042_A18C);
    let near = sub_player.unk_1f4();
    if sub_player.unk_1fc() == near
        || sub_player.unk_1f8() == near
    {
        return zero;
    }

    let mut first = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut second = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as usize,
        database,
        near
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as usize,
        database,
        sub_player.unk_1fc()
    );
    let mut v1 = crate::platform::GuestLocal::new( [
        second[0] - first[0],
        0.0,
        second[2] - first[2],
    ]);

    abi_call3!(
        0x8010_0200,
        first.as_mut_ptr() as usize,
        database,
        near
    );
    abi_call3!(
        0x8010_0200,
        second.as_mut_ptr() as usize,
        database,
        sub_player.unk_1f8()
    );
    let mut v2 = crate::platform::GuestLocal::new( [
        second[0] - first[0],
        0.0,
        second[2] - first[2],
    ]);

    let zx = platform::read_f32(0x8037_7DC8);
    let zy = platform::read_f32(0x8037_7DCC);
    let zz = platform::read_f32(0x8037_7DD0);
    if (v1[0] == zx && 0.0 == zy && v1[2] == zz)
        || (v2[0] == zx && 0.0 == zy && v2[2] == zz)
    {
        return zero;
    }

    let length1 = call_f32_1(0x801C_14C0, v1.as_mut_ptr() as u32);
    let dot = (v1[0] * v2[0] + v1[1] * v2[1]) + v1[2] * v2[2];
    let length2 = call_f32_1(0x801C_14C0, v2.as_mut_ptr() as u32);
    // observed: `f30 / f31` then `/ f1` - two separate single-precision divides.
    (dot / length1) / length2
}

/// Blends the enemy-distance estimate and feeds the animation denominator.
///
/// `0x80780A90` supplies the distance, `0x80781880` gates the update, and the
/// `0x807818F0` branch selects between a `1.0 - 0.25*(f32)n` blend and a
/// four-level `0.1/0.75/1.0/1.2` ladder before the `0.9*x + 0.1*x` smoothing.
///
/// # Original
/// - Ghidra: `FUN_80780fa0` at `0x80780FA0` (520 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780fa0_FUN_80780fa0.c`
///
/// # Arguments
/// * `this` - enemy: smoothed value `+0x10C`, mode `+0x200`, state `+0x2A8`,
///   positions `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80780A90`, `0x8079A3E0`, `0x80781880`, `0x807818F0`, `0x80780A40`,
/// `0x807805C0` (at most twice), `0x80780B80`, `0x801C1650` and `0x802BE470`.
///
/// # Safety
/// `this` must be a live enemy and the `0x8042A1A0` manager initialised.
///
/// # Confidence
/// high - the four blend constants are literal and the `psq` words are only the
/// `f31`/`f30` prologue spill; the twice-written `+0x10C` is genuine.
pub unsafe fn da_wm_sub_player_calc_walk_speed(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let distance = call_f32_1(crate::platform::rel(0x8078_0A90), this as u32);
    let previous = body.forward_speed();
    let slot = abi_call1!(crate::platform::rel(0x8079_A3E0), platform::read_u32(0x8042_A1A0));
    if abi_call3!(
        crate::platform::rel(0x8078_1880),
        this,
        (sub_player.unk_200() as u32),
        slot
    ) != 0
    {
        return;
    }

    if abi_call1!(crate::platform::rel(0x8078_18F0), this) != 0 {
        // observed: the callee's `f1` is `1.0 - 0.75`, not the 1.0 the export
        // prints for its unprototyped call.
        let factor = platform::read_f32(crate::platform::rel(0x807C_F69C)) - platform::read_f32(crate::platform::rel(0x807C_F66C));
        let count = call_f32_u32(crate::platform::rel(0x8078_0A40), factor, this as u32);
        call_f32_u32(
            crate::platform::rel(0x8078_05C0),
            // observed: `xoris r3,r3,0x8000`: the count converts signed.
            platform::read_f32(crate::platform::rel(0x807C_F69C)) - factor * count as i32 as f32,
            this as u32,
        );
    } else if sub_player.unk_200() != 0
        && sub_player.unk_200() != 1
    {
        let first = abi_call1!(crate::platform::rel(0x8078_0B80), this);
        let second = if RecDaWmSubPlayerCalcWalkSpeedFirst::at(first as usize).unk_188() == 0 {
            0
        } else {
            abi_call1!(crate::platform::rel(0x8078_0B80), first)
        };
        if second != 0 {
            // observed: each `0x801C1650` leaves the squared distance in `f1`
            // and `0x802BE470` consumes it there; the result is discarded.
            let squared = call_u32x2_f32(
                0x801C_1650,
                (second + 0xAC) as u32,
                body.pos().addr,
            );
            let _ = call_f32_f32(MATH_FLOAT_SQRT, squared);
            let squared = call_u32x2_f32(
                0x801C_1650,
                (second + 0xAC) as u32,
                (first + 0xAC) as u32,
            );
            let _ = call_f32_f32(MATH_FLOAT_SQRT, squared);
        }
        let near = call_f32_1(crate::platform::rel(0x8078_12E0), this as u32);
        let seventy = platform::read_f32(crate::platform::rel(0x807C_F674)) * platform::read_f32(crate::platform::rel(0x807C_F664));
        if near > distance {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F7A0)), this as u32); // 0.1
            sub_player.set_unk_2a8(2);
        } else if distance < seventy {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F66C)), this as u32); // 0.75
            sub_player.set_unk_2a8(2);
        } else if distance <= platform::read_f32(crate::platform::rel(0x807C_F674))
            * platform::read_f32(crate::platform::rel(0x807C_F660))
        {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F69C)), this as u32); // 1.0
        } else {
            call_f32_u32(crate::platform::rel(0x8078_05C0), platform::read_f32(crate::platform::rel(0x807C_F668)), this as u32); // 1.2
            sub_player.set_unk_2a8(1);
        }
    }

    body.set_forward_speed(platform::read_f32(crate::platform::rel(0x807C_F7D8)) * previous       // 0.9
            + platform::read_f32(crate::platform::rel(0x807C_F7A0)) * body.forward_speed()); // 0.1
}

/// Re-initialises an actor at the manager's position for a respawn.
///
/// Snapshots the previous handle, allocates a new one through `0x8079A3E0`,
/// copies the manager's angle halfword, runs the two placement helpers with
/// three position snapshots, probes the course ground at `+0x1F4`, and clears
/// the two "active" bytes.
///
/// # Original
/// - Ghidra: `FUN_80780010` at `0x80780010` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780010_FUN_80780010.c`
///
/// # Arguments
/// * `this` - actor: handles `+0x200`/`+0x204`, angle `+0x1E6`, position
///   `+0xAC`, spawn record `+0x1F4`, mode `+0x1D0`, bytes `+0x18C`/`+0x20C`/
///   `+0x284`/`+0x2A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8079A3E0`, `0x80780510`, `0x8077E410`, `0x800F57A0`,
/// `0x80780BD0` and `0x807813F0`, and may zero the position height.
///
/// # Safety
/// `this` must be a live actor and the manager `[0x8042A1A0]` plus scene root
/// `[0x8042A18C]` loaded.
///
/// # Confidence
/// medium - every operand is explicit and the course arithmetic matches
/// `probe_scene_anchor_80781950`; the three `[f32; 3]` snapshots are consumed by two callees
/// whose vector roles are not visible in this REL.
pub unsafe fn start_arc_move_to_player_80780010(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let current_demo = || DWmDemoActor::at(platform::read_u32(0x8042_A1A0) as usize);
    let zero = platform::read_f32(crate::platform::rel(0x807C_F698)); // 0.0

    sub_player.set_unk_18c(1);
    sub_player.set_unk_204(sub_player.unk_200() as u32);
    sub_player.set_unk_200(abi_call1!(crate::platform::rel(0x8079_A3E0), manager) as i32);
    sub_player.set_unk_20c(0);
    sub_player.set_unk_2a4(0);
    sub_player.set_unk_1e6(current_demo().unk_102());

    abi_call1!(crate::platform::rel(0x8078_0510), this);
    call_f32_u32x3(
        crate::platform::rel(0x8077_E410),
        zero,
        this as u32,
        2,
        0xFFFF_FFFFu32,
    );
    sub_player.set_unk_1d0((7) as i32);

    // The first vector uses the reloaded global, the third uses the saved r28.
    let demo = current_demo();
    let mut first =
        crate::platform::GuestLocal::at_frame(0x2C, [demo.unk_ac(), demo.unk_b0(), demo.unk_b4()]);
    let second = crate::platform::GuestLocal::at_frame(
        0x20,
        [body.pos().x(), body.pos().y(), body.pos().z()],
    );
    let demo = DWmDemoActor::at(manager);
    let mut third =
        crate::platform::GuestLocal::at_frame(0x14, [demo.unk_ac(), demo.unk_b0(), demo.unk_b4()]);

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
    if abi_call3!(0x800F_57A0, course, sub_player.unk_1f4(), 0x800) != 0 {
        body.pos().set_y(zero);
        third[1] = zero;
        first[1] = zero;
    }

    // unknown: 0x80780BD0 / 0x807813F0 vector roles; the argument order is the
    // export's own (`&first`, `&second`, `&third`).
    let out = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    abi_call4!(
        crate::platform::rel(0x8078_0BD0),
        out.as_mut_ptr() as usize,
        this,
        first.as_mut_ptr() as usize,
        (current_demo().unk_102() as i16) as i32 as u32
    );
    let second_ptr = second.as_mut_ptr() as usize;
    let third_ptr = third.as_mut_ptr() as usize;
    abi_call4!(
        crate::platform::rel(0x8078_13F0),
        this,
        second_ptr,
        third_ptr,
        out.as_mut_ptr() as usize
    );

    sub_player.set_unk_284(0);
    sub_player.set_unk_2c4(zero);
}

/// Evaluates one sample of a rotated spread along a line.
///
/// Quantises `angle_rate * index / (count - 1) * 32767 / 180` to a 16-bit angle,
/// builds a basis from it, rotates the `from - base` delta, normalises it, scales
/// it by `delta * index / (count - 1) + length` and adds `base`.
///
/// # Original
/// - Ghidra: `FUN_807816b0` at `0x807816B0` (460 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807816b0_FUN_807816b0.c`
///
/// # Arguments
/// * `out` - three-float destination (`r3`).
/// * `ctx` - context with the sample count at `+0x290` (`r4`).
/// * `from` - three-float source (`r5`).
/// * `base` - three-float origin (`r6`).
/// * `index` - sample index (`r7`).
/// * `delta` - per-sample spread (`f1`).
/// * `angle_rate` - total angle in degrees (`f2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016ED10`, `0x801C1160`, `0x80170980` and `0x801C14C0`.
///
/// # Safety
/// `out`, `from` and `base` must each be readable/writable for twelve bytes and
/// `ctx + 0x290` readable.
///
/// # Confidence
/// medium - all seven arguments and both conversion ladders are verified from the
/// registers; the 48-byte basis produced only by `0x8016ED10` is emitted as an
/// opaque word block because its layout is not visible in this REL.
pub unsafe fn sample_rotated_spread_807816b0(
    out: *mut f32,
    ctx: usize,
    from: *const f32,
    base: *const f32,
    index: i32,
    delta: f32,
    angle_rate: f32,
) {
    let count = Rec807816b0Ctx::at(ctx).unk_290() as i32;

    // observed: 32767.0 * (angle_rate * index) / (count - 1) / 180.0, truncated
    // by `fctiwz` and stored as a 16-bit value.
    let angle = (angle_rate * index as f32) / (count - 1) as f32 * 32767.0 / 180.0;
    let angle_word = crate::platform::GuestLocal::new( (angle as i32) as u16);

    let mut basis = crate::platform::GuestLocal::new( [0u32; 12]); // unknown: 48-byte basis produced by 0x8016ED10
    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_f32(from as usize) - platform::read_f32(base as usize),
        RecSampleRotatedSpreadFrom::at(from as usize).unk_4() - RecSampleRotatedSpreadBase::at(base as usize).unk_4(),
        RecSampleRotatedSpreadFrom::at(from as usize).unk_8() - RecSampleRotatedSpreadBase::at(base as usize).unk_8(),
    ]);
    abi_call2!(
        M_MTX_YROT_S,
        basis.as_mut_ptr() as usize,
        ((angle_word.as_ptr() as *const u16)) as usize
    );
    // observed: the same pointer is passed as source and destination.
    abi_call3!(
        0x801C_1160,
        basis.as_mut_ptr() as usize,
        vector.as_mut_ptr() as usize,
        vector.as_mut_ptr() as usize
    );
    abi_call1!(M_VEC3_NORMALIZE, vector.as_mut_ptr() as usize);

    let mut difference = crate::platform::GuestLocal::new( [
        platform::read_f32(from as usize) - platform::read_f32(base as usize),
        RecSampleRotatedSpreadFrom::at(from as usize).unk_4() - RecSampleRotatedSpreadBase::at(base as usize).unk_4(),
        RecSampleRotatedSpreadFrom::at(from as usize).unk_8() - RecSampleRotatedSpreadBase::at(base as usize).unk_8(),
    ]);
    let length = call_f32_1(0x801C_14C0, difference.as_mut_ptr() as u32);
    let scale = (delta * index as f32) / (count - 1) as f32 + length;

    platform::write_f32(out as usize, vector[0] * scale + platform::read_f32(base as usize));
    RecSampleRotatedSpreadOut::at(out as usize).set_unk_4(vector[1] * scale + RecSampleRotatedSpreadBase::at(base as usize).unk_4());
    RecSampleRotatedSpreadOut::at(out as usize).set_unk_8(vector[2] * scale + RecSampleRotatedSpreadBase::at(base as usize).unk_8());
}

/// Proximity / pending test for the `0x8042A1A0` manager.
///
/// Projects the manager's `+0x2D0` direction against its `+0xAC` position,
/// takes the length of the result, and - only when that is below FLT_EPSILON -
/// ticks the countdown at `+0x2D4`. A secondary test then compares the actor's
/// distance from the manager against twice `0x807812E0`'s answer and the actor's
/// height against the manager's.
///
/// # Original
/// - Ghidra: `FUN_807819b0` at `0x807819B0` (388 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807819b0_FUN_807819b0.c`
///
/// # Arguments
/// * `this` - actor: countdown `+0x2D4`, gate word `+0x220`, position `+0xAC`.
///
/// # Returns
/// `1` when the actor is within twice its radius or below the manager, else `0`.
///
/// # Side effects
/// May write the countdown word at `+0x2D4`.
///
/// # Safety
/// `this` must be a live actor and the manager `[0x8042A1A0]` loaded.
///
/// # Confidence
/// high - every operand is a literal offset and two of the five callees are
/// already translated; the distance comparison is the `CR0.LT` bit
/// (`mfcr`/`rlwinm 1,31,31` at `0x80781ACC`).
pub unsafe fn update_proximity_countdown_807819b0(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let manager = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(manager);
    let demo = DWmDemoActor::at(manager);
    let body_view = DBaseActor::at(manager);
    let mut direction = crate::platform::GuestLocal::new( [
        wm_player.unk_2d0(),
        wm_player.unk_2d4(),
        wm_player.unk_2d8(),
    ]);
    let dot = call_u32x2_f32(
        0x801C_1650,
        body_view.pos().addr,
        direction.as_mut_ptr() as u32,
    );
    // observed: `0x802BE470` takes its argument in `f1` and returns `f1`.
    let projected = f32_of_f32(0x802B_E470, dot).abs();

    let mut hit = false;
    if projected <= platform::read_f32(crate::platform::rel(0x807C_F7A8)) {
        let countdown = sub_player.unk_2d4();
        if countdown < 0 {
            sub_player.set_unk_2d4((2) as i32);
        } else if countdown == 0 {
            hit = true;
        } else {
            sub_player.set_unk_2d4(((countdown - 1) as u32) as i32);
        }
    }

    let armed = if hit {
        ((sub_player.unk_220() as u32) == 0) as u32
    } else {
        0
    };

    let mut near = 0u32;
    if armed != 0 {
        let mut delta = crate::platform::GuestLocal::new( [
            body.pos().x() - demo.unk_ac(),
            body.pos().y() - demo.unk_b0(),
            body.pos().z() - demo.unk_b4(),
        ]);
        let length = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32);
        let radius = crate::platform::in_frame(crate::platform::rel(0x8078_12E0u32), || da_wm_sub_player_get_player_order_distance(this));
        // observed: `fcmpo` + `mfcr` + `rlwinm ...,1,31,31` extracts `CR0.GT`.
        near = (length < platform::read_f32(crate::platform::rel(0x807C_F7FC)) * radius) as u32;
    }

    let mut below = 0u32;
    if crate::platform::in_frame(crate::platform::rel(0x8078_1950u32), || probe_scene_anchor_80781950(this)) != 0
        && body.pos().y() < demo.unk_b0()
    {
        below = 1;
    }

    ((near | below) != 0) as u32
}

/// Adds a rotated offset to a caller vector, or passes the vector through.
///
/// `0x80775800(manager, *(this+0x1F8))` selects the two arms: non-zero copies
/// `src` to `out`, zero builds an offset from the height at `0x807812E0` and
/// the angle `0x80781330(this) + extra`, rotates it through the 48-byte basis
/// produced by `0x8016ED10`, and adds it to `src`.
///
/// # Original
/// - Ghidra: `FUN_80780bd0` at `0x80780BD0` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780bd0_FUN_80780bd0.c`
///
/// # Arguments
/// * `out` - three-float destination.
/// * `this` - actor: key word `+0x1F8`.
/// * `src` - three-float source.
/// * `extra` - angle added to the actor's own angle before truncation to 16
///   bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..2]` and populates a 48-byte stack basis.
///
/// # Safety
/// `out` and `src` must be valid for three floats; `this` must be live.
///
/// # Confidence
/// medium - both arms, the four call sites and the three stores are literal;
/// the 48-byte basis is produced only by `0x8016ED10`, so its layout stays
/// opaque.
pub unsafe fn add_rotated_offset_80780bd0(out: *mut f32, this: usize, src: *const f32, extra: i16) {
    let sub_player = DaWmSubPlayer::at(this);
    // observed: the manager pointer is loaded from main.dol cell 0x8042A18C.
    let manager = platform::read_u32(0x8042_A18C);
    if abi_call2!(crate::platform::rel(0x8077_5800), manager, sub_player.unk_1f8()) != 0 {
        platform::write_f32(out as usize, platform::read_f32(src as usize));
        RecAddRotatedOffsetOut::at(out as usize).set_unk_4(platform::read_f32(src as usize + 4));
        RecAddRotatedOffsetOut::at(out as usize).set_unk_8(platform::read_f32(src as usize + 8));
        return;
    }

    let height = call_f32_1(crate::platform::rel(0x8078_12E0), this as u32);
    let angle = abi_call1!(crate::platform::rel(0x8078_1330), this) as u16;
    let mut angle_slot = crate::platform::GuestLocal::new( [0u16; 8]);
    // observed: `sth` truncates the 32-bit sum to 16 bits.
    angle_slot[0] = angle.wrapping_add(extra as u16);

    let mut vector = crate::platform::GuestLocal::new( [0u32; 4]);
    platform::write_f32(
        vector.as_mut_ptr() as usize,
        platform::read_f32(crate::platform::rel(0x807C_F698)), // 0.0
    );
    RecAddRotatedOffsetVectorAsMutPtr::at(vector.as_mut_ptr() as usize).set_unk_4(platform::read_f32(crate::platform::rel(0x807C_F698)),);
    RecAddRotatedOffsetVectorAsMutPtr::at(vector.as_mut_ptr() as usize).set_unk_8(height);

    // unknown: 0x8016ED10(&basis48, &angle) and 0x801C1160(&basis48, &v, &v)
    // are the rotation pair; the basis is never read as anything else here.
    let mut basis = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call2!(
        M_MTX_YROT_S,
        basis.as_mut_ptr() as u32,
        angle_slot.as_ptr() as u32
    );
    abi_call3!(
        0x801C_1160,
        basis.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );

    platform::write_f32(
        out as usize,
        platform::read_f32(vector.as_ptr() as usize) + platform::read_f32(src as usize),
    );
    RecAddRotatedOffsetOut::at(out as usize).set_unk_4(RecAddRotatedOffsetVectorAsPtr::at(vector.as_ptr() as usize).unk_4() + platform::read_f32(src as usize + 4));
    RecAddRotatedOffsetOut::at(out as usize).set_unk_8(RecAddRotatedOffsetVectorAsPtr::at(vector.as_ptr() as usize).unk_8() + platform::read_f32(src as usize + 8));
}

/// Re-resolves one pane's level/scale record and inherits the facing angle.
///
/// Copies the two-word lookup at `0x80782050(this+0x214)` to `+0x1F8`/`+0x26C`,
/// asks `0x800F57A0` for the level record and stores `1.0` when it is absent or
/// `0.95` when present, then samples the three floats at `m+0x2D0..0x2D8`
/// through `0x801C1650` and reduces the implicit `f1` with `0x802BE470`. A
/// non-zero reduction copies `m+0x102` into the signed halfword at `+0x1E6`;
/// finally `+0x200` moves to `+0x204` and the pane record is re-resolved.
///
/// # Original
/// - Ghidra: `FUN_80780e20` at `0x80780E20` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780e20_FUN_80780e20.c`
///
/// # Arguments
/// * `this` - pane: level key `+0x1F4`, lookup base `+0x214`, facing `+0x1E6`,
///   record `+0x200`/`+0x204`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five calls and seven field writes.
///
/// # Safety
/// `this` must be a live pane and both manager tables reachable.
///
/// # Confidence
/// medium - both strides, the two scale constants and every store are literal;
/// the two-word lookup, the implicit float return and `0x802BE470`'s role are
/// inferred.
pub unsafe fn load_next_trail_node_80780e20(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    // observed: main.dol cell 0x8042A18C holds the manager pointer; the
    // wave-132 prose printed 0x8043A18C.
    let manager = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(manager);
    let lookup = abi_call1!(crate::platform::rel(0x8078_2050), this + 0x214) as usize;
    sub_player.set_unk_1f8(platform::read_u32(lookup));
    sub_player.set_unk_26c((RecLoadNextTrailNodeLookup::at(lookup).unk_4()) as i32);

    let index = (world_scene.unk_338c() as u32) as usize;
    let level = abi_call3!(
        0x800F_57A0,
        manager + index * 0x16518 + 0x3394,
        sub_player.unk_1f4(),
        0x100
    );
    sub_player.set_unk_310(if level == 0 {
            platform::read_f32(crate::platform::rel(0x807C_F69C)) // 1.0
        } else {
            platform::read_f32(crate::platform::rel(0x807C_F7D0)) // 0.95
        });

    // observed: 0x8042A1A0 is the main.dol actor cell.
    let actor = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    sample[0] = wm_player.unk_2d0();
    sample[1] = wm_player.unk_2d4();
    sample[2] = wm_player.unk_2d8();
    // observed: 0x801C1650 leaves its length in `f1`, which 0x802BE470
    // consumes without any register setup between the two calls.
    let length = call_u32x2_f32(
        0x801C_1650,
        body.pos().addr,
        sample.as_mut_ptr() as u32,
    );
    let reduced = f32_of_f32(0x802B_E470, length);
    if reduced > platform::read_f32(crate::platform::rel(0x807C_F698)) {
        sub_player.set_unk_1e6(demo.unk_102());
    }

    sub_player.set_unk_204(sub_player.unk_200() as u32);
    let index = (world_scene.unk_338c() as u32) as usize;
    let record = abi_call3!(
        D_WM_CONNECT_GET_DIR,
        manager + 0x5C7F4 + index * 0x3F08,
        sub_player.unk_1f4(),
        sub_player.unk_1f8()
    );
    sub_player.set_unk_200((record) as i32);
}

/// Places the actor along a path with a distance bucket.
///
/// Stores `kind` at `+0x270`, requests the path type from the `{4, 9, 10}` table
/// at `0x807CF7C4`, copies the caller position to `+0x1D8..+0x1E0`, and picks
/// bucket `15` when `0x80780A90(this)` is below `70.0 * 0.5`. The delta
/// `pos - this position` and the source record's `+0x18` float go to
/// `0x800F69F0` together with the caller's `extra` and `scale`.
///
/// # Original
/// - Ghidra: `FUN_80780d00` at `0x80780D00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780d00_FUN_80780d00.c`
///
/// # Arguments
/// * `this` - actor: path kind `+0x270`, position `+0xAC..+0xB4`, source
///   record `+0x294`.
/// * `kind` - table index; the shipped caller passes `0`.
/// * `pos` - three input floats.
/// * `extra` - forwarded distance argument.
/// * `scale` - the `f1` argument of `0x800F69F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One path request, three position stores and one placement call.
///
/// # Safety
/// `this` and `pos` must be live and `kind` must be 0..2 for the table read.
///
/// # Confidence
/// medium - the threshold, the table and every argument are literal; the
/// placement callee's contract is not visible here.
pub unsafe fn start_sub_player_jump_to_position_80780d00(
    this: usize,
    kind: u32,
    pos: *const f32,
    extra: i32,
    scale: f32,
) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    sub_player.set_unk_270(kind);
    // observed: the {4, 9, 10} path-type table at 0x807CF7C4, indexed by kind.
    let type_id = platform::read_u32(crate::platform::rel(TBL_807CF7C4) + kind as usize * 4);
    call_f32_u32x3(
        crate::platform::rel(0x8077_E410),
        platform::read_f32(crate::platform::rel(0x807C_F698)), // 0.0
        this as u32,
        type_id,
        u32::MAX,
    );

    sub_player.set_unk_1d8(platform::read_f32(pos as usize));
    sub_player.set_unk_1dc(RecPlaceActorOnPathPos::at(pos as usize).unk_4());
    sub_player.set_unk_1e0(RecPlaceActorOnPathPos::at(pos as usize).unk_8());

    let reached = call_f32_1(crate::platform::rel(0x8078_0A90), this as u32);
    // observed: 70.0 * 0.5 = 35.0, the shipped two-load product.
    let threshold = platform::read_f32(crate::platform::rel(0x807C_F674)) * platform::read_f32(crate::platform::rel(0x807C_F7B0));
    let bucket = if reached < threshold { 15 } else { 0 };

    let delta = crate::platform::GuestLocal::new( [
        platform::read_f32(pos as usize) - body.pos().x(),
        RecPlaceActorOnPathPos::at(pos as usize).unk_4() - body.pos().y(),
        RecPlaceActorOnPathPos::at(pos as usize).unk_8() - body.pos().z(),
    ]);
    let source = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(source);
    let f2 = sub_member_294.unk_18();
    // unknown: 0x800F69F0(scale, f2, f3, this, pos, bucket, extra, &delta).
    call_f32x3_u32x5(
        0x800F_69F0,
        scale,
        f2,
        f2,
        this as u32,
        pos as u32,
        bucket,
        extra as u32,
        delta.as_ptr() as u32,
    );
}

/// Answers whether the opponent is more than 45 degrees away.
///
/// Converts the opponent's `+0x102` angle and the actor's `+0x1E6`/`+0x1EC`
/// angles from 16-bit units to degrees (`* 360/65536`), wraps each negative
/// value by `+360.0`, and returns `1` when `|opponent - ownA| > 45.0`. When the
/// first test fails and the state word at `+0x1D0` is `6`, it repeats the test
/// with `ownB`; otherwise it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807811d0` at `0x807811D0` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807811d0_FUN_807811d0.c`
///
/// # Arguments
/// * `this` - actor: angles `+0x1E6`/`+0x1EC`, state word `+0x1D0`.
///
/// # Returns
/// `1` when the angular difference exceeds `45.0`, else `0`.
///
/// # Side effects
/// None: a leaf with no call and no store.
///
/// # Safety
/// `this` must be live and `[0x8042A1A0]` must hold the opponent object.
///
/// # Confidence
/// high - all 64 words decode, there is no indirection, and the constants were
/// read from the shipped images. The specification printed the opponent cell as
/// `0x80429EA0`; the shipped instruction is `lwz r5,-24160(r4)` with
/// `lis r4,0x8043`, i.e. `0x8042A1A0` (Ghidra's `_DAT_8042a1a0`).
pub unsafe fn check_opponent_angle_gap_807811d0(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let opponent = platform::read_u32(0x8042_A1A0) as usize;
    let demo = DWmDemoActor::at(opponent);
    let scale = platform::read_f32(0x8042_DCD8); // observed: 360/65536
    let mut theirs =
        (demo.unk_102() as i16) as f32 * scale;
    let mut own_a = (sub_player.unk_1e6() as i16) as f32 * scale;
    let mut own_b = (sub_player.unk_1ec() as i16) as f32 * scale;

    if theirs < 0.0 {
        theirs += 360.0; // observed: 0x807CF7DC
    }
    if own_a < 0.0 {
        own_a += 360.0;
    }
    if own_b < 0.0 {
        own_b += 360.0;
    }

    // observed: `fabs` + `frsp` then `bgt` against 45.0 (0x807CF7E0)
    if (theirs - own_a).abs() > 45.0 {
        return 1;
    }
    if (sub_player.unk_1d0() as u32) != 6 {
        return 0;
    }
    if (theirs - own_b).abs() > 45.0 {
        1
    } else {
        0
    }
}

/// Returns the distance to the first live actor on `this`'s chain.
///
/// Computes three lengths: `this+0xAC` to the chain head, the chain head to
/// `this+0x1D8`, and `this+0x1D8` to `this+0xAC`. With one live actor it keeps
/// the direct distance only when `this+0x200` equals the manager's `+0x23C` id;
/// otherwise it keeps the direct distance only when the ids agree or the state
/// word `+0x1D0` is `3`, and returns the two-leg path length otherwise.
///
/// # Original
/// - Ghidra: `FUN_80780a90` at `0x80780A90` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80780a90_FUN_80780a90.c`
///
/// # Arguments
/// * `this` - actor: positions `+0xAC` and `+0x1D8`, id `+0x200`, state `+0x1D0`.
///
/// # Returns
/// The selected `f32` length in `f1`.
///
/// # Side effects
/// Four calls on already-translated helpers plus `0x801C1650`.
///
/// # Safety
/// The `+0x188` chain and the `0x8042A1A0` manager pointer must be live.
///
/// # Confidence
/// medium - every instruction is literal and all four callees exist; only the
/// meaning of the `+0x1D8` second position and of state `3` is inferred.
pub unsafe fn da_wm_sub_player_get_distance_to_ahead_player(this: usize) -> f32 {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let other = abi_call1!(crate::platform::rel(0x8078_0B80), this) as usize;

    // unknown: 0x801C1650 returns the *squared* distance between two positions.
    let d1 = call_f32_f32(
        MATH_FLOAT_SQRT,
        call_u32x2_f32(0x801C_1650, body.pos().addr, (other + 0xAC) as u32),
    );
    let d2 = call_f32_f32(
        MATH_FLOAT_SQRT,
        call_u32x2_f32(0x801C_1650, (this + 0x1D8) as u32, (other + 0xAC) as u32),
    );
    let d3 = call_f32_f32(
        MATH_FLOAT_SQRT,
        call_u32x2_f32(0x801C_1650, body.pos().addr, (this + 0x1D8) as u32),
    );
    let two_leg = d2 + d3;

    let count = abi_call1!(crate::platform::rel(0x8078_0A40), this) as i32;
    if count == 1 {
        if (sub_player.unk_200() as u32)
            == RecDaWmSubPlayerGetDistanceToAheadPlayerPtrAt0x8042A1A0::at(ptr_at(0x8042_A1A0))
                .unk_23c()
        {
            d1
        } else {
            two_leg
        }
    } else if (sub_player.unk_200() as u32)
        == RecDaWmSubPlayerGetDistanceToAheadPlayerOther::at(other).unk_200()
        || (sub_player.unk_1d0() as u32) == 3
    {
        d1
    } else {
        two_leg
    }
}

/// Writes a mode-selected transformed actor position.
///
/// Asks `0x800FC040` for a control mode: mode `0` uses angle bias `0x7FFF`,
/// mode `1` uses `0x3FFF`, and any other mode writes nothing. Each arm obtains
/// the manager position through `0x80775860` and combines it with the actor
/// through [`add_rotated_offset_80780bd0`].
///
/// # Original
/// - Ghidra: `FUN_80781b60` at `0x80781B60` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781b60_FUN_80781b60.c`
///
/// # Arguments
/// * `out` - destination triple, written only for modes 0 and 1.
/// * `actor` - actor passed to the position combiner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls per selected arm and three float stores.
///
/// # Safety
/// `out` must be writable for three floats; the `0x8042A18C` manager must exist.
///
/// # Confidence
/// medium - both arms, both angle biases and the copies are literal; only the
/// meaning of `0x800FC040`'s modes (control-character selection) is inferred.
pub unsafe fn write_transformed_actor_position_80781b60(out: *mut f32, actor: usize) {
    // unknown: 0x8042A18C is a manager singleton.
    let manager = platform::read_u32(0x8042_A18C);
    // unknown: 0x800FC040 selects a control mode: 0 and 1 are the two arms,
    // anything else means "write nothing".
    let mode = call0_ret(0x800F_C040);

    let mut source = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let mut dst = crate::platform::GuestLocal::new( [0.0f32; 3]);
    let extra = match mode {
        0 => 0x7FFFi16, // observed: `li r6,32767`
        1 => 0x3FFFi16, // observed: `li r6,16383`
        _ => return,
    };

    // unknown: 0x80775860 writes the manager's three-float position.
    abi_call2!(crate::platform::rel(0x8077_5860), source.as_mut_ptr(), manager);
    crate::platform::in_frame(crate::platform::rel(0x8078_0BD0u32), || add_rotated_offset_80780bd0(dst.as_mut_ptr(), actor, source.as_ptr(), extra));

    platform::write_f32(out as usize, dst[0]);
    platform::write_f32(out as usize + (1) * 4, dst[1]);
    platform::write_f32(out as usize + (2) * 4, dst[2]);
}

/// Enters the spawn state: copies a global transform, orients and starts an effect.
///
/// Copies the three signed halfwords at `+0x100..+0x106` of the global transform
/// into `this+0x1E4..+0x1E8`, orients the actor from the direction cell at
/// `0x80377DEC`, starts the spawn helper with `0.0` and `-1`, then pushes a
/// twelve-entry camera parameter pair from the entity at `+0x1CC`.
///
/// # Original
/// - Ghidra: `FUN_80781d10` at `0x80781D10` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781d10_FUN_80781d10.c`
///
/// # Arguments
/// * `this` - actor: rotation shorts `+0x1E4`, entity `+0x1CC`.
/// * `arg` - second argument of the spawn-state helper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three halfwords and calls four external helpers.
///
/// # Safety
/// `this` must be a live actor; the BSS cells `0x8042A1A0` and `0x8042A27C` must
/// hold live objects.
///
/// # Confidence
/// medium - steps 1, 3, 4 and 5 are literal; `0x800F6410` has no export row and
/// is carried as an unknown call that consumes the vector at `0x80377DEC`.
pub unsafe fn face_and_animate_with_voice_80781d10(this: usize, arg: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    // unknown: 0x8042A1A0 is a BSS pointer to the global transform record.
    let transform = ptr_at(0x8042_A1A0);
    // observed: three `lha`/`sth` pairs - the bits are copied unchanged.
    for i in 0..3usize {
        WmHalfCell::at(this + DaWmSubPlayer::OFFSET_UNK_1E4 + 2 * i).set_value(
            WmHalfCell::at(transform + RecEnterSpawnStateTransform::OFFSET_UNK_100 + 2 * i).value(),
        );
    }

    // unknown: 0x800F6410(this, &vec3) normalises the direction cell at
    // 0x80377DEC and picks an orientation arm; no Ghidra export exists for it.
    abi_call2!(0x800F_6410, this, 0x8037_7DEC);

    // unknown: 0x8077E410(0.0, this, arg, -1) is the spawn-state entry helper.
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, arg as u32, 0xFFFF_FFFF);

    let entity = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(entity);
    let sub = sub_member_1cc.unk_4() as usize;
    let sub_obj = WmSubPlayerUnk1ccUnk4::at(sub);
    // unknown: 0x80104FD0(camera_owner, 12, sub[0x151], sub[0x152]).
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        ptr_at(0x8042_A27C),
        12,
        sub_obj.unk_151(),
        sub_obj.unk_152()
    );
}

/// Tail-calls `0x800F6D60` with the name table `0x807CF608` and count `6`.
///
/// # Original
/// - Ghidra: `FUN_80781c80` at `0x80781C80` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c80_FUN_80781c80.c`
///
/// # Arguments
/// * `this` - first argument forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects; the body itself only builds `r4`/`r5`.
///
/// # Safety
/// The `this` value must be valid for `0x800F6D60`.
///
/// # Confidence
/// medium - the four words decode exactly (`r4 = 0x807CF608`, `r5 = 6`, tail
/// `b`), but the export truncates at `halt_baddata`, so the first argument is
/// address-only.
pub unsafe fn forward_to_hash_0bba0d02_e2db304b_80781c80(this: usize) -> u32 {
    abi_call3!(0x800F_6D60, this, crate::platform::rel(0x807C_F608u32), 6)
}

/// Plays a record's effect through `0x80104FD0`.
///
/// # Original
/// - Ghidra: `FUN_80781c90` at `0x80781C90` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80781c90_FUN_80781c90.c`
///
/// # Arguments
/// * `this` - object with the record pointer at `+0x1CC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Reads the two effect bytes `+0x151`/`+0x152` of the record and tail-calls
/// `0x80104FD0(pool, 9, byte151, byte152)` where `pool` is the `main.dol` word
/// at `0x8043A27C`.
///
/// # Safety
/// `+0x1CC` must hold a live record, and `0x8043A27C` must hold the effect pool.
///
/// # Confidence
/// high - the two dependent loads, both bytes, the literal `9` and the tail
/// branch are literal; `0x80104FD0` is the effect dispatcher documented in
/// `worldmap.rs`.
pub unsafe fn play_player_voice_80781c90(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let record = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(record);
    let entry = sub_member_1cc.unk_4() as usize;
    let entry_obj = WmSubPlayerUnk1ccUnk4::at(entry);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        9,
        entry_obj.unk_151(),
        entry_obj.unk_152()
    )
}

/// Tail-branches to `0x80100940` and forwards all arguments.
///
/// # Original
/// - Ghidra: `FUN_807812d0` at `0x807812D0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807812d0_thunk_EXT_FUN_80100940.c`
///
/// # Arguments
/// * `this` - forwarded unchanged in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x80100940`.
///
/// # Confidence
/// medium - the only raw word is the tail branch; `0x80100940` is outside this
/// REL, so the one-argument shape is inferred from the surrounding family.
pub unsafe fn da_wm_sub_player_get_sub_player_num(this: usize) -> u32 {
    abi_call1!(DA_WM_PLAYER_GET_SUB_PLAYER_NUM, this)
}

/// Re-applies the per-slot pose/motion record when the cached mode changed.
///
/// # Original
/// - Ghidra: `FUN_8077e410` at `0x8077E410` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077e410_FUN_8077e410.c`
///
/// # Arguments
/// * `value` - `f1`, forwarded untouched to the model's `+0x84` refresh
///   unless `index` is `0` (see below). Callers load it with `lfs` from
///   `0x807CF698` (`0.0`), so it is a single-precision argument, not a double.
/// * `this` - player-model actor; `+0x294` holds the record table pointer,
///   `+0x1CC` the player view and `+0x1F0` the cached mode word.
/// * `index` - record index, multiplied by the `0xC`-byte record stride.
/// * `mode` - `0xFFFFFFFF` selects the record's own id at `+0x298`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the resolved mode to `+0x1F0` and, when the body runs, calls the
/// model's virtual `+0x5C` with the two record floats plus `0.0` and the mode,
/// then virtual `+0x84` with the frame value. For `index == 0` it also clears
/// the mode to `0` when `+0x2F8` is set and re-derives the frame value through
/// `0x800B2F10` from `model[+0x50] - 1.0f`.
///
/// # Safety
/// `this` must be live with a valid `+0x294` table and `+0x1CC` view.
///
/// # Confidence
/// high - the early-out is the short-circuited `mode == +0x1F0` /
/// `record[+0x29C] == 0x801680C0(model + 0x28)` pair, every field offset and
/// both virtual slots come from the raw words; the meaning of the mode word is
/// `// inferred:` from the `0x298/0x29C/0x2A0` record shape.
pub unsafe fn reapply_slot_pose_8077e410(value: f32, this: usize, index: u32, mode: u32) {
    let sub_player = DaWmSubPlayer::at(this);
    let record = sub_player.unk_294() as usize + index as usize * 0xC;
    let first = Rec8077e410Record::at(record).unk_29c();
    let second = Rec8077e410Record::at(record).unk_2a0();
    let mut mode = mode;
    if mode == 0xFFFF_FFFF {
        mode = Rec8077e410Record::at(record).unk_298();
    }
    // observed: the `cmpwi r5,2` at 0x8077E474 has no consumer - the next
    // instruction overwrites both the register and cr0.
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);

    // observed: `fcmpu` + `beq` keeps the `==` sense; an unordered pair falls
    // through into the body, exactly like the raw words.
    if mode == (sub_player.unk_1f0() as u32)
        && first == call_f32_1(BANM_GET_RATE, (model + 0x28) as u32)
    {
        return;
    }

    let mut frame = value;
    if index == 0 {
        if sub_player.unk_2f8() != 0 {
            mode = 0;
        }
        frame = f32_of_f32(
            0x800B_2F10,
            model_obj.unk_50() - platform::read_f32(crate::platform::rel(0x807C_F69C)),
        );
    }
    sub_player.set_unk_1f0((mode) as i32);

    let set_pose = platform::read_u32(platform::read_u32(model) as usize + 0x5C) as usize;
    call_f32x3_u32x2(
        set_pose,
        first,
        second,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        model as u32,
        mode,
    );
    let refresh = platform::read_u32(platform::read_u32(model) as usize + 0x84) as usize;
    // observed: `fmr f1,f29` passes the frame value in f1; the export lost it.
    call_f32_u32(refresh, frame, model as u32);
}


/// Seeds the target position and countdown used by the respawn state.
///
/// # Original
/// - Ghidra: `FUN_8077cd80` at `0x8077CD80` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077cd80_FUN_8077cd80.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `count` - segment count; the countdown keeps `count - 1`.
/// * `target` - 12-byte vector copied to `+0x1D8` (the target position).
/// * `variant` - word stored at `+0x2E8`, forwarded to `0x8077CED0`.
/// * `offset` - 12-byte vector copied to `+0x2AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1D8..+0x1E0`, `+0x2AC..+0x2B4`, `+0x2E8` and `+0x2C0`; calls the
/// animation selector `0x8077E410` with slot `4`, then the spawn helper
/// `0x8077CED0`.
///
/// # Safety
/// `actor` must be live for at least `0x2E9` bytes; both vectors must be
/// readable for 12 bytes.
///
/// # Confidence
/// medium - every store and both call argument lists are literal; the role of
/// the `+0x2E8` word is `// inferred:` from its use as a spawn argument.
pub unsafe fn start_sub_player_repeat_jump_8077cd80(actor: usize, count: i32, target: usize, variant: u32, offset: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    sub_player.set_unk_1d8(f32::from_bits(platform::read_u32(target)));
    sub_player.set_unk_1dc(f32::from_bits(Rec8077cd80Target::at(target).unk_4()));
    sub_player.set_unk_1e0(f32::from_bits(Rec8077cd80Target::at(target).unk_8()));
    sub_player.set_unk_2e8(variant);
    sub_player.set_unk_2ac(platform::read_u32(offset));
    sub_player.set_unk_2b0(f32::from_bits(Rec8077cd80Offset::at(offset).unk_4()));
    sub_player.set_unk_2b4(Rec8077cd80Offset::at(offset).unk_8());
    // observed: the selector takes 0.0f and slot 4 before the spawn helper.
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 4, 0xFFFF_FFFF);
    abi_call4!(crate::platform::rel(0x8077_CED0), actor, actor + 0x1D8, variant, actor + 0x2AC);
    sub_player.set_unk_2c0(count - 1);
}

/// Re-arms the respawn spawner when the animation gate allows it.
///
/// # Original
/// - Ghidra: `FUN_8077ce20` at `0x8077CE20` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ce20_FUN_8077ce20.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Asks the class vtable at `+0x60` for slots `0x64` (predicate) and `0x6C`
/// (step), calls [`finish_sub_player_jump_8077cf60`] and `0x8077CED0`, and decrements `+0x2C0`.
///
/// # Safety
/// `actor` must be live and `*(actor + 0x60)` must be a valid class vtable.
///
/// # Confidence
/// medium - the two virtual slots and the countdown guard are literal;
/// `// observed:` Ghidra prints the first call without arguments, but `r3` still
/// holds the actor, so it is passed here.
pub unsafe fn repeat_sub_player_jump_8077ce20(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    // The original reads the vtable and the slot again before each call
    // (0x8077CE34, 0x8077CE54, 0x8077CE7C).
    let slot = |offset: usize| {
        let vtable = platform::read_u32(actor + DaWmSubPlayer::OFFSET_VPTR) as usize;
        platform::read_u32(vtable + offset) as usize
    };
    if abi_call1!(slot(0x64), actor) == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8077_CF60u32), || finish_sub_player_jump_8077cf60(actor));
        if abi_call1!(slot(0x64), actor) != 0 && sub_player.unk_2c0() > 0 {
            abi_call1!(slot(0x6C), actor);
            abi_call4!(
                crate::platform::rel(0x8077_CED0),
                actor,
                actor + 0x1D8,
                sub_player.unk_2e8(),
                actor + 0x2AC
            );
            let count = sub_player.unk_2c0();
            sub_player.set_unk_2c0(count - 1);
        }
    }
}

/// Re-binds the current animation after a respawn and resets the model scale.
///
/// # Original
/// - Ghidra: `FUN_8077cf60` at `0x8077CF60` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077cf60_FUN_8077cf60.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On a non-zero `0x800F6AB0` result: runs `0x800F6CB0`, [`reset_idle_animation_8077e570`],
/// copies `+0x1F8` into `+0x1F4`, plays the animation through `0x8079EE70`,
/// overwrites `+0xDC..+0xE4` with the block scale and sets `+0x139`.
///
/// # Safety
/// `actor` must be live; `+0x1CC` and `+0x294` must be valid pointers.
///
/// # Confidence
/// medium - the guard and every store are literal; `0x800F6AB0` is
/// `// inferred:` to be the "animation finished" query from its use here and in
/// [`run_sub_player_jump_sub_machine_8077d7b0`].
pub unsafe fn finish_sub_player_jump_8077cf60(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let demo = DWmDemoActor::at(actor);
    let body = DBaseActor::at(actor);
    if platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor as u32) != 0 {
        abi_call1!(0x800F_6CB0, actor);
        crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
        sub_player.set_unk_1f4(sub_player.unk_1f8());
        let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
        let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
        abi_call4!(
            crate::platform::rel(0x8079_EE70),
            sub_player.unk_1f8(),
            body.pos().addr,
            model_obj.unk_151() as u32,
            model_obj.unk_152() as u32
        );
        let scale = platform::read_u32(sub_player.unk_294() as usize + 0x18);
        body.scale().set_x(f32::from_bits(scale));
        body.scale().set_y(f32::from_bits(scale));
        body.scale().set_z(f32::from_bits(scale));
        demo.set_unk_139(1);
    }
}

/// Starts the climb-out state and creates the hand attachment when needed.
///
/// # Original
/// - Ghidra: `FUN_8077cfe0` at `0x8077CFE0` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077cfe0_FUN_8077cfe0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x2C0` (15 frames per chain member), the spawn anchor
/// `+0x1D8..+0x1E0`, the three animation-scale words at `+0x10C`/`+0x114`/
/// `+0x118`, the direction `+0x200` (`5` or `3` from `0x800FC040`), the
/// animation handle `+0x2D8` and, when `+0x1AC` is still `-1`, a new hand
/// effect handle through `0x80103410`.
///
/// # Safety
/// `actor` must be live; `+0x1CC` and `+0x294` must be valid pointers.
///
/// # Confidence
/// medium - all stores, the two `0x800F6410` inputs and the creation call are
/// literal; the meaning of the `+0x338C`-scaled scene base is `// unknown:`.
pub unsafe fn start_sub_player_exit_to_anchor_8077cfe0(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let members = da_wm_sub_player_get_player_order(actor);
    sub_player.set_unk_2c0(members * 0xF);

    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(
        crate::platform::rel(0x8077_5860),
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C)
    );
    sub_player.set_unk_1d8(anchor[0]);
    sub_player.set_unk_1dc(anchor[1]);
    sub_player.set_unk_1e0(anchor[2]);

    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    body.set_forward_speed(f32::from_bits(sub_member_294.unk_4()));
    body.set_gravity(f32::from_bits(sub_member_294.unk_c()));
    body.set_fall_speed_limit(f32::from_bits(sub_member_294.unk_10()));
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 2, 0xFFFF_FFFF);

    // observed: the export fills `local_20`/`local_24`/`local_28` with z, y, x;
    // the stack order makes `&local_28` the usual (x, y, z) vector.
    let mut delta = crate::platform::GuestLocal::new( [0f32; 3]);
    delta[0] = sub_player.unk_1d8() - body.pos().x();
    delta[1] = sub_player.unk_1dc() - body.pos().y();
    delta[2] = sub_player.unk_1e0() - body.pos().z();
    abi_call2!(0x800F_6410, actor, delta.as_mut_ptr() as u32);

    let kind = call0_ret(0x800F_C040) as i32;
    if kind == 1 {
        sub_player.set_unk_200(5);
    } else if kind == 0 {
        sub_player.set_unk_200(3);
    }

    let animation = abi_call2!(
        crate::platform::rel(0x8077_5080),
        platform::read_u32(0x8042_A18C),
        sub_player.unk_1f4()
    );
    sub_player.set_unk_2d8((animation) as i32);

    if sub_player.unk_1ac() < 0 {
        let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
        let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
        let character = model_obj.unk_151();
        let lookup = platform::read_u32(platform::read_u32(model) as usize + 0x28) as usize;
        let origin = abi_call1!(lookup, model);
        let player_scale = abi_call1!(0x8010_0A50, character as u32);
        let variant = abi_call1!(0x8010_0970, animation);
        let created = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            variant,
            origin,
            player_scale,
            0,
            actor + 0x2EC
        );
        sub_player.set_unk_1ac((created) as i32);
    }
}

/// Waits out the respawn countdown, then restores the model and re-enters `4`.
///
/// # Original
/// - Ghidra: `FUN_8077d170` at `0x8077D170` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d170_FUN_8077d170.c`
///
/// # Arguments
/// * `actor` - player-model actor; `+0x2C0` is the frame countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the countdown is positive it only decrements. Otherwise it runs
/// `0x8006CC00`/`0x8006CD40`, samples the manager through `0x8079B300`, applies
/// the recorded spawn record with `0x800F6CD0`, and on a non-zero
/// `0x807819B0` re-enables the renderer, restores the scale words, calls
/// [`record_move_target_8077f910`] and the vtable slot `0x68`.
///
/// # Safety
/// `actor` must be live and the manager global initialised.
///
/// # Confidence
/// medium - the countdown branch, the resolved call list and the three scale
/// stores are literal; the 20-byte manager sample is `// inferred:` from its
/// only consumer.
pub unsafe fn wait_countdown_then_move_sub_player_8077d170(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    if sub_player.unk_2c0() < 1 {
        platform::call1(D_BASE_ACTOR_CALC_SPEED, actor as u32);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, actor);
        let mut sample = crate::platform::GuestLocal::new( [0u8; 20]);
        abi_call2!(
            crate::platform::rel(0x8079_B300),
            sample.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A1A0)
        );
        abi_call4!(
            D_WM_DEMO_ACTOR_ADJUST_HEIGHT_BASE,
            actor,
            sample.as_mut_ptr() as u32,
            actor + 0x1D8,
            (sub_player.unk_200() as u32)
        );
        if abi_call1!(crate::platform::rel(0x8078_19B0), actor) != 0 {
            abi_call1!(0x800F_DC80, actor);
            let zero = platform::read_u32(crate::platform::rel(0x807C_F698));
            body.set_forward_speed(f32::from_bits(zero));
            body.set_gravity(f32::from_bits(zero));
            body.set_fall_speed_limit(f32::from_bits(zero));
            crate::platform::in_frame(crate::platform::rel(0x8077_F910u32), || record_move_target_8077f910(actor));
            let vtable = platform::read_u32(actor + DaWmSubPlayer::OFFSET_VPTR) as usize;
            abi_call1!(platform::read_u32(vtable + 0x68) as usize, actor);
        }
    } else {
        let count = sub_player.unk_2c0();
        sub_player.set_unk_2c0(count - 1);
    }
}

/// Re-enters state `0` (or `13`) and restarts the drift phase.
///
/// # Original
/// - Ghidra: `FUN_8077d580` at `0x8077D580` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d580_FUN_8077d580.c`
///
/// # Arguments
/// * `actor` - player-model actor.
/// * `mode` - `0` and `2` select the animation ids `12`/`13` with a `+z` and
///   `-z` motion vector; `1` re-binds the current animation and uses `-z`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animation selector `0x8077E410` (modes `0`/`2`), [`reset_idle_animation_8077e570`]
/// (mode `1`) and hands the motion vector to `0x800F6410`.
///
/// # Safety
/// `actor` must be live for at least `0x305` bytes.
///
/// # Confidence
/// high - the three branches, the two ids and all three vectors are literal.
pub unsafe fn face_sub_player_by_mode_8077d580(actor: usize, mode: i32) {
    if mode == 0 {
        call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 0xC, 0xFFFF_FFFF);
        let forward = crate::platform::GuestLocal::new( [0f32, 0f32, platform::read_f32(crate::platform::rel(0x807C_F69C))]);
        abi_call2!(0x800F_6410, actor, forward.as_ptr() as u32);
    } else if mode == 1 {
        crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
        let backward = crate::platform::GuestLocal::new( [0f32, 0f32, platform::read_f32(crate::platform::rel(0x807C_F6C0))]);
        abi_call2!(0x800F_6410, actor, backward.as_ptr() as u32);
    } else if mode == 2 {
        call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 0xD, 0xFFFF_FFFF);
        let backward = crate::platform::GuestLocal::new( [0f32, 0f32, platform::read_f32(crate::platform::rel(0x807C_F6C0))]);
        abi_call2!(0x800F_6410, actor, backward.as_ptr() as u32);
    }
}

/// Spawns the landing dust puff and schedules the `12` state.
///
/// # Original
/// - Ghidra: `FUN_8077d680` at `0x8077D680` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d680_FUN_8077d680.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x8079B260` reports a landing site: plays sound `5` and `1`, builds a
/// 12-byte aim record 100 units below the actor, emits the effect through
/// `0x800F69F0`, selects animation `12`, re-arms `+0x2C0` and clears `+0x304`.
///
/// # Safety
/// `actor` must be live; `+0x1CC` and `+0x294` must be valid pointers.
///
/// # Confidence
/// medium - every constant and call argument is literal; the local record
/// layout is `// observed:` (Ghidra overlaps `auStack_28` with the actor
/// snapshot words).
pub unsafe fn start_sub_player_jump_with_voice_8077d680(actor: usize) {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    if abi_call1!(crate::platform::rel(0x8079_B260), platform::read_u32(0x8042_A1A0)) == 0 {
        return;
    }
    let view = sub_player.unk_1cc() as usize;
    let sub_member_1cc = WmSubPlayerUnk1cc::at(view);
    let model = sub_member_1cc.unk_4() as usize;
    let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
    // observed: r3 = the manager, r4 = 5, r5/r6 = the two bytes, f1 = the
    // `0x807CF698` float.
    crate::platform::guest_fn!(0x8010_5060usize, fn(u32, u32, u32, u32, f32) -> u32)(
        platform::read_u32(0x8042_A27C),
        5,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32,
        platform::read_f32(crate::platform::rel(0x807C_F698)),
    );
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        1,
        model_obj.unk_151() as u32,
        model_obj.unk_152() as u32
    );

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = body.pos().x();
    position[1] = body.pos().y() - platform::read_f32(crate::platform::rel(0x807C_F6C4));
    position[2] = body.pos().z();
    let mut aim = crate::platform::GuestLocal::new( [0u8; 12]);
    abi_call2!(
        0x800F_C2D0,
        aim.as_mut_ptr() as u32,
        (sub_player.unk_200() as u32)
    );

    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    let members = da_wm_sub_player_get_player_order(actor);
    call_f32x3_u32x5(
        0x800F_69F0,
        sub_member_294.unk_1d4(),
        sub_member_294.unk_1dc() * sub_member_294.unk_18(),
        sub_member_294.unk_1e0() * sub_member_294.unk_18(),
        actor as u32,
        position.as_mut_ptr() as u32,
        (sub_member_294.unk_1d0() as i16 as i32 * members) as u32,
        sub_member_294.unk_1d8() as i16 as i32 as u32,
        aim.as_mut_ptr() as u32,
    );
    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 0xC, 0xFFFF_FFFF);
    sub_player.set_unk_2c0(sub_member_294.unk_218() as i16 as i32);
    sub_player.set_unk_304((0) as i32);
}

/// Runs the six-step respawn sub-machine stored at `+0x304`.
///
/// # Original
/// - Ghidra: `FUN_8077d7b0` at `0x8077D7B0` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d7b0_FUN_8077d7b0.c`
///
/// # Arguments
/// * `actor` - player-model actor.
///
/// # Returns
/// `1` when the sub-machine reports the respawn finished (`+0x304` reaches
/// `6`), otherwise `0`. Also `1` while `0x8079B260` returns zero (no respawn
/// site), matching the C.
///
/// # Side effects
/// Advances `+0x304`, counts down `+0x2C0`, and drives `0x800F6AB0`,
/// `0x80101090`, `0x801010B0` and the two virtuals [`run_sub_player_jump_sub_machine_8077d7b0`] extracts
/// from `0x8077D660`/`0x8077D670`.
///
/// # Safety
/// `actor` must be live; `+0x294` must be a valid pointer.
///
/// # Confidence
/// high - the six branches and their guards are literal; only the `0x80101090`
/// family is `// unknown:` (input-trigger queries).
pub unsafe fn run_sub_player_jump_sub_machine_8077d7b0(actor: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    if abi_call1!(crate::platform::rel(0x8079_B260), platform::read_u32(0x8042_A1A0)) == 0 {
        return 1;
    }
    match sub_player.unk_304() {
        0 => {
            if sub_player.unk_2c0() < 1 {
                sub_player.set_unk_304((1) as i32);
            } else {
                let count = sub_player.unk_2c0();
                sub_player.set_unk_2c0(count - 1);
            }
        }
        1 => {
            platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor as u32);
            if body.pos().y() < body.prev_pos().y() {
                let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
                sub_player.set_unk_2c0(sub_member_294.unk_21a() as i16 as i32);
                sub_player.set_unk_304((2) as i32);
            }
        }
        2 => {
            if sub_player.unk_2c0() < 1 {
                if call0_ret(0x8010_1090) == 0 {
                    abi_call1!(crate::platform::rel(0x8077_D660), actor);
                }
                sub_player.set_unk_304((3) as i32);
            } else {
                let count = sub_player.unk_2c0();
                sub_player.set_unk_2c0(count - 1);
            }
        }
        3 => {
            if call0_ret(0x8010_1090) != 0 {
                sub_player.set_unk_304((4) as i32);
            } else if abi_call1!(crate::platform::rel(0x8077_D670), actor) != 0 {
                sub_player.set_unk_304((4) as i32);
            }
        }
        4 => {
            if call0_ret(0x8010_10B0) != 0 {
                sub_player.set_unk_304((5) as i32);
            }
        }
        5 => {
            if platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor as u32) != 0 {
                sub_player.set_unk_304((6) as i32);
            }
        }
        6 => return 1,
        _ => {}
    }
    0
}

/// In-place constructor of the player-model actor: vtables, flags and handles.
///
/// # Original
/// - Ghidra: `FUN_8077d960` at `0x8077D960` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d960_FUN_8077d960.c`
///
/// # Arguments
/// * `actor` - storage to initialise, already sized for the class.
///
/// # Returns
/// `actor`, as the C does.
///
/// # Side effects
/// Runs the base constructor `0x800F5FD0`, installs the class vtable
/// `0x80818518` at `+0x60` and the interface vtable `0x808185A0` at `+0x214`,
/// clears `+0x18C`, sets `+0x1A8`, and fills `+0x1AC`/`+0x1B0`/`+0x1C8` with
/// `-1` plus the ring words `+0x218..+0x224` with zero.
///
/// # Safety
/// `actor` must be writable for at least `0x228` bytes; the base constructor
/// must accept an uninitialised object.
///
/// # Confidence
/// high - the two vtable stores, the `-1` sentinels and the zero stores are
/// literal.
pub unsafe fn da_wm_sub_player_ctor(actor: usize) -> usize {
    let sub_player = DaWmSubPlayer::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    sub_player.set_unk_18c(0);
    sub_player.set_unk_1a8(1);
    sub_player.set_unk_1c8(-1);
    sub_player.set_unk_1ac(-1);
    sub_player.set_unk_1b0(-1);
    platform::write_u32(actor + DaWmSubPlayer::OFFSET_VPTR, crate::platform::rel(VTABLE));
    sub_player.set_unk_218(0);
    sub_player.set_unk_21c(0);
    sub_player.set_unk_214(crate::platform::rel(0x8081_85A0));
    sub_player.set_unk_220((0) as i32);
    sub_player.set_unk_224(0);
    actor
}

/// Places the two position vectors and rebuilds the message record.
///
/// # Original
/// - Ghidra: `FUN_8077D230` at `0x8077D230` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d230_FUN_8077d230.c`
///
/// # Arguments
/// * `this` - actor: position at `+0xAC`, listener position at `+0x1D8`.
/// * `position` - three-word source written to `+0xAC`.
/// * `listener` - three-word source written to `+0x1D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both vectors, calls `0x8077E410` with `f1 = 0.0`, `4` and `-1`,
/// compares the listener vector with `0x80775860([0x8042A18C])` and replaces it
/// with `0x80781B60(this)` on a match, then stores the `+0x2C0` counter.
///
/// # Safety
/// `this` must be a live actor and both source vectors readable.
///
/// # Confidence
/// high - the two vector copies, the `0x2C0` counter and the four REL-local
/// callees are literal.
pub unsafe fn set_position_and_jump_target_8077d230(this: usize, position: usize, listener: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    body.pos().set_x(f32::from_bits(platform::read_u32(position)));
    body.pos().set_y(f32::from_bits(RecSetPositionAndListenerPosition::at(position).unk_4()));
    body.pos().set_z(f32::from_bits(RecSetPositionAndListenerPosition::at(position).unk_8()));
    call_f32_u32x3(
        crate::platform::rel(0x8077_E410),
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        this as u32,
        4,
        0xFFFF_FFFF,
    );

    sub_player.set_unk_1d8(f32::from_bits(platform::read_u32(listener)));
    sub_player.set_unk_1dc(f32::from_bits(RecSetPositionAndListenerListener::at(listener).unk_4()));
    sub_player.set_unk_1e0(f32::from_bits(RecSetPositionAndListenerListener::at(listener).unk_8()));

    let mut reference = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(
        crate::platform::rel(0x8077_5860),
        reference.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C)
    );
    if sub_player.unk_1d8() == f32::from_bits(reference[0])
        && sub_player.unk_1dc() == f32::from_bits(reference[1])
        && sub_player.unk_1e0() == f32::from_bits(reference[2])
    {
        let mut replacement = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(crate::platform::rel(0x8078_1B60), replacement.as_mut_ptr() as u32, this);
        sub_player.set_unk_1d8(f32::from_bits(replacement[0]));
        sub_player.set_unk_1dc(f32::from_bits(replacement[1]));
        sub_player.set_unk_1e0(f32::from_bits(replacement[2]));
    }

    let count = abi_call1!(crate::platform::rel(0x8078_0A40), this);
    let step = WmSubPlayerUnk294::at(sub_player.unk_294() as usize).unk_c8() as i16;
    sub_player.set_unk_2c0(((step as i32 * count as i32 + 1) as u32) as i32);
}

/// Advances the eight-state course-select scene controller and its model.
///
/// The state index `+0x1D0` selects one of eight handlers from the table at
/// `0x807CF6C8`, every entry of which is a `{ 0, -1, handler }` triplet. The body
/// then forwards the scene's interface id to vtable slot `+0x60`, probes the two
/// `"Fs00"`/`"Fs01"` effect points, submits the object to the sound manager and
/// finally pushes the model matrix, the three scale copies and the 3D submit.
///
/// # Original
/// - Ghidra: `FUN_8077dc80` at `0x8077DC80` (936 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077dc80_FUN_8077dc80.c`
///
/// # Arguments
/// * `this` - controller; alive byte `+0x124`, state `+0x1D0`, render owner
///   `+0x1CC` (`+4` = NW4R object), effect id `+0x1F0`, sound handle `+0x1C8`,
///   sound manager `+0x2D8`, model `+0x294`, vtable `+0x60`.
///
/// # Returns
/// `1` on both paths (the short path and the main path load `r3 = 1` through the
/// `__restgprlr` helper).
///
/// # Side effects
/// Writes the state, the interface id, the effect scalar, the three `+0x2EC`
/// scale copies and the `+0x268` snapshot, and submits sound records.
///
/// # Safety
/// `this` must be live with a valid `+0x1CC` owner, `+0x294` model and `+0x2D8`
/// sound manager; the scene at `0x8042A18C` must be mapped.
///
/// # Confidence
/// medium - the dispatch table, the two probe strings and every field write are
/// literal; `0x80100CA0`'s float second argument is recovered from the `fmr f2`
/// at `0x8077de58` (Ghidra types the callee as returning `undefined8`), and
/// `0x802DCBFC` is replaced by its documented `index < 0` reduction.
pub unsafe fn execute_sub_player_frame_8077dc80(this: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    let controller = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(controller);

    // observed: short path - reset the state and publish "entered".
    if !body.draw_enabled() {
        if (sub_player.unk_220() as u32) != 0 {
            let source = abi_call1!(crate::platform::rel(0x8078_2050), (this + 0x214) as u32) as usize;
            sub_player.set_unk_1f4(platform::read_u32(source));
        }
        sub_player.set_unk_1d0(0);
        demo.set_unk_139(1);
        return 1;
    }

    // observed: dispatch gate - the id probe runs once per comparison, exactly
    // as the short-circuit `||` chain in the raw words.
    if abi_call1!(crate::platform::rel(0x8078_1C80), this) != 0
        || abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, controller) == 0x5E
        || abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, controller) == 0x70
    {
        let base = crate::platform::rel(0x807C_F6C8usize);
        let offset = sub_player.unk_1d0().wrapping_mul(12) as u32;
        interface_call2::<u32>(base, this as u32, offset, offset);
    }

    // observed: interface id at vtable slot +0x60 with three arguments.
    let interface_id = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, controller);
    abi_call3!(
        ptr_at(ptr_at(this + DaWmSubPlayer::OFFSET_VPTR) + 0x60),
        this,
        interface_id,
        seq_mng.unk_164() as u32
    );

    // observed: state 4 runs its handler a second time outside the dispatch.
    if sub_player.unk_1d0() == 4 {
        abi_call1!(crate::platform::rel(0x8077_FA10), this);
    }

    // observed: the two-string effect probe, only in two-player mode 2.
    if platform::read_u8(0x8042_A24D) == 2 {
        let scene = platform::read_u32(0x8042_A18C) as usize;
        let mut other = crate::platform::GuestLocal::new( [
            body.pos().x(),
            0.0f32,
            body.pos().z(),
        ]);
        for index in 0..2usize {
            let name = platform::read_u32(crate::platform::rel(TBL_808184A0) + index * 4);
            if abi_call2!(0x8010_0700, scene, name) == 0 {
                continue;
            }
            let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(DA_WM_MAP_GET_POS, probe.as_mut_ptr() as u32, scene, name);
            let mut flat = crate::platform::GuestLocal::new( [probe[0], 0.0f32, probe[2]]);
            // 0x801C1650 returns the squared distance in `f1`, which the square
            // root 0x802BE470 takes straight from `f1`.
            let squared = call_u32x2_f32(
                0x801C_1650,
                flat.as_mut_ptr() as u32,
                other.as_mut_ptr() as u32,
            );
            let distance = f32_of_f32(0x802B_E470, squared);
            if distance < 20.0 && sub_player.unk_1d0() != 7 {
                body.pos().set_y(15.0);
            }
        }
    }

    // observed: sound/effect submit. `0x80100CA0` takes
    // (f1 = owner+0x58, f2 = 0x80168080(owner+0x28), r3 = manager,
    //  r4 = id, r5 = owner); the second float is an `fmr f2,f1` in the image.
    let owner = WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
    let mut submit = abi_call1!(D_PY_MDL_BASE_IS_FOOT_STEP_TIMING, owner) != 0;
    if !submit {
        submit = call_f32x2_u32x3(
            0x8010_0CA0,
            Rec8077dc80Owner::at(owner).unk_58(),
            call_f32_1(BANM_GET_FRAME, (owner + 0x28) as u32),
            sub_player.unk_2d8() as u32,
            sub_player.unk_1f0() as u32,
            owner as u32,
        ) != 0;
    }
    if submit && abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, controller) != 0x42 {
        call_f32_u32x4(
            D_WM_SE_MANAGER_PLAY_PLY_SOUND,
            body.forward_speed(),
            platform::read_u32(0x8042_A27C),
            abi_call2!(
                0x8010_0BD0,
                (sub_player.unk_2d8() as u32),
                (sub_player.unk_1f0() as u32)
            ),
            Rec8077dc80Owner::at(owner).unk_151() as u32,
            Rec8077dc80Owner::at(owner).unk_152() as u32,
        );
    }

    // observed: looping sound for the two special effects, otherwise teardown.
    if abi_call1!(0x8010_0F70, sub_player.unk_2d8() as u32) != 0
        && (sub_player.unk_1f0() == 0x16
            || sub_player.unk_1f0() == 0x8B)
    {
        if sub_player.unk_1c8() < 0 {
            let handle = abi_call5!(
                0x8010_51C0,
                platform::read_u32(0x8042_A27C),
                0x0Bu32,
                0u32,
                Rec8077dc80Owner::at(owner).unk_151() as u32,
                Rec8077dc80Owner::at(owner).unk_152() as u32
            );
            sub_player.set_unk_1c8(handle as i32);
        }
    } else {
        abi_call1!(0x800F_DCF0, this);
    }

    // observed: model submit - three scale copies, transform, then the 3D entry.
    let scale = call_f32_1(0x8010_0A00, Rec8077dc80Owner::at(owner).unk_152() as u32);
    sub_player.set_unk_2ec(scale);
    sub_player.set_unk_2f0(scale);
    sub_player.set_unk_2f4(scale);

    let position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let angles = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    let target = crate::platform::GuestLocal::new( [
        body.scale().x(),
        body.scale().y(),
        body.scale().z(),
    ]);
    abi_call4!(
        D_PY_MDL_MNG_CALC,
        sub_player.unk_1cc(),
        position.as_ptr() as u32,
        angles.as_ptr() as u32,
        target.as_ptr() as u32
    );
    abi_call1!(D_PY_MDL_MNG_PLAY, sub_player.unk_1cc());

    let model = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(model);
    let vertex = model + Rec8077dc80Owner::at(owner).unk_152() as usize * 12 + 0x24;
    call_f32x4_u32(
        D_WM_DEMO_ACTOR_CALC_SHADOW_800F6810,
        sub_member_294.unk_b0(),
        platform::read_f32(vertex),
        Rec8077dc80Vertex::at(vertex).unk_4(),
        Rec8077dc80Vertex::at(vertex).unk_8(),
        this as u32,
    );
    sub_player.set_unk_268(Rec8077dc80This::at(this).unk_124());
    1
}

/// Drives the twelve-state cursor transition of the course-select object.
///
/// A countdown at `+0x210` gates the whole update. The state at `+0x274` indexes
/// the jump table at `0x8081845C`; states 0, 2, 4 and 6 **fall through** into the
/// following state's body in the same frame, while state 8 jumps straight to the
/// common tail. The arms move the selection between the source position
/// `+0x278..+0x280` and the destination `+0x1D8..+0x1E0`, publish the travelled
/// span into `+0x108`/`+0x102`, and the tail asks the class vtable slot `+0x64`
/// whether the transition finished.
///
/// # Original
/// - Ghidra: `FUN_8077c670` at `0x8077C670` (924 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077c670_FUN_8077c670.c`
///
/// # Arguments
/// * `this` - cursor object; countdown `+0x210`, state `+0x274`, source
///   `+0x278..+0x280`, destination `+0x1D8..+0x1E0`, effect scalar `+0x10C`,
///   entered byte `+0x139`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the state, the source/destination vectors, the two published halfwords,
/// the effect scalar and the `+0x18C` byte, and calls `0x8006CC00`/`0x8006CD40`
/// and the class vtable on every arm.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable; `0x8042A1A0` (controller) and
/// `0x8042A480` (frame counter) must be mapped.
///
/// # Confidence
/// medium - the twelve-entry jump table, both distance ladders and every field
/// write are literal; `0x800FDC60`, `0x800F9CD0` and `0x800F6410` stay
/// address-only and the `0x43300000` ladder is written as `u16 as f32`.
pub unsafe fn drive_sub_player_movement_8077c670(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    let controller = platform::read_u32(0x8042_A1A0) as usize;
    let zero = platform::read_f32(crate::platform::rel(0x807C_F698)); // 0.0

    // observed: countdown gate - `> 0` decrements and skips the whole update.
    let countdown = sub_player.unk_210();
    if countdown > 0 {
        sub_player.set_unk_210(countdown - 1);
        return;
    }

    let mut state = sub_player.unk_274();

    // observed: states 0, 2, 4 and 6 fall through into the next state body in
    // the same frame; the jump table has no `break` for them.
    if state == 0 {
        sub_player.set_unk_274(1);
        call_f32_u32x3(crate::platform::rel(0x8077_E410), zero, this as u32, 1u32, 0xFFFF_FFFF);
        state = 1;
    }
    if state == 2 {
        snapshot_source_and_target(this, controller, 3);
        state = 3;
    }
    if state == 4 {
        sub_player.set_unk_274(5);
        call_f32_u32x3(crate::platform::rel(0x8077_E410), zero, this as u32, 1u32, 0xFFFF_FFFF);
        state = 5;
    }
    if state == 6 {
        sub_player.set_unk_274(7);
        call_f32_u32x3(crate::platform::rel(0x8077_E410), zero, this as u32, 1u32, 0xFFFF_FFFF);
        state = 7;
    }

    if state == 1 || state == 7 {
        // observed: plain move probe; state 1 advances to 2, state 7 to 8.
        abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
        if abi_call3!(
            0x800F_DC60,
            this,
            (this + 0x278) as u32,
            (this + 0x1D8) as u32
        ) != 0
        {
            sub_player.set_unk_274(if state == 1 { 2 } else { 8 });
        }
    } else if state == 3 || state == 5 {
        // observed: completed transition - clear the scalar and publish it.
        abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
        if abi_call3!(
            0x800F_DC60,
            this,
            (this + 0x278) as u32,
            (this + 0x1D8) as u32
        ) != 0
        {
            body.set_forward_speed(zero);
            abi_call1!(crate::platform::rel(0x8077_E570), this);
            demo.set_unk_139(1);
        }
    } else if state == 8 {
        // observed: the same snapshot as state 2, but it does NOT fall through.
        snapshot_source_and_target(this, controller, 9);
    } else if state == 9 || state == 11 {
        // observed: distance arm - the limit is 200 + the frame counter's u16.
        // `0x8077C8B0`/`0x8077C954`: both arms run the move probes first.
        abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
        abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
        let mut out = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(D_WM_LIB_PROJECT_SCREEN_POS, out.as_mut_ptr() as u32, body.pos().addr);
        // observed 0x8077C8D0/0x8077C8E0: `lwz r5,-0x5A80(r3)` then
        // `lwz r5,0x0(r5)` - the screen cell is dereferenced twice.
        let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
        let limit = 200.0 + Rec8077c670Screen::at(screen).unk_4() as f32;
        if out[0] > limit {
            body.set_forward_speed(zero);
            abi_call1!(crate::platform::rel(0x8077_E570), this);
            demo.set_unk_139(1);
        }
    } else if state == 10 {
        // observed: the `0x80377DD4` object is main.dol BSS and reads as zero.
        abi_call2!(0x800F_6410, this, 0x8037_7DD4u32);
        call_f32_u32x3(crate::platform::rel(0x8077_E410), zero, this as u32, 1u32, 0xFFFF_FFFF);
    }

    // observed: common tail - ask vtable slot +0x64 whether the move finished.
    let finished = abi_call1!(ptr_at(ptr_at(this + DaWmSubPlayer::OFFSET_VPTR) + 0x64), this);
    if finished != 0 {
        abi_call1!(0x800F_DC80, this);
        sub_player.set_unk_18c(0);
    }
}

/// Advances the world-map walker: countdown, move effects and node transition.
///
/// While `+0x2C0` is above `1` the body only decrements it. At `1` it plays the
/// per-mode move effect (mode `6` places from `+0x294`, mode `7` places from
/// `+0x184`, both through `0x800F69F0`) and decrements to `0`. Below `1` it
/// runs the `0x800F6AB0` ramp and, when the actor is settled and its state id is
/// not `0xA9`, performs the node transition (`0x8079EE70`, `0x800F6410`,
/// [`reset_idle_animation_8077e570`]); otherwise, when the actor is below its floor, it plays the
/// fall animation `5`.
///
/// # Original
/// - Ghidra: `FUN_8077d340` at `0x8077D340` (568 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d340_FUN_8077d340.c`
///
/// # Arguments
/// * `actor` - the walker; position `+0x0AC`, floor `+0x0BC`, countdown
///   `+0x2C0`, emit byte `+0x124`, view `+0x1CC`, model record `+0x294`, state
///   id `+0x1F0`, node handle `+0x1F4`, copied words `+0x1E6`/`+0x200` and the
///   effect anchor `+0x1D8`.
///
/// # Returns
/// `0` for the counter-only arms and the `0x800F6AB0` result in the
/// settled/transition arm.
///
/// # Side effects
/// Writes `+0x2C0`, the two copied words `+0x1E6`/`+0x200`, the model position
/// through `0x800F6410`, and emits the move effect / node effect / fall
/// animation.
///
/// # Safety
/// `actor` must be live; `+0x1CC` must point at a view whose `+4` is the model
/// and `+0x294` at a readable node record.
///
/// # Confidence
/// medium - the counter machine, both effect placements, both side vectors and
/// the fall arm are literal; the state name of `+0x2C0` is inferred from
/// [`run_sub_player_jump_sub_machine_8077d7b0`]'s respawn sub-machine.
pub unsafe fn advance_world_map_walker_8077d340(actor: usize) -> u32 {
    let sub_player = DaWmSubPlayer::at(actor);
    let body = DBaseActor::at(actor);
    let mut result = 0u32;
    let counter = sub_player.unk_2c0();

    if counter > 1 {
        sub_player.set_unk_2c0(counter - 1);
        return result;
    }

    if counter == 1 {
        if body.draw_enabled() {
            let view = sub_player.unk_1cc() as usize;
            let view_obj = WmSubPlayerUnk1cc::at(view);
            let model = view_obj.unk_4() as usize;
            let model_obj = WmSubPlayerUnk1ccUnk4::at(model);
            // unknown: 0x80104FD0 plays a named world-map effect record.
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                platform::read_u32(0x8042_A27C),
                8,
                model_obj.unk_151() as u32,
                model_obj.unk_152() as u32
            );
        }
        let mode = platform::read_i32(platform::read_u32(0x8042_A1A0) as usize + 0x27C);
        if mode == 6 {
            let record = sub_player.unk_294() as usize;
            let record_obj = WmSubPlayerUnk294::at(record);
            call_f32x3_u32x5(
                0x800F_69F0,
                record_obj.unk_170(),
                record_obj.unk_178() * record_obj.unk_18(),
                record_obj.unk_17c() * record_obj.unk_18(),
                actor as u32,
                (actor + 0x1D8) as u32,
                0,
                (record_obj.unk_174() as i16) as i32 as u32,
                0x8037_7DE0,
            );
        } else if mode == 7 {
            // unknown: 0x800FC040 reads the current input record and returns 0
            // for `'1'`, 1 for `'0'`, 2 otherwise.
            let side = abi_call1!(0x800F_C040, 0);
            // observed: 0.0f is `0x807CF698`, 1.0f `0x807CF69C`, -1.0f
            // `0x807CF6C0`.
            let vector = crate::platform::GuestLocal::<[f32; 3]>::new( if side == 0 {
                [0.0, 0.0, -1.0]
            } else {
                [1.0, 0.0, 0.0]
            });
            let record = sub_player.unk_294() as usize;
            let record_obj2 = WmSubPlayerUnk294::at(record);
            call_f32x3_u32x5(
                0x800F_69F0,
                record_obj2.unk_184(),
                record_obj2.unk_18c() * record_obj2.unk_18(),
                record_obj2.unk_190() * record_obj2.unk_18(),
                actor as u32,
                (actor + 0x1D8) as u32,
                0,
                (record_obj2.unk_188() as i16) as i32 as u32,
                vector.as_ptr() as u32,
            );
        }
        sub_player.set_unk_2c0(sub_player.unk_2c0() - 1);
        return result;
    }

    // counter <= 0.
    result = abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, actor);
    if result != 0 && (sub_player.unk_1f0() as u32) != 0xA9 {
        let view = sub_player.unk_1cc() as usize;
        let view_obj2 = WmSubPlayerUnk1cc::at(view);
        let model = view_obj2.unk_4() as usize;
        let model_obj2 = WmSubPlayerUnk1ccUnk4::at(model);
        // unknown: 0x8079EE70 emits the node effect through 0x80103390 and
        // 0x80105060.
        abi_call4!(
            crate::platform::rel(0x8079_EE70),
            sub_player.unk_1f4(),
            body.pos().addr,
            model_obj2.unk_151() as u32,
            model_obj2.unk_152() as u32
        );
        sub_player.set_unk_1e6(platform::read_u16(platform::read_u32(0x8042_A1A0) as usize + 0x102));
        sub_player.set_unk_200((platform::read_u32(platform::read_u32(0x8042_A1A0) as usize + 0x240)) as i32);
        let side = abi_call1!(0x800F_C040, 0);
        let vector = crate::platform::GuestLocal::<[f32; 3]>::new( if side == 0 {
            [0.0, 0.0, -1.0]
        } else {
            [1.0, 0.0, 0.0]
        });
        abi_call2!(0x800F_6410, actor, vector.as_ptr() as u32);
        crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(actor));
    } else if body.pos().y() < body.prev_pos().y() {
        // unknown: 0x8077E410 selects the model animation; 0 is its `f1`,
        // `0xFFFFFFFF` keeps the record's own animation id.
        call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, actor as u32, 5, 0xFFFF_FFFF);
    }
    result
}

/// Chooses the world-map route actor's next target and heading.
///
/// The body writes the player-count-derived table index `+0x210`, snapshots the
/// position, rebuilds the target point `+0x1D8..+0x1E0` from the player, the
/// `+0x1F4` scene node or the player's carried node, sets the heading and
/// finally selects one of the four direction states `2..5` by comparing the
/// target against the position.
///
/// # Original
/// - Ghidra: `FUN_8077c440` at `0x8077C440` (556 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077c440_FUN_8077c440.c`
///
/// # Arguments
/// * `this` - world-map route actor; class vtable `+0x60`, position
///   `+0xAC..+0xB4`, route model `+0x294`, player holder `+0x1CC`, scene node
///   `+0x1F4`, heading halfwords `+0x102`/`+0x108`, target `+0x1D8..+0x1E0`,
///   target kind `+0x274`, direction state `+0x200`, position snapshots
///   `+0x278..+0x280`, flag `+0x18C` and table index `+0x210`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x210`, the three position snapshots, `+0x10C`, `+0x114`, `+0x118`,
/// the target triple, `+0x274`, the two heading halfwords, `+0x200` and
/// `+0x18C`, and may release the `+0x1CC` effect or run the `+0x60` slot `+0x68`.
///
/// # Safety
/// `this` must be live; `0x8042A18C` (world), `0x8042A1A0` (player) and
/// `0x8042A1AC` (context) must be initialised.
///
/// # Confidence
/// medium - all offsets, states and constants are literal and both `0x60` slots
/// are visible; `0x80780A40`, `0x80780BD0` and `0x80101630` stay address-named.
pub unsafe fn choose_route_next_target_8077c440(this: usize) {
    let sub_player = DaWmSubPlayer::at(this);
    let body = DBaseActor::at(this);
    let context = platform::read_u32(0x8042_A1AC);
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(player);
    let world = platform::read_u32(0x8042_A18C);

    // observed: the two `0x80780A40` calls are literal; the first result is used
    // as `n1 - 1`, the second as `15 * n2`.
    let n1 = da_wm_sub_player_get_player_order(this);
    let n2 = da_wm_sub_player_get_player_order(this);
    sub_player.set_unk_210(n2 * 0xF + (n1 - 1) * 4);

    crate::platform::in_frame(crate::platform::rel(0x8077_E570u32), || reset_idle_animation_8077e570(this));

    sub_player.set_unk_278(body.pos().x());
    sub_player.set_unk_27c(body.pos().y());
    sub_player.set_unk_280(body.pos().z());
    let model = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(model);
    body.set_forward_speed(f32::from_bits(sub_member_294.unk_8()));
    body.set_gravity(0.0);
    body.set_fall_speed_limit(0.0);

    // unknown: 0x80101630 returns the current context record's `+4` or -1.
    let selection = abi_call1!(0x8010_1630, context);
    if selection == 0 {
        sub_player.set_unk_1d8(wm_player.unk_264());
        sub_player.set_unk_1dc(wm_player.unk_268());
        sub_player.set_unk_1e0(wm_player.unk_26c());
        sub_player.set_unk_274(0);
    } else if selection == 1 || selection == 3 {
        // observed: 0x80100200 writes the node transform of a scene node
        // ([`crate::engine::globals::get_point_pos_80100200`]).
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            point.as_mut_ptr() as u32,
            world,
            sub_player.unk_1f4()
        );
        // unknown: 0x80780BD0 maps a scene point into the actor's route space.
        let mut target = crate::platform::GuestLocal::new( [0.0f32; 3]);
        crate::platform::in_frame(crate::platform::rel(0x8078_0BD0u32), || add_rotated_offset_80780bd0(target.as_mut_ptr(), this, point.as_ptr(), 0));
        sub_player.set_unk_1d8(target[0]);
        sub_player.set_unk_1dc(target[1]);
        sub_player.set_unk_1e0(target[2]);
        sub_player.set_unk_274(4);
        if selection == 3 {
            actor_method0(this, 0x68);
        }
    } else if selection == 2 {
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            point.as_mut_ptr() as u32,
            world,
            wm_player.unk_22c()
        );
        sub_player.set_unk_1d8(point[0]);
        sub_player.set_unk_1dc(point[1]);
        sub_player.set_unk_1e0(point[2]);
        sub_player.set_unk_274(6);
    } else if selection == 5 {
        sub_player.set_unk_274(10);
    }

    // unknown: 0x80160E80 returns the `s16` yaw from the first vector to the
    // second; both stores are halfword writes.
    let heading = abi_call2!(C_LIB_TARGET_ANGLE_Y, body.pos().addr, this + 0x1D8) as u16;
    body.move_angle().set_y((heading) as i16);
    body.angle().set_y((heading) as i16);

    sub_player.set_unk_200(2);
    let target_x = sub_player.unk_1d8();
    let target_z = sub_player.unk_1e0();
    let pos_x = body.pos().x();
    let pos_z = body.pos().z();
    let direction = if target_x > pos_x {
        5
    } else if target_x < pos_x {
        4
    } else if target_z > pos_z {
        2
    } else if target_z < pos_z {
        3
    } else {
        2
    };
    sub_player.set_unk_200(direction);
    sub_player.set_unk_18c(1);
}

/// Returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8077d670` at `0x8077D670` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d670_FUN_8077d670.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body performs no memory access.
///
/// # Confidence
/// high - `li r3,1` and `blr`.
pub unsafe fn return_1_8077d670() -> u32 {
    1
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8077d660` at `0x8077D660` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077d660_FUN_8077d660.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn noop_8077d660() {}

/// Emits the effect described by a record at the object's `+0x294` shape.
///
/// # Original
/// - Ghidra: `FUN_8077ced0` at `0x8077CED0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ced0_FUN_8077ced0.c`
///
/// # Arguments
/// * `this` - effect owner; `+0x294` holds the parameter block.
/// * `target` - pointer forwarded as the second `0x800F69F0` argument.
/// * `record` - 20-byte record: signed count at `+0x00`, `f32` scale at `+0x04`,
///   signed id at `+0x08`, `f32` factors at `+0x0C`/`+0x10`.
/// * `extra` - pointer forwarded as the last `0x800F69F0` argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects effect mode `4` through `0x8077E410`, then spawns the effect through
/// `0x800F69F0` with the `+0x294` record shape, the count scaled by
/// [`da_wm_sub_player_get_player_order`] and the two `+0x18` factors.
///
/// # Safety
/// `this`, `target` and `record` must be live; `+0x294` must point at the
/// parameter block whose `+0x18` is a readable `f32`.
///
/// # Confidence
/// high - every load offset/type is read from the raw words (`lha` at `+0x00`
/// and `+0x08`, `lfs` at `+0x04`/`+0x0C`/`+0x10`); the body mirrors the already
/// translated `start_sub_player_jump_with_voice_8077d680` effect call.
pub unsafe fn start_sub_player_jump_8077ced0(this: usize, target: usize, record: usize, extra: u32) {
    let sub_player = DaWmSubPlayer::at(this);
    call_f32_u32x3(
        crate::platform::rel(0x8077_E410),
        platform::read_f32(crate::platform::rel(0x807C_F698)),
        this as u32,
        4,
        0xFFFF_FFFF,
    );
    let slot = sub_player.unk_294() as usize;
    let sub_member_294 = WmSubPlayerUnk294::at(slot);
    let members = da_wm_sub_player_get_player_order(this);
    call_f32x3_u32x5(
        0x800F_69F0,
        Rec8077ced0Record::at(record).unk_4(),
        Rec8077ced0Record::at(record).unk_c() * sub_member_294.unk_18(),
        Rec8077ced0Record::at(record).unk_10() * sub_member_294.unk_18(),
        this as u32,
        target as u32,
        (platform::read_u16(record) as i16 as i32 * members) as u32,
        Rec8077ced0Record::at(record).unk_8() as i16 as i32 as u32,
        extra,
    );
}

/// Runs one frame of the course-scene controller: an optional per-state switch
/// body, then the shared post-processing decision tree keyed on the same state.
///
/// `state` arrives in `r4` and is already resolved against the 0x99-entry jump
/// table at `0x8081_81F8` (states `10..=0xA2`; everything else falls through to
/// the shared tail). The switch bodies each perform a one-shot action for their
/// state, and the tail then dispatches the per-frame follow-up, closes the state
/// (vtable `+0x68` at `this + 0x60`) or latches `this + 0x139` when the state is
/// not one of the handled ones.
///
/// # Original
/// - Ghidra: `FUN_8077b450` at `0x8077B450` (4,076 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077b450_FUN_8077b450.c`
///
/// # Arguments
/// * `this` - the scene actor (`r3`): position `+0xAC..+0xB4`, vtable `+0x60`,
///   interface `+0x294`, state counter `+0x2C0`, timer `+0x1AC`,
///   `+0x2D8` (current message id), `+0x2F8`/`+0x139`/`+0x1A8` flags.
/// * `state` - the behaviour state; `-1` returns immediately.
/// * `run_state_machine` - non-zero enables the one-shot switch bodies.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to a dozen engine calls per state, writes to the position/flags/state
/// counter, and messages through `0x80104FD0` / `0x8077E410`.
///
/// # Safety
/// `this` must be the live scene actor; `this + 0x60` must hold a callable
/// vtable; `[0x8042_A1AC]`, `[0x8042_A1A0]`, `[0x8042_A18C]`, `[0x8042_A26C]`
/// and `[0x8042_A27C]` must hold the corresponding singletons (`lis 0x8043`
/// plus a negative offset).
///
/// # Confidence
/// high - the jump table at `0x8081_81F8` was read out for all 0x99 entries and
/// matches the case list, every branch polarity was re-derived from the `BO`/`BI`
/// fields (`bc 12,n` = branch when the CR bit is set, `bc 4,n` = when it is
/// clear), and the second decision tree at `0x8077BD20` was transcribed branch by
/// branch. The three dead stack stores that Ghidra names `local_134/130/12c` in
/// the `0x3D` tail are omitted. `0x802DCD68`/`0x802DCDB4` are the
/// `_savegpr`/`_restgpr` helpers and are not emitted.
pub unsafe fn run_sub_player_cut_8077b450(this: usize, state: i32, run_state_machine: u32) {
    let sub_player = DaWmSubPlayer::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    if state == -1 {
        return;
    }

    let manager = platform::read_u32(0x8042_A1AC) as usize;

    if run_state_machine != 0 && (state as u32).wrapping_sub(10) <= 0x98 {
        match state {
            // observed: jump table 0x8081_81F8[0] -> 0x8077B538
            0x0A => {
                abi_call1!(crate::platform::rel(0x8077_C440), this);
            }
            // observed: jump table 0x8081_81F8[1] -> 0x8077B540
            0x0B => {
                let request = abi_call1!(0x8010_1630, manager);
                if actor_method1(this, 0x84, request) == 0 {
                    let slot = platform::read_u32(
                        platform::read_u32(this + DaWmSubPlayer::OFFSET_VPTR) as usize + 0x70,
                    ) as usize;
                    abi_call3!(slot, this, request, 0);
                } else {
                    actor_method1(this, 0x78, request);
                }
            }
            // observed: 0x31/0x33/0x35 -> 0x8077B4B4
            0x31 | 0x33 | 0x35 => {
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                let value = abi_call1!(0x8010_0B40, sub_player.unk_1f4());
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    value,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
                sub_player.set_unk_2d8((18) as i32);
            }
            // observed: 0x32/0x34/0x36 -> 0x8077B4EC (r5 = [manager + 0x1AC])
            0x32 | 0x34 | 0x36 => {
                let primary = Rec8077b450Manager::at(manager).unk_1ac() as usize;
                body.pos().set_x(Rec8077b450Primary::at(primary).unk_ac());
                body.pos().set_y(Rec8077b450Primary::at(primary).unk_b0());
                body.pos().set_z(Rec8077b450Primary::at(primary).unk_b4());
                sub_player.set_unk_2d8((18) as i32);
            }
            // observed: 0x37 -> 0x8077B510
            0x37 => {
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                call_f32_u32x4(
                    D_WM_SE_MANAGER_PLAY_PLY_SOUND,
                    0.0,
                    platform::read_u32(0x8042_A27C),
                    6,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32,
                );
            }
            // observed: 0x39 -> 0x8077B5B4
            0x39 => {
                let forward = crate::platform::GuestLocal::new( [0.0f32, 0.0, 1.0]);
                abi_call2!(0x800F_6410, this, forward.as_ptr() as usize);
                call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 11, 0xFFFF_FFFF);
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                let value = abi_call1!(0x8010_0B40, sub_player.unk_1f4());
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    value,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
            }
            // observed: 0x3D -> 0x8077B614
            0x3D => {
                let object = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
                let object_obj = ActorProf284::at(object);
                if object != 0 {
                    // observed: 50.0 at 0x807CF6A0 is subtracted from y and z.
                    let mut near = crate::platform::GuestLocal::new( [
                        object_obj.unk_ac(),
                        object_obj.unk_b0() - 50.0,
                        object_obj.unk_b4() - 50.0,
                    ]);
                    abi_call4!(
                        crate::platform::rel(0x8077_CED0),
                        this,
                        near.as_mut_ptr() as usize,
                        sub_player.unk_294() as usize + 0xCC,
                        0x8037_7DE0
                    );
                    // observed: the deltas are re-read after the call.
                    let delta = crate::platform::GuestLocal::new( [
                        near[0] - body.pos().x(),
                        near[1] - body.pos().y(),
                        near[2] - body.pos().z(),
                    ]);
                    abi_call2!(0x800F_6410, this, delta.as_ptr() as usize);
                } else {
                    let forward = crate::platform::GuestLocal::new( [0.0f32, 0.0, 1.0]);
                    abi_call2!(0x800F_6410, this, forward.as_ptr() as usize);
                    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 11, 0xFFFF_FFFF);
                }
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                let value = abi_call1!(0x8010_0B40, sub_player.unk_1f4());
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    value,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
            }
            // observed: 0x40 -> 0x8077B70C
            0x40 => {
                if abi_call1!(crate::platform::rel(0x8078_1B40), this) != 0 {
                    abi_call1!(crate::platform::rel(0x8077_CFE0), this);
                }
            }
            // observed: 0x46 -> 0x8077BC28
            0x46 => {
                sub_player.set_unk_2c0((5) as i32);
            }
            // observed: 0x49 -> 0x8077B7F0
            0x49 => {
                abi_call1!(crate::platform::rel(0x8077_D680), this);
            }
            // observed: 0x4C/0x5B -> 0x8077B7F8
            0x4C | 0x5B => {
                if platform::read_u8(0x8042_A24D) == 3 {
                    let layout = sub_player.unk_294() as usize;
                    let layout_obj = WmSubPlayerUnk294::at(layout);
                    sub_player.set_unk_2c0(layout_obj.unk_216() as i16 as i32);
                } else {
                    sub_player.set_unk_2c0((1) as i32);
                }
            }
            // observed: 0x56 -> 0x8077BC34
            0x56 => {
                abi_call1!(crate::platform::rel(0x8077_D660), this);
            }
            // observed: 0x59 -> 0x8077B824
            0x59 => {
                let mut probe = crate::platform::GuestLocal::new( [
                    body.pos().x(),
                    body.pos().y(),
                    body.pos().z(),
                ]);
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj = DaWmPlayer::at(other);
                let other_demo = DWmDemoActor::at(other);
                let other_body = DBaseActor::at(other);
                if abi_call1!(0x800F_C7F0, this) != 0 {
                    let layout = sub_player.unk_294() as usize;
                    let layout_obj2 = WmSubPlayerUnk294::at(layout);
                    // observed: y is shifted by the layout's `+0x20C` before the
                    // projection.
                    probe[1] = probe[1] + layout_obj2.unk_20c();
                    let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call4!(
                        crate::platform::rel(0x8078_0BD0),
                        projected.as_mut_ptr() as usize,
                        this,
                        probe.as_ptr() as usize,
                        other_demo.unk_102() as i16 as u32
                    );
                    probe = projected;
                    abi_call5!(
                        crate::platform::rel(0x8077_CD80),
                        this,
                        1,
                        probe.as_ptr() as usize,
                        sub_player.unk_294() as usize + 0x1E4,
                        0x8037_7DE0
                    );
                    sub_player.set_unk_1e4((other_body.angle().x() as u16));
                    sub_player.set_unk_1e6(other_demo.unk_102());
                    sub_player.set_unk_1e8((other_body.angle().z() as u16));
                } else {
                    let delta = crate::platform::GuestLocal::new( [
                        other_demo.unk_ac() - probe[0],
                        other_demo.unk_b0() - probe[1],
                        other_demo.unk_b4() - probe[2],
                    ]);
                    abi_call5!(
                        crate::platform::rel(0x8077_CD80),
                        this,
                        1,
                        probe.as_ptr() as usize,
                        sub_player.unk_294() as usize + 0x1BC,
                        delta.as_ptr() as usize
                    );
                }
            }
            // observed: 0x64 -> 0x8077B954
            0x64 => {
                let layout = sub_player.unk_294() as usize;
                let layout_obj3 = WmSubPlayerUnk294::at(layout);
                sub_player.set_unk_2c0(layout_obj3.unk_214() as i16 as i32);
            }
            // observed: 0x6C -> 0x8077B928
            0x6C => {
                let request = abi_call1!(0x8010_1630, manager);
                abi_call2!(crate::platform::rel(0x8077_D580), this, request);
                actor_method0(this, 0x68);
            }
            // observed: 0x70 -> 0x8077B964
            0x70 => {
                if abi_call1!(0x800F_C9F0, this) != 0 {
                    sub_player.set_unk_2f8(1);
                    let sub =
                        WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                    let slot = platform::read_u32(platform::read_u32(sub) as usize + 0x5C) as usize;
                    // observed: 1.0 / 5.0 / 0.0 in f1..f3, r4 = 0.
                    call_f32x3_u32x2(slot, 1.0, 5.0, 0.0, sub as u32, 0);
                }
            }
            // observed: 0x7A -> 0x8077BA18
            0x7A => {
                while (sub_player.unk_220() as u32) != 0 {
                    abi_call1!(crate::platform::rel(0x8078_2050), this + 0x214);
                }
                // observed: 10000.0 at 0x807CF6A8
                body.pos().set_y(body.pos().y() + 10000.0);
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj2 = DaWmPlayer::at(other);
                let other_demo2 = DWmDemoActor::at(other);
                let other_body2 = DBaseActor::at(other);
                let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call3!(
                    0x8010_0200,
                    probe.as_mut_ptr() as usize,
                    platform::read_u32(0x8042_A18C),
                    other_obj2.unk_22c()
                );
                let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call4!(
                    crate::platform::rel(0x8078_0BD0),
                    projected.as_mut_ptr() as usize,
                    this,
                    probe.as_ptr() as usize,
                    other_demo2.unk_102() as i16 as u32
                );
                body.pos().set_x(other_demo2.unk_ac());
                body.pos().set_y(other_demo2.unk_b0());
                body.pos().set_z(other_demo2.unk_b4());
                sub_player.set_unk_1e6(other_demo2.unk_102());
                sub_player.set_unk_200((other_obj2.unk_240()) as i32);
                let mut placed = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(
                    0x800F_C2D0,
                    placed.as_mut_ptr() as usize,
                    (sub_player.unk_200() as u32)
                );
                let layout = sub_player.unk_294() as usize;
                let layout_obj4 = WmSubPlayerUnk294::at(layout);
                let scale = layout_obj4.unk_18();
                call_f32x3_u32x5(
                    0x800F_69F0,
                    layout_obj4.unk_258(),
                    layout_obj4.unk_260() * scale,
                    layout_obj4.unk_264() * scale,
                    this as u32,
                    projected.as_mut_ptr() as usize as u32,
                    layout_obj4.unk_254() as i16 as u32,
                    layout_obj4.unk_25c() as i16 as u32,
                    placed.as_mut_ptr() as usize as u32,
                );
            }
            // observed: 0x7B -> 0x8077B9A4
            0x7B => {
                while (sub_player.unk_220() as u32) != 0 {
                    abi_call1!(crate::platform::rel(0x8078_2050), this + 0x214);
                }
                let mut probe = crate::platform::GuestLocal::new( [
                    body.pos().x(),
                    body.pos().y(),
                    body.pos().z(),
                ]);
                let mut placed = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(
                    0x800F_C2D0,
                    placed.as_mut_ptr() as usize,
                    (sub_player.unk_200() as u32)
                );
                let layout = sub_player.unk_294() as usize;
                let layout_obj5 = WmSubPlayerUnk294::at(layout);
                let scale = layout_obj5.unk_18();
                call_f32x3_u32x5(
                    0x800F_69F0,
                    layout_obj5.unk_244(),
                    layout_obj5.unk_24c() * scale,
                    layout_obj5.unk_250() * scale,
                    this as u32,
                    probe.as_mut_ptr() as usize as u32,
                    layout_obj5.unk_240() as i16 as u32,
                    layout_obj5.unk_248() as i16 as u32,
                    placed.as_mut_ptr() as usize as u32,
                );
            }
            // observed: 0x7F -> 0x8077BB00
            0x7F => {
                let object = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
                let object_obj2 = ActorProf284::at(object);
                body.pos().set_x(object_obj2.unk_ac());
                body.pos().set_y(object_obj2.unk_b0());
                body.pos().set_z(object_obj2.unk_b4());
                // observed: 0.001 at 0x807CF6AC
                body.scale().set_x(0.001);
                body.scale().set_y(0.001);
                body.scale().set_z(0.001);
            }
            // observed: 0x82 -> 0x8077BB44
            0x82 => {
                let mut mode = 6u32;
                if abi_call1!(0x8010_1630, manager) == 1 {
                    mode = 3;
                }
                sub_player.set_unk_200((mode) as i32);
            }
            // observed: 0x87 -> 0x8077BB64
            0x87 => {
                if abi_call1!(0x800F_DF40, this) != 0 {
                    actor_method1(this, 0x78, 4);
                }
            }
            // observed: 0x8E -> 0x8077BB8C
            0x8E => {
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj3 = DaWmPlayer::at(other);
                let other_demo3 = DWmDemoActor::at(other);
                let other_body3 = DBaseActor::at(other);
                if abi_call1!(crate::platform::rel(0x8079_B260), other) != 0 {
                    let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call3!(
                        0x8010_0200,
                        probe.as_mut_ptr() as usize,
                        platform::read_u32(0x8042_A18C),
                        other_obj3.unk_22c()
                    );
                    let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call4!(
                        crate::platform::rel(0x8078_0BD0),
                        projected.as_mut_ptr() as usize,
                        this,
                        probe.as_ptr() as usize,
                        other_demo3.unk_102() as i16 as u32
                    );
                    sub_player.set_unk_1e4((other_body3.angle().x() as u16));
                    sub_player.set_unk_1e6(other_demo3.unk_102());
                    sub_player.set_unk_1e8((other_body3.angle().z() as u16));
                    abi_call5!(
                        crate::platform::rel(0x8077_CD80),
                        this,
                        1,
                        projected.as_ptr() as usize,
                        sub_player.unk_294() as usize + 0x1E4,
                        0x8037_7DE0
                    );
                }
            }
            // observed: 0x9E -> 0x8077BC3C
            0x9E => {
                if abi_call1!(0x800F_DF40, this) != 0 {
                    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 4, 0xFFFF_FFFF);
                    let other = platform::read_u32(0x8042_A1A0) as usize;
                    let other_obj4 = DaWmPlayer::at(other);
                    let other_demo4 = DWmDemoActor::at(other);
                    let other_body4 = DBaseActor::at(other);
                    let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call3!(
                        0x8010_0200,
                        probe.as_mut_ptr() as usize,
                        platform::read_u32(0x8042_A18C),
                        other_obj4.unk_22c()
                    );
                    let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call4!(
                        crate::platform::rel(0x8078_0BD0),
                        projected.as_mut_ptr() as usize,
                        this,
                        probe.as_ptr() as usize,
                        other_demo4.unk_102() as i16 as u32
                    );
                    body.pos().set_x(other_demo4.unk_ac());
                    body.pos().set_y(other_demo4.unk_b0());
                    body.pos().set_z(other_demo4.unk_b4());
                    sub_player.set_unk_200((other_obj4.unk_240()) as i32);
                    let mut placed = crate::platform::GuestLocal::new( [0.0f32; 3]);
                    abi_call2!(
                        0x800F_C2D0,
                        placed.as_mut_ptr() as usize,
                        (sub_player.unk_200() as u32)
                    );
                    let layout = sub_player.unk_294() as usize;
                    let layout_obj6 = WmSubPlayerUnk294::at(layout);
                    let scale = layout_obj6.unk_18();
                    call_f32x3_u32x5(
                        0x800F_69F0,
                        layout_obj6.unk_15c(),
                        layout_obj6.unk_164() * scale,
                        layout_obj6.unk_168() * scale,
                        this as u32,
                        projected.as_ptr() as usize as u32,
                        layout_obj6.unk_158() as i16 as u32,
                        layout_obj6.unk_160() as i16 as u32,
                        placed.as_mut_ptr() as usize as u32,
                    );
                }
            }
            // observed: 0xA2 -> 0x8077BD10
            0xA2 => {
                call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 13, 0xFFFF_FFFF);
            }
            // observed: 0x30 -> 0x8077B724 (jump table entry 0x26), which the
            // Rust had no arm for.
            0x30 => {
                if abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) != 0 {
                    let sub =
                        WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                    abi_call4!(
                        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                        platform::read_u32(0x8042_A27C),
                        3,
                        Rec8077b450Sub::at(sub).unk_151() as u32,
                        Rec8077b450Sub::at(sub).unk_152() as u32
                    );
                }
                // observed: 0x80775080's result stays in r3 for 0x80100970.
                let node = abi_call2!(
                    crate::platform::rel(0x8077_5080),
                    platform::read_u32(0x8042_A18C),
                    sub_player.unk_1f4()
                );
                sub_player.set_unk_2d8((node) as i32);
                if sub_player.unk_1ac() < 0 {
                    let mut kind = abi_call1!(0x8010_0970, node);
                    if platform::read_u8(0x8042_A24D) == 2 {
                        kind = 5;
                    }
                    let sub =
                        WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                    let world = Rec8077b450Sub::at(sub).unk_151() as u32;
                    // observed: vtable at `+0`, slot `+0x28`, receiver in r3.
                    let slot = platform::read_u32(platform::read_u32(sub) as usize + 0x28) as usize;
                    let course = abi_call1!(slot, sub);
                    let manager = platform::read_u32(0x8042_A26C);
                    let id = abi_call1!(0x8010_0A50, world);
                    let handle = abi_call6!(0x8010_3410, manager, kind, course, id, 0, this + 0x2EC);
                    sub_player.set_unk_1ac((handle) as i32);
                }
                abi_call1!(crate::platform::rel(0x8077_C440), this);
            }
            _ => {}
        }
    }

    // Shared tail: vtable +0x64 aborts the frame update.
    if actor_method0(this, 0x64) != 0 {
        return;
    }

    // observed: the binary-search tree at 0x8077BD3C..0x8077BE1C.
    match state {
        0x56 => {
            if abi_call1!(crate::platform::rel(0x8077_D670), this) != 0 {
                actor_method0(this, 0x68);
            }
            return;
        }
        0x40 => {
            if abi_call1!(crate::platform::rel(0x8078_1B40), this) == 0 {
                actor_method0(this, 0x68);
            } else {
                abi_call1!(crate::platform::rel(0x8077_D170), this);
            }
            return;
        }
        0x0A => {
            abi_call1!(crate::platform::rel(0x8077_C670), this);
            return;
        }
        0x30 => {
            abi_call1!(crate::platform::rel(0x8077_C670), this);
            return;
        }
        0x0B => {
            let request = abi_call1!(0x8010_1630, manager);
            let handled = if actor_method1(this, 0x84, request) == 0 {
                actor_method0(this, 0x74)
            } else {
                actor_method0(this, 0x7C)
            };
            if handled != 0 {
                actor_method0(this, 0x68);
            }
            return;
        }
        0x3D => {
            let object = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
            let object_obj3 = ActorProf284::at(object);
            if object != 0 {
                abi_call1!(crate::platform::rel(0x8077_CF60), this);
                if actor_method0(this, 0x64) != 0 {
                    // observed: 0.01 at 0x807CF6B0 (the three stack stores are dead)
                    body.scale().set_x(0.01);
                    body.scale().set_y(0.01);
                    body.scale().set_z(0.01);
                }
            } else {
                demo.set_unk_139(1);
            }
            return;
        }
        0x46 => {
            let count = sub_player.unk_2c0();
            if count > 0 {
                sub_player.set_unk_2c0(count - 1);
            } else if count != 0 {
                abi_call1!(crate::platform::rel(0x8077_CF60), this);
            } else {
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    0x0B,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
                call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 4, 0xFFFF_FFFF);
                abi_call4!(
                    crate::platform::rel(0x8077_CED0),
                    this,
                    body.pos().addr,
                    sub_player.unk_294() as usize + 0x194,
                    0x8037_7DE0
                );
                let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, up.as_ptr() as usize);
                sub_player.set_unk_2c0(-2);
            }
            if body.pos().y() < body.prev_pos().y() {
                call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 2, 0xFFFF_FFFF);
            }
            return;
        }
        0x49 => {
            if abi_call1!(crate::platform::rel(0x8077_D7B0), this) != 0 {
                actor_method0(this, 0x68);
            }
            return;
        }
        0x4B | 0x4D => {
            actor_method0(this, 0x68);
            return;
        }
        0x4C | 0x5B => {
            let count = sub_player.unk_2c0();
            if count > 1 {
                sub_player.set_unk_2c0(count - 1);
            } else if count == 1 {
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    1,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
                abi_call1!(0x800F_DC80, this);
                call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 9, 0xFFFF_FFFF);
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj5 = DaWmPlayer::at(other);
                let other_demo5 = DWmDemoActor::at(other);
                let other_body5 = DBaseActor::at(other);
                let mut projected = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call4!(
                    crate::platform::rel(0x8078_0BD0),
                    projected.as_mut_ptr() as usize,
                    this,
                    other + 0x1FC,
                    other_demo5.unk_102() as i16 as u32
                );
                let delta = crate::platform::GuestLocal::new( [
                    other_demo5.unk_ac() - body.pos().x(),
                    other_demo5.unk_b0() - body.pos().y(),
                    other_demo5.unk_b4() - body.pos().z(),
                ]);
                abi_call4!(
                    crate::platform::rel(0x8077_CED0),
                    this,
                    projected.as_ptr() as usize,
                    sub_player.unk_294() as usize + 0x1A8,
                    delta.as_ptr() as usize
                );
                abi_call1!(crate::platform::rel(0x8077_FD50), this);
                let left = sub_player.unk_2c0();
                sub_player.set_unk_2c0(left - 1);
            } else {
                abi_call1!(crate::platform::rel(0x8077_CF60), this);
                if actor_method0(this, 0x64) != 0 {
                    call_f32_u32x3(crate::platform::rel(0x8077_E410), 0.0, this as u32, 13, 0xFFFF_FFFF);
                }
            }
            return;
        }
        0x59 => {
            abi_call1!(crate::platform::rel(0x8077_CE20), this);
            return;
        }
        0x64 => {
            let count = sub_player.unk_2c0();
            if count > 0 {
                sub_player.set_unk_2c0(count - 1);
            } else if count == 0 {
                let slot = platform::read_u32(platform::read_u32(this + DaWmSubPlayer::OFFSET_VPTR) as usize + 0x70) as usize;
                abi_call3!(slot, this, 3, 0);
                let left = sub_player.unk_2c0();
                sub_player.set_unk_2c0(left - 1);
            } else if actor_method0(this, 0x74) != 0 {
                actor_method0(this, 0x68);
            }
            return;
        }
        0x7A => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj6 = DaWmPlayer::at(other);
                let other_demo6 = DWmDemoActor::at(other);
                let other_body6 = DBaseActor::at(other);
                sub_player.set_unk_1f4(other_obj6.unk_22c());
                body.pos().set_y(body.pos().y() - 10000.0);
                actor_method0(this, 0x68);
            }
            if body.pos().y() < body.prev_pos().y() {
                sub_player.set_unk_1a8(1);
            }
            return;
        }
        0x7B => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                let scale = WmSubPlayerUnk294::at(sub_player.unk_294() as usize).unk_18();
                body.scale().set_x(scale);
                body.scale().set_y(scale);
                body.scale().set_z(scale);
                abi_call1!(crate::platform::rel(0x8077_E570), this);
                sub_player.set_unk_200((6) as i32);
                abi_call1!(crate::platform::rel(0x8077_E680), this);
                actor_method0(this, 0x68);
            }
            if body.pos().y() < body.prev_pos().y() {
                sub_player.set_unk_1a8(0);
            }
            return;
        }
        0x87 => {
            if abi_call1!(0x800F_DF40, this) == 0 {
                actor_method0(this, 0x68);
            } else if actor_method0(this, 0x7C) != 0 {
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj7 = DaWmPlayer::at(other);
                let other_demo7 = DWmDemoActor::at(other);
                let other_body7 = DBaseActor::at(other);
                sub_player.set_unk_1e6(other_demo7.unk_102());
                actor_method0(this, 0x68);
            }
            return;
        }
        0x8E => {
            if abi_call1!(crate::platform::rel(0x8079_B260), platform::read_u32(0x8042_A1A0)) == 0 {
                actor_method0(this, 0x68);
            } else {
                abi_call1!(crate::platform::rel(0x8077_CE20), this);
            }
            return;
        }
        0x9E => {
            if abi_call1!(0x800F_DF40, this) == 0 {
                actor_method0(this, 0x68);
            } else if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                abi_call1!(crate::platform::rel(0x8077_E570), this);
                let sub =
                    WmSubPlayerUnk1cc::at(sub_player.unk_1cc() as usize).unk_4() as usize;
                abi_call4!(
                    crate::platform::rel(0x8079_EE70),
                    sub_player.unk_1f4(),
                    body.pos().addr,
                    Rec8077b450Sub::at(sub).unk_151() as u32,
                    Rec8077b450Sub::at(sub).unk_152() as u32
                );
                let other = platform::read_u32(0x8042_A1A0) as usize;
                let other_obj8 = DaWmPlayer::at(other);
                let other_demo8 = DWmDemoActor::at(other);
                let other_body8 = DBaseActor::at(other);
                sub_player.set_unk_1e6(other_demo8.unk_102());
                sub_player.set_unk_200((6) as i32);
                abi_call1!(crate::platform::rel(0x8077_E680), this);
                actor_method0(this, 0x68);
            }
            return;
        }
        _ => {
            demo.set_unk_139(1);
        }
    }
}
