//! `daWmPlayer_c`: Mario's (the player's) actor on the world map, 132 functions.
//!
//! Start at [`from_bases::da_wm_player_ctor`] (the constructor). The fields are typed by the
//! [`DaWmPlayer`] view of guest memory (`layouts/worldmap/daWmPlayer_c.json`); engine calls
//! are named in [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::bases::*;
    use crate::game::layouts::GlobTbl8031d39c;
    use crate::game::layouts::GlobTbl8031d5bc;
    use crate::game::layouts::GlobTbl8031d5c0;
    use crate::game::layouts::GlobTbl8031d5c4;
    use crate::game::layouts::GlobTbl8031d5d4;
    use crate::game::layouts::GlobTbl80354e50;
    use crate::game::layouts::GlobTbl80354e60;
    use crate::game::layouts::GlobTbl80354e64;
    use crate::game::layouts::GlobTbl80354e70;
    use crate::game::layouts::GlobTbl80354e80;
    use crate::game::layouts::RecUpdateDemoAndFootstepSound80795aa0Base;
    use crate::game::layouts::RecFindNearbyTargetTarget;
    use crate::game::layouts::RecFindNextSiblingIdFirst;
    use crate::game::layouts::RecFindNextSiblingIdNode;
    use crate::game::layouts::RecResolveNeighbourNodeEntry;
    use crate::game::layouts::RecResolveNeighbourNodeRecord;
    use crate::game::layouts::RecRunCourseEntryHandoverEntry;
    use crate::game::layouts::CourseSelectManagerUnk534;
    use crate::game::layouts::RecAdvanceAirStateTable;
    use crate::game::layouts::RecApplyValueFromSourceSource;
    use crate::game::layouts::RecCheckCollisionAtPositionPosition;
    use crate::game::layouts::RecCopyNodePositionWordsDst;
    use crate::game::layouts::RecCopyNodePositionWordsTwinDst;
    use crate::game::layouts::RecCopyStateFromSourceSource;
    use crate::game::layouts::RecDaWmPlayerUpdateCourseNodeName;
    use crate::game::layouts::RecDispatchStateHandlerCrateRel0x80834470;
    use crate::game::layouts::RecEnterRidingStateTable;
    use crate::game::layouts::RecMoveToAdjacentNodePosition;
    use crate::game::layouts::RecPlaceCourseActorPosition;
    use crate::game::layouts::RecPlacePlayerAtPositionListener;
    use crate::game::layouts::RecPlacePlayerAtPositionPosition;
    use crate::game::layouts::RecPlacePlayerAtPositionTable;
    use crate::game::layouts::RecResolvePoseIndexPtrAt0x80429F7C;
    use crate::game::layouts::RecSelectCourseIdOncePtrAt0x8042A1A0;
    use crate::game::layouts::RecSelectWorldGhostRecordSource;
    use crate::game::layouts::WmIntCell;
    use crate::game::layouts::WmWordCell;
    use crate::game::layouts::WmByteCell;
    use crate::game::layouts::Rec807980f0Ability;
use crate::game::layouts::{DBaseActor, DCourseSelectManager, DCsSeqMng, DInfo, DWCamera, DWmDemoActor, DaWmPlayer, Obj80429C30, Rec80795c40Record, Rec80795fe0Actor, Rec80795fe0Block, Rec80796180Block, Rec807987e0Child, Rec80799200Child, Rec80799960Record, Rec807999d0Child, Rec8079a310Node, Rec8079a310This, Rec8079a330Node, Rec8079a330This, Rec8079b1d0Save, Rec8079b240Manager, Rec8079b260Manager, Rec8079b3f0Child, Rec8079b5b0Child, Rec8079b700Manager, Rec8079bac0Found, Rec8079bc10Node, Rec8079bce0Node, Rec8079bdf0Node, Rec8079c150Peer, Rec8079c330Board, Rec8079c330Candidate, Rec8079c330Carrier, Rec8079c330Child, Rec8079c330Rider, Rec8079d3c0Model, Rec8079e030Node, Rec8079e1e0Child, Rec8079e550Record, Rec8079edd0Child, Rec8079edd0Holder, Rec8079edd0Interface, Rec8079f4b0Save, Rec8079f500Board, Rec8079f5f0Course, Rec8079f5f0Node, RecDaWmPlayerCreateSubPlayersOwner, RecDaWmPlayerPlayerEntryInitChild, RecDaWmPlayerPlayerEntryUpdateBoard, RecDaWmPlayerPlayerEntryUpdateChild, RecDaWmPlayerSetPlayerEntryChild, RecDaWmPlayerUndef80904440Manager, RecDaWmPlayerUpdateSubPlayerModelChild, RecDaWmPlayerUpdateSubPlayerModelHolder, RecWmEffectTransitionSpawnDescriptor, RecWmEffectTransitionSpawnObject, RecWmModelRecordApplyManager, Ret800F9BE0, RetDCsvDataGetPointName, RetFun800bbbb0, SceneA18C, WmPlayerUnk1d0, WmPlayerUnk29c, WmPlayerUnk2a0};
use crate::world_map::engine::*;

/// Data table at `0x8031_D39C`, indexed by `compare_sample_to_position_80799d70`.
const TBL_8031D39C: usize = 0x8031_D39C;

/// Data table at `0x8031_D5BC`, indexed by `offset_marker_by_area_anchor_8079b300`.
const TBL_8031D5BC: usize = 0x8031_D5BC;

/// Data table at `0x8031_D5C0`, indexed by `offset_marker_by_area_anchor_8079b300`.
const TBL_8031D5C0: usize = 0x8031_D5C0;

/// Data table at `0x8031_D5C4`, indexed by `offset_marker_by_area_anchor_8079b300`.
const TBL_8031D5C4: usize = 0x8031_D5C4;

/// Data table at `0x8031_D5D4`, indexed by `offset_marker_by_area_anchor_8079b300`.
const TBL_8031D5D4: usize = 0x8031_D5D4;

/// Data table at `0x8031_D634`, indexed by `resolve_pose_index_80798f10`.
const TBL_8031D634: usize = 0x8031_D634;

/// Data table at `0x8035_4E50`, indexed by `da_wm_player_player_entry_update`.
const TBL_80354E50: usize = 0x8035_4E50;

/// Data table at `0x8035_4E60`, indexed by `da_wm_player_update_player_mode`.
const TBL_80354E60: usize = 0x8035_4E60;

/// Data table at `0x8035_4E64`, indexed by `da_wm_player_player_entry_update`.
const TBL_80354E64: usize = 0x8035_4E64;

/// Data table at `0x8035_4E70`, indexed by `create_player_model_807954c0`.
const TBL_80354E70: usize = 0x8035_4E70;

/// Data table at `0x8035_4E80`, indexed by `da_wm_player_update_player_mode`.
const TBL_80354E80: usize = 0x8035_4E80;

/// Data table at `0x807D_0080`, indexed by `dispatch_state_handler_8079c330`.
const TBL_807D0080: usize = 0x807D_0080;

/// Data table at `0x807D_00B8`, indexed by `find_enemy_by_node_key_8079bac0`.
const TBL_807D00B8: usize = 0x807D_00B8;

/// Data table at `0x807D_0178`, indexed by `da_wm_player_undef_80904810`.
const TBL_807D0178: usize = 0x807D_0178;

/// Data table at `0x807D_01B0`, indexed by `build_rotation_word_from_table_80798d10`.
const TBL_807D01B0: usize = 0x807D_01B0;

/// Data table at `0x807D_0218`, indexed by `spawn_variant_actor_8079ed20`.
const TBL_807D0218: usize = 0x807D_0218;

/// Data table at `0x807D_0228`, indexed by `spawn_variant_actor_8079ed20`.
const TBL_807D0228: usize = 0x807D_0228;

/// Data table at `0x807D_0240`, indexed by `set_save_mode_and_reselect_world_8079f4b0`.
const TBL_807D0240: usize = 0x807D_0240;

/// Data table at `0x807D_026C`, indexed by `pick_enemy_course_number_8079fa10`.
const TBL_807D026C: usize = 0x807D_026C;

/// Data table at `0x8083_2EB8`, indexed by `da_wm_player_player_entry_update`.
const TBL_80832EB8: usize = 0x8083_2EB8;

/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_B768;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_B778;
/// `"wrist_l1"`
const STR_WRIST_L1: usize = 0x8081_B834;
/// `"wrist_r1"`
const STR_WRIST_R1: usize = 0x8081_B840;


/// Selects state `5` and resets both animation selectors.
///
/// # Original
/// - Ghidra: `FUN_807982a0` at `0x807982A0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807982a0_FUN_807982a0.c`
///
/// # Arguments
/// * `this` - object whose state is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 5 to `+0x254` and to `+0x228`.
///
/// # Safety
/// `this` must point to the state words.
///
/// # Confidence
/// high - both stores are literal.
pub unsafe fn set_fields_254_228_807982a0(this: usize) {
    let player = DaWmPlayer::at(this);
    player.set_unk_254((5) as i32);
    player.set_unk_228((5) as i32);
}

/// Copies the shared animation-start word into both animation slots.
///
/// # Original
/// - Ghidra: `FUN_80798310` at `0x80798310` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798310_FUN_80798310.c`
///
/// # Arguments
/// * `this` - object whose animation slots are written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x807D0160` to `+0xEC` and `+0x114`, then state `3` to `+0x228`.
///
/// # Safety
/// `this` must point to both animation slots and the state word.
///
/// # Confidence
/// high - the one loaded constant is copied to two literal offsets.
pub unsafe fn stop_vertical_motion_and_set_state_three_80798310(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let start = platform::read_u32(crate::platform::rel(0x807D_0160));
    body.speed().set_y(f32::from_bits(start));
    body.set_gravity(f32::from_bits(start));
    player.set_unk_228((3) as i32);
}

/// Sets the object's sub-state to `10`.
///
/// # Original
/// - Ghidra: `FUN_80798370` at `0x80798370` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798370_FUN_80798370.c`
///
/// # Arguments
/// * `this` - object whose state is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 10 to `+0x228`.
///
/// # Safety
/// `this + 0x228` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn set_field_228_80798370(this: usize) {
    let player = DaWmPlayer::at(this);
    player.set_unk_228((10) as i32);
}

/// Sets the object's sub-state to `11`.
///
/// # Original
/// - Ghidra: `FUN_80798410` at `0x80798410` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798410_FUN_80798410.c`
///
/// # Arguments
/// * `this` - object whose state is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 11 to `+0x228`.
///
/// # Safety
/// `this + 0x228` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn set_field_228_80798410(this: usize) {
    let player = DaWmPlayer::at(this);
    player.set_unk_228((0xB) as i32);
}

/// Sets the object's sub-state to `4`.
///
/// # Original
/// - Ghidra: `FUN_807984f0` at `0x807984F0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807984f0_FUN_807984f0.c`
///
/// # Arguments
/// * `this` - object whose state is set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes word 4 to `+0x228`.
///
/// # Safety
/// `this + 0x228` must be writable.
///
/// # Confidence
/// high - one literal store.
pub unsafe fn set_field_228_807984f0(this: usize) {
    let player = DaWmPlayer::at(this);
    player.set_unk_228((4) as i32);
}

/// Builds the four-slot `character_SV` player panel in caller-provided storage.
///
/// Installs the base vtable `0x8031BF68` through `0x800F5FD0`, clears the
/// `+0x18C`/`+0x1A8` bytes, seeds `+0x1AC..+0x1B0` with `-1`, replaces the
/// vtable with the class table `0x8081BD78`, initialises the `+0x1CC` model
/// holder, copies the vector `0x80377DC8..0x80377DD0` to `+0x1F0..+0x1F8`, and
/// seeds the counters `+0x23C`/`+0x240` with `6`. The object publishes itself
/// through `0x8042A1A0`.
///
/// # Original
/// - Ghidra: `FUN_80795140` at `0x80795140` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795140_FUN_80795140.c`
///
/// # Arguments
/// * `this` - pre-allocated object of this class.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the whole field layout, the class vtable, the global
/// `0x8042A1A0` and runs the `+0x1CC` holder constructor.
///
/// # Safety
/// `this` must point to writable storage of this class.
///
/// # Confidence
/// medium - every store is literal; the base constructor `0x800F5FD0` is
/// printed without its `this`, and which class owns the global instance pointer
/// is not provable from the export.
pub unsafe fn da_wm_player_ctor(this: usize) -> usize {
    let player = DaWmPlayer::at(this);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    player.set_unk_18c(0);
    player.set_unk_1a8(1);
    player.set_unk_1c8(-1);
    player.set_unk_1ac(-1);
    player.set_unk_1b0(-1);
    platform::write_u32(this + DaWmPlayer::OFFSET_VPTR, crate::platform::rel(0x8081_BD78));
    // unknown: 0x800D6CC0 initialises the +0x1CC model holder with index 0.
    abi_call2!(D_PY_MDL_MNG_CT, this + 0x1CC, 0);
    // inferred: 0x80377DC8..0x80377DD0 is a three-component vector.
    player.set_unk_1f0(platform::read_u32(0x8037_7DC8));
    player.set_unk_1f4(platform::read_u32(0x8037_7DCC));
    player.set_unk_1f8(platform::read_u32(0x8037_7DD0));
    player.set_unk_23c((6) as i32);
    player.set_unk_240(6);
    player.set_unk_25a(0);
    player.set_unk_25b(0);
    player.set_unk_27c((0) as i32);
    // inferred: 0x807D00C4 is copied as a word; 0x80795A20 reads +0x298 as a
    // scale factor, so the word is most likely a float constant.
    player.set_unk_298(f32::from_bits(platform::read_u32(crate::platform::rel(0x807D_00C4))));
    player.set_unk_2e0(2);
    player.set_unk_2fc(0);
    platform::write_u32(0x8042_A1A0, this as u32);
    player.set_unk_29c(0);
    this
}

/// Starts the panel's model and binds the `character_SV` layout.
///
/// The model id comes from `0x80354E70[character_of_slot_0]`, low byte only,
/// and is handed to the `+0x1CC` holder with index `0`. The state word `+0x0`
/// is then selected, and the `character_SV` model table is bound.
///
/// # Original
/// - Ghidra: `FUN_807954c0` at `0x807954C0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807954c0_FUN_807954c0.c`
///
/// # Arguments
/// * `this` - live panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds the model holder, selects state `0` and binds `character_SV`.
///
/// # Safety
/// `this` must be live and the `0x80354E60`/`0x80354E70` tables initialised.
///
/// # Confidence
/// medium - the index chain and the low-byte mask are literal; the meanings of
/// the two slot tables are inferred from `0x8079F790`, which fills them from
/// `0x807C3B60`.
pub unsafe fn create_player_model_807954c0(this: usize) {
    let slot0_character = platform::read_u32(0x8035_4E60) as usize;
    let model = GlobTbl80354e70::at(TBL_80354E70).unk_0(slot0_character) & 0xFF;
    abi_call4!(D_PY_MDL_MNG_CREATE, this + 0x1CC, 0, model, 1);
    abi_call3!(crate::platform::rel(0x8079_9960), this, 0, 0xFFFF_FFFF);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Chains three `0x295` child actors onto the panel.
///
/// The panel and the three children are linked through `+0x184` (next) and
/// `+0x188` (owner); the tail's `+0x184` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80795550` at `0x80795550` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795550_FUN_80795550.c`
///
/// # Arguments
/// * `this` - live panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns three actors of kind `0x295` through `0x800F2A00` and rewrites the
/// `+0x184`/`+0x188` links.
///
/// # Safety
/// `this` must be live and the actor factory initialised.
///
/// # Confidence
/// medium - the spawn arguments, link offsets and loop bound are literal; the
/// role of the child kind is inferred from the surface.
pub unsafe fn da_wm_player_create_sub_players(this: usize) {
    let player = DaWmPlayer::at(this);
    player.set_unk_188(0);
    let mut owner = this;
    let mut index = 1u32;
    loop {
        let child = abi_call5!(0x800F_2A00, 0x295, this, index, 0, 0);
        RecDaWmPlayerCreateSubPlayersOwner::at(owner).set_unk_184(child);
        index += 1;
        platform::write_u32((child as usize) + 0x188, owner as u32);
        owner = child as usize;
        if index >= 4 {
            break;
        }
    }
    RecDaWmPlayerCreateSubPlayersOwner::at(owner).set_unk_184(0);
}

/// Runs the presence refresh and tears the child chain down.
///
/// # Original
/// - Ghidra: `FUN_807955d0` at `0x807955D0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807955d0_FUN_807955d0.c`
///
/// # Arguments
/// * `this` - live panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`da_wm_player_player_entry_update`] and then `0x8077E250` on every child of the chain.
///
/// # Safety
/// `this` must be live and each `+0x184` pointer valid.
///
/// # Confidence
/// high - the call, the chain walk and the release address are literal.
pub unsafe fn da_wm_player_player_entry_init(this: usize) {
    let player = DaWmPlayer::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8079_5620u32), || da_wm_player_player_entry_update(this));
    let mut child = player.unk_184() as usize;
    while child != 0 {
        abi_call1!(crate::platform::rel(0x8077_E250), child);
        child = RecDaWmPlayerPlayerEntryInitChild::at(child).unk_184() as usize;
    }
}

/// Refreshes the four per-player presence words and the character mirror.
///
/// Clears the four words at `0x80354E50`, forces slot `0` present, and for
/// slots `1..3` sets the presence word when the board word at `+0x388` is `3`.
/// On a presence change it swaps the two `0x8076AEE0`/`0x8076AF60` modes, copies
/// the board words `+0x388..+0x390` into `0x80832EB8[character]`, and resets
/// the three children's `+0x294` interface pointer to `0x8031D39C`.
///
/// # Original
/// - Ghidra: `FUN_80795620` at `0x80795620` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795620_FUN_80795620.c`
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`). The prologue `bl` returns no
///   value; `mr r30,r3` is the incoming actor.
///
/// # Arguments
/// * `actor` - the actor this callback runs for, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the global presence and character-mirror arrays, calls the two mode
/// helpers, and rewrites three child interface pointers.
///
/// # Safety
/// `actor` and the four-child chain must be live.
///
/// # Confidence
/// medium - every store and branch is literal; the two arrays and the
/// `0x800FC9C0` mode value are named only by address.
pub unsafe fn da_wm_player_player_entry_update(actor: usize) {
    let player = DaWmPlayer::at(actor);
    let board = platform::read_u32(0x8042_9F7C) as usize;
    // `rlwinm r0,rN,2,0,29` / `lwzx`, `stwx`: the index and the sum stay in 32 bits.
    let saved_state = |character: u32| {
        (crate::platform::rel(TBL_80832EB8) as u32).wrapping_add(character << 2) as usize
    };
    let previous_mode = call0_ret(0x800F_C9C0);

    let mut slot = 0usize;
    loop {
        abi_call4!(crate::platform::rel(0x8079_57B0), actor, slot, 0, 0);
        platform::write_u32(TBL_80354E50 + slot * 4, 0);
        slot += 1;
        if slot >= 4 {
            break;
        }
    }

    // observed: the C forces slot 0 present after the clearing loop.
    platform::write_u32(0x8035_4E50, 1);
    let mut slot = 1usize;
    loop {
        let character = platform::read_u32(TBL_80354E64 + (slot - 1) * 4);
        if WmWordCell::at(board + DInfo::OFFSET_UNK_384 + slot * 4).value() == 3 {
            platform::write_u32(TBL_80354E50 + slot * 4, 1);
            if platform::read_u32(saved_state(character)) == 3 {
                abi_call4!(crate::platform::rel(0x8079_57B0), actor, character, 1, 0);
            } else {
                abi_call4!(crate::platform::rel(0x8079_57B0), actor, character, 1, 1);
            }
        }
        slot += 1;
        if slot >= 4 {
            break;
        }
    }

    if previous_mode != call0_ret(0x800F_C9C0) {
        if previous_mode == 0 {
            call0_ret(0x800F_D0B0);
            crate::platform::in_frame(crate::platform::rel(0x8076_AF60u32), || da_wm_kino_balloon_balloon_appear());
        } else {
            crate::platform::in_frame(crate::platform::rel(0x8076_AEE0u32), || da_wm_kino_balloon_balloon_remove());
        }
    }

    let slot0 = platform::read_u32(0x8035_4E64);
    let slot1 = platform::read_u32(0x8035_4E68);
    platform::write_u32(saved_state(slot0), RecDaWmPlayerPlayerEntryUpdateBoard::at(board).unk_388());
    let slot2 = platform::read_u32(0x8035_4E6C);
    platform::write_u32(saved_state(slot1), RecDaWmPlayerPlayerEntryUpdateBoard::at(board).unk_38c());
    platform::write_u32(saved_state(slot2), RecDaWmPlayerPlayerEntryUpdateBoard::at(board).unk_390());

    let mut child = player.unk_184() as usize;
    for _ in 0..3 {
        RecDaWmPlayerPlayerEntryUpdateChild::at(child).set_unk_294(0x8031_D39C);
        child = RecDaWmPlayerPlayerEntryUpdateChild::at(child).unk_184() as usize;
    }
}

/// Finds the child bound to `key` and arms or clears its active byte.
///
/// # Original
/// - Ghidra: `FUN_807957b0` at `0x807957B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807957b0_FUN_807957b0.c`
///
/// # Arguments
/// * `actor` - panel whose `+0x184` chain is searched.
/// * `key` - value matched by `0x80781C30`.
/// * `arm` - nonzero sets the child's `+0x124` byte.
/// * `reset` - when `arm` is set and this is nonzero, runs `0x80781C90`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the child's `+0x124` byte and may call `0x80781C90`.
///
/// # Safety
/// `actor` and every `+0x184` link must be valid.
///
/// # Confidence
/// high - the search loop, the null guard, the three branches and the callee
/// are literal.
pub unsafe fn da_wm_player_set_player_entry(actor: usize, key: u32, arm: u32, reset: u32) {
    let player = DaWmPlayer::at(actor);
    let mut child = player.unk_184() as usize;
    loop {
        if child == 0 {
            return;
        }
        if abi_call2!(crate::platform::rel(0x8078_1C30), child, key) != 0 {
            break;
        }
        child = RecDaWmPlayerSetPlayerEntryChild::at(child).unk_184() as usize;
    }
    if arm != 0 {
        RecDaWmPlayerSetPlayerEntryChild::at(child).set_unk_124(1);
        if reset == 0 {
            return;
        }
        abi_call1!(crate::platform::rel(0x8078_1C90), child);
        return;
    }
    RecDaWmPlayerSetPlayerEntryChild::at(child).set_unk_124(0);
}

/// Finds the child bound to `key` and drives its model interface.
///
/// Calls slot `+0x30` on the interface at `*(*(child + 0x1CC) + 4)` with the
/// model id, then relatches slots `+0x40` and `+0x48` when `reset` is set.
///
/// # Original
/// - Ghidra: `FUN_80795850` at `0x80795850` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795850_FUN_80795850.c`
///
/// # Arguments
/// * `actor` - panel whose `+0x184` chain is searched.
/// * `key` - value matched by `0x80781C30`.
/// * `model` - model id handed to interface slot `+0x30`.
/// * `reset` - nonzero runs interface slots `+0x40` and `+0x48`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls on the child's model interface.
///
/// # Safety
/// The child's `+0x1CC` holder and its interface must be valid.
///
/// # Confidence
/// medium - every offset and slot is literal; the interface role is inferred
/// from the `+0x1CC` holder written by the constructor.
pub unsafe fn da_wm_player_update_sub_player_model(actor: usize, key: u32, model: u32, reset: u32) {
    let player = DaWmPlayer::at(actor);
    let mut child = player.unk_184() as usize;
    loop {
        if child == 0 {
            return;
        }
        if abi_call2!(crate::platform::rel(0x8078_1C30), child, key) != 0 {
            break;
        }
        child = RecDaWmPlayerUpdateSubPlayerModelChild::at(child).unk_184() as usize;
    }
    let holder = RecDaWmPlayerUpdateSubPlayerModelChild::at(child).unk_1cc() as usize;
    let interface = RecDaWmPlayerUpdateSubPlayerModelHolder::at(holder).unk_4() as usize;
    vmethod1(interface, 0x30, model);
    if reset == 0 {
        return;
    }
    vmethod0(interface, 0x40);
    vmethod0(interface, 0x48);
}

/// Pushes the current character models into the player's interface.
///
/// For slot `0` the model id from `0x807C3B60` is selected unconditionally; for
/// slots `1..3` the board word `+0x388` must equal `3`, and the model id is
/// selected when the per-character flag at `0x80354E80` has bit 0 set.
///
/// # Original
/// - Ghidra: `FUN_80795920` at `0x80795920` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795920_FUN_80795920.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` is the incoming actor.
///
/// # Arguments
/// * `actor` - the actor this callback runs for, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At least one interface store plus one call to [`da_wm_player_update_sub_player_model`] per active
/// slot, and the `0x802DCDBC` restore.
///
/// # Safety
/// The actor, its `+0x1D0` interface and the player board must be live.
///
/// # Confidence
/// medium - the loop bounds and indices are literal; `0x807C3B60` and the
/// `0x80354E80` flag table are known only by address.
pub unsafe fn da_wm_player_update_player_mode(actor: usize) {
    let player_view = DaWmPlayer::at(actor);
    let player = platform::read_u32(crate::platform::rel(0x8083_4470));
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let interface = player_view.unk_1d0() as usize;
    if call0_ret(0x8010_1090) != 0 {
        vmethod0(interface, 0x40);
        vmethod0(interface, 0x48);
    }
    let model = abi_call2!(crate::platform::rel(0x807C_3B60), player, 0);
    vmethod1(interface, 0x30, model);
    for slot in 1..4usize {
        let character = GlobTbl80354e60::at(TBL_80354E60).unk_0(slot);
        if WmWordCell::at(board + DInfo::OFFSET_UNK_384 + slot * 4).value() == 3 {
            let next = abi_call2!(crate::platform::rel(0x807C_3B60), player, slot as u32);
            let flag = platform::read_u32(TBL_80354E80 + character as usize * 4) & 1;
            abi_call4!(
                crate::platform::rel(0x8079_5850),
                actor,
                character,
                next,
                flag
            );
        }
    }
}

/// Scales the actor while its state is not `9` and the panel is closed.
///
/// # Original
/// - Ghidra: `FUN_80795a20` at `0x80795A20` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795a20_FUN_80795a20.c`
///
/// # Arguments
/// * `this` - live actor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Multiplies `+0xDC..+0xE4` by the factor at `+0x298` when `0x807A7F80` returns
/// zero and `+0x228` is not `9`.
///
/// # Safety
/// `this` must be live and the `0x8042A1AC` pointer valid.
///
/// # Confidence
/// high - the guard, the three float multiplies and the factor offset are
/// literal.
pub unsafe fn scale_actor_by_factor_80795a20(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    if abi_call1!(crate::platform::rel(0x807A_7F80), platform::read_u32(0x8042_A1AC)) == 0
        && player.unk_228() != 9
    {
        let scale = player.unk_298();
        body.scale().set_x(body.scale().x() * scale);
        body.scale().set_y(body.scale().y() * scale);
        body.scale().set_z(body.scale().z() * scale);
    }
}

/// Writes the actor transform from its position, rotation and scale.
///
/// The per-character offset is `0x8031D3C0[character]` (0xC-byte stride, where
/// `character` is the byte at `+0x152` of the player record at `+0x1D0`); it is
/// handed to `0x800F6810` together with the global `0x8031D44C` before the
/// `+0x1CC` model writer is updated.
///
/// # Original
/// - Ghidra: `FUN_80795c40` at `0x80795C40` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795c40_FUN_80795c40.c`
///
/// # Arguments
/// * `this` - live actor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the offset setter `0x800F6810` and the transform writer `0x800D6F40`.
///
/// # Safety
/// `this` and its `+0x1D0` player record must be valid.
///
/// # Confidence
/// medium - the table, stride, offsets and call order are literal; the role of
/// `0x8031D44C` is inferred because the export prints it as a bare word.
pub unsafe fn write_actor_transform_80795c40(this: usize) {
    let player_view = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let player = player_view.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(player);
    let character = member_1d0.unk_152() as usize;
    let record = 0x8031_D3C0 + character * 0xC;
    // observed 0x80795C58..0x80795C7C: r3 is still `this`
    // (`dWmDemoActor_c::CalcShadow(float, float, float, float)`).
    crate::platform::guest_fn!(0x800F_6810usize, fn(u32, f64, f64, f64, f64))(
        this as u32,
        platform::read_f32(0x8031_D44C) as f64,
        platform::read_f32(record) as f64,
        Rec80795c40Record::at(record).unk_4() as f64,
        Rec80795c40Record::at(record).unk_8() as f64,
    );
    let position = crate::platform::GuestLocal::new( [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::new( [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);
    let scale = crate::platform::GuestLocal::new( [
        body.scale().x(),
        body.scale().y(),
        body.scale().z(),
    ]);
    abi_call4!(
        D_PY_MDL_MNG_CALC,
        this + 0x1CC,
        position.as_ptr() as u32,
        rotation.as_ptr() as u32,
        scale.as_ptr() as u32
    );
    abi_call1!(D_PY_MDL_MNG_PLAY, this + 0x1CC);
}

/// Rebuilds the panel layout for the current course variant.
///
/// The course record at `+0x1A0` of the active scene layout selects one of six
/// panel factories (actor kinds `0x284`/`0x288`, layout factories
/// `0x80C51CE0`..`0x80C55490`) into `+0x29C` and sets the mode `+0x240` to `2`
/// or `5` for variants `1..4`. It then rebuilds the label block through
/// [`build_route_for_point_pair_80796180`], hands it to `0x80C56A10`, and for panel states `9` and
/// `0xC` draws the per-player label through [`build_route_between_points_80795fe0`] or the
/// single-player name lookup `0x801002C0`.
///
/// # Original
/// - Ghidra: `FUN_80795d00` at `0x80795D00` (732 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795d00_FUN_80795d00.c`
/// - Removed: the modelled `_savegpr_25` prologue call (`0x802DCD6C`) and the
///   `_restgpr_25` epilogue call (`0x802DCDB8`). The prologue `bl` returns no
///   value; `mr r29,r3` is the incoming actor.
///
/// # Arguments
/// * `actor` - the actor this callback runs for, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x29C`, `+0x240`, the `0x8042A248` name buffer and the layout
/// object; runs up to four layout/name calls.
///
/// # Safety
/// The actor and the scene manager `0x8042A18C` must be live.
///
/// # Confidence
/// medium - all six variants and both panel states are literal; the meaning of
/// the layout index and the panel factories is inferred from the call shapes.
pub unsafe fn da_wm_player_init_camera(actor: usize) {
    let player = DaWmPlayer::at(actor);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let layout_index = (world_scene.unk_338c() as u32) as usize;
    let kind = abi_call1!(
        D_WM_MAP_MODEL_GET_START_NODE_TYPE,
        scene + layout_index * 0xBF8 + 0x1A0
    );
    match kind {
        0 => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x284);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_1CE0), alloc);
            }
            player.set_unk_29c(panel);
        }
        1 => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x288);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_1E80), alloc);
            }
            player.set_unk_29c(panel);
            player.set_unk_240(2);
        }
        2 => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x288);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_37C0), alloc);
            }
            player.set_unk_29c(panel);
            player.set_unk_240(5);
        }
        3 => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x284);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_52F0), alloc);
            }
            player.set_unk_29c(panel);
            player.set_unk_240(2);
        }
        4 => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x288);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_55C0), alloc);
            }
            player.set_unk_29c(panel);
            player.set_unk_240(5);
        }
        _ => {
            let mut panel = 0u32;
            let alloc = abi_call1!(0x802B_9210, 0x284);
            if alloc != 0 {
                panel = abi_call1!(crate::platform::rel(0x80C5_5490), alloc);
            }
            player.set_unk_29c(panel);
        }
    }

    // inferred: 0x801002F0 returns the source label string, with the empty
    // buffer 0x8042A248 as the fallback.
    let mut name = abi_call1!(DA_WM_MAP_GET_START_POINT_NAME, scene) as usize;
    if name == 0 {
        name = 0x8042_A248;
    }
    let label = abi_call2!(
        D_CSV_DATA_GET_POINT_NAME,
        scene + layout_index * 0x16518 + 0x3394,
        player.unk_22c()
    );
    let buffer = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let buffer_ptr = buffer.as_mut_ptr() as u32;
    abi_call4!(
        crate::platform::rel(0x8079_6180),
        actor as u32,
        buffer_ptr,
        name as u32,
        label
    );
    abi_call2!(
        crate::platform::rel(0x80C5_6A10),
        player.unk_29c(),
        buffer_ptr
    );
    abi_call1!(D_CSV_DATA_DESTROY_ROUTE_STRUCT, buffer_ptr);

    let panel_state = player.unk_27c();
    if panel_state == 0xC || panel_state == 9 {
        let player_count = platform::read_u8(0x8042_A24D);
        if player_count == 5 {
            abi_call4!(
                crate::platform::rel(0x8079_5FE0),
                actor as u32,
                buffer_ptr,
                player.unk_22c(),
                platform::read_u32(platform::read_u32(0x8042_9F7C) as usize + 0x48)
            );
        } else if player_count == 1 {
            let board = platform::read_u32(0x8042_9F7C) as usize;
            let info = DInfo::at(board);
            let slot0 = abi_call2!(
                DA_WM_MAP_GET_INDEX,
                scene,
                crate::platform::rel(0x8081_B788u32)
            );
            let slot1 = abi_call2!(
                DA_WM_MAP_GET_INDEX,
                scene,
                crate::platform::rel(0x8081_B790u32)
            );
            let slot2 = abi_call2!(
                DA_WM_MAP_GET_INDEX,
                scene,
                crate::platform::rel(0x8081_B798u32)
            );
            let slot3 = abi_call2!(
                DA_WM_MAP_GET_INDEX,
                scene,
                crate::platform::rel(0x8081_B7A0u32)
            );
            let selected = (info.unk_48() as i32);
            let mut label_id = 0xFFFF_FFFF;
            if selected == slot0 as i32 {
                label_id = abi_call3!(
                    DA_WM_MAP_GET_INDEX,
                    scene,
                    crate::platform::rel(0x8081_B7A8u32),
                    0xFFFF_FFFF
                );
            } else if selected == slot1 as i32 {
                label_id = abi_call3!(
                    DA_WM_MAP_GET_INDEX,
                    scene,
                    crate::platform::rel(0x8081_B7B0u32),
                    0xFFFF_FFFF
                );
            } else if selected == slot2 as i32 {
                label_id = abi_call3!(
                    DA_WM_MAP_GET_INDEX,
                    scene,
                    crate::platform::rel(0x8081_B7B8u32),
                    0xFFFF_FFFF
                );
            } else if selected == slot3 as i32 {
                label_id = abi_call3!(
                    DA_WM_MAP_GET_INDEX,
                    scene,
                    crate::platform::rel(0x8081_B7C0u32),
                    0xFFFF_FFFF
                );
            }
            abi_call4!(
                crate::platform::rel(0x8079_5FE0),
                actor as u32,
                buffer_ptr,
                label_id,
                selected as u32
            );
        } else {
            WmPlayerUnk29c::at(player.unk_29c() as usize)
                .set_unk_190(platform::read_u32(crate::platform::rel(0x807D_0160)));
        }
    }
    platform::write_u8(0x8042_A248, 0);
}

/// Draws one player label into the panel's text block.
///
/// Resolves both name ids through `0x800F56B0`, lays them out with
/// `0x800F5C10`/`0x800F5A90`, and appends the two 5-byte strings to the block's
/// `+0xC` storage. If the layout overflows (`+0x14 > 10000`) the pair is retried
/// swapped once, and the block is released when it still overflows.
///
/// # Original
/// - Ghidra: `FUN_80795fe0` at `0x80795FE0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795fe0_FUN_80795fe0.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The `bl` is the outlined
///   register save: it takes no arguments and returns nothing, so the earlier
///   `call_u64` split was fake. The real arguments are the incoming registers
///   `r3` = owner (saved to `r28`) and `r4` = record (saved to `r29`).
/// - Corrected: the `call_u64(0x802DCD68)` split had the two words reversed.
///   In the image the text block is `r29 = r4` (`mr r3,r29` feeds
///   `0x800F59E0`/`0x800F5C10` and the `+0x14` overflow test) and the actor is
///   `r28 = r3` (`lwz r3,668(r28)` = `+0x29C`). The old code used `r3` as the
///   block and `r4` as the actor. **The two arguments were swapped.**
/// - Corrected: the epilogue `r3` values `0`/`1` are the function's return
///   value, not a stub argument.
///
/// # Arguments
/// * `owner` - the actor whose `+0x29C` panel is updated, incoming `r3`.
/// * `record` - text control block (filled by [`build_route_for_point_pair_80796180`]), incoming `r4`.
/// * `source` - first name id, incoming `r5`.
/// * `target` - second name id, incoming `r6`.
///
/// # Returns
/// `1` when both strings were appended, `0` when the layout overflowed twice and
/// the block was released.
///
/// # Side effects
/// Appends two 5-byte strings, advances the block's `+0x10` counter and may
/// release and rebuild the block.
///
/// # Safety
/// `record` must be the control block built by `0x800F59E0` and the scene
/// manager live.
///
/// # Confidence
/// medium - the overflow threshold, both layout calls and the retry are
/// literal; `owner`/`record` are the incoming `r3`/`r4`.
pub unsafe fn build_route_between_points_80795fe0(owner: u32, record: u32, source: u32, target: u32) -> u32 {
    let block = record as usize;
    let actor = owner as usize;
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let group = scene + index * 0x16518 + 0x3394;

    let mut current = abi_call2!(D_CSV_DATA_GET_POINT_NAME, group, source);
    let mut other = abi_call2!(D_CSV_DATA_GET_POINT_NAME, group, target);
    let mut reversed = 0u32;
    abi_call2!(D_CSV_DATA_INIT_ROUTE_STRUCT, block as u32, 0xA0);
    abi_call6!(
        0x800F_5C10,
        group as u32,
        current,
        other,
        block as u32,
        0xA0,
        1
    );
    if Rec80795fe0Block::at(block).unk_14() > 10000 {
        reversed = 1;
        abi_call6!(
            0x800F_5C10,
            group as u32,
            other,
            current,
            block as u32,
            0xA0,
            1
        );
        core::mem::swap(&mut current, &mut other);
        if Rec80795fe0Block::at(block).unk_14() > 10000 {
            abi_call1!(D_CSV_DATA_DESTROY_ROUTE_STRUCT, block as u32);
            return 0;
        }
    }
    abi_call6!(
        D_CSV_DATA_APPEND_CHILD_FROM_SUB_ROUTE,
        group as u32,
        current,
        other,
        block as u32,
        0xA0,
        1
    );
    let first_index = Rec80795fe0Block::at(block).unk_10();
    Rec80795fe0Block::at(block).set_unk_10(first_index + 1);
    abi_call3!(
        0x802E_19F8,
        Rec80795fe0Block::at(block).unk_c() + (first_index as u32) * 5,
        current,
        5
    );
    abi_call2!(D_CSV_DATA_ADJUST_CHILD_INFO, group as u32, block as u32);
    let second_index = Rec80795fe0Block::at(block).unk_10();
    Rec80795fe0Block::at(block).set_unk_10(second_index + 1);
    abi_call3!(
        0x802E_19F8,
        Rec80795fe0Block::at(block).unk_c() + (second_index as u32) * 5,
        other,
        5
    );
    abi_call3!(
        crate::platform::rel(0x80C5_6A90),
        Rec80795fe0Actor::at(actor).unk_29c(),
        block as u32,
        reversed
    );
    abi_call1!(D_CSV_DATA_DESTROY_ROUTE_STRUCT, block as u32);
    1
}

/// Fills a text control block with two name ids and pads it to `0xA0` entries.
///
/// # Original
/// - Ghidra: `FUN_80796180` at `0x80796180` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80796180_FUN_80796180.c`
///
/// # Arguments
/// * `_owner` - first argument; unused by the body.
/// * `record` - text control block with the storage pointer at `+0xC` and the
///   entry counter at `+0x10`.
/// * `first` - first name id.
/// * `second` - second name id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x10` twice, copies two 5-byte strings, then writes the fill
/// string `0x8081B7C8` into the remaining `0xA0` slots.
///
/// # Safety
/// `record` must be initialised and its `+0xC` pointer valid for `0x500` bytes.
///
/// # Confidence
/// high - all call arguments, offsets and the 160-iteration fill are literal.
pub unsafe fn build_route_for_point_pair_80796180(_owner: u32, record: u32, first: u32, second: u32) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let group = scene + index * 0x16518 + 0x3394;
    let block = record as usize;

    abi_call2!(D_CSV_DATA_INIT_ROUTE_STRUCT, record, 0xA0);
    abi_call6!(0x800F_5C10, group as u32, first, second, record, 0xA0, 1);
    abi_call6!(D_CSV_DATA_APPEND_CHILD_FROM_SUB_ROUTE, group as u32, first, second, record, 0xA0, 1);
    let first_index = Rec80796180Block::at(block).unk_10();
    Rec80796180Block::at(block).set_unk_10(first_index + 1);
    abi_call3!(
        0x802E_19F8,
        Rec80796180Block::at(block).unk_c() + (first_index as u32) * 5,
        first,
        5
    );
    abi_call2!(D_CSV_DATA_ADJUST_CHILD_INFO, group as u32, record);
    let second_index = Rec80796180Block::at(block).unk_10();
    Rec80796180Block::at(block).set_unk_10(second_index + 1);
    abi_call3!(
        0x802E_19F8,
        Rec80796180Block::at(block).unk_c() + (second_index as u32) * 5,
        second,
        5
    );
    let mut entry = Rec80796180Block::at(block).unk_c() as usize;
    for _ in 0..0xA0 {
        abi_call2!(0x802E_1AB4, entry, crate::platform::rel(0x8081_B7C8u32));
        entry += 5;
    }
}

/// Spawns the actor's `0x282` effect and starts the glow state.
///
/// # Original
/// - Ghidra: `FUN_80798510` at `0x80798510` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798510_FUN_80798510.c`
///
/// # Arguments
/// * `this` - live course actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the spawned actor at `+0x2A0`, selects state `4`, builds the effect
/// record `0x800F6110` from the spawn position with `+0x1A4` height offset, sets
/// `+0x2B8` and finally writes state `7` to `+0x228`.
///
/// # Safety
/// `this` must be live, `+0x230` a valid spawn id and the actor factory
/// initialised.
///
/// # Confidence
/// medium - the kind, offsets and states are literal; the five-argument effect
/// call `0x800F6110` is passed as printed.
pub unsafe fn start_jump_to_map_object_80798510(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let spawned = abi_call2!(0x800F_9BE0, 0x282, player.unk_230()) as usize;
    let spawned_obj = Ret800F9BE0::at(spawned);
    player.set_unk_2a0(spawned as u32);
    let mut effect_position = crate::platform::GuestLocal::new( [
        spawned_obj.unk_ac(),
        spawned_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x807D_01A4)),
        spawned_obj.unk_b4(),
    ]);
    abi_call3!(crate::platform::rel(0x8079_9960), this, 4, 0xFFFF_FFFF);
    call_f64x2_u32x4(
        D_WM_DEMO_ACTOR_INIT_JUMP_PARAM,
        platform::read_f32(0x8031_D3B0) as f64,
        platform::read_f32(crate::platform::rel(0x807D_0188)) as f64,
        this as u32,
        body.pos().addr,
        effect_position.as_mut_ptr() as u32,
        platform::read_u16(0x8031_D3BA) as i16 as i32 as u32,
    );
    player.set_unk_2b8(1);
    abi_call1!(0x800F_DC80, this);
    player.set_unk_228((7) as i32);
}

/// Spawns the `0x282` effect and switches to state `8`.
///
/// # Original
/// - Ghidra: `FUN_807986b0` at `0x807986B0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807986b0_FUN_807986b0.c`
///
/// # Arguments
/// * `this` - live course actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer `0x8031D454` to `+0x2B4`, the spawned actor to `+0x2A0`,
/// the spawn position (with the `+0x1A4` height offset minus `0x8042D0BC`) to
/// `+0x1FC..+0x204`, plays sound `7` and writes state `8` to `+0x228`.
///
/// # Safety
/// `this` and its `+0x1D0` player record must be live.
///
/// # Confidence
/// medium - every store and offset is literal; `0x8031D454` and `0x8042D0BC`
/// are named only by address.
pub unsafe fn record_map_object_position_and_enter_state_eight_807986b0(this: usize) {
    let player_view = DaWmPlayer::at(this);
    player_view.set_unk_2b4(platform::read_u16(0x8031_D454) as i16 as i32 as u32);
    let spawned = abi_call2!(0x800F_9BE0, 0x282, player_view.unk_22c()) as usize;
    let spawned_obj = Ret800F9BE0::at(spawned);
    player_view.set_unk_2a0(spawned as u32);
    let x = spawned_obj.unk_ac().to_bits();
    let mut y = spawned_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x807D_01A4));
    let z = spawned_obj.unk_b4().to_bits();
    let player = player_view.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(player);
    call_f64_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807D_0160)) as f64,
        platform::read_u32(0x8042_A27C),
        7,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32,
    );
    y -= platform::read_f32(0x8042_D0BC);
    player_view.set_unk_1fc(f32::from_bits(x));
    player_view.set_unk_204(f32::from_bits(z));
    player_view.set_unk_200(y);
    player_view.set_unk_228((8) as i32);
}

/// Spawns the `0x282` effect and enters the flashing state `9`.
///
/// Copies the actor position to every child of the `+0x184` chain, drops the
/// spawn position into `+0x1FC..+0x204`, scans the six course records with
/// `0x80772280`/`0x80772370` and keeps the first record id returned by
/// `0x80774FA0` in `+0x230`. It then sets the colour `0x807D016C`, state `9`,
/// and the flash ratio `(0x8031D3B4 - colour) / 0x807D01AC` in `+0x304`.
///
/// # Original
/// - Ghidra: `FUN_807987e0` at `0x807987E0` (376 bytes in `functions.tsv`; the
///   measured body is 380 bytes to the `blr` at `0x80798958`)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807987e0_FUN_807987e0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `sth`/`stb` from the first instructions on use the incoming `r3`
///   (`mr r27,r3`).
///
/// # Arguments
/// * `actor` - the actor this callback runs for, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the child positions, five actor fields, and runs the sound and the
/// two course queries.
///
/// # Safety
/// The actor, its child chain and the course manager `0x8042A18C` must be live.
///
/// # Confidence
/// medium - every store, bound and call is literal; the constants are named
/// only by address and the `selected` record id is inferred from the query
/// order.
pub unsafe fn enter_state_nine_at_map_object_807987e0(actor: usize) {
    let player_view = DaWmPlayer::at(actor);
    let body = DBaseActor::at(actor);
    player_view.set_unk_18c(1);
    player_view.set_unk_2b4(platform::read_u16(0x8031_D454) as i16 as i32 as u32);
    let spawned = abi_call2!(0x800F_9BE0, 0x282, player_view.unk_22c()) as usize;
    let spawned_obj = Ret800F9BE0::at(spawned);
    player_view.set_unk_2a0(spawned as u32);
    let x = spawned_obj.unk_ac().to_bits();
    let y = spawned_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x807D_01A4));
    let z = spawned_obj.unk_b4().to_bits();
    player_view.set_unk_1fc(f32::from_bits(x));
    player_view.set_unk_200(y);
    player_view.set_unk_204(f32::from_bits(z));

    let mut child = player_view.unk_184() as usize;
    while child != 0 {
        Rec807987e0Child::at(child).set_unk_ac(body.pos().x().to_bits());
        Rec807987e0Child::at(child).set_unk_b0(body.pos().y().to_bits());
        Rec807987e0Child::at(child).set_unk_b4(body.pos().z().to_bits());
        child = Rec807987e0Child::at(child).unk_184() as usize;
    }

    let player = player_view.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(player);
    call_f64_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807D_0160)) as f64,
        platform::read_u32(0x8042_A27C),
        7,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32,
    );

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let mut selected = 0xFFFF_FFFF;
    for slot in 0..6u32 {
        if crate::platform::in_frame(crate::platform::rel(0x8077_2280u32), || lookup_record_key_80772280(scene, player_view.unk_22c(), slot)) != 0
            && abi_call3!(
                crate::platform::rel(0x8077_2370),
                scene,
                player_view.unk_22c(),
                slot
            ) != 0
        {
            selected = abi_call3!(
                crate::platform::rel(0x8077_4FA0),
                scene,
                player_view.unk_22c(),
                slot
            );
        }
    }
    let colour = platform::read_u32(crate::platform::rel(0x807D_016C));
    player_view.set_unk_1a8(1);
    player_view.set_unk_230(selected);
    body.scale().set_x(f32::from_bits(colour));
    body.scale().set_y(f32::from_bits(colour));
    body.scale().set_z(f32::from_bits(colour));
    let filled = platform::read_f32(0x8031_D3B4) - platform::read_f32(crate::platform::rel(0x807D_016C));
    player_view.set_unk_228((9) as i32);
    player_view.set_unk_304(filled / platform::read_f32(crate::platform::rel(0x807D_01AC)));
}

/// Tests whether this layer of the course tree may start a chain event.
///
/// Returns `0` unless both course queries succeed, and `1` while the tree
/// record name does not start with `W` (or is a `W...S` world name). When a
/// plain `W` record is found and the player is idle, it plays message
/// `0x800FD130` and latches the player's `+0x544`/`+0x546`/`+0x55C` fields.
///
/// # Original
/// - Ghidra: `FUN_80798b10` at `0x80798B10` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798b10_FUN_80798b10.c`
///
/// # Arguments
/// * `this` - live course actor.
/// * `key` - record key passed to the queries.
///
/// # Returns
/// `1` when the layer may start, `0` when it may not.
///
/// # Safety
/// `this`, the course manager and the player object must be live.
///
/// # Confidence
/// medium - the guards, the `W`/`S` character tests and the stores are literal;
/// the meaning of the name prefix is inferred from the comparison.
pub unsafe fn check_path_slot_open_80798b10(this: usize, key: u32) -> u32 {
    let player_view = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let id = player_view.unk_22c();
    let mut result;
    if crate::platform::in_frame(crate::platform::rel(0x8077_2280u32), || lookup_record_key_80772280(scene, id, key)) == 0
        || abi_call3!(crate::platform::rel(0x8077_2370), scene, id, key) == 0
    {
        result = 0;
    } else if abi_call2!(crate::platform::rel(0x8079_A690), this, id) == 0 {
        result = 1;
    } else {
        let record = abi_call3!(crate::platform::rel(0x8077_4FA0), scene, id, key);
        let index = (world_scene.unk_338c() as u32) as usize;
        let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, scene + index * 0x16518 + 0x3394, record) as usize;
        let name_obj = RetDCsvDataGetPointName::at(name);
        if platform::read_u8(name) == b'W' as u8 && name_obj.unk_2() != b'S' as u8 {
            let player = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let select_mng = DCourseSelectManager::at(player);
            if select_mng.unk_546() == 0
                && CourseSelectManagerUnk534::at(select_mng.unk_534() as usize).unk_255() == 0
            {
                let message = abi_call1!(D_WM_LIB_GET_SPECIAL_WORLD_MESSAGE_ID, player_view.unk_22c());
                select_mng.set_unk_544(1);
                select_mng.set_unk_546(1);
                select_mng.set_unk_55c(message);
            }
            return 0;
        }
        result = 1;
    }
    result
}

/// Rebuilds the actor's tree link and plays the panel refresh.
///
/// # Original
/// - Ghidra: `FUN_80798c30` at `0x80798C30` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798c30_FUN_80798c30.c`
///
/// # Arguments
/// * `this` - live course actor.
/// * `flag` - forwarded to `0x8079A870`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8079BE80`, stores the `0x800F3330` result in `+0x23C`, calls
/// `0x8079A870` and `0x807C3A70`.
///
/// # Safety
/// `this` and the course manager must be live.
///
/// # Confidence
/// medium - the offsets and calls are literal; `0x8079BE80` is printed without
/// arguments, but the original passes `this` and `flag` through (r3, r4).
pub unsafe fn rebuild_tree_link_and_refresh_80798c30(this: usize, flag: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    platform::call2(crate::platform::rel(0x8079_BE80), this as u32, flag);
    let index = (world_scene.unk_338c() as u32) as usize;
    let value = abi_call3!(
        D_WM_CONNECT_GET_DIR,
        scene + index * 0x3F08 + 0x5C7F4,
        player.unk_22c(),
        player.unk_230()
    );
    player.set_unk_23c((value) as i32);
    abi_call2!(crate::platform::rel(0x8079_A870), this, flag);
    abi_call1!(crate::platform::rel(0x807C_3A70), platform::read_u32(crate::platform::rel(0x8083_4470)));
}

/// Builds one rotation word from the table at `0x807D01B0`.
///
/// # Original
/// - Ghidra: `FUN_80798d10` at `0x80798D10` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798d10_FUN_80798d10.c`
///
/// # Arguments
/// * `this` - object receiving the rotation triple.
/// * `index` - index into the `0x807D01B0` halfword table.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x1D8`/`+0x1DC` zeros and the `+0x1DA` halfword.
///
/// # Safety
/// `this` must point to the rotation triple.
///
/// # Confidence
/// high - three literal stores and one table read.
pub unsafe fn build_rotation_word_from_table_80798d10(this: usize, index: u32) {
    let player = DaWmPlayer::at(this);
    player.set_unk_1d8(0);
    player.set_unk_1da(platform::read_u16(crate::platform::rel(TBL_807D01B0) + index as usize * 2));
    player.set_unk_1dc(0);
}

/// Selects the rotation word for one slot or one chain probe.
///
/// For slots `0` and `1` the record kind returned by `0x80775030` remaps
/// `0x15` to index `4` and `0x16` to index `5` before [`build_rotation_word_from_table_80798d10`] writes
/// the rotation. Other slots build a probe with `0x80100200` and `0x8079BB60`
/// and keep only the halfword from `0x80160E80`.
///
/// # Original
/// - Ghidra: `FUN_80798d40` at `0x80798D40` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798d40_FUN_80798d40.c`
///
/// # Arguments
/// * `this` - live course actor.
/// * `slot` - player/slot index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1D8..+0x1DC` or `+0x1DA` and runs three helper calls.
///
/// # Safety
/// `this` and the course manager must be live.
///
/// # Confidence
/// medium - the remap values and both branches are literal; the roles of the
/// probe helpers are inferred from the three-vector copy shape.
pub unsafe fn select_rotation_word_for_slot_80798d40(this: usize, slot: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let mut index = slot;
    if slot < 2 {
        let kind = abi_call3!(crate::platform::rel(0x8077_5030), scene, player.unk_22c(), slot);
        if kind == 0x15 {
            index = 4;
        } else if kind == 0x16 {
            index = 5;
        }
    }
    if slot < 2 {
        build_rotation_word_from_table_80798d10(this, index);
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            0x8010_0200,
            position.as_mut_ptr() as u32,
            scene,
            player.unk_22c()
        );
        let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call3!(
            crate::platform::rel(0x8079_BB60),
            probe.as_mut_ptr() as u32,
            this,
            player.unk_230()
        );
        let value = abi_call2!(
            C_LIB_TARGET_ANGLE_Y,
            position.as_mut_ptr() as u32,
            probe.as_mut_ptr() as u32
        ) as u16;
        player.set_unk_1da(value);
    }
}

/// Advances the actor to state `0xD` when its target check succeeds.
///
/// # Original
/// - Ghidra: `FUN_8079e4e0` at `0x8079E4E0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079e4e0_FUN_8079e4e0.c`
///
/// # Arguments
/// * `this` - live course actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects state `0xD`, spawns the effect through `0x8079EE70` with the actor
/// position and player bytes, then calls virtual `+0x68`.
///
/// # Safety
/// `this` and its `+0x1D0` player record must be live.
///
/// # Confidence
/// medium - the state and the four effect arguments are literal; `0x800F6AB0`
/// is printed without its argument here and is re-supplied from the sibling
/// call at `0x8079F040`.
pub unsafe fn advance_to_state_d_on_target_8079e4e0(this: usize) {
    let player_view = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    // observed: Ghidra prints `func_0x800f6ab0()` without the actor.
    if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 0xD, 0xFFFF_FFFF);
        let player = player_view.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(player);
        abi_call4!(
            crate::platform::rel(0x8079_EE70),
            player_view.unk_22c(),
            body.pos().addr,
            member_1d0.unk_151() as u32,
            member_1d0.unk_152() as u32
        );
        actor_method0(this, 0x68);
    }
}

/// Selects the state and scale triple for one of three layout modes.
///
/// # Original
/// - Ghidra: `FUN_8079ec40` at `0x8079EC40` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ec40_FUN_8079ec40.c`
///
/// # Arguments
/// * `this` - live actor object.
/// * `mode` - `0`, `1` or `2`; other values do nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects state `0xC`, `0` or `0xD` and writes a three-float scale triple
/// through `0x800F6410`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three branches, their states and the three constants are literal.
pub unsafe fn set_animation_and_facing_by_mode_8079ec40(this: usize, mode: i32) {
    if mode == 0 {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 0xC, 0xFFFF_FFFF);
        let scale = crate::platform::GuestLocal::new( [
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_00C4)),
        ]);
        abi_call2!(0x800F_6410, this, scale.as_ptr() as u32);
    } else if mode == 1 {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 0, 0xFFFF_FFFF);
        let scale = crate::platform::GuestLocal::new( [
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_0204)),
        ]);
        abi_call2!(0x800F_6410, this, scale.as_ptr() as u32);
    } else if mode == 2 {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 0xD, 0xFFFF_FFFF);
        let scale = crate::platform::GuestLocal::new( [
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_f32(crate::platform::rel(0x807D_0204)),
        ]);
        abi_call2!(0x800F_6410, this, scale.as_ptr() as u32);
    }
}

/// Plays one effect for the actor and for every armed child.
///
/// # Original
/// - Ghidra: `FUN_8079edd0` at `0x8079EDD0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079edd0_FUN_8079edd0.c`
///
/// # Arguments
/// * `this` - live actor object.
/// * `effect` - effect id forwarded to `0x80104FD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80104FD0` once per armed child and once for the actor itself, with
/// the two player bytes from the `+0x1CC` interface.
///
/// # Safety
/// `this`, its child chain and each child's `+0x1CC` holder must be valid.
///
/// # Confidence
/// high - the chain walk, the `+0x124` guard and all four call arguments are
/// literal.
pub unsafe fn play_voice_for_actor_and_children_8079edd0(this: usize, effect: u32) {
    let player = DaWmPlayer::at(this);
    let mut child = player.unk_184() as usize;
    while child != 0 {
        if Rec8079edd0Child::at(child).unk_124() != 0 {
            let holder = Rec8079edd0Child::at(child).unk_1cc() as usize;
            let interface = Rec8079edd0Holder::at(holder).unk_4() as usize;
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                platform::read_u32(0x8042_A27C),
                effect,
                Rec8079edd0Interface::at(interface).unk_151() as u32,
                Rec8079edd0Interface::at(interface).unk_152() as u32
            );
        }
        child = Rec8079edd0Child::at(child).unk_184() as usize;
    }
    let interface = player.unk_1d0() as usize;
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        effect,
        Rec8079edd0Interface::at(interface).unk_151() as u32,
        Rec8079edd0Interface::at(interface).unk_152() as u32
    );
}

/// Mirrors one layout pane flag into the panel state byte.
///
/// # Original
/// - Ghidra: `FUN_8079f260` at `0x8079F260` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f260_FUN_8079f260.c`
///
/// # Arguments
/// * `this` - live panel actor.
/// * `flag` - forwarded to `0x800FDD40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads bit 4 of the layout word `+0x78` into `+0x308`, hides layout pane
/// `0x10`, and calls `0x800FDD40`.
///
/// # Safety
/// `this` and its `+0x29C` layout must be valid.
///
/// # Confidence
/// high - the shift, mask, pane id and both calls are literal.
pub unsafe fn da_wm_player_vt_0x78(this: usize, flag: u32) {
    let player = DaWmPlayer::at(this);
    let layout = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(layout);
    player.set_unk_308(((member_29c.unk_78() >> 4) & 1) as u8);
    abi_call3!(crate::platform::rel(0x80C5_6270), layout, 0x10, 0);
    abi_call2!(0x800F_DD40, this, flag);
}

/// Restores the pane visibility saved by [`da_wm_player_vt_0x78`].
///
/// # Original
/// - Ghidra: `FUN_8079f2c0` at `0x8079F2C0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f2c0_FUN_8079f2c0.c`
///
/// # Arguments
/// * `this` - live panel actor.
///
/// # Returns
/// The value returned by `0x800FDD60`.
///
/// # Side effects
/// When the value is nonzero, writes the saved `+0x308` byte to layout pane
/// `0x10` through `0x80C56270`.
///
/// # Safety
/// `this` and its `+0x29C` layout must be valid.
///
/// # Confidence
/// medium - the guard and the pane write are literal; `0x800FDD60` is printed
/// without an argument and is re-supplied from the sibling `0x800FDD40`.
pub unsafe fn da_wm_player_proc_demo_lose(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    // observed: Ghidra prints `func_0x800fdd60()` with no argument.
    let result = abi_call1!(0x800F_DD60, this);
    if result != 0 {
        abi_call3!(
            crate::platform::rel(0x80C5_6270),
            player.unk_29c(),
            0x10,
            player.unk_308() as u32
        );
    }
    result
}

/// Tests whether the actor may still collide at the given position.
///
/// # Original
/// - Ghidra: `FUN_8079f320` at `0x8079F320` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f320_FUN_8079f320.c`
///
/// # Arguments
/// * `this` - live actor object.
/// * `position` - pointer to the three-float position record.
///
/// # Returns
/// The `0x800FDB30` result, forced to `0` in modes `5` and `6`; mode `6` only
/// cancels when the position's `+4` float is below the actor's `+0xB0`.
///
/// # Safety
/// `this` and `position` must be valid.
///
/// # Confidence
/// high - the two mode guards and the float comparison are literal.
pub unsafe fn check_collision_allowed_at_position_8079f320(this: usize, position: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let mut result = abi_call3!(
        0x800F_DB30,
        this,
        position,
        (player.unk_23c() as u32)
    );
    if player.unk_250() == 5 {
        result = 0;
    } else if player.unk_250() == 6
        && RecCheckCollisionAtPositionPosition::at(position).unk_4() < body.pos().y()
    {
        result = 0;
    }
    result
}

// ---------------------------------------------------------------------------
// Course-tree queries (0x807995A0..0x8079A870)
// ---------------------------------------------------------------------------

/// Publishes the record id at `+0x22C` through the node probe `0x80775100`.
///
/// # Original
/// - Ghidra: `FUN_807995a0` at `0x807995A0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807995a0_FUN_807995a0.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// The word returned by `0x80775100`.
///
/// # Side effects
/// Calls `0x80775100` with the scene and the id. The callee's C body reads only
/// its first argument, so the id in the second register is ignored.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - the two-argument call is literal, but the callee drops `arg2`.
pub unsafe fn query_record_probe_807995a0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    abi_call2!(
        crate::platform::rel(0x8077_5100),
        platform::read_u32(0x8042_A18C),
        player.unk_22c()
    )
}

/// Returns the `0x80775100` probe for `+0x234`, or `0x2A` when it is unset.
///
/// # Original
/// - Ghidra: `FUN_807995c0` at `0x807995C0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807995c0_FUN_807995c0.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// The probe result, or `0x2A` when `+0x234` is negative.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the signed guard and both results are literal.
pub unsafe fn get_probe_or_default_807995c0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    if player.unk_234() >= 0 {
        abi_call2!(
            crate::platform::rel(0x8077_5100),
            platform::read_u32(0x8042_A18C),
            (player.unk_234() as u32)
        )
    } else {
        0x2A
    }
}

/// Walks up to `0x14` two-hop links until it leaves the `0x2A` area band.
///
/// Starts from the record at `+0x230` and checks the `0x800F3330` relation to
/// the `+0x22C` record. While the current node has more than `0x29` on the
/// `0x80775100` scale and a live `0x80775150` link, it counts the six child
/// slots through `0x80772370`; a node with exactly two children moves to the
/// child that is not the previous node. The walk stops when the next node
/// leaves the band or loses its link, and the surviving id is returned.
///
/// # Original
/// - Ghidra: `FUN_807995e0` at `0x807995E0` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807995e0_FUN_807995e0.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `lwz r29,560(r3)` / `lwz r28,556(r3)` read the incoming node.
/// - Corrected: the epilogue `r3` is the function's return value, not a stub
///   argument; it is now the tail expression.
///
/// # Arguments
/// * `this` - the incoming node pointer, `r3`.
///
/// # Returns
/// The selected id, or `-1` when the relation or the band check fails.
///
/// # Side effects
/// Runs the six-slot scans `0x80772370`/`0x80774FA0`.
///
/// # Safety
/// The scene `0x8042A18C` and the inline arrays selected by `+0x338C` must be
/// live.
///
/// # Confidence
/// medium - every bound, call and store is literal; the two-hop rule and the
/// `0x2A` band are inferred from the guards.
pub unsafe fn walk_course_links_807995e0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let start = player.unk_22c() as i32;
    let mut current = player.unk_230() as i32;
    let index = (world_scene.unk_338c() as u32) as usize;
    let mut spare = 6u32;
    let mut previous = start;
    let mut budget = 0x14i32;
    let mut found = false;
    let mut next;
    if abi_call3!(
        D_WM_CONNECT_GET_DIR,
        scene + index * 0x3F08 + 0x5C7F4,
        start as u32,
        current as u32
    ) == 6
    {
        current = -1;
    } else if abi_call2!(crate::platform::rel(0x8077_5100), scene, current as u32) > 0x29
        && abi_call2!(crate::platform::rel(0x8077_5150), scene, current as u32) != 0
    {
        loop {
            let mut count = 0u32;
            next = current;
            for slot in 0..6u32 {
                if abi_call3!(crate::platform::rel(0x8077_2370), scene, current as u32, slot) != 0 {
                    count += 1;
                    let child = abi_call3!(crate::platform::rel(0x8077_4FA0), scene, current as u32, slot) as i32;
                    if child != previous {
                        spare = slot;
                    }
                }
            }
            if count != 2 {
                break;
            }
            next = abi_call3!(crate::platform::rel(0x8077_4FA0), scene, current as u32, spare) as i32;
            let value = abi_call2!(crate::platform::rel(0x8077_5100), scene, next as u32);
            if value < 0x2A || abi_call2!(crate::platform::rel(0x8077_5150), scene, next as u32) == 0 {
                found = true;
                break;
            }
            budget -= 1;
            previous = current;
            current = next;
            if budget <= 0 {
                break;
            }
        }
        current = if found { next } else { -1 };
    }
    current as u32
}

/// Classifies the `+0x22C` record against the current course tree.
///
/// # Original
/// - Ghidra: `FUN_80799750` at `0x80799750` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799750_FUN_80799750.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// The `0x800F9970` verdict, forced to `1` when the record is absent and every
/// flag probe fails, or to `0` when it is `1` and the `Fk`/`Ka` probe hits.
///
/// # Side effects
/// Runs the name lookup and the four record probes.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - the guard tree is literal; the roles of `0x800F9970` and the
/// `0x800F57A0` flag word are inferred from the branch results.
pub unsafe fn classify_course_record_80799750(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let id = player.unk_22c();
    let index = (world_scene.unk_338c() as u32) as usize;
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, scene + index * 0x16518 + 0x3394, id);
    let mut result = abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, name);
    if result == 0 {
        if abi_call3!(0x800F_57A0, scene + index * 0x16518 + 0x3394, id, 2) == 0
            && crate::platform::in_frame(crate::platform::rel(0x8079_A5D0u32), || check_child_slot_count_8079a5d0(this, id)) == 0
            && crate::platform::in_frame(crate::platform::rel(0x8079_9860u32), || check_node_name_prefix_80799860(this, id)) == 0
            && crate::platform::in_frame(crate::platform::rel(0x8079_A4B0u32), || test_record_low_flag_bits_8079a4b0(this, id)) == 0
        {
            result = 1;
        }
    } else if result == 1 && crate::platform::in_frame(crate::platform::rel(0x8079_9860u32), || check_node_name_prefix_80799860(this, id)) != 0 {
        result = 0;
    }
    result
}

/// Tests whether the current node's name starts with `Fk` or `Ka`.
///
/// # Original
/// - Ghidra: `FUN_80799860` at `0x80799860` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799860_FUN_80799860.c`
///
/// # Arguments
/// * `this` - course-tree node record; only `+0x22C` is read.
///
/// # Returns
/// `1` when the `0x400` probe succeeds or the name matches one of the two
/// prefixes, `0` otherwise.
///
/// # Side effects
/// None beyond the two queries.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - both guards and the four character tests are literal; the name
/// pointer comes from the one-argument form of `0x800F56B0`, so its source node
/// is taken as the current one.
pub unsafe fn check_node_name_prefix_80799860(this: usize, id: u32) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, id) as usize;
    let name_obj = RetDCsvDataGetPointName::at(name);
    if abi_call3!(0x800F_57C0, base, player.unk_22c(), 0x400) != 0 {
        return 1;
    }
    let first = platform::read_u8(name);
    let second = name_obj.unk_1();
    if first == b'F' && second == b'k' {
        1
    } else if first == b'K' && second == b'a' {
        1
    } else {
        0
    }
}

/// Restarts the `+0x1D0` model animation and resets every child node.
///
/// # Original
/// - Ghidra: `FUN_807999d0` at `0x807999D0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807999d0_FUN_807999d0.c`
///
/// # Arguments
/// * `this` - live course-tree node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x1D0` model's virtual slot `+0x5C` with the first record of the
/// `0x8031D634` table (selector plus two floats), then runs `0x8077E5E0` on
/// every actor of the `+0x184` chain.
///
/// # Safety
/// The `+0x1D0` object, its vtable and the child chain must be live.
///
/// # Confidence
/// medium - the slot, the table base and the chain walk are literal; the
/// record layout is inferred from `set_player_animation_80799960`, which indexes the same table
/// with stride `0xC`.
pub unsafe fn restart_model_animation_807999d0(this: usize) {
    let player = DaWmPlayer::at(this);
    let model = player.unk_1d0() as usize;
    let vtable = ptr_at(model);
    let function = ptr_at(vtable + 0x5C);
    call_f32x3_u32x2(
        function,
        platform::read_f32(0x8031_D638),
        platform::read_f32(0x8031_D63C),
        platform::read_f32(crate::platform::rel(0x807D_0160)),
        model as u32,
        platform::read_u32(0x8031_D634),
    );
    let mut child = player.unk_184() as usize;
    while child != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8077_E5E0u32), || reapply_sub_player_animation_8077e5e0(child));
        child = Rec807999d0Child::at(child).unk_184() as usize;
    }
}

/// Returns the next sibling id that shares the copied slot key.
///
/// # Original
/// - Ghidra: `FUN_80799a50` at `0x80799A50` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799a50_FUN_80799a50.c`
///
/// # Arguments
/// * `_this` - unused by the body; present in the C signature.
/// * `record` - id that the found node's `+0x4C` must differ from.
/// * `dropped` - second argument forwarded to `0x80772300`; its body ignores it.
/// * `key` - lookup key forwarded to `0x80772300`.
///
/// # Returns
/// The first `+0x4C` id that differs from `record`, or `-1`.
///
/// # Side effects
/// None; the queries only read the course tree.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - every comparison and the six-slot scan are literal; the `+0x4C`
/// field is identified only by its use as the node id.
pub unsafe fn find_next_sibling_id_80799a50(_this: usize, record: i32, dropped: u32, key: u32) -> i32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    // observed: 0x80772300 is declared `void` but the callers read the record
    // pointer left in r3 by its last query (0x800F3270).
    let first = abi_call3!(crate::platform::rel(0x8077_2300), scene, dropped, key) as usize;
    if first == 0 || RecFindNextSiblingIdFirst::at(first).unk_4c() == record {
        for slot in 0..6u32 {
            let node = abi_call3!(crate::platform::rel(0x8077_2300), scene, dropped, slot) as usize;
            if node != 0 && RecFindNextSiblingIdNode::at(node).unk_4c() != record {
                return RecFindNextSiblingIdNode::at(node).unk_4c();
            }
        }
        -1
    } else {
        RecFindNextSiblingIdFirst::at(first).unk_4c()
    }
}

/// Returns `1` when the `+0x230` record is absent and its gate byte is clear.
///
/// # Original
/// - Ghidra: `FUN_80799c90` at `0x80799C90` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799c90_FUN_80799c90.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// `0` when the `0x800` query fails or the spawned `0x278` actor's `+0x214`
/// byte is set, `1` otherwise.
///
/// # Side effects
/// Spawns actor `0x278` through `0x800F9BE0`.
///
/// # Safety
/// The scene `0x8042A18C` and the actor factory must be live.
///
/// # Confidence
/// medium - both guards, the spawn and the byte test are literal; the gate role
/// of `+0x214` is inferred from the inverted result.
pub unsafe fn check_gate_clear_for_record_80799c90(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    let id = player.unk_230();
    if abi_call3!(0x800F_57A0, base, id, 0x800) == 0 {
        return 0;
    }
    let spawned = abi_call2!(0x800F_9BE0, 0x278, id) as usize;
    let spawned_obj = Ret800F9BE0::at(spawned);
    if spawned_obj.unk_214() != 0 {
        0
    } else {
        1
    }
}

/// Tests the `0x4000` flag of the `+0x22C` record.
///
/// # Original
/// - Ghidra: `FUN_80799d10` at `0x80799D10` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799d10_FUN_80799d10.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// `1` when the `0x4000` query is non-zero, `0` otherwise.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the query, the constant and the `(-x | x) >> 31` idiom are literal.
pub unsafe fn test_record_flag_4000_80799d10(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let value = abi_call3!(
        0x800F_57A0,
        scene + index * 0x16518 + 0x3394,
        player.unk_22c(),
        0x4000
    );
    (0u32.wrapping_sub(value) | value) >> 31
}

/// Tests the `0x400` flag of the `+0x22C` record.
///
/// # Original
/// - Ghidra: `FUN_80799eb0` at `0x80799EB0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799eb0_FUN_80799eb0.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// `1` when the `0x400` query is non-zero, `0` otherwise.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the query, the constant and the `(-x | x) >> 31` idiom are literal.
pub unsafe fn test_record_flag_400_80799eb0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let value = abi_call3!(
        0x800F_57A0,
        scene + index * 0x16518 + 0x3394,
        player.unk_22c(),
        0x400
    );
    (0u32.wrapping_sub(value) | value) >> 31
}

/// Records the current node in the course cursor and rebuilds the map.
///
/// # Original
/// - Ghidra: `FUN_80799f10` at `0x80799F10` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799f10_FUN_80799f10.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the `0x3388` scene word matches `0x8081B738` and `0x802E1BD0` matches
/// the four bytes at `0x8081B73C`, the map is left alone. Otherwise the name is
/// classified (`F` + lowercase except `k`, or `W`), the `+0x48` course cursor is
/// set to `+0x22C`, and `0x8079A040` rebuilds the map.
///
/// # Safety
/// The scene, the course object `0x80429F7C` and the byte tables must be live.
///
/// # Confidence
/// medium - every test and store is literal; the `F`/`W` classes are inferred
/// from the character comparisons.
pub unsafe fn da_wm_player_update_course_node(this: usize) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(course);
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    let id = player.unk_22c();
    let mut handled = false;
    if platform::read_i32(crate::platform::rel(0x8081_B738)) == (world_scene.unk_3388() as i32) {
        let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, id);
        if abi_call3!(0x802E_1BD0, name, platform::read_u32(crate::platform::rel(0x8081_B73C)), 4) == 0 {
            handled = true;
        }
    }
    if !handled {
        let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, id) as usize;
        let first = platform::read_u8(name);
        let second = RecDaWmPlayerUpdateCourseNodeName::at(name).unk_1();
        if first == b'F' {
            // observed: `(byte)(second + 0x9F) > 2` is the unsigned test
            // `second >= 0x64`; `second != 'k'` excludes the `Fk` class.
            if second.wrapping_add(0x9F) > 2 && second != b'k' {
                info.set_unk_48(id);
            }
        } else if first == b'W' {
            info.set_unk_48(id);
        }
        abi_call1!(crate::platform::rel(0x8079_A040), this);
    }
}

/// Copies the three position words at `+0x29C[+0xC]` to the caller.
///
/// # Original
/// - Ghidra: `FUN_8079a310` at `0x8079A310` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a310_FUN_8079a310.c`
///
/// # Arguments
/// * `dst` - writable three-word vector.
/// * `this` - course-tree node record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `dst[0..3]`; the paired body at `0x8079A330` is byte-identical.
///
/// # Safety
/// `this + 0x29C` must hold a live record and `dst` must be writable.
///
/// # Confidence
/// high - the pointer load and the three word copies are literal.
pub unsafe fn copy_node_position_words_8079a310(dst: usize, this: usize) {
    let node = Rec8079a310This::at(this).unk_29c() as usize;
    platform::write_u32(dst, Rec8079a310Node::at(node).unk_c());
    RecCopyNodePositionWordsDst::at(dst).set_unk_4(Rec8079a310Node::at(node).unk_10());
    RecCopyNodePositionWordsDst::at(dst).set_unk_8(Rec8079a310Node::at(node).unk_14());
}

/// Copies the same three position words as [`copy_node_position_words_8079a310`].
///
/// # Original
/// - Ghidra: `FUN_8079a330` at `0x8079A330` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a330_FUN_8079a330.c`
///
/// # Arguments
/// * `dst` - writable three-word vector.
/// * `this` - course-tree node record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `dst[0..3]`; the exports of this body and `0x8079A310` differ only in
/// their address, which suggests two landing pads of the same routine.
///
/// # Safety
/// `this + 0x29C` must hold a live record and `dst` must be writable.
///
/// # Confidence
/// high - the instruction sequence matches `0x8079A310` word for word.
pub unsafe fn copy_node_position_words_twin_8079a330(dst: usize, this: usize) {
    let node = Rec8079a330This::at(this).unk_29c() as usize;
    platform::write_u32(dst, Rec8079a330Node::at(node).unk_c());
    RecCopyNodePositionWordsTwinDst::at(dst).set_unk_4(Rec8079a330Node::at(node).unk_10());
    RecCopyNodePositionWordsTwinDst::at(dst).set_unk_8(Rec8079a330Node::at(node).unk_14());
}

/// Compares the `+0x22C` record name against the `0x801002F0` name.
///
/// # Original
/// - Ghidra: `FUN_8079a350` at `0x8079A350` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a350_FUN_8079a350.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// `1` when the two names compare equal, `0` when the probe name is null.
///
/// # Side effects
/// None; both callees are read-only lookups.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - the null guard, the two lookups and the equality result are
/// literal; the `0x801002F0` name source is inferred from its use as a string.
pub unsafe fn compare_node_name_to_start_point_8079a350(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let probe = abi_call1!(DA_WM_MAP_GET_START_POINT_NAME, scene) as usize;
    if probe == 0 {
        return 0;
    }
    let index = (world_scene.unk_338c() as u32) as usize;
    let name = abi_call2!(
        D_CSV_DATA_GET_POINT_NAME,
        scene + index * 0x16518 + 0x3394,
        player.unk_22c()
    );
    if abi_call2!(0x802E_1AB4, probe as u32, name) == 0 {
        1
    } else {
        0
    }
}

/// Classifies the node's position into one of the six direction ids.
///
/// Compares the node's own `+0xAC..+0xB4` triple with the target triple at
/// `+0xB8..+0xC0`. An exact match, or the two moving states `5`/`6` at
/// `+0x250`, keeps the current direction at `+0x240`; otherwise the first
/// differing axis selects ids `4`/`5` (x), `2`/`3` (z) or `0`/`1` (y).
///
/// # Original
/// - Ghidra: `FUN_8079a3e0` at `0x8079A3E0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a3e0_FUN_8079a3e0.c`
///
/// # Arguments
/// * `this` - course-tree node record.
///
/// # Returns
/// Direction id `0..5`, or the stored `+0x240` when no axis differs.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0xAC..+0xC0` and `+0x240`/`+0x250` must be readable.
///
/// # Confidence
/// medium - every comparison and constant is literal; the six ids are named
/// only by their numeric value.
pub unsafe fn da_wm_player_get_movement_direction(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let same = body.pos().x() == body.prev_pos().x()
        && body.pos().y() == body.prev_pos().y()
        && body.pos().z() == body.prev_pos().z();
    if same || (player.unk_250() as u32).wrapping_sub(5) < 2 {
        return player.unk_240();
    }
    if body.pos().x() < body.prev_pos().x() {
        return 4;
    }
    if body.prev_pos().x() < body.pos().x() {
        return 5;
    }
    if body.prev_pos().z() < body.pos().z() {
        return 2;
    }
    if body.pos().z() < body.prev_pos().z() {
        return 3;
    }
    if body.prev_pos().y() < body.pos().y() {
        return 0;
    }
    if body.pos().y() < body.prev_pos().y() {
        return 1;
    }
    player.unk_240()
}

/// Tests the five low flag bits `4`/`8`/`0x10`/`0x20`/`0x40` of a record.
///
/// # Original
/// - Ghidra: `FUN_8079a4b0` at `0x8079A4B0` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a4b0_FUN_8079a4b0.c`
///
/// # Arguments
/// * `_this` - unused by the body; present in the C signature.
/// * `id` - record id passed to the five queries.
///
/// # Returns
/// `1` when any of the five queries is non-zero, `0` when all are zero.
///
/// # Side effects
/// None; the queries only read the course tree.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the five constants and the short-circuit chain are literal.
pub unsafe fn test_record_low_flag_bits_8079a4b0(_this: usize, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    for flag in [4u32, 8, 0x10, 0x20, 0x40] {
        if abi_call3!(0x800F_57A0, base, id, flag) != 0 {
            return 1;
        }
    }
    0
}

/// Counts the six occupied child slots of a `0x40000` record.
///
/// # Original
/// - Ghidra: `FUN_8079a5d0` at `0x8079A5D0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a5d0_FUN_8079a5d0.c`
///
/// # Arguments
/// * `_this` - unused by the body; present in the C signature.
/// * `id` - record id passed to the queries.
///
/// # Returns
/// `1` when exactly one or more than two slots are occupied, `0` otherwise
/// (including when the `0x40000` gate fails).
///
/// # Side effects
/// None; the six queries only read the course tree.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the gate, the six-slot count and the `1`/`>2` test are literal.
pub unsafe fn check_child_slot_count_8079a5d0(_this: usize, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    if abi_call3!(0x800F_57A0, base, id, 0x40000) == 0 {
        return 0;
    }
    let mut count = 0u32;
    for slot in 0..6u32 {
        if abi_call3!(crate::platform::rel(0x8077_2370), scene, id, slot) != 0 {
            count += 1;
        }
    }
    if count == 1 || count > 2 {
        1
    } else {
        0
    }
}

/// Returns `1` when the record name's fourth byte selects the digit code.
///
/// # Original
/// - Ghidra: `FUN_8079a690` at `0x8079A690` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a690_FUN_8079a690.c`
///
/// # Arguments
/// * `_this` - unused by the body; present in the C signature.
/// * `id` - record id passed to the queries.
///
/// # Returns
/// `1` when `0x800FC470(name[3] - '1')` is zero, `0` when either gate fails.
///
/// # Side effects
/// None; both callees are read-only.
///
/// # Safety
/// The scene `0x8042A18C` must be live and the name pointer valid.
///
/// # Confidence
/// medium - the gates and the character arithmetic are literal; the roles of
/// `0x800FC370` and `0x800FC470` are unknown beyond their result use.
pub unsafe fn da_wm_player_is_route_closed_by_gate(_this: usize, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    // observed: the export prints no arguments for 0x800FC370.
    if call0_ret(0x800F_C370) == 0 {
        return 0;
    }
    let index = (world_scene.unk_338c() as u32) as usize;
    let base = scene + index * 0x16518 + 0x3394;
    if abi_call3!(0x800F_57A0, base, id, 0x100000) == 0 {
        return 0;
    }
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, id) as usize;
    let name_obj = RetDCsvDataGetPointName::at(name);
    let code = name_obj.unk_3() as i8 as i32 - 0x31;
    if abi_call1!(D_WM_LIB_IS_SPECIAL_WORLD_COURSE_OPEN, code as u32) == 0 {
        1
    } else {
        0
    }
}

/// Tests the `0x200000` flag once the `0x801015E0` event has run.
///
/// # Original
/// - Ghidra: `FUN_8079a750` at `0x8079A750` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a750_FUN_8079a750.c`
///
/// # Arguments
/// * `_this` - unused by the body; present in the C signature.
/// * `id` - record id passed to the query.
///
/// # Returns
/// `1` when the event is not `-1` and the `0x200000` query is non-zero.
///
/// # Side effects
/// None.
///
/// # Safety
/// The scheduler `0x8042A1AC` and the scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the `-1` guard, the query and the sign idiom are literal.
pub unsafe fn test_record_flag_200000_8079a750(_this: usize, id: u32) -> u32 {
    if abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, platform::read_u32(0x8042_A1AC)) == 0xFFFF_FFFF {
        return 0;
    }
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let value = abi_call3!(
        0x800F_57A0,
        scene + index * 0x16518 + 0x3394,
        id,
        0x200000
    );
    (0u32.wrapping_sub(value) | value) >> 31
}

/// Combines the link probe with the three per-record tests.
///
/// # Original
/// - Ghidra: `FUN_8079a7d0` at `0x8079A7D0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a7d0_FUN_8079a7d0.c`
///
/// # Arguments
/// * `this` - course-tree node record.
/// * `id` - record id passed to the three tests.
///
/// # Returns
/// `1` when `0x80775150` has no link or any of the three tests reports a hit.
///
/// # Side effects
/// None; all four callees are read-only.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// medium - the chain is literal; `0x80775150` takes `(scene, id)` and the
/// record id is forwarded to it.
pub unsafe fn combine_route_block_tests_8079a7d0(this: usize, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    if abi_call2!(crate::platform::rel(0x8077_5150), scene, id) == 0
        || crate::platform::in_frame(crate::platform::rel(0x8079_A5D0u32), || check_child_slot_count_8079a5d0(this, id)) != 0
        || crate::platform::in_frame(crate::platform::rel(0x8079_A690u32), || da_wm_player_is_route_closed_by_gate(this, id)) != 0
        || crate::platform::in_frame(crate::platform::rel(0x8079_A750u32), || test_record_flag_200000_8079a750(this, id)) != 0
    {
        1
    } else {
        0
    }
}

/// Rebuilds the map from three constants, two flag passes and the node walk.
///
/// # Original
/// - Ghidra: `FUN_8079a870` at `0x8079A870` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a870_FUN_8079a870.c`
///
/// # Arguments
/// * `this` - course-tree node record.
/// * `id` - record id forwarded to every pass.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs `0x8079A930` for each of the three words at `0x807D01C8..0x807D01D0`,
/// then `0x8079AC60` for `0x20000000` and `0x40000000`, stores the
/// [`walk_course_links_807995e0`] result at `+0x234` and finishes with `0x8079AE00`.
///
/// # Safety
/// The scene and the three callbacks must be live.
///
/// # Confidence
/// medium - the constant table, the two masks and the order are literal; the
/// semantics of the three `0x8079A930` words are unknown.
pub unsafe fn refresh_player_node_flags_8079a870(this: usize, id: u32) {
    let player = DaWmPlayer::at(this);
    for constant in [crate::platform::rel(0x807D_01C8usize), crate::platform::rel(0x807D_01CC), crate::platform::rel(0x807D_01D0)] {
        abi_call3!(
            crate::platform::rel(0x8079_A930),
            this,
            id,
            platform::read_u32(constant)
        );
    }
    abi_call3!(crate::platform::rel(0x8079_AC60), this, id, 0x2000_0000);
    abi_call3!(crate::platform::rel(0x8079_AC60), this, id, 0x4000_0000);
    player.set_unk_234((crate::platform::in_frame(crate::platform::rel(0x8079_95E0u32), || walk_course_links_807995e0(this))) as i32);
    abi_call2!(crate::platform::rel(0x8079_AE00), this, id);
}

/// Maps the object's `+0x288` word to an effect/state id.
///
/// # Original
/// - Ghidra: `FUN_807972e0` at `0x807972E0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807972e0_FUN_807972e0.c`
///
/// # Arguments
/// * `this` - object with the discriminator at `+0x288`.
///
/// # Returns
/// `3`, `2`, `4` or `5` for selectors `0..3`, otherwise `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this..this+0x28C` must be readable.
///
/// # Confidence
/// high - both guards and the return value are literal.
pub unsafe fn map_state_word_to_effect_id_807972e0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    match player.unk_288() as u32 {
        0 => 3,
        1 => 2,
        2 => 4,
        3 => 5,
        _ => 6,
    }
}

/// Refreshes the object and copies three state halfwords into its output slots.
///
/// # Original
/// - Ghidra: `FUN_80798cc0` at `0x80798CC0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798cc0_FUN_80798cc0.c`
///
/// # Arguments
/// * `this` - object: sources `+0x1D8..+0x1DC`, destinations `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call to `0x80798D10` and three halfword stores.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// medium - the copy is literal; the role of `0x80798D10` is not described by
/// this REL.
pub unsafe fn refresh_and_copy_angle_halfwords_80798cc0(this: usize, index: u32) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    // observed: `r4` (the index into the `0x807D01B0` angle table) passes
    // straight through to 0x80798D10.
    abi_call2!(crate::platform::rel(0x8079_8D10), this, index);
    // observed: `lha` + `sth` pairs; the sign extension is discarded again by
    // the halfword store, so the copy is 16-bit clean.
    body.angle().set_x((player.unk_1d8()) as i16);
    body.angle().set_y((player.unk_1da()) as i16);
    body.angle().set_z((player.unk_1dc()) as i16);
}

/// Maps the four flag bits at `+0x258` to an id in `2..=6`.
///
/// # Original
/// - Ghidra: `FUN_8079af60` at `0x8079AF60` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079af60_FUN_8079af60.c`
///
/// # Arguments
/// * `this` - object with the flag byte at `+0x258`.
///
/// # Returns
/// `3` for bit 0, `2` for bit 1, `4` for bit 2, `5` for bit 3, else `6`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this..this+0x259` must be readable.
///
/// # Confidence
/// high - the four `rlwinm` bit tests and the six returns are literal.
pub unsafe fn map_flags_to_state_id_8079af60(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let flags = player.unk_258();
    if flags & 1 != 0 {
        return 3;
    }
    if flags & 2 != 0 {
        return 2;
    }
    if flags & 4 != 0 {
        return 4;
    }
    if flags & 8 == 0 {
        return 6;
    }
    5
}

/// Tests whether any of the four flag bits at `+0x258` is set.
///
/// # Original
/// - Ghidra: `FUN_8079b0c0` at `0x8079B0C0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b0c0_FUN_8079b0c0.c`
///
/// # Arguments
/// * `this` - object with the flag byte at `+0x258`.
///
/// # Returns
/// `1` when any of bits 0, 1, 2 or 3 is set, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this..this+0x259` must be readable.
///
/// # Confidence
/// high - the three `bne` guards and the two `bnelr` returns are literal.
pub unsafe fn test_any_state_flag_8079b0c0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let flags = player.unk_258();
    let low_pair = flags & 1 != 0 || flags & 2 != 0;
    let any_of_three = low_pair || flags & 4 != 0;
    if any_of_three {
        return 1;
    }
    if flags & 8 != 0 {
        return 1;
    }
    0
}

/// Returns whether two activity probes both accept the object.
///
/// # Original
/// - Ghidra: `FUN_8079b120` at `0x8079B120` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b120_FUN_8079b120.c`
///
/// # Arguments
/// * `this` - object forwarded to both probes.
///
/// # Returns
/// `1` when the two masks share a set bit, else `0`.
///
/// # Side effects
/// Two calls.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// medium - the `and`/`neg`/`srwi` sequence is literal; the two callees'
/// contracts are not described by this REL.
pub unsafe fn da_wm_player_undef_809087_a0(this: usize) -> u32 {
    let first = abi_call1!(crate::platform::rel(0x8079_B160), this);
    // unknown: 0x800F9080 returns a mask; `r3` still carries `first` here.
    let mask = abi_call1!(0x800F_9080, first);
    // observed: `(-(a & b) | (a & b)) >> 31` is a non-zero test.
    ((first & mask) != 0) as u32
}

/// Reports whether the `+0x2B8` activity byte is still set.
///
/// If the byte is set and `0x80100900` reports the entry as inactive, the byte
/// is cleared first; the return then reports the final value.
///
/// # Original
/// - Ghidra: `FUN_8079b160` at `0x8079B160` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b160_FUN_8079b160.c`
///
/// # Arguments
/// * `this` - object with the activity byte at `+0x2B8`.
///
/// # Returns
/// `1` when the byte is non-zero after the check, else `0`.
///
/// # Side effects
/// May clear `+0x2B8`; one call.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// medium - the clear and the `cntlzw`-based test are literal; the callee
/// contract is inferred.
pub unsafe fn check_activity_byte_clear_8079b160(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    if player.unk_2b8() != 0 {
        // unknown: 0x80100900 queries whether the entry is still active.
        if abi_call1!(DA_WM_PLAYER_CHECK_WALK_PLAYERS, this) == 0 {
            player.set_unk_2b8(0);
        }
    }
    let flags = player.unk_2b8();
    // observed: `cntlzw(flags) >> 5` is 1 when the byte is zero.
    (flags == 0) as u32
}

/// Tests whether the manager state word at `+0x370` equals `3`.
///
/// # Original
/// - Ghidra: `FUN_8079b240` at `0x8079B240` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b240_FUN_8079b240.c`
///
/// # Arguments
/// None; the manager pointer is read from `0x80429F7C`.
///
/// # Returns
/// `1` when the state word is `3`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80429F7C` singleton must be initialised.
///
/// # Confidence
/// high - `cntlzw(x - 3) >> 5` is exactly this equality test.
pub unsafe fn is_manager_state_3_8079b240() -> u32 {
    // unknown: 0x80429F7C is a manager singleton; `+0x370` is its state word.
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    (Rec8079b240Manager::at(manager).unk_370() == 3) as u32
}

/// Tests whether the manager state word at `+0x370` equals `2`.
///
/// # Original
/// - Ghidra: `FUN_8079b700` at `0x8079B700` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b700_FUN_8079b700.c`
///
/// # Arguments
/// None; the manager pointer is read from `0x80429F7C`.
///
/// # Returns
/// `1` when the state word is `2`, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `0x80429F7C` singleton must be initialised.
///
/// # Confidence
/// high - `cntlzw(x - 2) >> 5` is exactly this equality test.
pub unsafe fn is_manager_state_2_8079b700() -> u32 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    (Rec8079b700Manager::at(manager).unk_370() == 2) as u32
}

/// Scans five effect ids for one that matches the key and passes the filter.
///
/// # Original
/// - Ghidra: `FUN_8079bac0` at `0x8079BAC0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079bac0_FUN_8079bac0.c`
///
/// # Arguments
/// * `_unused` - the incoming `r3` is never read by the body.
/// * `key` - lookup key forwarded to `0x800F9C50`.
///
/// # Returns
/// The first matching entry, or `0` when none matches or the filter rejects it.
///
/// # Side effects
/// Up to six calls; no writes.
///
/// # Safety
/// The `0x8042A24D` world byte and the shipped table at `0x807D00B8` must be
/// readable.
///
/// # Confidence
/// medium - the five-entry scan and the filter are literal; both callees'
/// contracts and the table's meaning are inferred.
pub unsafe fn find_enemy_by_node_key_8079bac0(_unused: u32, key: usize) -> usize {
    // observed: the five halfword ids at 0x807D00B8 are {655, 658, 656, 657, 659}.
    let mut found = 0usize;
    for i in 0..5usize {
        let id = platform::read_u16(crate::platform::rel(TBL_807D00B8) + 2 * i) as u32;
        // unknown: 0x800F9C50(entry_id, key) looks up one table entry.
        found = abi_call2!(0x800F_9C50, id, key) as usize;
        if found != 0 {
            break;
        }
    }

    if found != 0 {
        let slot = Rec8079bac0Found::at(found).unk_4() & 0xF;
        // unknown: 0x800FC140(world_byte, slot) filters the entry.
        if abi_call2!(
            D_WM_LIB_GET_ENEMY_REVIVAL_COUNT,
            platform::read_u8(0x8042_A24D) as u32,
            slot
        ) != 0
        {
            found = 0;
        }
    }
    found
}

/// Applies one value to the object, taken from the caller or a fallback query.
///
/// In states `5` and `6` the value is the second float of the caller's record;
/// otherwise it comes from `0x800F6B50`. The value is then handed to
/// `0x800F6C40` with the object and the fourth argument.
///
/// # Original
/// - Ghidra: `FUN_8079b060` at `0x8079B060` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b060_FUN_8079b060.c`
///
/// # Arguments
/// * `this` - object: state word at `+0x250`.
/// * `_unused` - the incoming `r4` is never read by the body.
/// * `source` - record whose second float supplies the value in states 5/6.
/// * `arg` - fourth argument forwarded to `0x800F6C40`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One or two calls; the callee applies the float.
///
/// # Safety
/// `this` and `source` must be readable for the offsets used.
///
/// # Confidence
/// medium - the unsigned state test and both call sites are literal; the two
/// callees' contracts are not described by this REL.
pub unsafe fn apply_value_from_source_8079b060(this: usize, start_point: u32, source: usize, arg: u32) {
    let player = DaWmPlayer::at(this);
    let state = player.unk_250() as u32;
    // observed: `addi r0,state,-5` / `cmplwi r0,1` / `bgt` -> states 5 and 6.
    let value = if state.wrapping_sub(5) < 2 {
        RecApplyValueFromSourceSource::at(source).unk_4()
    } else {
        // unknown: 0x800F6B50 returns the fallback float for `this`.
        platform::guest_fn!(0x800F_6B50, fn(u32, u32, u32, u32) -> f32)(
            this as u32,
            start_point,
            source as u32,
            arg,
        )
    };
    // unknown: 0x800F6C40(value, this, arg) applies the value.
    call_f32_u32x2(D_WM_DEMO_ACTOR_CRR_POS_SIMPLE, value, this as u32, arg);
}

/// Emits the variant sound for this object when the mode allows it.
///
/// Returns immediately unless `0x800FC370` reports zero. Variant `2` reads the
/// table at `0x807D0218`, variant `1` the table at `0x807D0228`, both indexed
/// by the world byte `0x8042A24D`; anything else uses `0x2EB`, which is also the
/// sentinel that suppresses the spawn.
///
/// # Original
/// - Ghidra: `FUN_8079ed20` at `0x8079ED20` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ed20_FUN_8079ed20.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC` passed to the sound call.
/// * `variant` - selects the table (`1` or `2`) and is shifted into `r5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One gate call and, when a sound id was found, one five-argument sound call.
///
/// # Safety
/// `this` must be a live actor; the two shipped tables are read-only.
///
/// # Confidence
/// medium - the gate, both table reads and the sentinel are literal; the two
/// callees' contracts and the tables' meaning are inferred.
pub unsafe fn spawn_variant_actor_8079ed20(this: usize, variant: i32) {
    let body = DBaseActor::at(this);
    // unknown: 0x800FC370 gates the body; a non-zero result suppresses it.
    if abi_call1!(0x800F_C370, this) != 0 {
        return;
    }

    let world = platform::read_u8(0x8042_A24D) as usize; // observed: byte index
    let sound = match variant {
        2 => platform::read_u16(crate::platform::rel(TBL_807D0218) + 2 * world) as i16,
        1 => platform::read_u16(crate::platform::rel(TBL_807D0228) + 2 * world) as i16,
        _ => 0x2EB,
    };

    if sound != 0x2EB {
        // unknown: 0x800F2A00(sound, actor, variant << 16, actor+0xAC, 0).
        abi_call5!(
            0x800F_2A00,
            sound as i32,
            this,
            (variant as u32) << 16,
            body.pos().addr,
            0
        );
    }
}

/// Advances the course-select node actor by one frame.
///
/// The body classifies the record id `+0x22C` against the current course tree,
/// fires the two world-map effect records `0x36`/`0x37` when a newly unlocked
/// area is entered, and then runs the seven-arm state machine: "arrived"
/// (`0x8079F5F0`), "waiting for the scene" (`0x8079B660` plus `0x8075C010`),
/// the selection arm (`0x8079A7D0`), the plain retry (`0x8079A4B0`) and the
/// default advance.
///
/// # Original
/// - Ghidra: `FUN_80797d30` at `0x80797D30` (960 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80797d30_FUN_80797d30.c`
///
/// # Arguments
/// * `this` - node actor; record id `+0x22C`, selection `+0x23C`, node `+0x1D0`
///   (`+0x154` = kind), controller `+0x29C`, position `+0xAC..+0xC0`, spawn
///   point `+0x2C4..+0x2CC`, handle `+0x230`, angles `+0x102`/`+0x108`/`+0x1DA`.
///
/// # Returns
/// Nothing. The export's `void` and its `iVar2 = func_0x802dcd74()` preamble are
/// both artefacts of `__savegprlr_27`; the receiver is entry `r3`.
///
/// # Side effects
/// Writes the record id, the position, the previous position, the spawn handle
/// and the two published angles, and submits up to two world-map effect records.
///
/// # Safety
/// `this` must be live with a valid `+0x1D0` node and `+0x29C` controller; the
/// scene at `0x8042A18C` and the slot table at `0x80429F7C` must be mapped.
///
/// # Confidence
/// medium - every guard, field write and call argument is literal; 18 of the 34
/// callees are unclaimed `0x8079xxxx` siblings and stay address-only, and the
/// `0x8079F900`/`0x807984F0` tail of the failed-probe arm follows the raw words
/// rather than the wave-145 prose (see the coverage doc).
pub unsafe fn run_player_walk_frame_80797d30(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let zero = platform::read_f32(crate::platform::rel(0x807D_0160));

    // observed: 40-byte name record built on the stack; it is only passed on.
    let mut record = crate::platform::GuestLocal::new( [0u8; 40]);
    abi_call3!(
        crate::platform::rel(0x8079_BB60),
        record.as_mut_ptr() as u32,
        this,
        player.unk_22c()
    );

    // observed: the "newly unlocked area" test.
    let slot = platform::read_u8(0x8042_A24D) as usize;
    let table = platform::read_u32(0x8042_9F7C) as usize;
    let current = WmByteCell::at(table + DInfo::OFFSET_UNK_395 + slot).value() as u32;
    let probe = abi_call1!(crate::platform::rel(0x8079_95A0), this);
    if current == probe
        && WmByteCell::at(table + DInfo::OFFSET_UNK_3A9 + slot).value() == 0
        && call0_ret(0x800F_C9C0) != 0
    {
        let world = platform::read_u32(0x8042_A27C);
        abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world, 0x36u32, body.pos().addr, 2u32);
        abi_call4!(D_WM_SE_MANAGER_PLAY_SOUND, world, 0x37u32, body.pos().addr, 1u32);
    }

    // observed: arm A - the node reports "arrived".
    if abi_call1!(crate::platform::rel(0x8079_F5F0), this) != 0 {
        call_f32x2_u32x5(
            crate::platform::rel(0x8079_80F0),
            zero,
            zero,
            this as u32,
            record.as_ptr() as u32,
            1u32,
            1u32,
            0u32,
        );
        abi_call1!(crate::platform::rel(0x8079_84F0), this);
        return;
    }

    // observed: arm B - the node waits while the scene gate is open.
    if abi_call1!(crate::platform::rel(0x8079_B660), this) != 0 && call0_ret(crate::platform::rel(0x8075_C010)) != 0 {
        abi_call1!(crate::platform::rel(0x8079_8370), this);
        call_f32x2_u32x5(
            crate::platform::rel(0x8079_80F0),
            zero,
            zero,
            this as u32,
            record.as_ptr() as u32,
            1u32,
            1u32,
            0u32,
        );
        return;
    }

    // observed: arm C - the selection probe accepts the current record id.
    if abi_call2!(crate::platform::rel(0x8079_A7D0), this, player.unk_22c()) != 0 {
        let controller = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(controller);
        if member_29c.unk_70() & 0x40 != 0 {
            body.prev_pos().set_x(body.pos().x());
            body.prev_pos().set_y(body.pos().y());
            body.prev_pos().set_z(body.pos().z());
        }
        // unknown: 0x80C561E0 lives in `d_en_bossNP`, not in this REL; the
        // three registers are literal (controller, 0x40, 0).
        abi_call3!(crate::platform::rel(0x80C5_61E0), controller, 0x40u32, 0u32);

        if abi_call2!(crate::platform::rel(0x8079_A4B0), this, player.unk_22c()) == 0
            || abi_call3!(
                0x800F_57A0,
                scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394,
                player.unk_22c(),
                0x400u32
            ) != 0
        {
            // observed: the two nested retry/reset arms of the specification.
            if call0_ret(0x800F_9080) == 0
                || abi_call1!(crate::platform::rel(0x8079_B0C0), this) == 0
                || abi_call1!(crate::platform::rel(0x8079_B720), this) != 0
            {
                call_f32x2_u32x5(
                    crate::platform::rel(0x8079_80F0),
                    zero,
                    zero,
                    this as u32,
                    record.as_ptr() as u32,
                    1u32,
                    1u32,
                    0u32,
                );
                abi_call1!(crate::platform::rel(0x8079_6A10), this);
            } else {
                let index = abi_call1!(crate::platform::rel(0x8079_AF60), this) as i32;
                if player.unk_23c() == index
                    && abi_call2!(crate::platform::rel(0x8079_8B10), this, index as u32) != 0
                {
                    body.pos().set_x(f32::from_bits(player.unk_2c4()));
                    body.pos().set_y(f32::from_bits(player.unk_2c8()));
                    body.pos().set_z(f32::from_bits(player.unk_2cc()));
                    let handle = abi_call3!(
                        crate::platform::rel(0x8077_4FA0),
                        scene,
                        player.unk_22c(),
                        (player.unk_23c() as u32)
                    );
                    player.set_unk_230(handle);
                    abi_call2!(crate::platform::rel(0x8079_8C30), this, player.unk_23c() as u32);
                    abi_call3!(
                        crate::platform::rel(0x8079_9200),
                        this,
                        (player.unk_23c() as u32),
                        1u32
                    );
                    abi_call1!(crate::platform::rel(0x8079_7810), this);
                } else {
                    call_f32x2_u32x5(
                        crate::platform::rel(0x8079_80F0),
                        zero,
                        zero,
                        this as u32,
                        record.as_ptr() as u32,
                        1u32,
                        1u32,
                        0u32,
                    );
                    abi_call2!(crate::platform::rel(0x8079_6CF0), this, 0u32);
                    crate::platform::in_frame(crate::platform::rel(0x8079_7190u32), || da_wm_player_undef_80904810(this));
                }
            }
        } else {
            // observed: the 0x400 name probe failed - retry, clear the record id
            // and close the transition with 0x807984F0 (raw 0x80797F1C..F28).
            call_f32x2_u32x5(
                crate::platform::rel(0x8079_80F0),
                zero,
                zero,
                this as u32,
                record.as_ptr() as u32,
                1u32,
                1u32,
                0u32,
            );
            abi_call2!(crate::platform::rel(0x8079_F900), this, 0u32);
            abi_call1!(crate::platform::rel(0x8079_84F0), this);
        }
        abi_call1!(crate::platform::rel(0x8079_9F10), this);
        return;
    }

    // observed: arm D - the plain retry clears the record id to the BSS word.
    if abi_call2!(crate::platform::rel(0x8079_A4B0), this, player.unk_22c()) != 0 {
        abi_call2!(crate::platform::rel(0x8079_F900), this, 0u32);
        player.set_unk_22c(platform::read_u32(crate::platform::rel(0x8083_2EB0)));
        abi_call1!(crate::platform::rel(0x8079_8310), this);
        return;
    }

    // observed: default advance. The kind is read before 0x80799340 and read
    // again after 0x8079A870; the second load decides the 0x35 test.
    let selection = player.unk_23c();
    let kind = (WmPlayerUnk1d0::at(player.unk_1d0() as usize).unk_154() as i32);
    abi_call2!(crate::platform::rel(0x8079_9340), this, record.as_ptr() as u32);
    abi_call2!(crate::platform::rel(0x8079_A870), this, player.unk_23c() as u32);
    if kind == 0x35
        && selection == 1
        && (WmPlayerUnk1d0::at(player.unk_1d0() as usize).unk_154() as i32) == 2
    {
        abi_call1!(crate::platform::rel(0x8079_82A0), this);
    } else {
        let angle = player.unk_1da();
        body.move_angle().set_y((angle) as i16);
        body.angle().set_y((angle) as i16);
    }
}

/// Toggles one course-route node's flag mask and mirrors its position into the
/// two effect layers of the object at `+0x668`.
///
/// # Original
/// - Ghidra: `FUN_8079a930` at `0x8079A930` (816 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a930_FUN_8079a930.c`
///
/// # Arguments
/// * `this` - course-tree node; index `+0x22C`, latch `+0x294`, ability object
///   `+0x29C` (mask word `+0x70`, per-layer bytes `+0x27C`), effects `+0x668`.
/// * `course` - course selector, forwarded to `0x80799A50`/`0x80799B00`.
/// * `mask` - node flag mask tested against the route record and the ability
///   word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x294`, sets/clears the ability bit through `0x80C561E0` and updates
/// the effect layers through `0x80C56600`/`0x80C565A0`.
///
/// # Safety
/// `this` must be live through `+0x668`; `0x8042A18C` must hold the scene manager
/// and the route record for `[scene+0x338C]` must exist.
///
/// # Confidence
/// medium - the control flow, both mask tests and every argument register are
/// literal; the two effect-layer setters and the `+0x27C` byte are
/// role-inferred.
pub unsafe fn update_route_node_flag_8079a930(this: usize, course: u32, mask: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let ability = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(ability);
    let bit = abi_call2!(crate::platform::rel(0x80C5_6B20), ability, mask);
    let self_bit = (member_29c.unk_70() & bit) != 0;
    let node = player.unk_22c() as i32;
    let route = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;

    let node_on = abi_call3!(0x800F_57A0, route, node, mask) != 0;
    // Each map lookup writes a temporary which is copied to the effect argument.
    let position_at = |slot: u32| {
        let point = crate::platform::GuestLocal::at_frame_unwritten(slot + 12, [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            point.as_mut_ptr() as u32,
            scene,
            player.unk_22c()
        );
        crate::platform::GuestLocal::at_frame(slot, *point)
    };
    let mut enabled = false;
    if node_on || self_bit {
        let alternate =
            abi_call3!(crate::platform::rel(0x8079_9B00), this, node as u32, course) as i32;

        let position = position_at(if self_bit { 0x68 } else { 0x38 });
        if self_bit {
            // observed: the self-bit arm writes the second effect layer, then
            // re-reads the same world position for the first layer.
            let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
            abi_call3!(
                crate::platform::rel(0x80C5_6600),
                ability,
                layer,
                position.as_ptr() as u32
            );
            let again = position_at(0x50);
            let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
            abi_call3!(
                crate::platform::rel(0x80C5_65A0),
                ability,
                layer,
                again.as_ptr() as u32
            );
        } else {
            let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
            abi_call3!(
                crate::platform::rel(0x80C5_65A0),
                ability,
                layer,
                position.as_ptr() as u32
            );
        }

        let mut next =
            abi_call4!(crate::platform::rel(0x8079_9A50), this, node, node, course) as i32;
        if next >= 0 {
            let mut previous = node;
            let mut to_tail = false;
            loop {
                // observed: `0x800F56B0` returns the record's `+0x18` name
                // pointer in `r3`, which `0x800F9970` consumes.
                let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, route, next);
                let kind = abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, record);
                if kind != 1 {
                    break;
                }
                if next == alternate {
                    to_tail = true;
                    break;
                }
                let following = abi_call4!(
                    crate::platform::rel(0x8079_9A50),
                    this,
                    previous,
                    next,
                    course
                ) as i32;
                previous = next;
                next = following;
                if next < 0 {
                    to_tail = true;
                    break;
                }
            }

            if !to_tail && abi_call3!(0x800F_57A0, route, next, mask) != 0 {
                player.set_unk_294(1);
                abi_call3!(crate::platform::rel(0x80C5_61E0), ability, bit, 1u32);
                enabled = true;
            }
        }
    }

    if !enabled {
        // observed: 0x8079AB78 - clear the layer that still carries the byte,
        // then the self-bit arm, then the latch and the ability bit.
        let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
        if WmByteCell::at(ability + WmPlayerUnk29c::OFFSET_UNK_27C + layer as usize).value() != 0 {
            let position = position_at(0x20);
            let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
            abi_call3!(
                crate::platform::rel(0x80C5_6600),
                ability,
                layer,
                position.as_ptr() as u32
            );
        }
        if self_bit {
            let position = position_at(8);
            let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, mask);
            abi_call3!(
                crate::platform::rel(0x80C5_6600),
                ability,
                layer,
                position.as_ptr() as u32
            );
        }
        player.set_unk_294(0);
        abi_call3!(crate::platform::rel(0x80C5_61E0), ability, bit, 0u32);
    }
}

/// Constant predicate that always returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8079ef10` at `0x8079EF10` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ef10_FUN_8079ef10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body touches no memory.
///
/// # Confidence
/// high - `li r3,1; blr`.
pub unsafe fn return_1_8079ef10() -> u32 {
    1
}

/// Counts down a `+0x254` timer and re-seeds the pose when it reaches zero.
///
/// # Original
/// - Ghidra: `FUN_807982b0` at `0x807982B0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807982b0_FUN_807982b0.c`
///
/// # Arguments
/// * `this` - record; timer `+0x254`, animation source `+0x1DA`, pose copies
///   `+0x102`/`+0x108`, argument word `+0x23C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x254`; on zero calls `0x80798E20(this, [+0x23C])`, copies the
/// `+0x1DA` halfword into `+0x102`/`+0x108` and calls `0x80797810`.
///
/// # Safety
/// `this` must be writable through `+0x254`.
///
/// # Confidence
/// high - `addic. r0,r0,-1` / `stw` / `bne` is the whole guard.
pub unsafe fn count_down_pose_timer_807982b0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let remaining = player.unk_254().wrapping_sub(1);
    player.set_unk_254(remaining);
    if remaining == 0 {
        crate::platform::in_frame(crate::platform::rel(0x8079_8E20u32), || set_motion_by_direction_80798e20(this, (player.unk_23c() as u32) as i32));
        let pose = player.unk_1da();
        body.move_angle().set_y((pose) as i16);
        body.angle().set_y((pose) as i16);
        abi_call1!(crate::platform::rel(0x8079_7810), this);
    }
}

/// Resets the world-map object and releases every child on its `+0x184` chain.
///
/// # Original
/// - Ghidra: `FUN_8079bce0` at `0x8079BCE0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079bce0_FUN_8079bce0.c`
///
/// # Arguments
/// None; the root is the `main.dol` BSS pointer `0x8042A1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80799960(root, 0, -1)` and then `0x8077E570` on every live child
/// (`+0x124 != 0`).
///
/// # Safety
/// `0x8042A1A0` must hold a live object when this runs; each `+0x184` link must
/// be a valid node or zero.
///
/// # Confidence
/// high - the chain snapshot before the reset and the two guards are literal.
pub unsafe fn reset_all_player_animations_8079bce0() {
    let root = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(root);
    let mut node = wm_player.unk_184() as usize;
    abi_call3!(crate::platform::rel(0x8079_9960), root, 0u32, 0xFFFF_FFFFu32);
    while node != 0 {
        if Rec8079bce0Node::at(node).unk_124() != 0 {
            abi_call1!(crate::platform::rel(0x8077_E570), node);
        }
        node = Rec8079bce0Node::at(node).unk_184() as usize;
    }
}

/// Runs one optional step and then the node's `+0x64` follow-up.
///
/// # Original
/// - Ghidra: `FUN_8079c2c0` at `0x8079C2C0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079c2c0_FUN_8079c2c0.c`
///
/// # Arguments
/// * `this` - actor; vtable `+0x60`, slot `+0x64` consulted last.
/// * `arg` - forwarded as `r4` to `0x8079D3C0`.
/// * `flag` - when non-zero, `0x8079C330(this)` runs first.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8079C330` and `0x8079D3C0`.
///
/// # Safety
/// `this` must be a live actor with a vtable at `+0x60`.
///
/// # Confidence
/// high - `r3` still holds `this` at the `0x8079C330` call site, so the
/// receiver-less export signature is recoverable.
pub unsafe fn da_wm_player_vt_0x60(this: usize, arg: u32, flag: u32) {
    if flag != 0 {
        abi_call1!(crate::platform::rel(0x8079_C330), this);
    }
    if actor_method0(this, 0x64) == 0 {
        abi_call2!(crate::platform::rel(0x8079_D3C0), this, arg);
    }
}

/// Leaves the `+0x18C` flag state and either re-enters the follow-up body or
/// clears the `+0x228` word.
///
/// # Original
/// - Ghidra: `FUN_80796a10` at `0x80796A10` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80796a10_FUN_80796a10.c`
///
/// # Arguments
/// * `this` - actor; flag byte `+0x18C`, ability object `+0x29C`, mode `+0x290`,
///   bit field `+0x259`, word `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x18C = 0`; may write `+0x290 = 4`, call `0x80796DC0(this)`, call
/// `0x807C39D0([0x80834470])` and clear `+0x228`.
///
/// # Safety
/// `this` must be live; `0x8081A554` and `0x80834470` are read when the
/// `0x10` bit of `+0x259` is clear.
///
/// # Confidence
/// high - the `rlwinm. r0,r0,0,27,27` bit test and every store are literal.
pub unsafe fn leave_flag_state_80796a10(this: usize) {
    let player = DaWmPlayer::at(this);
    let ability = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(ability);
    player.set_unk_18c(0);
    if ability != 0 && member_29c.unk_74() == 0 {
        player.set_unk_290(4);
    }
    if (player.unk_259() & 0x10) != 0 {
        abi_call1!(crate::platform::rel(0x8079_6DC0), this);
    } else {
        if platform::read_u8(crate::platform::rel(0x8081_A554)) != 0 {
            abi_call1!(crate::platform::rel(0x807C_39D0), platform::read_u32(crate::platform::rel(0x8083_4470)));
        }
        player.set_unk_228((0) as i32);
    }
}

/// Reports whether the player slot byte has bit 0 or any live child reports a
/// set flag.
///
/// # Original
/// - Ghidra: `FUN_8079bdf0` at `0x8079BDF0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079bdf0_FUN_8079bdf0.c`
///
/// # Arguments
/// * `this` - object whose `+0x184` child chain is walked.
///
/// # Returns
/// `1` when `([0x80354E80 + [0x80354E60]*4] & 1) != 0` or any live child's
/// `0x80781C50` result is non-zero, otherwise `0`.
///
/// # Side effects
/// None; the chain is only read.
///
/// # Safety
/// Every `+0x184` link must be a valid node or zero; `0x80354E60` must be a
/// valid table index.
///
/// # Confidence
/// high - the `neg`/`or`/`rlwinm` idiom is an OR-accumulate of two non-zero
/// tests, and the loop bounds are literal.
pub unsafe fn check_any_child_flag_8079bdf0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let slot = platform::read_u32(0x8035_4E60) as usize;
    let mut any = GlobTbl80354e80::at(TBL_80354E80).unk_0(slot) & 1;
    let mut node = player.unk_184() as usize;
    while node != 0 {
        if Rec8079bdf0Node::at(node).unk_124() != 0 {
            let bit = abi_call1!(crate::platform::rel(0x8078_1C50), node);
            any = ((any | bit) != 0) as u32;
        }
        node = Rec8079bdf0Node::at(node).unk_184() as usize;
    }
    any
}

/// Posts the `0x2A` cue when the `0x278` actor exists.
///
/// # Original
/// - Ghidra: `FUN_80799c20` at `0x80799C20` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799c20_FUN_80799c20.c`
///
/// # Arguments
/// None; the `0x278` actor is looked up through `0x800F9BE0`.
///
/// # Returns
/// `0` when the lookup fails, `1` after the cue is posted.
///
/// # Side effects
/// Calls one of `0x807BA810`/`0x807BA830` (selected by bit 16 of the actor word
/// at `+0x04`) and posts cue `0x2A` through `0x801016B0`.
///
/// # Safety
/// `0x8042A1AC` must hold the cue manager when the lookup succeeds.
///
/// # Confidence
/// high - the `rlwinm. r0,r0,16,31,31` test, both branch targets and the five
/// cue arguments are literal.
pub unsafe fn post_cue_if_actor_exists_80799c20(param: u32) -> u32 {
    // observed: `li r3,0x278` with `r4` passed straight through to 0x800F9BE0.
    let object = abi_call2!(0x800F_9BE0, 0x278u32, param) as usize;
    let object_obj = Ret800F9BE0::at(object);
    if object == 0 {
        return 0;
    }
    if ((object_obj.unk_4() >> 16) & 1) == 0 {
        abi_call1!(crate::platform::rel(0x807B_A810), object);
    } else {
        abi_call1!(crate::platform::rel(0x807B_A830), object);
    }
    abi_call5!(
        0x8010_16B0,
        platform::read_u32(0x8042_A1AC),
        0x2Au32,
        0u32,
        0u32,
        0x80u32
    );
    1
}

/// Dispatches the world-map course-type message for the current zone.
///
/// Reads the world byte through `0x807714F0`, maps the current zone through
/// `0x80775100` and the course-type classifier `0x800F9840`, and posts one of
/// the engine messages `0x04`, `0x08`, `0x0C`, `0x1F`, `0x21`, `0x12`/`0x13`
/// (or nothing) from an 11-way jump table. Types `0`, `6` and the conditional
/// arms `4`/`9` never pass an effect argument; types `1`, `2`, `3` and `10`
/// resolve one through `0x800F9BA0` and reset the `+0x29C` cue handle.
///
/// # Original
/// - Ghidra: `FUN_80796dc0` at `0x80796DC0` (728 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80796dc0_FUN_80796dc0.c`
///
/// # Arguments
/// * `this` - world-map object; zone `+0x22C`, cue handle `+0x29C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts one engine message and may reset the `+0x29C` cue handle.
///
/// # Safety
/// `this` must be a live world-map object, `0x8042A18C` the world manager and
/// `0x8042A1AC` the message context.
///
/// # Confidence
/// high - all 11 table targets, every message id and both completion
/// predicates are literal. `observed:` the default arm's record stride is
/// `0x16518` (`lis r3,1` + `addi r0,r3,0x6518`), not the `0x6518` of the
/// wave-149 prose.
pub unsafe fn da_wm_player_undef_80904440(this: usize) {
    let player = DaWmPlayer::at(this);
    let manager = platform::read_u32(0x8042_A18C);
    let context = platform::read_u32(0x8042_A1AC);
    let world = call0_ret(crate::platform::rel(0x8077_14F0)) & 0xFF;
    let zone = abi_call2!(crate::platform::rel(0x8077_5100), manager, player.unk_22c());
    let course = abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, zone);
    call0_ret(crate::platform::rel(0x8076_B0A0));

    match course {
        0 | 6 => {
            abi_call5!(0x8010_16B0, context, 0x1Fu32, 0u32, 0u32, 0x80u32);
        }
        1 => {
            let effect = abi_call2!(D_WM_LIB_SEARCH_MAP_OBJ_FROM_COURSE_NO, world, zone);
            abi_call5!(0x8010_16B0, context, 0x0Cu32, this as u32, effect, 0x80u32);
            abi_call3!(
                crate::platform::rel(0x80C5_6270),
                player.unk_29c(),
                0x10u32,
                0u32
            );
        }
        2 => {
            let effect = abi_call2!(D_WM_LIB_SEARCH_MAP_OBJ_FROM_COURSE_NO, world, zone);
            abi_call5!(0x8010_16B0, context, 0x04u32, this as u32, effect, 0x80u32);
            abi_call3!(
                crate::platform::rel(0x80C5_6270),
                player.unk_29c(),
                0x10u32,
                0u32
            );
        }
        3 | 10 => {
            let effect = abi_call2!(D_WM_LIB_SEARCH_MAP_OBJ_FROM_COURSE_NO, world, zone);
            abi_call5!(0x8010_16B0, context, 0x08u32, this as u32, effect, 0x80u32);
            abi_call3!(
                crate::platform::rel(0x80C5_6270),
                player.unk_29c(),
                0x10u32,
                0u32
            );
        }
        4 => {
            let probe = abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, world, zone);
            if probe == 0 || call0_ret(0x800F_D2E0) != 0 {
                abi_call5!(0x8010_16B0, context, 0x1Fu32, 0u32, 0u32, 0x80u32);
            }
        }
        8 => {
            abi_call5!(0x8010_16B0, context, 0x21u32, 0u32, 0u32, 0x80u32);
            abi_call3!(
                crate::platform::rel(0x80C5_6270),
                player.unk_29c(),
                0x10u32,
                0u32
            );
        }
        9 => {
            if abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, world, zone) == 0
                && (call0_ret(0x800F_B350) & 0xFF) != 0
            {
                abi_call5!(0x8010_16B0, context, 0x1Fu32, 0u32, 0u32, 0x80u32);
            }
        }
        _ => {
            // Types 5, 7 and anything above 10 use the route-table probe.
            let index = RecDaWmPlayerUndef80904440Manager::at(manager as usize).unk_338c();
            let offset = index.wrapping_mul(0x1_6518);
            let record = abi_call3!(
                0x800F_57A0,
                manager.wrapping_add(offset).wrapping_add(0x3394),
                player.unk_22c(),
                0x400u32
            );
            if record != 0 {
                let hit = abi_call2!(crate::platform::rel(0x8079_A4B0), this, player.unk_22c()) != 0;
                let message = if hit { 0x13u32 } else { 0x12u32 };
                abi_call5!(0x8010_16B0, context, message, this as u32, 0u32, 0x80u32);
            }
        }
    }
}

/// Resolves the world-map pose index and re-attaches the animation node.
///
/// Asks `0x80775030` for the pose index, reads the 12-byte record from the
/// `main.dol` table `0x8031D634`, optionally overrides it by a two-anchor
/// height test (indices `0x8B`/`0x16`) or the `0x0E` remap, fires the effect
/// `0x800F6110` when the record is `5`, transitions the object through
/// `0x80799960` when the pose changed, and re-attaches `wrist_l1`/`wrist_r1`
/// (index `6`) or the generic animation node.
///
/// # Original
/// - Ghidra: `FUN_80798f10` at `0x80798F10` (744 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80798f10_FUN_80798f10.c`
///
/// # Arguments
/// * `this` - world-map object; zone ids `+0x22C`/`+0x230`, transition counter
///   `+0x24C`, animation handles `+0x1AC`/`+0x1B0`, sub-object `+0x1D0`.
/// * `slot` - selection id forwarded to `0x80775030`.
///
/// # Returns
/// The resolved pose index (the caller stores it at `+0x2E0`).
///
/// # Side effects
/// May write `+0x24C`, `+0x1AC` and `+0x1B0`, and calls the state setter and
/// two animation-node attaches.
///
/// # Safety
/// `this` must be a live world-map object and `0x8042A18C`/`0x8042A26C`/
/// `0x8042A27C` must hold their managers.
///
/// # Confidence
/// medium - the record table, both strings, every index test and every store
/// are literal; the three-float out-parameter shape of the unexported
/// `0x80100200` is `// inferred:` from the six-word stack block and its later
/// use as a point pair, as recorded in the wave-130 precedent.
pub unsafe fn resolve_pose_index_80798f10(this: usize, slot: u32) -> u32 {
    let player = DaWmPlayer::at(this);
    let manager = platform::read_u32(0x8042_A18C);
    let mut index = abi_call3!(crate::platform::rel(0x8077_5030), manager, player.unk_22c(), slot);
    let mut pose = platform::read_u32(TBL_8031D634 + index as usize * 12);
    let mode = platform::call1(0x8010_0F70, index as u32);

    if mode == 0 {
        if index == 0x0E {
            let mut key = 4u32;
            if RecResolvePoseIndexPtrAt0x80429F7C::at(ptr_at(0x8042_9F7C)).unk_380() != 0 {
                key = 2;
            }
            // observed 0x80798FEC/0x80799000: `r31` (the index) is rewritten to
            // the remap key, so later uses and the return see 2 or 4.
            index = key;
            pose = platform::read_u32(TBL_8031D634 + index as usize * 12);
        }
    } else {
        let mut a = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let mut b = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            a.as_mut_ptr(),
            manager,
            player.unk_22c()
        );
        abi_call3!(
            0x8010_0200,
            b.as_mut_ptr(),
            manager,
            player.unk_230()
        );
        if b[1] < a[1] {
            let sub = player.unk_1d0() as usize;
            let sub_obj = WmPlayerUnk1d0::at(sub);
            pose = if sub_obj.unk_152() == 5 {
                0x8B
            } else {
                0x16
            };
        }
    }

    if pose == 5 {
        let mut a = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let mut b = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            a.as_mut_ptr(),
            manager,
            player.unk_22c()
        );
        abi_call3!(
            0x8010_0200,
            b.as_mut_ptr(),
            manager,
            player.unk_230()
        );
        let sub = player.unk_1d0() as usize;
        let sub_obj2 = WmPlayerUnk1d0::at(sub);
        let left = sub_obj2.unk_151();
        let right = sub_obj2.unk_152();
        abi_call4!(
            D_WM_SE_MANAGER_PLAY_PLY_VOICE,
            platform::read_u32(0x8042_A27C),
            0u32,
            left as u32,
            right as u32
        );
        call_f32_u32x4(
            D_WM_SE_MANAGER_PLAY_PLY_SOUND,
            platform::read_f32(crate::platform::rel(0x807D_0160)),
            platform::read_u32(0x8042_A27C),
            1u32,
            left as u32,
            right as u32,
        );
        call_f32x2_u32x4(
            D_WM_DEMO_ACTOR_INIT_JUMP_PARAM,
            platform::read_f32(0x8031_D3B0),
            platform::read_f32(crate::platform::rel(0x807D_0188)),
            this as u32,
            a.as_mut_ptr() as u32,
            b.as_mut_ptr() as u32,
            (platform::read_u16(0x8031_D3BA) as i16) as i32 as u32,
        );
    }

    let sub = player.unk_1d0() as usize;
    let sub_obj3 = WmPlayerUnk1d0::at(sub);
    if pose != sub_obj3.unk_154() {
        player.set_unk_24c(0);
        abi_call3!(crate::platform::rel(0x8079_9960), this, index, pose);
    }
    abi_call1!(0x800F_DC80, this);

    if index == 6 {
        let sub = player.unk_1d0() as usize;
        let sub_obj4 = WmPlayerUnk1d0::at(sub);
        let first = vmethod0(sub, 0x28);
        player.set_unk_1ac((abi_call6!(
                0x8010_3410,
                platform::read_u32(0x8042_A26C),
                10u32,
                first,
                crate::platform::rel(STR_WRIST_L1), // "wrist_l1"
                this + 0x100,
                0u32
            )) as i32);
        let second = vmethod0(sub, 0x28);
        player.set_unk_1b0((abi_call6!(
                0x8010_3410,
                platform::read_u32(0x8042_A26C),
                10u32,
                second,
                crate::platform::rel(STR_WRIST_R1), // "wrist_r1"
                this + 0x100,
                0u32
            )) as i32);
    } else {
        let sub = player.unk_1d0() as usize;
        let sub_obj5 = WmPlayerUnk1d0::at(sub);
        let left = sub_obj5.unk_151();
        let node = vmethod0(sub, 0x28);
        let name = abi_call1!(0x8010_0A50, left as u32);
        let kind = abi_call1!(0x8010_0970, index);
        player.set_unk_1ac((abi_call6!(
                0x8010_3410,
                platform::read_u32(0x8042_A26C),
                kind,
                node,
                name,
                0u32,
                this + 0x2E4
            )) as i32);
    }

    index
}

/// Selects the world-map course id once, while none is set.
///
/// Runs only while `[0x80429F7C]+0x48 == -1`. Switches on the map node byte
/// `0x8042A24D`, builds a course code with `0x800F9370` (or uses the fixed
/// `"F101"` string for case 5), resolves it through `0x801002C0` and stores the
/// result at `+0x48`. Case 4 scans the four actors through `0x80793BC0` and
/// compares their `+0x70` virtual against the global actor id.
///
/// # Original
/// - Ghidra: `FUN_8079a040` at `0x8079A040` (716 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079a040_FUN_8079a040.c`
///
/// # Arguments
/// * `_this` - the world-map object; the binary never dereferences it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the selected course id to `[0x80429F7C]+0x48`.
///
/// # Safety
/// `0x80429F7C` and `0x8042A18C` must hold their managers; the 40-byte course
/// name buffer must be writable (it is a stack buffer in the binary).
///
/// # Confidence
/// high - all eight case targets, the three fixed strings and the generated
/// name ranges are read from the image. `observed:` the selector byte is
/// `0x8042A24D` (`lbz r0,-0x5DB3(r3)` with `lis r3,0x8043`), not the
/// `0x8043A24D` of the wave-149 prose.
pub unsafe fn select_course_id_once_8079a040(_this: usize) {
    let global = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(global);
    if (info.unk_48() as i32) != -1 {
        return;
    }

    let manager = platform::read_u32(0x8042_A18C);
    let mut buf = crate::platform::GuestLocal::new( [0u8; 40]);
    let mut result: i32 = -1;

    match platform::read_u8(0x8042_A24D) {
        0 => {
            abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 0u32, 3u32, buf.as_mut_ptr());
            result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
        }
        1 => {
            let first = abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, 1u32, 4u32);
            let second = abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, 1u32, 5u32);
            if second != 0 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 1u32, 5u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            } else if first != 0 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 1u32, 4u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            }
        }
        2 => {
            abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 2u32, 1u32, buf.as_mut_ptr());
            result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
        }
        3 => {
            abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 3u32, 0u32, buf.as_mut_ptr());
            result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
        }
        4 => {
            let mut found: i32 = -1;
            for slot in 0..4u32 {
                let actor = abi_call1!(crate::platform::rel(0x8079_3BC0), slot);
                if actor != 0
                    && actor_method0(actor as usize, 0x70)
                        == RecSelectCourseIdOncePtrAt0x8042A1A0::at(ptr_at(0x8042_A1A0)).unk_22c()
                {
                    found = slot as i32;
                    break;
                }
            }
            if found == 0 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 4u32, 0u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            } else if found == 1 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 4u32, 0x14u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            } else if found == 2 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 4u32, 4u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            }
        }
        5 => {
            let variant = platform::read_u32(crate::platform::rel(0x8083_273C));
            if variant.wrapping_sub(1) <= 2 {
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, crate::platform::rel(0x8081_B84Cu32)) as i32; // "F101"
            } else if variant == 0 {
                abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 5u32, 2u32, buf.as_mut_ptr());
                result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
            }
        }
        6 => {
            abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 6u32, 0x14u32, buf.as_mut_ptr());
            result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
        }
        7 => {
            abi_call3!(D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO, 7u32, 2u32, buf.as_mut_ptr());
            result = abi_call2!(DA_WM_MAP_GET_INDEX, manager, buf.as_mut_ptr()) as i32;
        }
        _ => {}
    }

    info.set_unk_48((result) as u32);
}

/// Moves the world-map actor onto the first adjacent course node whose state
/// differs from the current one.
///
/// Walks the six child slots twice - first through the crossing test
/// `0x80772370`, then through the plain key lookup `0x80772280` - and, for the
/// first slot whose resolved record id differs from `+0x23C`, installs the
/// record, swaps the id pair through `0x800F3330`, optionally snaps the position
/// when the two node directions are not within `0.05` of collinear, applies the
/// state through `0x80799200` and publishes the node id to the BSS word
/// `0x80832EB0`.
///
/// # Original
/// - Ghidra: `FUN_80799340` at `0x80799340` (604 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799340_FUN_80799340.c`
///
/// # Arguments
/// * `this` - the world-map node actor; node id `+0x22C`, record `+0x230`,
///   current state `+0x23C`, position `+0xAC..+0xB4`.
/// * `position` - the three-float snapshot installed when the angle gate fires.
///
/// # Returns
/// The **displaced** state id (the first `0x800F3330` result), or `6` when no
/// slot matched. All three callers discard it and reload `+0x23C` instead.
///
/// # Side effects
/// Writes `+0x230`, `+0x23C`, the position triple and the BSS word
/// `0x80832EB0`; calls `0x80799200` with the new state id.
///
/// # Safety
/// The scene manager cell `0x8042A18C` must be live, `this + 0x22C` must be a
/// valid node id for its `+0x338C` sub-array, and `position` must point to three
/// readable floats.
///
/// # Confidence
/// medium - the whole control flow, both constants and the BSS word are read;
/// `0x80774FA0`, `0x800F3330` and `0x80799200` stay address-only, and the two
/// `0x800F3330` argument orders really are reversed (record/id then id/record).
pub unsafe fn move_to_adjacent_node_80799340(this: usize, position: *const [f32; 3]) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let current = player.unk_23c() as u32;
    let container = || scene + world_scene.unk_338c() as usize * 0x3F08 + 0x5C7F4;

    for pass in 0..2 {
        for slot in 0..6u32 {
            // `r4` is dead on entry in both resolvers; the key is `r5`.
            let node = player.unk_22c();
            let hit = if pass == 0 {
                abi_call3!(crate::platform::rel(0x8077_2370), scene, node, slot)
            } else {
                abi_call3!(crate::platform::rel(0x8077_2280), scene, node, slot)
            };
            if hit == 0 {
                continue;
            }

            let record = abi_call3!(
                crate::platform::rel(0x8077_4FA0),
                scene,
                player.unk_22c(),
                slot
            );
            let id = abi_call3!(D_WM_CONNECT_GET_DIR, container(), record, player.unk_22c());
            if id == current {
                continue;
            }

            player.set_unk_230(record);
            let new_id = abi_call3!(D_WM_CONNECT_GET_DIR, container(), player.unk_22c(), record);

            // 0x807D00C4 is 1.0f ("still parallel"), 0x807D01C4 is 0.05f.
            let cosine = call_u32_f64(crate::platform::rel(0x8079_B7C0), this as u32) as f32;
            let deviation =
                (cosine.abs() - platform::read_f32(crate::platform::rel(0x807D_00C4))).abs();
            if platform::read_f32(crate::platform::rel(0x807D_01C4)) < deviation {
                // `position` is a guest address.
                body.pos()
                    .set_x(RecMoveToAdjacentNodePosition::at(position as usize).unk_0());
                body.pos()
                    .set_y(RecMoveToAdjacentNodePosition::at(position as usize).unk_4());
                body.pos()
                    .set_z(RecMoveToAdjacentNodePosition::at(position as usize).unk_8());
            }

            abi_call3!(crate::platform::rel(0x8079_9200), this, new_id, 1);
            player.set_unk_23c((new_id) as i32);
            platform::write_u32(crate::platform::rel(0x8083_2EB0), player.unk_22c());
            return id;
        }
    }
    6
}

/// Tests the current course node for the two proximity flags and resolves the
/// sibling entry that owns the same handle.
///
/// Resolves the current save image and node id, gets the node world position,
/// then tests the two layer masks (`0x1000`, `0x2000`) of the scene container:
/// each set half whose engine predicate returns zero sets its latch byte and
/// fires its sound flag. When either latch is set it rescans up to 192 entries
/// for the sibling that resolves to the same handle and, on the first match,
/// applies the one-shot course id `0x8042A24D` through `0x800CE3C0` and clears
/// both latches.
///
/// # Original
/// - Ghidra: `FUN_8079bf00` at `0x8079BF00` (588 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079bf00_FUN_8079bf00.c`
///
/// # Arguments
/// * `this` - the world-map actor; latches `+0x25A`/`+0x25B`, sound object
///   `+0x29C`.
/// * `node` - the node handle passed to `0x80799B00`.
/// * `kind` - the third `0x80799B00` argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two latch bytes and fires the `(4, 1)` / `(8, 1)` flag calls;
/// applies the one-shot course id to the save image.
///
/// # Safety
/// The scene manager cell `0x8042A18C` and the save-image record cell
/// `0x8042A040` must be live.
///
/// # Confidence
/// medium - all 147 words decoded and every offset, mask and bound is literal;
/// four `0x800Fxxxx` scene-API callees stay address-only and the two engine
/// predicates are only fixed to "returns zero" (`countlz(v) >> 5`).
pub unsafe fn check_proximity_flags_8079bf00(this: usize, node: u32, kind: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let record = abi_call2!(
        D_SAVE_MNG_GET_SAVE_GAME,
        platform::read_u32(0x8042_A040),
        0xFFFF_FFFF
    );
    let id = abi_call3!(crate::platform::rel(0x8079_9B00), this, node, kind) as i32;

    let position = crate::platform::GuestLocal::at_frame_unwritten(0x20, [0.0f32; 3]);
    abi_call3!(0x8010_0200, position.as_mut_ptr() as u32, scene, id);
    let table = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;

    // Half 1: layer 0x1000. `countLeadingZeros(v) >> 5` is `v == 0`.
    if abi_call3!(0x800F_57A0, table, id, 0x1000) != 0 {
        let probe = crate::platform::GuestLocal::at_frame(0x14, *position);
        if abi_call1!(0x800F_A070, probe.as_ptr() as u32) == 0 {
            player.set_unk_25a(1);
            abi_call3!(crate::platform::rel(0x80C5_61E0), player.unk_29c(), 4, 1);
        }
    }

    // Half 2: layer 0x2000 (the store follows the sound call here).
    if abi_call3!(0x800F_57A0, table, id, 0x2000) != 0 {
        let probe = crate::platform::GuestLocal::at_frame(8, *position);
        if abi_call1!(D_WM_LIB_CHECK_HALF_AREA_Y, probe.as_ptr() as u32) == 0 {
            abi_call3!(crate::platform::rel(0x80C5_61E0), player.unk_29c(), 8, 1);
            player.set_unk_25b(1);
        }
    }

    if player.unk_25a() != 0 || player.unk_25b() != 0 {
        let target = abi_call2!(0x800F_57E0, table, id);
        if target != 0 {
            for slot in 0..192u32 {
                if abi_call3!(0x800F_57A0, table, slot, 1) == 0 {
                    continue;
                }
                if abi_call2!(0x800F_57E0, table, slot) != target {
                    continue;
                }

                let course = platform::read_u8(0x8042_A24D) as u32;
                let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, table, slot);
                let value = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, name) & 0xFF;
                if abi_call4!(D_MJ2D_GAME_IS_COURSE_DATA_FLAG, record, course, value, 0x20) != 0 {
                    player.set_unk_25a(0);
                    player.set_unk_25b(0);
                }
                // The first handle match ends the scan even when the course-id
                // test then fails.
                break;
            }
        }
    }
}

/// Returns the XZ cosine between the published node, this node and the next.
///
/// Projects the three node positions through `0x80100200`, forms the XZ
/// segments `pos(published) -> pos(+0x22C)` and `pos(+0x22C) -> pos(+0x230)`,
/// and returns `dot / (|c| * |f|)`. The published-node id, a repeated node id and
/// either zero segment all return `0.0`.
///
/// # Original
/// - Ghidra: `FUN_8079b7c0` at `0x8079B7C0` (568 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b7c0_FUN_8079b7c0.c`
///
/// # Arguments
/// * `owner` - the map object: current node id `+0x22C`, next node id `+0x230`.
///
/// # Returns
/// The cosine as `f32` (the export's `double` is the `f31` restore guess), or
/// `0.0` in the degenerate cases.
///
/// # Side effects
/// None; the two `0x80100200` lookups only read the scene graph.
///
/// # Safety
/// `owner` must be readable at `+0x22C`/`+0x230` and the scene manager cell
/// `0x8042A18C` must be live so both node ids resolve.
///
/// # Confidence
/// high - the two early-outs, the two subtractions, the zero projections, the
/// dot product and both divisions are literal; the data-side paired-single
/// traffic is the plain `qr0` `f32` pair form.
pub unsafe fn compute_xz_cosine_8079b7c0(owner: usize) -> f32 {
    let player = DaWmPlayer::at(owner);
    let node = player.unk_22c();
    if node == platform::read_u32(crate::platform::rel(0x8083_2EB0)) || node == player.unk_230() {
        return platform::read_f32(crate::platform::rel(0x807D_0160));
    }

    let manager = platform::read_u32(0x8042_A18C) as usize;
    // observed: 0x8079B828 fetches `node` into `a` (r5 still holds +0x22C from 0x8079B7F4),
    // 0x8079B83C fetches *(0x80832EB0) into `b`, and 0x8079B858 computes `c = b - a`.
    let mut a = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(0x8010_0200, a.as_mut_ptr() as u32, manager, node);
    let mut b = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        b.as_mut_ptr() as u32,
        manager,
        platform::read_u32(crate::platform::rel(0x8083_2EB0))
    );

    let mut c = crate::platform::GuestLocal::new( [b[0] - a[0], b[1] - a[1], b[2] - a[2]]);

    let mut d = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(0x8010_0200, d.as_mut_ptr() as u32, manager, node);
    let mut e = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        e.as_mut_ptr() as u32,
        manager,
        player.unk_230()
    );

    let mut f = crate::platform::GuestLocal::new( [e[0] - d[0], e[1] - d[1], e[2] - d[2]]);

    // observed: the ground-plane projection overwrites both y lanes with 0.0.
    c[1] = 0.0;
    f[1] = 0.0;

    // observed: three component-wise `fcmpu`/`bne` pairs against the zero
    // triple at `0x80377DC8..0x80377DD0`.
    if (c[0] == 0.0 && c[1] == 0.0 && c[2] == 0.0)
        || (f[0] == 0.0 && f[1] == 0.0 && f[2] == 0.0)
    {
        return platform::read_f32(crate::platform::rel(0x807D_0160));
    }

    let length_c = call_f32_1(0x801C_14C0, c.as_ptr() as u32);
    let dot = c[0] * f[0] + c[1] * f[1] + c[2] * f[2];
    let length_f = call_f32_1(0x801C_14C0, f.as_ptr() as u32);
    (dot / length_c) / length_f
}

/// Forwards the `+0x1D0` member plus `0x28` to `0x80169020`.
///
/// # Original
/// - Ghidra: `FUN_8079b1c0` at `0x8079B1C0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b1c0_FUN_8079b1c0.c`
///
/// # Arguments
/// * `this` - object with the pointer at `+0x1D0`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `+0x1D0` must hold a live object with the `+0x28` member.
///
/// # Confidence
/// high - the dependent load, the `0x28` add and the tail `b` are literal.
pub unsafe fn forward_to_fanm_is_stop_8079b1c0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let object = player.unk_1d0() as usize;
    abi_call1!(FANM_IS_STOP, object + 0x28)
}

/// Runs [`forward_to_fanm_is_stop_8079b1c0`] on the global at `0x8042A1A0`.
///
/// # Original
/// - Ghidra: `FUN_8079bd40` at `0x8079BD40` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079bd40_FUN_8079bd40.c`
///
/// # Arguments
/// None; the global supplies the object.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `0x8042A1A0` must hold a live object.
///
/// # Confidence
/// high - the recomputed `-0x5E60` global load and the tail `b` are literal;
/// the export shows the same call shape with the shortened symbol name.
pub unsafe fn forward_to_8079b1c0_8079bd40() -> u32 {
    forward_to_fanm_is_stop_8079b1c0(platform::read_u32(0x8042_A1A0) as usize)
}

/// Tail-calls the name table `0x807D00A0` with count `6`.
///
/// # Original
/// - Ghidra: `FUN_8079b110` at `0x8079B110` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b110_FUN_8079b110.c`
///
/// # Arguments
/// * `this` - first argument forwarded in `r3`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `this` must be valid for `0x800F6D60`.
///
/// # Confidence
/// high - `r4 = 0x807D00A0`, `r5 = 6` and the tail `b` are literal.
pub unsafe fn forward_to_hash_0bba0d02_e2db304b_8079b110(this: usize) -> u32 {
    abi_call3!(0x800F_6D60, this, crate::platform::rel(0x807D_00A0u32), 6)
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_8079ef00` at `0x8079EF00` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ef00_FUN_8079ef00.c`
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
pub unsafe fn noop_8079ef00() {}

/// Advances the actor's air state, then either ends the ride or ticks the
/// countdown and spawns the effect through `0x800F69F0`.
///
/// # Original
/// - Ghidra: `FUN_8079e680` at `0x8079E680` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079e680_FUN_8079e680.c`
///
/// # Arguments
/// * `this` - actor with the `+0x1D0`, `+0x22C`, `+0x240` and `+0x2C0`
///   members.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x80799960`, `0x8079EE70`, `0x8079B260`, `0x8075C1C0` and
/// `0x800F69F0` with the `0x8031D39C` table constants.
///
/// # Safety
/// The embedded `+0x60` vtable and the `0x8031D39C` table must be valid.
///
/// # Confidence
/// high - the two state ids, the `0x151`/`0x152` bytes, the `0x198`/`0x19C`
/// table reads and the two `fmuls` scalings are literal.
pub unsafe fn advance_air_state_8079e680(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    if actor_method0(this, 0x64) != 0 {
        return;
    }
    if body.pos().y() < body.prev_pos().y() {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 5, 0xFFFF_FFFF);
    }
    if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) == 0 {
        return;
    }
    let config = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(config);
    abi_call4!(
        crate::platform::rel(0x8079_EE70),
        player.unk_22c(),
        body.pos().addr,
        member_1d0.unk_151(),
        member_1d0.unk_152()
    );
    let countdown = player.unk_2c0() as u32;
    if countdown == 0 {
        abi_call3!(crate::platform::rel(0x8079_9960), this, 0, 0xFFFF_FFFF);
        actor_method0(this, 0x68);
        if abi_call1!(crate::platform::rel(0x8079_B260), this) != 0 {
            platform::call0(crate::platform::rel(0x8075_C1C0));
        }
        return;
    }

    player.set_unk_2c0((countdown - 1) as i32);
    abi_call3!(crate::platform::rel(0x8079_9960), this, 4, 0xFFFF_FFFF);
    let mut buffer = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
    abi_call2!(
        0x800F_C2D0,
        buffer.as_mut_ptr() as u32,
        player.unk_240()
    );
    let table: usize = 0x8031_D39C;
    let scale = platform::read_f32(table + 0x18);
    call_f32x3_u32x6(
        0x800F_69F0,
        RecAdvanceAirStateTable::at(table).unk_198(),
        RecAdvanceAirStateTable::at(table).unk_1a0() * scale,
        RecAdvanceAirStateTable::at(table).unk_1a4() * scale,
        this as u32,
        body.pos().addr,
        0,
        RecAdvanceAirStateTable::at(table).unk_19c() as i16 as i32 as u32,
        buffer.as_mut_ptr() as u32,
        table as u32,
    );
}

/// Compares the selected local x/z sample against the actor position.
///
/// # Original
/// - Ghidra: `FUN_80799d70` at `0x80799D70` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799d70_FUN_80799d70.c`
///
/// # Arguments
/// * `this` - actor with the `+0x230` sample id and the `+0x23C` axis id.
///
/// # Returns
/// `1` when the selected axis delta is below the `0x8031D39C + 0xBC` limit,
/// otherwise `0`.
///
/// # Side effects
/// Queries the `0x8042A18C` world and `0x80100200` sampler.
///
/// # Safety
/// `this + 0x230` must select a live sample record.
///
/// # Confidence
/// high - the `+0x230`/`+0x23C` fields, the `(2, 3)` x and `(4, 5)` z axis
/// windows and the absolute differences are literal.
pub unsafe fn compare_sample_to_position_80799d70(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let sample = player.unk_230();
    let axis = player.unk_23c() as u32;
    let world = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(world);
    let record = world
        + (world_scene.unk_338c() as u32) as usize * 0x16518
        + 0x3394;
    if abi_call3!(0x800F_57A0, record as u32, sample, 0x400) == 0 {
        return 0;
    }
    let mut local = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(0x8010_0200, local.as_mut_ptr() as u32, world as u32, sample);

    let delta = if axis.wrapping_sub(2) < 2 {
        (local[2] - body.pos().z()).abs()
    } else if axis.wrapping_sub(4) < 2 {
        (local[0] - body.pos().x()).abs()
    } else {
        0.0
    };
    u32::from(delta < GlobTbl8031d39c::at(TBL_8031D39C).unk_bc())
}

/// Maps the state id from `0x80798F10` into a bool, propagates it to the
/// children and refreshes the `+0x29C` renderer flag.
///
/// # Original
/// - Ghidra: `FUN_80799200` at `0x80799200` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80799200_FUN_80799200.c`
///
/// # Arguments
/// * `this` - actor with the `+0x184` child chain, `+0x230` sample and
///   `+0x29C` renderer.
/// * `argument` - forwarded state argument.
/// * `propagate` - non-zero to push the flag to every child.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Updates `+0x2E0`, calls `0x80780F50` per child and `0x80C561E0` on the
/// renderer.
///
/// # Safety
/// The child chain and the `0x8042A18C` world must be live.
///
/// # Confidence
/// high - the state windows `{4}`, `{2,3}`, `{6}` and `0xE..=0x1C` and the
/// `0x4000` world query are literal.
pub unsafe fn apply_state_flag_to_children_80799200(this: usize, argument: u32, propagate: u32) {
    let player = DaWmPlayer::at(this);
    platform::call2(crate::platform::rel(0x8079_8D40), this as u32, argument);
    crate::platform::in_frame(crate::platform::rel(0x8079_8E20u32), || set_motion_by_direction_80798e20(this, argument as i32));
    let state = abi_call2!(crate::platform::rel(0x8079_8F10), this, argument) as i32;
    player.set_unk_2e0(state as u32);
    let flag = match state {
        4 => 1,
        6 | 2 | 3 => 0,
        value if (0xE..=0x1C).contains(&value) => 0,
        _ => argument,
    };

    if propagate != 0 {
        let mut child = player.unk_184();
        while child != 0 {
            abi_call3!(
                crate::platform::rel(0x8078_0F50),
                child,
                player.unk_230(),
                flag
            );
            child = Rec80799200Child::at(child as usize).unk_184();
        }
    }

    let world = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(world);
    let record = world
        + (world_scene.unk_338c() as u32) as usize * 0x16518
        + 0x3394;
    let present = abi_call3!(
        0x800F_57A0,
        record as u32,
        player.unk_230(),
        0x4000
    );
    abi_call3!(
        crate::platform::rel(0x80C5_61E0),
        player.unk_29c(),
        2,
        u32::from(present != 0)
    );
}

/// Starts the throw and nudges the spawn position one unit along the
/// `+0x23C` direction.
///
/// # Original
/// - Ghidra: `FUN_80797810` at `0x80797810` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80797810_FUN_80797810.c`
///
/// # Arguments
/// * `this` - actor with the `+0x23C` direction and the `+0x2A8` spawn point.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x280`/`+0x281`/`+0x2A4`, sets `+0x228 = 2`, and on success runs
/// `0x80799960` plus `0x800F6110`.
///
/// # Safety
/// The `0x80834470` state object must be live.
///
/// # Confidence
/// high - the five direction arms `{2, 3, 4, 5}`, the `-10` and `0x8031D39C`
/// constants and the `+0x545` latch are literal.
pub unsafe fn start_player_jump_in_direction_80797810(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    player.set_unk_280(0);
    player.set_unk_281(0);
    player.set_unk_2a4(0);
    player.set_unk_228((2) as i32);
    if platform::call1(crate::platform::rel(0x8079_9EB0), this as u32) != 0 {
        let direction = player.unk_23c() as u32;
        let offset = GlobTbl8031d39c::at(TBL_8031D39C).unk_bc();
        let mut x = body.pos().x();
        let y = body.pos().y();
        let mut z = body.pos().z();
        player.set_unk_2a4(1);
        match direction {
            2 => z += offset,
            3 => z -= offset,
            4 => x -= offset,
            5 => x += offset,
            _ => {}
        }
        player.set_unk_2a8(x);
        player.set_unk_2ac(y.to_bits());
        player.set_unk_2b0(z);
        abi_call3!(crate::platform::rel(0x8079_9960), this, 4, 0xFFFF_FFFF);
        call_f32x2_u32x4(
            D_WM_DEMO_ACTOR_INIT_JUMP_PARAM,
            platform::read_f32(0x8031_D3B0),
            platform::read_f32(crate::platform::rel(0x807D_0188)),
            this as u32,
            body.pos().addr,
            (this + 0x2A8) as u32,
            platform::read_u16(0x8031_D3BA) as i16 as i32 as u32,
        );
    }
    let state = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
    let select_mng = DCourseSelectManager::at(state);
    reset_guide_state_first_half_807c3a70(state);
    if select_mng.unk_546() != 0
        || CourseSelectManagerUnk534::at(select_mng.unk_534() as usize).unk_255() != 0
    {
        select_mng.set_unk_545(1);
    }
}

/// Sets the course-node weight from the result of a forward route scan.
///
/// Walks the course route from the node at `+0x22C` through the `0x80799A50`
/// sibling query, stopping at the alternate id `0x80799B00` reports, at a node
/// whose `0x800F9970` type is not `1`, or when the query returns a negative id.
/// A node of type `1` that ends the walk is re-probed with `0x800F57A0`; the
/// `+0x298` float then becomes the `main.dol` value at `0x8031D5B8` when that
/// probe succeeds and `1.0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_8079ae00` at `0x8079AE00` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ae00_FUN_8079ae00.c`
///
/// # Arguments
/// * `this` - course-tree node; index `+0x22C`, weight `+0x298`.
/// * `key` - forwarded as the fourth argument of `0x80799A50` and the third of
///   `0x80799B00`, matching [`find_next_sibling_id_80799a50`]'s `key` and the `course` selector of
///   [`update_route_node_flag_8079a930`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads `0x8042A18C` and the route record for `[scene+0x338C]`; writes the
/// `+0x298` float.
///
/// # Safety
/// The scene `0x8042A18C` must be live, `+0x22C` must be a valid route id and
/// `0x8031D5B8` must be mapped.
///
/// # Confidence
/// medium - the scan, both loop exits and the `1.0` fallback are literal; the
/// success value lives in `main.dol` (`0x8031D39C + 0x21C`), not in this REL, so
/// it is read at run time instead of being folded to a constant.
pub unsafe fn set_player_scale_factor_from_route_8079ae00(this: usize, key: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    // observed: the raw words recompute the `0x16518`-strided route base before
    // each use; the scene and its `+0x338C` index are stable in this body.
    let node = player.unk_22c();
    let base = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
    let mut enabled = false;

    if abi_call3!(0x800F_57A0, base, node, 0x100) != 0 {
        let alternate =
            abi_call3!(crate::platform::rel(0x8079_9B00), this, node as u32, key) as i32;
        let mut next = abi_call4!(crate::platform::rel(0x8079_9A50), this, node, node, key) as i32;
        let mut previous = node as i32;

        if next >= 0 {
            loop {
                // observed: `0x800F56B0` leaves the record pointer in `r3` and
                // `0x800F9970` consumes it; Ghidra prints the second call as
                // argument-less because of the undeclared prototype.
                let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, next);
                let kind = abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, record);
                if kind != 1 {
                    enabled = abi_call3!(0x800F_57A0, base, next, 0x100) != 0;
                    break;
                }
                if next == alternate {
                    break;
                }
                let following =
                    abi_call4!(crate::platform::rel(0x8079_9A50), this, previous, next, key) as i32;
                previous = next;
                next = following;
                if next < 0 {
                    break;
                }
            }
        }
    }

    let weight = if enabled {
        platform::read_f32(0x8031_D5B8)
    } else {
        platform::read_f32(crate::platform::rel(0x807D_00C4))
    };
    player.set_unk_298(weight);
}

/// Republishes the four player panes and pushes a name/selection record.
///
/// For each of the four slots, manager state `+0x384 + 4*i == 3` sets the
/// `0x80354E50` visibility word and refreshes `0x80354E70[0x80354E60[i]]` from
/// `0x807C3B60(player, i)`; other states clear the visibility word. It then
/// forwards `this` to `0x80799F10`, stores the two record ids at manager
/// `+0x50`/`+0x54`, clears `+0x6D`, and on `0x800FC9C0() == 0` sets the
/// `+0x3A9`/`+0x395` bytes at the id-selected offset.
///
/// # Original
/// - Ghidra: `FUN_8079f790` at `0x8079F790` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/8079f790_FUN_8079f790.c`
///
/// # Arguments
/// * `this` - forwarded untouched to `0x80799F10`.
/// * `record_id` - stored at manager `+0x50`; its low byte is the manager
///   offset used for `+0x3A9`/`+0x395` and record bytes `0x1C`/`0x1E`.
/// * `selection` - stored at manager `+0x54`; low byte used for record bytes
///   `0x1D`/`0x1F`.
/// * `tag` - byte stored at record offset `0x15`.
///
/// # Returns
/// `1` (the `li r3,1` at `0x8079F8E0` survives the restore helper).
///
/// # Side effects
/// Writes the two `0x80354E5x`/`0x80354E6x`/`0x80354E7x` tables, manager
/// `+0x50`/`+0x54`/`+0x6D`/`+0x3A9`/`+0x395`, runs `0x800FD120` (which may
/// rewrite both low bytes), `0x807BAF10`, and hands the 16-byte stack record to
/// `0x800BB780`.
///
/// # Safety
/// `[0x80429F7C]`, `[0x80834470]` and the three `0x80354E50` tables must be
/// mapped; every call target must be initialised.
///
/// # Confidence
/// high - the four-slot do/while, the `+0x384` state stride, the three tables,
/// the two byte rewrites by `0x800FD120` and the record byte map
/// (`0x15`, `0x18`, `0x1C..0x1F`) all decode literally. Record bytes `0x10..0x14`
/// are never written by the shipped body and are kept at zero here.
pub unsafe fn da_wm_player_start_game(this: usize, record_id: u32, selection: u32, tag: u8) -> u32 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let manager_obj = DInfo::at(manager);
    let player = platform::read_u32(crate::platform::rel(0x8083_4470));

    for i in 0..4usize {
        if WmWordCell::at(manager + DInfo::OFFSET_UNK_384 + i * 4).value() == 3 {
            GlobTbl80354e50::at(TBL_80354E50).set_unk_0(i, 1);
            let value = abi_call2!(crate::platform::rel(0x807C_3B60), player, i as u32);
            let index = GlobTbl80354e60::at(TBL_80354E60).unk_0(i) as usize;
            GlobTbl80354e70::at(TBL_80354E70).set_unk_0(index, value);
        } else {
            GlobTbl80354e50::at(TBL_80354E50).set_unk_0(i, 0);
        }
    }

    abi_call1!(crate::platform::rel(0x8079_9F10), this);
    manager_obj.set_unk_50(record_id);
    manager_obj.set_unk_54(selection);
    manager_obj.set_unk_6d(0);

    let mut id_byte = crate::platform::GuestLocal::new( record_id as u8);
    let mut selection_byte = crate::platform::GuestLocal::new( selection as u8);
    // observed: the query takes no arguments; Ghidra prints none.
    if call0_ret(0x800F_C9C0) == 0 {
        let manager = platform::read_u32(0x8042_9F7C) as usize;
        let manager_obj2 = DInfo::at(manager);
        WmByteCell::at(manager + DInfo::OFFSET_UNK_3A9 + *id_byte as usize).set_value(1);
        let manager = platform::read_u32(0x8042_9F7C) as usize;
        let manager_obj3 = DInfo::at(manager);
        WmByteCell::at(manager + DInfo::OFFSET_UNK_395 + *id_byte as usize).set_value(42);
    }
    abi_call4!(
        0x800F_D120,
        record_id,
        selection,
        (id_byte.as_mut_ptr() as *mut u8) as u32,
        (selection_byte.as_mut_ptr() as *mut u8) as u32
    );

    // observed: 16-byte stack record; the first five bytes are not written.
    let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
    record[5] = tag;
    record[0xC] = record_id as u8;
    record[0xD] = selection as u8;
    record[0xE] = *id_byte;
    record[0xF] = *selection_byte;
    platform::call0(crate::platform::rel(0x807B_AF10));
    abi_call2!(D_INFO_START_GAME, manager as u32, record.as_ptr() as u32);
    1
}

/// Re-evaluates one course-tree node and sets or clears its ability bit.
///
/// # Original
/// - Ghidra: `FUN_8079ac60` at `0x8079AC60` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ac60_FUN_8079ac60.c`
///
/// # Arguments
/// * `this` - course-tree node; index `+0x22C`, ability object `+0x29C` (mask
///   word `+0x70`).
/// * `course` - course selector forwarded to `0x80799B00`/`0x80799A50`.
/// * `mask` - node flag mask tested against the route record and the ability
///   word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Enables the ability bit through `0x80C561E0` when the last visited record of
/// the `kind == 1` chain resolves, otherwise disables it.
///
/// # Safety
/// `this` must be live through `+0x29C`; `0x8042A18C` must hold the scene
/// manager and the route record for `[scene+0x338C]` must exist.
///
/// # Confidence
/// high - the shortened sibling of the already translated [`update_route_node_flag_8079a930`]: the
/// same `0x29C`/`0x22C`/`0x338C`/`0x16518`/`0x3394` offsets, the same
/// `0x800F57A0` gate, the same `0x800F56B0` + `0x800F9970` cursor walk and the
/// same `0x80C561E0` set/clear. The third argument of both walks is the incoming
/// `r4` (`mr r5,r28`, `mr r6,r28`), which is `course`, not the value Ghidra
/// mis-assigns to the `_savegpr` return. `0x802DCD5C`/`0x802DCDA8` are the
/// `_savegpr`/`_restgpr` helpers and are not emitted.
pub unsafe fn update_node_ability_bit_8079ac60(this: usize, course: u32, mask: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let ability = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(ability);
    let bit = abi_call2!(crate::platform::rel(0x80C5_6B20), ability, mask);
    let self_bit = (member_29c.unk_70() & bit) != 0;
    let node = player.unk_22c() as i32;
    let route = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;

    let node_on = abi_call3!(0x800F_57A0, route, node, mask) != 0;
    let mut enabled = false;
    if node_on || self_bit {
        let alternate =
            abi_call3!(crate::platform::rel(0x8079_9B00), this, node as u32, course) as i32;
        let mut previous = node;
        let mut next = abi_call4!(
            crate::platform::rel(0x8079_9A50),
            this,
            previous,
            previous as u32,
            course
        ) as i32;
        while next >= 0 {
            let record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, route, next);
            if abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, record) != 1 {
                // observed: the first non-`1` record of the chain decides.
                if abi_call3!(0x800F_57A0, route, next, mask) != 0 {
                    abi_call3!(crate::platform::rel(0x80C5_61E0), ability, bit, 1u32);
                    enabled = true;
                }
                break;
            }
            if next == alternate {
                break;
            }
            let following = abi_call4!(
                crate::platform::rel(0x8079_9A50),
                this,
                previous,
                next as u32,
                course
            ) as i32;
            previous = next;
            next = following;
        }
    }

    if !enabled {
        abi_call3!(crate::platform::rel(0x80C5_61E0), ability, bit, 0u32);
    }
}

/// Publishes the pad state and mirrors the current interface id and scale into
/// the object's transform.
///
/// # Original
/// - Ghidra: `FUN_80795aa0` at `0x80795AA0` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80795aa0_FUN_80795aa0.c`
///
/// # Arguments
/// * `this` - world-map pad object; input owner `+0x1D0`, flags `+0x250`,
///   manager `+0x2E0`, looping-sound handle `+0x1C8`, scale `+0x2E4..+0x2EC`,
///   angle `+0x10C`, state index `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May run the `+0x228` entry of the `0x807D00D0` handler table, calls the
/// `+0x60` vtable slot `+0x60`, submits the sound through `0x80105060`, opens
/// or tears down the looping sound, and writes three copies of the `0x80100A00`
/// scale.
///
/// # Safety
/// `this` must be live through `+0x2EC`, `0x8042A1AC` must hold the scene
/// manager and `0x8042A27C` the sound manager.
///
/// # Confidence
/// medium - the body is the sibling of the already translated
/// [`execute_sub_player_frame_8077dc80`] and reuses its conventions (`ptr_at(ptr_at(this + 0x60) +
/// 0x60)` for the interface-id call, `call_f32_1` for `0x8016_8080` and
/// `0x8010_0A00`, `platform::call7`/`abi_call5!` for the sound helpers, the
/// `submit` short-circuit around `0x800D6AB0` + `0x80100CA0`). The
/// `0x807D00D0` table is a CodeWarrior member-function table: all twelve entries
/// `0x807D00D0..0x807D015C` carry index `-1`, so `0x802DCBFC` reduces to a plain
/// call of the `+0x8` handler with `r3 = this`, exactly as in [`execute_sub_player_frame_8077dc80`].
/// `0x8079B110` has no Rust body (Ghidra sees bad instruction data, it is a
/// paired-single body) and is only probed for non-zero.
pub unsafe fn update_demo_and_footstep_sound_80795aa0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(scene);
    let owner = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(owner);

    if call0_ret(crate::platform::rel(0x8079_B110)) != 0 {
        let base = crate::platform::rel(0x807D_00D0usize);
        let offset = player.unk_228().wrapping_mul(12);
        interface_call2::<u32>(base, this as u32, offset as u32, base as u32);
    }

    let interface_id = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, scene as u32);
    abi_call3!(
        ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x60),
        this,
        interface_id,
        seq_mng.unk_164() as u32
    );

    let mut submit = abi_call1!(D_PY_MDL_BASE_IS_FOOT_STEP_TIMING, owner as u32) != 0;
    if !submit {
        submit = call_f32x2_u32x2(
            0x8010_0CA0,
            member_1d0.unk_58(),
            call_f32_1(BANM_GET_FRAME, (owner + 0x28) as u32),
            player.unk_2e0(),
            player.unk_250() as u32,
        ) != 0;
    }
    if submit && abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, scene as u32) != 0x42 {
        call_f32_u32x4(
            D_WM_SE_MANAGER_PLAY_PLY_SOUND,
            body.forward_speed(),
            platform::read_u32(0x8042_A27C),
            abi_call2!(
                0x8010_0BD0,
                player.unk_2e0(),
                (player.unk_250() as u32)
            ),
            member_1d0.unk_151() as u32,
            member_1d0.unk_152() as u32,
        );
    }

    let flags = player.unk_250();
    if flags == 0x16 || flags == 0x8B {
        if player.unk_1c8() < 0 {
            let handle = abi_call5!(
                0x8010_51C0,
                platform::read_u32(0x8042_A27C),
                0x0Bu32,
                0u32,
                member_1d0.unk_151() as u32,
                member_1d0.unk_152() as u32
            );
            player.set_unk_1c8(handle as i32);
        }
    } else {
        abi_call1!(0x800F_DCF0, this as u32);
    }

    // observed: `frsp` follows the call, so the value is rounded to `f32`
    // before the three stores; the local copies are the `stfs` to `0x8/0xC/0x10(r1)`.
    let scale = call_f32_1(0x8010_0A00, member_1d0.unk_152() as u32);
    player.set_unk_2e4(scale);
    player.set_unk_2e8(scale);
    player.set_unk_2ec(scale);
}

/// Places a course actor at `position` and re-evaluates its route node.
///
/// Copies the three incoming floats into `+0xAC..+0xB4`, then for the three
/// `0x807D0198`-family masks resolves the ability layer with `0x80C56B90` and
/// the route record with `0x800F57A0`; a hit re-submits the position through
/// `0x80C56600`, and for the first and third masks a non-zero `+0x27C` byte
/// latches `detected`. When nothing latched, `0x80C560B0` clears the ability
/// layers. Finally mirrors the position into `+0xB8..+0xC0`, writes `-1` to
/// `+0x234`, the two incoming floats to `+0xEC`/`+0x10C`, optionally clears
/// `+0x18C` and sets `+0x23C` to `6`, then re-runs the pose through
/// `0x80799960` and `0x800FDC80`.
///
/// # Original
/// - Ghidra: `FUN_807980f0` at `0x807980F0` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807980f0_FUN_807980f0.c`
///
/// # Arguments
/// * `this` - course actor; ability object `+0x29C`, node index `+0x22C`.
/// * `position` - pointer to the three `f32` position components.
/// * `motion` - `f1`, stored into `+0xEC` (the callers pass `0.0`).
/// * `frame` - `f2`, stored into `+0x10C` (the callers pass `0.0`).
/// * `clear_field` - when non-zero, clears the `+0x18C` byte.
/// * `set_state` - when non-zero, writes `6` to the `+0x23C` state word.
/// * `pose` - forwarded to `0x80799960` as its second argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0xC0`, `+0x234`, `+0xEC`, `+0x10C`, `+0x18C`, `+0x23C`;
/// calls `0x80C56B90`, `0x800F57A0`, `0x80C56600`, `0x80C560B0`,
/// `0x80799960`, `0x800FDC80`.
///
/// # Safety
/// `this` must be live, `position` must be readable for three floats, and
/// `0x8042A18C` must hold the scene manager with a valid `+0x338C` block.
///
/// # Confidence
/// medium - every offset, mask, branch and call target is literal, and the
/// `+0x29C`/`+0x22C`/`0x338C`/`0x16518`/`0x3394` identities match the
/// translated [`update_route_node_flag_8079a930`]. The `+0xEC`/`+0x10C` meanings and the
/// `+0x18C`/`+0x23C` flag roles are `// inferred:` from the `1,1,0` arguments
/// at the four `0x80797D30` call sites. The `unaff_GQR0`/`ldexpf` pairs are the
/// `f30`/`f31` prologue spills of the two incoming floats and are not emitted.
pub unsafe fn place_course_actor_807980f0(
    this: usize,
    position: usize,
    motion: f32,
    frame: f32,
    clear_field: u32,
    set_state: u32,
    pose: u32,
) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    body.pos().set_x(platform::read_f32(position));
    body.pos().set_y(RecPlaceCourseActorPosition::at(position).unk_4());
    body.pos().set_z(RecPlaceCourseActorPosition::at(position).unk_8());

    // observed: the three words at 0x807D0198/9C/A0 are the 0x80/0x400000/
    // 0x80000000 masks fed to 0x80C56B90 and 0x800F57A0.
    let masks = [
        platform::read_u32(crate::platform::rel(0x807D_0198)),
        platform::read_u32(crate::platform::rel(0x807D_019C)),
        platform::read_u32(crate::platform::rel(0x807D_01A0)),
    ];
    let mut detected = false;
    for (index, mask) in masks.iter().enumerate() {
        let ability = player.unk_29c();
        let layer = abi_call2!(crate::platform::rel(0x80C5_6B90), ability, *mask);
        let scene = platform::read_u32(0x8042_A18C) as usize;
        let world_scene = SceneA18C::at(scene);
        let route = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
        let hit = abi_call3!(
            0x800F_57A0,
            route,
            player.unk_22c(),
            *mask
        );
        if hit != 0 {
            if (index == 0 || index == 2)
                && WmByteCell::at(ability as usize + Rec807980f0Ability::OFFSET_UNK_27C + layer as usize).value() != 0
            {
                detected = true;
            }
            abi_call3!(crate::platform::rel(0x80C5_6600), ability, layer, position);
        }
    }
    if !detected {
        abi_call1!(crate::platform::rel(0x80C5_60B0), player.unk_29c());
    }

    body.prev_pos().set_x(platform::read_f32(position));
    body.prev_pos().set_y(RecPlaceCourseActorPosition::at(position).unk_4());
    body.prev_pos().set_z(RecPlaceCourseActorPosition::at(position).unk_8());
    player.set_unk_234(-1);
    body.speed().set_y(motion);
    body.set_forward_speed(frame);
    if clear_field != 0 {
        player.set_unk_18c(0);
    }
    if set_state != 0 {
        player.set_unk_23c((6) as i32);
    }
    abi_call3!(crate::platform::rel(0x8079_9960), this, pose, 0xFFFF_FFFF);
    abi_call1!(0x800F_DC80, this);
}

/// Places the player at a position, broadcasts it to the `+0x184` chain and
/// restarts the course state.
///
/// Every node of the `+0x184` list is re-placed through [`set_position_and_jump_target_8077d230`]; then
/// the three position words and the three `+0x264` shadow words are written
/// from `position`, the `+0x1FC` target block from `listener`, and the state is
/// reset with `0x80799960(this, 4, -1)`. The `+0x1D0` config bytes `+0x151` and
/// `+0x152` are published through `0x80104FD0`. Finally mode `6` spawns effect
/// `60` at `1.9x` scale and mode `7` spawns effect `190` at `1.9x` after an
/// optional `0x80799960(this, 2, -1)` demotion plus a `±1.0/0.0` offset table
/// selected by `0x800FC040`.
///
/// # Original
/// - Ghidra: `FUN_8079e030` at `0x8079E030` (432 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079e030_FUN_8079e030.c`
///
/// # Arguments
/// * `this` - the player object; list head at `+0x184`, config at `+0x1D0`,
///   mode word at `+0x27C`, target block at `+0x1FC`.
/// * `position` - three-float source copied to `+0xAC..+0xB4` and
///   `+0x264..+0x26C`.
/// * `listener` - three-float source copied to `+0x1FC..+0x204`; also the
///   offset record handed to every [`set_position_and_jump_target_8077d230`] node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position/shadow/target triples, `+0x1D0`-derived interface words
/// and up to two effect spawns through `0x800F69F0`.
///
/// # Safety
/// `this`, both source vectors, every node of the `+0x184` chain and the
/// `0x800F69F0`/`0x80104FD0` consumers must be live. The spawns read the
/// main.dol table at `0x8031D39C`.
///
/// # Confidence
/// high - the list walk, all six copied words, both mode arms and every table
/// constant were re-read from the raw words; the export's `0x802dcd74` /
/// `0x802dcdc0` pair is the `_savegpr_26`/`_restgpr_26` prologue and epilogue
/// (Ghidra prints them as a 64-bit call), so `param_1`/`param_2` are `r3`/`r4`.
pub unsafe fn place_player_at_position_8079e030(this: usize, position: usize, listener: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let table: usize = 0x8031_D39C;

    let mut node = player.unk_184() as usize;
    while node != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8077_D230u32), || set_position_and_jump_target_8077d230(node, position, listener));
        node = Rec8079e030Node::at(node).unk_184() as usize;
    }

    let x = platform::read_u32(position);
    let y = RecPlacePlayerAtPositionPosition::at(position).unk_4();
    let z = RecPlacePlayerAtPositionPosition::at(position).unk_8();
    body.pos().set_x(f32::from_bits(x));
    body.pos().set_y(f32::from_bits(y));
    body.pos().set_z(f32::from_bits(z));
    player.set_unk_264(f32::from_bits(x));
    player.set_unk_268(f32::from_bits(y));
    player.set_unk_26c(f32::from_bits(z));
    player.set_unk_1fc(f32::from_bits(platform::read_u32(listener)));
    player.set_unk_200(f32::from_bits(RecPlacePlayerAtPositionListener::at(listener).unk_4()));
    player.set_unk_204(f32::from_bits(RecPlacePlayerAtPositionListener::at(listener).unk_8()));

    abi_call3!(crate::platform::rel(0x8079_9960), this, 4, 0xFFFF_FFFF);

    let config = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(config);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        8,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32
    );

    let mode = player.unk_27c();
    if mode == 6 {
        let scale = RecPlacePlayerAtPositionTable::at(table).unk_18(); // 1.9
        call_f32x3_u32x5(
            0x800F_69F0,
            RecPlacePlayerAtPositionTable::at(table).unk_170(), // 10.0
            RecPlacePlayerAtPositionTable::at(table).unk_178() * scale,
            RecPlacePlayerAtPositionTable::at(table).unk_17c() * scale,
            this as u32,
            (this + 0x1FC) as u32,
            0,
            RecPlacePlayerAtPositionTable::at(table).unk_174() as i16 as i32 as u32, // 60
            0x8037_7DE0,
        );
    } else if mode == 7 {
        if call0_ret(0x800F_C040) == 0 {
            abi_call3!(crate::platform::rel(0x8079_9960), this, 2, 0xFFFF_FFFF);
        }
        // observed: the two arms only swap which of the three offset words is
        // the -1.0 one; 0x807D0160 is 0.0 and 0x807D0204 is -1.0.
        let mut offset = crate::platform::GuestLocal::new( [0u32; 3]);
        if call0_ret(0x800F_C040) == 0 {
            offset[0] = platform::read_u32(crate::platform::rel(0x807D_0160));
            offset[1] = platform::read_u32(crate::platform::rel(0x807D_0160));
            offset[2] = platform::read_u32(crate::platform::rel(0x807D_0204));
        } else {
            offset[0] = platform::read_u32(crate::platform::rel(0x807D_00C4)); // 1.0
            offset[1] = platform::read_u32(crate::platform::rel(0x807D_0160));
            offset[2] = platform::read_u32(crate::platform::rel(0x807D_0160));
        }
        let scale = RecPlacePlayerAtPositionTable::at(table).unk_18(); // 1.9
        call_f32x3_u32x6(
            0x800F_69F0,
            RecPlacePlayerAtPositionTable::at(table).unk_184(), // 5.0
            RecPlacePlayerAtPositionTable::at(table).unk_18c() * scale,
            RecPlacePlayerAtPositionTable::at(table).unk_190() * scale,
            this as u32,
            (this + 0x1FC) as u32,
            0,
            RecPlacePlayerAtPositionTable::at(table).unk_188() as i16 as i32 as u32, // 190
            offset.as_mut_ptr() as u32,
            table as u32,
        );
    }
}

/// Runs the course-entry hand-over once the `F7C0` name matches.
///
/// The gate compares the scene word `+0x3388` with `0x8081B738` and then, for
/// record `this+0x230`, compares the resolved name with the four bytes pointed
/// to by `0x8081B73C` (`"F7C0"`). When either test fails the body returns `0`.
/// Otherwise it marks the course object `+0x3B3`, publishes the two floats
/// produced by `0x80100D90(this)` into `[0x80429C30] + 0x1B4/+0x1B8`, raises
/// `+0x1C2`, requests scene exit `5`/`60` through `0x800B0DB0`/`0x800B0A20`,
/// binds the `"W7C0"` model through `0x801002C0`, copies the entry's three
/// published floats into `0x80C71158..0x80C71160`, lowers every node's Y by
/// `1000.0`, and finally pushes record `6`/`0`/tag `4` through `da_wm_player_start_game`.
///
/// # Original
/// - Ghidra: `FUN_8079f5f0` at `0x8079_F5F0` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f5f0_FUN_8079f5f0.c`
///
/// # Arguments
/// * `this` - course-tree node record; its id word is `+0x230` and the node
///   chain head is `+0x184`.
///
/// # Returns
/// `0` when the gate fails, otherwise the `da_wm_player_start_game` result (`1`).
///
/// # Side effects
/// Writes the course object, the `0x80429C30` transition record and the three
/// `0x80C7115x` globals, mutates every chained node's `+0xB0`, and runs the
/// scene/map calls above.
///
/// # Safety
/// `this` and the scene `0x8042A18C` must be live; `0x80100D90` must be able to
/// write two floats to the scratch buffer.
///
/// # Confidence
/// high - the two-part gate, the record base (`+0x3394 + index * 0x16518`), the
/// `-0x48C8` `lwzu` base `0x8081B738`, the three masked table bytes at `+8`,
/// `+0xC`, `+0x10`, the `PTR` load at `+0x14`, the three floats at `+0x18..+0x20`
/// and the `1000.0` at `0x807D0268` are all literal. The table index is proven
/// `0` on this path: `r27` is `-1` and only the matching arm stores `0`, and the
/// body is entered only when `r27 == 0` (`blt`/`bge` both leave). This function
/// carries the incoming `r3` as `this`; Ghidra dropped the parameter and bound
/// `r3` to its `_savegpr` return.
pub unsafe fn run_course_entry_handover_8079f5f0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = (world_scene.unk_338c() as u32) as usize;
    let record = scene + index * 0x16518 + 0x3394;

    let mut matched = -1i32;
    if platform::read_i32(crate::platform::rel(0x8081_B738)) == (world_scene.unk_3388() as i32) {
        let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, record, player.unk_230());
        // observed: `lwz r4,0x4(r29)` with r29 = 0x8081B738 reads the `"F7C0"`
        // pointer at 0x8081B73C; `0x802E1BD0` is the 4-byte compare.
        if abi_call3!(0x802E_1BD0, name, platform::read_u32(crate::platform::rel(0x8081_B73C)), 4) == 0 {
            matched = 0;
        }
    }
    if matched < 0 || matched != 0 {
        return 0;
    }

    let course = platform::read_u32(0x8042_9F7C) as usize;
    let course_obj = DInfo::at(course);
    Rec8079f5f0Course::at(course).set_unk_3b3(1);

    let mut published = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call2!(0x8010_0D90, published.as_mut_ptr() as u32, this as u32);
    let transition = platform::read_u32(0x8042_9C30) as usize;
    let transition_obj = Obj80429C30::at(transition);
    transition_obj.set_unk_1b4(published[0]);
    transition_obj.set_unk_1b8(published[1]);
    transition_obj.set_unk_1c2(1);

    abi_call1!(D_FADER_SET_FADER, 5);
    abi_call1!(D_FADER_START_FADE_IN, 0x3C);

    // observed: the stride-0x24 entry index is `r27 == 0`, so this is entry 0.
    let entry = crate::platform::rel(0x8081_B738usize);
    let model = abi_call2!(DA_WM_MAP_GET_INDEX, scene, RecRunCourseEntryHandoverEntry::at(entry).unk_14());
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let course_obj2 = DInfo::at(course);
    course_obj2.set_unk_44(model);
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let course_obj3 = DInfo::at(course);
    course_obj3.set_unk_48(model);

    platform::write_f32(crate::platform::rel(0x80C7_1158), RecRunCourseEntryHandoverEntry::at(entry).unk_18());
    platform::write_f32(crate::platform::rel(0x80C7_115C), RecRunCourseEntryHandoverEntry::at(entry).unk_1c());
    platform::write_f32(crate::platform::rel(0x80C7_1160), RecRunCourseEntryHandoverEntry::at(entry).unk_20());

    let fall = platform::read_f32(crate::platform::rel(0x807D_0268)); // 1000.0
    let mut node = player.unk_184() as usize;
    while node != 0 {
        // observed: the export's three stack locals are write-only; only the
        // `+0xB0` store and the `+0x184` advance survive.
        Rec8079f5f0Node::at(node).set_unk_b0(Rec8079f5f0Node::at(node).unk_b0() - fall);
        node = Rec8079f5f0Node::at(node).unk_184() as usize;
    }

    crate::platform::in_frame(crate::platform::rel(0x8079_F790u32), || da_wm_player_start_game(
        this,
        RecRunCourseEntryHandoverEntry::at(entry).unk_8() & 0xFF,
        RecRunCourseEntryHandoverEntry::at(entry).unk_c() & 0xFF,
        (RecRunCourseEntryHandoverEntry::at(entry).unk_10() & 0xFF) as u8,
    ))
}

/// Seeds the actor position, rotation limits and the `+0x2E0` animation handle.
///
/// Copies the scene anchor returned by `0x80775860` into `+0x1FC..+0x204`,
/// feeds the anchor-minus-actor delta to `0x800F6410`, copies three words of
/// the main.dol transform block `0x8031D39C` into `+0x10C`/`+0x114`/`+0x118`,
/// then starts animation `2` and selects the rotation limit from
/// `0x800FC040`'s role: role `1` uses state `5` with `0x3FFF`, role `0` uses
/// state `3` with `0x7FFF`. Every child on the `+0x184` chain whose `+0x124`
/// byte is set inherits the three `+0x100`-relative angles.
///
/// # Original
/// - Ghidra: `FUN_8079b3f0` at `0x8079B3F0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b3f0_FUN_8079b3f0.c`
///
/// # Arguments
/// * `this` - live actor: position `+0xAC`, angles `+0x100..+0x104`, state
///   `+0x23C`, animation handle `+0x22C`, children `+0x184`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position block, the three transform words, the state word and
/// the three child angles, and creates an effect through `0x80103410` when
/// `+0x1AC` is negative.
///
/// # Safety
/// `this` must be live, `0x8042A18C` a valid scene, `+0x1D0` a live object
/// with a vtable, and `+0x184` a valid child chain.
///
/// # Confidence
/// high - the anchor/delta block, the `0x8031D39C` transform offsets, both
/// `0x3FFF`/`0x7FFF` limits and the `0x80103410` argument order were checked
/// against the raw words. The three constants at `0x8031D3A0`/`A8`/`AC` live in
/// main.dol, so they are read at runtime rather than inlined.
pub unsafe fn seed_actor_pose_8079b3f0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(
        crate::platform::rel(0x8077_5860),
        anchor.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C)
    );
    player.set_unk_1fc(anchor[0]);
    player.set_unk_200(anchor[1]);
    player.set_unk_204(anchor[2]);

    let mut delta = crate::platform::GuestLocal::new( [0f32; 3]);
    delta[0] = anchor[0] - body.pos().x();
    delta[1] = anchor[1] - body.pos().y();
    delta[2] = anchor[2] - body.pos().z();
    abi_call2!(0x800F_6410, this, delta.as_mut_ptr() as u32);

    // observed: the transform block at 0x8031D39C is copied from +4, +0xC and
    // +0x10; the words live in main.dol and are read at runtime.
    body.set_forward_speed(platform::read_f32(0x8031_D3A0));
    body.set_gravity(platform::read_f32(0x8031_D3A8));
    body.set_fall_speed_limit(platform::read_f32(0x8031_D3AC));

    abi_call3!(crate::platform::rel(0x8079_9960), this, 2, 0xFFFF_FFFF);

    let role = call0_ret(0x800F_C040);
    if role == 1 {
        player.set_unk_23c(5);
        body.angle().set_y(0x3FFF);
    } else if role == 0 {
        player.set_unk_23c(3);
        body.angle().set_y(0x7FFF);
    }

    let mut child = player.unk_184() as usize;
    while child != 0 {
        if Rec8079b3f0Child::at(child).unk_124() != 0 {
            Rec8079b3f0Child::at(child).set_unk_1e4(body.angle().x() as u16);
            Rec8079b3f0Child::at(child).set_unk_1e6(body.angle().y() as u16);
            Rec8079b3f0Child::at(child).set_unk_1e8(body.angle().z() as u16);
        }
        child = Rec8079b3f0Child::at(child).unk_184() as usize;
    }

    player.set_unk_240(player.unk_23c() as u32);
    let animation = abi_call2!(
        crate::platform::rel(0x8077_5080),
        platform::read_u32(0x8042_A18C),
        player.unk_22c()
    );
    player.set_unk_2e0(animation);

    if player.unk_1ac() < 0 {
        let view = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(view);
        let character = member_1d0.unk_151() as u32;
        let origin = vmethod0(view, 0x28);
        let player_scale = abi_call1!(0x8010_0A50, character);
        let variant = abi_call1!(0x8010_0970, animation);
        let created = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            variant,
            origin,
            player_scale,
            0,
            (this + 0x2E4) as u32
        );
        player.set_unk_1ac((created) as i32);
    }
}

/// Snapshots the actor position, refreshes the world-point box and spawns the
/// trailing effect record.
///
/// # Original
/// - Ghidra: `FUN_8079e310` at `0x8079E310` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079e310_FUN_8079e310.c`
///
/// # Arguments
/// * `this` - actor with the model position at `+0xAC..+0xB4`, the snapshot at
///   `+0x1FC..+0x204` and the anchor copy at `+0x264..+0x26C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position to `+0x264..+0x26C`, fills `+0x1FC..+0x204` from either
/// `0x800FC480` (world gate closed) or the scene node from `0x80100200`
/// (gate open), publishes pose `9` through `0x80799960`, runs `0x800FDC80` and
/// ends in the `0x800F69F0` spawn with the `this - snapshot` delta vector.
///
/// # Safety
/// `this` must be live; the scene global `0x8042A18C`, the node word
/// `0x80832EB0` and the `0x800FC480`/`0x80100200`/`0x80170980` helpers must be
/// valid for this object.
///
/// # Confidence
/// high - both branches, the eight `0x8031D39C` field offsets and the final
/// spawn argument split were read out of the raw words. Ghidra's paired-single
/// reconstruction produced negative displacements and three wrong `+0x1FC`
/// results; the machine code stores `+0xAC..+0xB4` plus the normalised delta times
/// `+0x210` in the open-gate branch.
pub unsafe fn start_jump_from_current_position_8079e310(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    player.set_unk_264(body.pos().x());
    player.set_unk_268(body.pos().y());
    player.set_unk_26c(body.pos().z());

    if call0_ret(0x800F_C810) == 0 {
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        // observed: `r3` is the out vector, `f1` the scale, `r4` the position
        // and `r5` the handle at `+0x240`.
        let sample = crate::platform::guest_fn!(0x800F_C480usize, fn(*mut f32, f32, usize, u32));
        sample(
            point.as_mut_ptr(),
            GlobTbl8031d39c::at(TBL_8031D39C).unk_210(),
            this + 0xAC,
            player.unk_240(),
        );
        player.set_unk_1fc(point[0]);
        player.set_unk_200(point[1]);
        player.set_unk_204(point[2]);
    } else {
        let mut node = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(
            0x8010_0200,
            node.as_mut_ptr() as u32,
            platform::read_u32(0x8042_A18C),
            platform::read_u32(crate::platform::rel(0x8083_2EB0))
        );
        let position = [
            body.pos().x(),
            body.pos().y(),
            body.pos().z(),
        ];
        let mut delta = crate::platform::GuestLocal::new( [
            node[0] - position[0],
            node[1] - position[1],
            node[2] - position[2],
        ]);
        abi_call1!(M_VEC3_NORMALIZE, delta.as_mut_ptr() as u32);
        // 0x8079E3A8..0x8079E404: the target lies `+0x210` (60.0) units from
        // the player towards the node.
        let reach = GlobTbl8031d39c::at(TBL_8031D39C).unk_210();
        player.set_unk_1fc(position[0] + delta[0] * reach);
        player.set_unk_200(position[1] + delta[1] * reach);
        player.set_unk_204(position[2] + delta[2] * reach);
    }

    abi_call3!(crate::platform::rel(0x8079_9960), this, 9, 0xFFFF_FFFF);
    abi_call1!(0x800F_DC80, this);

    let delta = crate::platform::GuestLocal::new( [
        body.pos().x() - player.unk_1fc(),
        body.pos().y() - player.unk_200(),
        body.pos().z() - player.unk_204(),
    ]);
    let scale = GlobTbl8031d39c::at(TBL_8031D39C).unk_18();
    call_f32x3_u32x5(
        0x800F_69F0,
        GlobTbl8031d39c::at(TBL_8031D39C).unk_1ac(),
        GlobTbl8031d39c::at(TBL_8031D39C).unk_1b4() * scale,
        GlobTbl8031d39c::at(TBL_8031D39C).unk_1b8() * scale,
        this as u32,
        (this + 0x1FC) as u32,
        0,
        (GlobTbl8031d39c::at(TBL_8031D39C).unk_1b0() as i16 as i32) as u32,
        delta.as_ptr() as u32,
    );
}

/// Runs the per-frame handler selected by the object's state word `+0x27C`.
///
/// # Original
/// - Ghidra: `FUN_80796850` at `0x80796850` (448 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80796850_FUN_80796850.c`
///
/// # Arguments
/// * `this` - the actor being updated. State word `+0x27C`, position `+0xAC`,
///   `+0xB0`, `+0xB4`, poses `+0x1FC`..`+0x204`, id `+0x22C`, sound/effect
///   handle `+0x29C`, byte `+0x2B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x2B8`, dispatches on `+0x27C` (`0..0xC`, `8` and `>0xC` fall
/// through), then always calls `0x80C55FC0(this->0x29C)` and stores the byte at
/// `0x8042A24E` into `[0x80429F7C]+0x40`.
///
/// # Safety
/// `this` must be the full actor object and the globals `0x8042A18C`,
/// `0x8042A1AC` and `0x80429C30` must be live. The two per-state constants
/// `0x8042D0BC` and `0x8031D5A8` live outside this REL and are read at runtime.
///
/// # Confidence
/// high - the jump table at `0x8081B7D4` gives the case map literally
/// (`0/9/10` and `3/4` share the `0x80796A10` thunk, `8` jumps straight to the
/// tail), and every field offset and constant is read from the words or the
/// table. Case `0xC`'s scale is `0x807D0170 = 0.3`.
pub unsafe fn da_wm_player_init_demo(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    // observed: the clear happens before the switch and both paths keep it.
    player.set_unk_2b8(0);

    match player.unk_27c() as u32 {
        // observed: the two thunks at `0x807968D4` and `0x807969DC` are both a
        // call to `0x80796A10` followed by the tail.
        0 | 3 | 4 | 9 | 10 => {
            abi_call1!(crate::platform::rel(0x8079_6A10), this);
        }
        1 => {
            // unknown: 0x80796CF0 initialises the pose with a mode argument.
            abi_call2!(crate::platform::rel(0x8079_6CF0), this, 0u32);
            abi_call2!(crate::platform::rel(0x8079_9340), this, this + 0xAC);
            // unknown: 0x8079BE80 takes the object's `+0x23C` slot word.
            abi_call2!(
                crate::platform::rel(0x8079_BE80),
                this,
                player.unk_23c() as u32
            );
            // unknown: 0x807970A0 is the per-state tick.
            abi_call1!(crate::platform::rel(0x8079_70A0), this);

            // observed: 0x80100200 projects one id of the current scene into a
            // three-float point ([`crate::engine::globals::get_point_pos_80100200`]).
            let scene = platform::read_u32(0x8042_A18C) as usize;
            let point = crate::platform::GuestLocal::at_frame_unwritten(0x28, [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                scene,
                player.unk_22c()
            );
            // observed: the body copies the three floats into a second stack
            // slot before the second call; the copy has no other reader.
            let copied =
                crate::platform::GuestLocal::at_frame(0x1C, [point[0], point[1], point[2]]);
            let out = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 2]);
            // unknown: 0x80100DA0 resolves the projected point against the
            // actor; its first two words are the result.
            abi_call3!(
                0x8010_0DA0,
                out.as_mut_ptr() as u32,
                this,
                copied.as_mut_ptr() as u32
            );

            let info = platform::read_u32(0x8042_9C30) as usize;
            let info_obj = Obj80429C30::at(info);
            info_obj.set_unk_1b4(out[0]);
            info_obj.set_unk_1b8(out[1]);
            info_obj.set_unk_1c2(1);
        }
        2 => {
            // observed: `+0xB0 - 0x8042D0BC` is computed once, stored to the
            // pose's `+0x200` and to the live position.
            let x = body.pos().x();
            let y = body.pos().y();
            let z = body.pos().z();
            let y = y - platform::read_f32(0x8042_D0BC);
            player.set_unk_2b8(1);
            player.set_unk_1fc(x);
            player.set_unk_204(z);
            player.set_unk_200(y);
            body.pos().set_y(y);
            // unknown: 0x801016B0(queue, 0x14, actor, 0, 0x80) posts a cue.
            abi_call5!(
                0x8010_16B0,
                platform::read_u32(0x8042_A1AC),
                0x14u32,
                this,
                0u32,
                0x80u32
            );
        }
        5 | 6 | 7 => {
            // unknown: 0x8079B300 writes the three-float pose for the state.
            let pose = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0f32; 3]);
            abi_call2!(
                crate::platform::rel(0x8079_B300),
                pose.as_mut_ptr() as u32,
                this
            );
            body.pos().set_x(pose[0]);
            body.pos().set_y(pose[1]);
            body.pos().set_z(pose[2]);
        }
        0xB => {
            // observed: `+0xB0 -= 0x8031D5A8`.
            let step = platform::read_f32(0x8031_D5A8);
            body.pos().set_y(body.pos().y() - step);
        }
        0xC => {
            // observed: `+0xB0 -= 0x807D0170 * 0x8031D5A8`, with
            // 0x807D0170 = 0.3.
            let step = platform::read_f32(crate::platform::rel(0x807D_0170))
                * platform::read_f32(0x8031_D5A8);
            body.pos().set_y(body.pos().y() - step);
        }
        // observed: case 8 and the default jump straight to the tail.
        _ => {}
    }

    // observed: the tail runs for every state, including the unmapped ones.
    abi_call1!(crate::platform::rel(0x80C5_5FC0), player.unk_29c());
    let names = platform::read_u32(0x8042_9F7C) as usize;
    let info_view = DInfo::at(names);
    info_view.set_unk_40(platform::read_u8(0x8042_A24E) as u32);
}

/// Runs the six-step arrival sub-machine stored at `+0x2F4`.
///
/// The body is the peer of the already translated [`run_sub_player_jump_sub_machine_8077d7b0`]: it first
/// bails out with `1` when `0x8079B260` reports no landing site. State `0`
/// counts `+0x2C0` down; state `1` runs the landing probe `0x800F6AB0` and
/// re-arms `+0x2C0` from the signed halfword `0x8031D5B6` once the object drops
/// below `+0xBC`; state `2` waits out that count, calls `0x8079EF00` while
/// `0x80101090` is clear and moves to `3`; state `3` promotes to `4` on either
/// `0x80101090` or a non-zero `0x8079EF10`; state `4` promotes on
/// `0x801010B0`; state `5` waits for `0x800F6AB0`, and while `0x80101090` is
/// clear it transforms `+0x22C` into the scene point, projects it with
/// `0x80100DA0`, publishes the two floats into `[0x80429C30]+0x1B4/+0x1B8`,
/// raises `+0x1C2` and requests scene exit `5`/`60`; state `6` returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8079f040` at `0x8079F040` (512 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f040_FUN_8079f040.c`
///
/// # Arguments
/// * `this` - arrival object; state `+0x2F4`, countdown `+0x2C0`, height
///   `+0xB0`/floor `+0xBC`, anchor `+0x22C`.
///
/// # Returns
/// `1` when `0x8079B260` reports no landing site and when the state machine
/// reaches `6`; `0` for every other state.
///
/// # Side effects
/// Writes the state and countdown words, the `0x80429C30` transition record and
/// the scene-exit requests; may call `0x8079EF00`.
///
/// # Safety
/// `this` must be live; `0x8031D39C` must be readable, `0x8042A18C` must hold
/// the live scene object and `0x80429C30` the live transition record.
///
/// # Confidence
/// high - every arm, guard and store is literal and matches the raw words. The
/// export's nullary `FUN_8079b260()` is correct (its own body never reads `r3`),
/// so `call0_ret` is used. `0x8031D5B6` is `lha` on the `0x8031D39C` table,
/// i.e. a signed halfword. The `0x80100DA0` third argument is the stack copy of
/// the `0x80100200` result, exactly like the `0x80100D90` call in
/// [`run_course_entry_handover_8079f5f0`].
pub unsafe fn run_arrival_state_machine_8079f040(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    if platform::call1(crate::platform::rel(0x8079_B260), this as u32) == 0 {
        return 1;
    }
    match player.unk_2f4() {
        0 => {
            if player.unk_2c0() < 1 {
                player.set_unk_2f4((1) as i32);
            } else {
                let count = player.unk_2c0();
                player.set_unk_2c0(count - 1);
            }
        }
        1 => {
            platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this as u32);
            if body.pos().y() < body.prev_pos().y() {
                player.set_unk_2c0(platform::read_u16(0x8031_D5B6) as i16 as i32);
                player.set_unk_2f4((2) as i32);
            }
        }
        2 => {
            if player.unk_2c0() < 1 {
                if call0_ret(0x8010_1090) == 0 {
                    abi_call1!(crate::platform::rel(0x8079_EF00), this);
                }
                player.set_unk_2f4((3) as i32);
            } else {
                let count = player.unk_2c0();
                player.set_unk_2c0(count - 1);
            }
        }
        3 => {
            if call0_ret(0x8010_1090) != 0 {
                player.set_unk_2f4((4) as i32);
            } else if abi_call1!(crate::platform::rel(0x8079_EF10), this) != 0 {
                player.set_unk_2f4((4) as i32);
            }
        }
        4 => {
            if call0_ret(0x8010_10B0) != 0 {
                player.set_unk_2f4((5) as i32);
            }
        }
        5 => {
            if platform::call1(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this as u32) != 0 {
                if call0_ret(0x8010_1090) == 0 {
                    let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
                    abi_call3!(
                        0x8010_0200,
                        point.as_mut_ptr() as u32,
                        platform::read_u32(0x8042_A18C),
                        player.unk_22c()
                    );
                    let mut projected = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
                    abi_call3!(
                        0x8010_0DA0,
                        projected.as_mut_ptr() as u32,
                        this as u32,
                        point.as_mut_ptr() as u32
                    );
                    let transition = platform::read_u32(0x8042_9C30) as usize;
    let transition_obj = Obj80429C30::at(transition);
                    transition_obj.set_unk_1b4(projected[0]);
                    transition_obj.set_unk_1b8(projected[1]);
                    transition_obj.set_unk_1c2(1);
                    abi_call1!(D_FADER_SET_FADER, 5);
                    abi_call1!(D_FADER_START_FADE_IN, 0x3C);
                }
                player.set_unk_2f4((6) as i32);
            }
        }
        6 => return 1,
        _ => {}
    }
    0
}

/// Snaps the rotation triple to its target and arms the interpolation state.
///
/// # Original
/// - Ghidra: `FUN_807970a0` at `0x807970A0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807970a0_FUN_807970a0.c`
///
/// # Arguments
/// * `this` - course actor; current angles `+0x106..+0x10A`, target angles
///   `+0x1D8..+0x1DC`, per-frame steps `+0x1DE..+0x1E2`, flags `+0x18C`/
///   `+0x228`, interpolation counter `+0x24C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `+0x18C = 1`, `+0x228 = 1`, `+0x24C = 0`, and stores the three
/// `(target - current)` differences divided by the `r9` counter into
/// `+0x1DE`/`+0x1E0`/`+0x1E2` (all zero here).
///
/// # Safety
/// `this` must point at the full rotation/step fields.
///
/// # Confidence
/// medium - every offset, the `extsh` sign extension and the two flag words are
/// literal. The divisors are the `r9` register, which the prologue sets to zero
/// (`li r9,0`) and also stores to `+0x24C`; PowerPC `divw` by zero yields -1
/// for a negative dividend and 0 otherwise (the emulator's rule), so each step
/// is `0xFFFF` or `0`, by the sign of the `extsh`'d difference. The body at `0x80797120` later uses `+0x24C` as the
/// countdown, and the four `sth` stores into the local frame are dead and
/// dropped.
pub unsafe fn arm_rotation_interpolation_807970a0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    // observed: `li r9,0`; `divw rX,rX,r9` is the zero-divisor step computation.
    // The dividend is `extsh` of the difference; `divw` by zero gives -1 for a
    // negative dividend and 0 otherwise.
    let divisor = 0i32;
    let step = |delta: i32| {
        let delta = delta as i16 as i32;
        delta.checked_div(divisor).unwrap_or(if delta < 0 { -1 } else { 0 }) as u16
    };

    let dx = player.unk_1d8() as i16 as i32
        - body.move_angle().x() as i32;
    let dy = player.unk_1da() as i16 as i32
        - body.move_angle().y() as i32;
    let dz = player.unk_1dc() as i16 as i32
        - body.move_angle().z() as i32;

    player.set_unk_18c(1);
    player.set_unk_24c(0);
    player.set_unk_1e2(step(dz));
    player.set_unk_1e0(step(dy));
    player.set_unk_1de(step(dx));
    player.set_unk_228((1) as i32);
}

/// Selects a rotation preset from the `0x8031D39C` table and dispatches it.
///
/// # Original
/// - Ghidra: `FUN_80799960` at `0x80799960` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80799960_FUN_80799960.c`
///
/// # Arguments
/// * `this` - live actor; model object pointer `+0x1D0`, preset word `+0x250`.
/// * `index` - row of the `0x8031D39C` preset table (stride `0xC`); the row's
///   `+0x298` selector and `+0x29C`/`+0x2A0` floats are used.
/// * `forced` - `0xFFFFFFFF` means "use the row's selector"; any other value is
///   stored directly, and `2` additionally forces the two floats to
///   `0x8031D650`/`0x8031D654`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the selector to `+0x250` and, when it changed, calls virtual slot
/// `+0x5C` of the model's vtable with `(f1, f2, f3 = 0.0, model, selector)`.
///
/// # Safety
/// `this`, `this+0x1D0` and the model vtable must be live; `index` must name a
/// valid row.
///
/// # Confidence
/// high - the row stride, table offsets (record 0 matches the `0x8031D634`
/// selector and `0x8031D638`/`0x8031D63C` floats used by `restart_model_animation_807999d0`), the
/// `-1`/`2` sentinels, the two override constants and the `+0x5C` dispatch are
/// all literal in the raw words.
pub unsafe fn set_player_animation_80799960(this: usize, index: u32, forced: u32) {
    let player = DaWmPlayer::at(this);
    let record = 0x8031_D39C + index as usize * 0xC;
    let mut first = Rec80799960Record::at(record).unk_29c();
    let mut second = Rec80799960Record::at(record).unk_2a0();
    let previous = player.unk_250() as u32;

    if forced == 0xFFFF_FFFF {
        player.set_unk_250((Rec80799960Record::at(record).unk_298()) as i32);
    } else {
        player.set_unk_250((forced) as i32);
        if forced == 2 {
            first = platform::read_f32(0x8031_D650);
            second = platform::read_f32(0x8031_D654);
        }
    }

    let selector = player.unk_250() as u32;
    if previous == selector {
        return;
    }
    let model = player.unk_1d0() as usize;
    let function = ptr_at(ptr_at(model) + 0x5C);
    call_f32x3_u32x2(
        function,
        first,
        second,
        platform::read_f32(crate::platform::rel(0x807D_0160)),
        model as u32,
        selector,
    );
}

/// Decides whether the actor may run its goal check this frame.
///
/// # Original
/// - Ghidra: `FUN_8079b1d0` at `0x8079B1D0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079b1d0_FUN_8079b1d0.c`
///
/// # Arguments
/// * `this` - actor; selector word `+0x27C`.
///
/// # Returns
/// `1` when the selector is `5`, when the save object's `+0x370` mode is `1`,
/// or when the `0x800FB2D0(0)` gate returns zero; otherwise `0`.
///
/// # Side effects
/// None; only reads.
///
/// # Safety
/// `0x80429F7C` must hold a live save object.
///
/// # Confidence
/// high - both comparisons, the global pointer and the gate call are literal.
pub unsafe fn is_state_5_or_flag_370_or_check_clear_8079b1d0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let save = platform::read_u32(0x8042_9F7C) as usize;
    let mut early = 0u32;
    if (player.unk_27c() as u32) == 5 || Rec8079b1d0Save::at(save).unk_370() == 1 {
        early = 1;
    }
    if early != 0 || abi_call1!(0x800F_B2D0, 0) == 0 {
        1
    } else {
        0
    }
}

/// Clears the two effect latches and re-runs the world-map course sync.
///
/// # Original
/// - Ghidra: `FUN_8079be80` at `0x8079BE80` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079be80_FUN_8079be80.c`
///
/// # Arguments
/// * `this` - world-map actor; latches `+0x25A`/`+0x25B`, sound object
///   `+0x29C`, course node `+0x22C`, saved node `+0x25C`, argument `+0x260`.
/// * `kind` - third argument forwarded to [`check_proximity_flags_8079bf00`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears both latch bytes, clears sound flags `4` and `8` on the `+0x29C`
/// object through `0x80C561E0`, copies `+0x22C` to `+0x25C`, stores `kind` at
/// `+0x260`, then calls [`check_proximity_flags_8079bf00`] with `(this, +0x22C, kind)`.
///
/// # Safety
/// `this` and the `+0x29C` sound object must be live.
///
/// # Confidence
/// high - every offset and both `0x80C561E0` flag pairs are literal; the direct
/// [`check_proximity_flags_8079bf00`] call is the same body reached by `bl 0x8079BF00`.
pub unsafe fn reset_proximity_latches_8079be80(this: usize, kind: u32) {
    let player = DaWmPlayer::at(this);
    player.set_unk_25a(0);
    player.set_unk_25b(0);
    abi_call3!(crate::platform::rel(0x80C5_61E0), player.unk_29c(), 4, 0);
    abi_call3!(crate::platform::rel(0x80C5_61E0), player.unk_29c(), 8, 0);
    player.set_unk_25c(player.unk_22c());
    player.set_unk_260(kind);
    abi_call3!(
        crate::platform::rel(0x8079_BF00),
        this,
        player.unk_22c(),
        kind
    );
}

/// Sets the save mode to `3` and re-selects the current world when needed.
///
/// # Original
/// - Ghidra: `FUN_8079f4b0` at `0x8079F4B0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079f4b0_FUN_8079f4b0.c`
///
/// # Arguments
/// None; the body reads the scene at `0x8042A18C` and the save object at
/// `0x80429F7C`.
///
/// # Returns
/// Nothing (the export declares `void`; the tail call's `r3` is discarded).
///
/// # Side effects
/// Indexes the byte table `0x807D0240` with `scene + 0x3388 & 0xFF`. When the
/// entry is not `10`, stores the save mode `3` at `+0x370` and tail-calls
/// `0x80102690(entry & 0xFF, 0, 0)`.
///
/// # Safety
/// The scene cell `0x8042A18C` and the save cell `0x80429F7C` must be live.
///
/// # Confidence
/// high - Ghidra's `halt_baddata` is the `b 0x80102690` tail call at
/// `0x8079F4F0`; the `rlwinm` pair is `(x & 0xFF) * 4`, the table entries are
/// `4,4,5,5,7,7,10,10,10,10` and `0x80102690(world, 0, 0)` is the same selector
/// used by `d_world_select_execute_state_decision_anime_end_wait`.
pub unsafe fn set_save_mode_and_reselect_world_8079f4b0() {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = world_scene.unk_3388() as usize & 0xFF;
    let entry = platform::read_u32(crate::platform::rel(TBL_807D0240) + index * 4);
    if entry == 10 {
        return;
    }
    let save = platform::read_u32(0x8042_9F7C) as usize;
    Rec8079f4b0Save::at(save).set_unk_370(3);
    abi_call3!(D_SC_W_MAP_SET_NEXT_WORLD_SCENE, entry & 0xFF, 0, 0);
}

/// Applies one course-tree node value, either from the `+0x23C` override or by
/// querying `0x800FC1F0`.
///
/// The point record at `+0x22C` is resolved with `0x80100200`; for kind `6` the
/// fourth argument is the node's own `+0x23C` word, otherwise `0x800FC1F0`
/// supplies it from the caller's record. The three floats and that argument are
/// then handed to [`apply_value_from_source_8079b060`].
///
/// # Original
/// - Ghidra: `FUN_8079afb0` at `0x8079AF_B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079afb0_FUN_8079afb0.c`
///
/// # Arguments
/// * `this` - course-tree node: handle `+0x22C`, override `+0x23C`.
/// * `source` - caller's record, forwarded to `0x800FC1F0` and to
///   [`apply_value_from_source_8079b060`] (whose `+4` float is the value in states 5/6).
/// * `kind` - selector; `6` bypasses the `0x800FC1F0` query.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One resolve call, one optional query call and one apply call.
///
/// # Safety
/// The scene `0x8042A18C` must be live and `source` must be a readable record.
///
/// # Confidence
/// medium - the branch, the register order and the stack copy are literal; the
/// contracts of `0x800FC1F0` and `0x80100200` are inferred from their other
/// call sites.
pub unsafe fn apply_course_node_value_8079afb0(this: usize, source: usize, kind: i32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C);
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        point.as_mut_ptr() as u32,
        scene,
        player.unk_22c()
    );

    // observed: the three floats are copied into a second contiguous stack block
    // that both downstream calls receive.
    let mut applied = crate::platform::GuestLocal::new( *point);
    let argument = if kind == 6 {
        player.unk_23c() as u32
    } else {
        // unknown: 0x800FC1F0(record, source) returns the fourth argument.
        abi_call2!(D_WM_LIB_GET_POINT_DIR, applied.as_mut_ptr() as u32, source)
    };

    crate::platform::in_frame(crate::platform::rel(0x8079_B060u32), || apply_value_from_source_8079b060(this, applied.as_mut_ptr() as u32, source, argument));
}

/// Finds the current node in the scene's two-entry record table and selects it.
///
/// Walks `0x800FC7F0`'s gate, then scans records `0..0x807CEBC4` with
/// `0x800BBC10(manager, world, index, &record)`; the first record whose second
/// word equals `+0x22C` is selected by writing its index to the manager's
/// `+0x9C`.
///
/// # Original
/// - Ghidra: `FUN_8079b260` at `0x8079B2_60` (152 bytes), declared `void` but
///   `r3` is set on both exits.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b260_FUN_8079b260.c`
///
/// # Arguments
/// * `this` - node record; only `+0x22C` is compared. The argument arrives in
///   `r3` and is recovered from the `_savegpr` pair at `0x8079B270`.
///
/// # Returns
/// `1` when a matching record was selected, `0` otherwise.
///
/// # Side effects
/// Writes `manager + 0x9C` on a match.
///
/// # Safety
/// `0x80429F7C` must hold the live manager; the table at `0x807CEBC4` bounds
/// the scan.
///
/// # Confidence
/// high - the loop bound (`0x807CEBC4 = 2`), the `record[1]` comparison and both
/// exit constants are literal; the `0x802DCD74`/`0x802DCDC0` calls are the
/// `_savegpr`/`_restgpr` pair and are not emitted.
pub unsafe fn find_and_select_node_record_8079b260(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    if call0_ret(0x800F_C7F0) == 0 {
        return 0;
    }

    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let count = platform::read_i32(crate::platform::rel(0x807C_EBC4));
    let world = platform::read_u8(0x8042_A24D) as u32;
    let key = player.unk_22c();

    let mut index = 0i32;
    while index < count {
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call4!(
            D_INFO_GET_MAP_ENEMY_INFO,
            manager,
            world,
            index as u32,
            record.as_mut_ptr() as u32
        );
        if record[1] == key {
            Rec8079b260Manager::at(manager).set_unk_9c(index as u32);
            return 1;
        }
        index += 1;
    }

    0
}

/// Resolves the node's `W1X0` handle, copies its position and refreshes the chain.
///
/// Looks the `0x8081B874` ("W1X0") name up with `0x801002C0`, stores the handle
/// at `+0x22C`, resolves the handle's point into `+0xAC..+0xB4` with
/// `0x80100200`, pushes the handle through [`switch_anchor_handle_80781cb0`] for every node of the
/// `+0x184` chain, sets the two `+0x288`/`+0x28C` flags and the `+0x238` copy,
/// and finally calls `0x80797190`.
///
/// # Original
/// - Ghidra: `FUN_8079b5b0` at `0x8079B5_B0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b5b0_FUN_8079b5b0.c`
///
/// # Arguments
/// * `this` - course-tree node: handle `+0x22C`, position `+0xAC..+0xB4`,
///   child chain `+0x184`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the handle, the position, three flags and every child's `+0x1F4`
/// (through [`switch_anchor_handle_80781cb0`]); calls `0x80797190`.
///
/// # Safety
/// The scene `0x8042A18C` and every node of the `+0x184` chain must be live.
///
/// # Confidence
/// high - the name lookup, the three float stores, the chain walk and all four
/// constant words are literal; the string at `0x8081B874` is the 4-byte tag
/// `W1X0`.
pub unsafe fn move_player_to_w1x0_node_8079b5b0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A18C);
    let handle = abi_call2!(DA_WM_MAP_GET_INDEX, scene, crate::platform::rel(0x8081_B874u32));
    player.set_unk_22c(handle);

    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(0x8010_0200, point.as_mut_ptr() as u32, scene, handle);
    body.pos().set_x(point[0]);
    body.pos().set_y(point[1]);
    body.pos().set_z(point[2]);

    let mut child = player.unk_184() as usize;
    while child != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8078_1CB0u32), || switch_anchor_handle_80781cb0(child, handle));
        child = Rec8079b5b0Child::at(child).unk_184() as usize;
    }

    player.set_unk_288((1) as i32);
    player.set_unk_28c(1);
    player.set_unk_238(handle);
    crate::platform::in_frame(crate::platform::rel(0x8079_7190u32), || da_wm_player_undef_80904810(this));
}

/// Tests the node's handle against the `0x400` or `0x800` scene probes.
///
/// Both probes go through the current scene record
/// (`scene + scene[+0x338C] * 0x16518 + 0x3394`) with the node's `+0x22C` word;
/// the second is only tried when the first misses.
///
/// # Original
/// - Ghidra: `FUN_8079b660` at `0x8079B6_60` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b660_FUN_8079b660.c`
///
/// # Arguments
/// * `this` - node record; only `+0x22C` is read.
///
/// # Returns
/// `1` when either probe succeeds, else `0`.
///
/// # Side effects
/// None beyond the two queries.
///
/// # Safety
/// The scene `0x8042A18C` must be live.
///
/// # Confidence
/// high - the `0x16518` stride is the `lis 0x1` / `addi 0x6518` pair, both probe
/// constants are literal, and the two results fold exactly as the raw branches
/// show; the same expression is already used by [`check_node_name_prefix_80799860`].
pub unsafe fn test_node_probe_flags_8079b660(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let base = scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394;
    let handle = player.unk_22c();

    if abi_call3!(0x800F_57C0, base, handle, 0x400) != 0 {
        return 1;
    }
    (abi_call3!(0x800F_57C0, base, handle, 0x800) != 0) as u32
}

/// Tests whether the node's name is the `F001` tag in the second world's first map.
///
/// Returns `0` unless the world byte `0x8042A24D` is `2` and the map byte
/// `0x8042A24E` is `1`. In that case the node's name is fetched with
/// `0x800F56B0` and compared against the 4-byte tag `0x8081B87C` ("F001").
///
/// # Original
/// - Ghidra: `FUN_8079b720` at `0x8079B7_20` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b720_FUN_8079b720.c`
///
/// # Arguments
/// * `this` - node record; only `+0x22C` is read.
///
/// # Returns
/// `1` when the name equals the tag, else `0`.
///
/// # Side effects
/// None beyond the two calls.
///
/// # Safety
/// The scene `0x8042A18C` must be live and `0x800F56B0` must return a readable
/// name pointer.
///
/// # Confidence
/// high - both `cmpli` gates, the scene stride and the `memcmp`-shaped
/// `0x802E1BD0(name, tag, 4)` call are literal; the tag bytes are `F001`.
pub unsafe fn da_wm_player_undef_80908_da0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    if platform::read_u8(0x8042_A24D) != 2 || platform::read_u8(0x8042_A24E) != 1 {
        return 0;
    }

    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let base = scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394;
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, base, player.unk_22c());

    (abi_call3!(0x802E_1BD0, name, crate::platform::rel(0x8081_B87Cu32), 4) == 0) as u32
}

/// Returns the nearby target whose virtual `+0x78` radius exceeds the distance.
///
/// Resolves the node's `+0x230` key with [`find_enemy_by_node_key_8079bac0`], builds two ground
/// planes (`{x, 0, z}` from `+0xAC`/`+0xB4` of each object) around the singleton
/// at `0x807D0160`, measures them with `0x801C1650` plus the `0x802BE470`
/// square root, and keeps the target only when that distance is below the
/// target's own `+0x60`-vtable slot `+0x78`.
///
/// # Original
/// - Ghidra: `FUN_8079ba00` at `0x8079BA_00` (192 bytes); the `ldexpf` and
///   `unaff_GQR0` lines are `psq_st`/`psq_l` f31 save/restore noise.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ba00_FUN_8079ba00.c`
///
/// # Arguments
/// * `this` - node record: key `+0x230`, position `+0xAC`/`+0xB4`.
///
/// # Returns
/// The resolved target object, or `0` when none is in range.
///
/// # Side effects
/// One scan (`find_enemy_by_node_key_8079bac0`), one distance call and one virtual call.
///
/// # Safety
/// The resolved target must be a live actor with a vtable at `+0x60`; the
/// `0x801C1650` scratch plane must stay writable.
///
/// # Confidence
/// high - the two planes, the `0` y fills and the `fcmpu`/`bc 4,0` test are read
/// from the words; `actor_method0_f32` is the established wrapper for this
/// `+0x60`/float-return shape.
pub unsafe fn find_nearby_target_8079ba00(this: usize) -> usize {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let target = crate::platform::in_frame(crate::platform::rel(0x8079_BAC0u32), || find_enemy_by_node_key_8079bac0(this as u32, player.unk_230() as usize));
    if target == 0 {
        return 0;
    }

    // observed: 0x807D0160 is the 0.0f32 constant used as the missing y.
    let zero = platform::read_u32(crate::platform::rel(0x807D_0160));
    let mut probe = crate::platform::GuestLocal::new( [0u32; 3]);
    probe[0] = body.pos().x().to_bits();
    probe[1] = zero;
    probe[2] = body.pos().z().to_bits();

    let mut other = crate::platform::GuestLocal::new( [0u32; 3]);
    other[0] = RecFindNearbyTargetTarget::at(target).unk_ac();
    other[1] = zero;
    other[2] = RecFindNearbyTargetTarget::at(target).unk_b4();

    // observed: 0x801C1650 returns the squared distance in f1, and
    // 0x802BE470 (a square root) takes it straight from f1.
    let squared = call_u32x2_f32(0x801C_1650, probe.as_mut_ptr() as u32, other.as_ptr() as u32);
    let distance = call_f32_f32(MATH_FLOAT_SQRT, squared);
    let radius = actor_method0_f32(target, 0x78);

    if distance < radius {
        target
    } else {
        0
    }
}

/// Samples a route node's position and lifts the Y axis when the node is solid.
///
/// # Original
/// - Ghidra: `FUN_8079bb60` at `0x8079BB60` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079bb60_FUN_8079bb60.c`
/// - Raw words: `lis r4,0x8043` + `lwz r31,-0x5E74(r4)`; `bl 0x80100200` with
///   `r3=r1+8`, `r4=scene`, `r5=node`; three `lfs` + `stfs` into `r29+0/4/8`;
///   `lwz r3,0x338C(r31)`, `mullw r0,r3,0x16518`, `add r3,r31,r0`,
///   `addi r3,r3,0x3394`, `bl 0x800F57A0(table, node, 0x800)`;
///   `lfs f1,4(r29)` + `lfs f0,0x164(0x807D)` + `fadds` + `stfs`.
///
/// # Arguments
/// * `out` - destination for the three sampled floats.
/// * `_unused` - incoming `r4`; the routine overwrites it with the scene
///   pointer before its first use, so there is no live second argument there.
/// * `node` - route node handed to `0x80100200` and `0x800F57A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out..out+8`. When the `0x800F57A0` mask test succeeds it adds
/// `15.0` (`0x807D0164`) to `out[1]`, read back from memory as the original
/// does.
///
/// # Safety
/// `out` must be three writable floats and the scene must be live.
///
/// # Confidence
/// high - the offsets, the `0x16518` record stride, the `0x800` mask and the
/// `15.0` constant are all literal.
pub unsafe fn sample_node_position_8079bb60(out: usize, _unused: u32, node: u32) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        position.as_mut_ptr() as u32,
        scene,
        node
    );
    crate::game::layouts::Vec3 { addr: out as u32 }.set_x(position[0]);
    crate::game::layouts::Vec3 { addr: out as u32 }.set_y(position[1]);
    crate::game::layouts::Vec3 { addr: out as u32 }.set_z(position[2]);
    let table = scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394;
    if abi_call3!(0x800F_57A0, table, node, 0x800) != 0 {
        platform::write_f32(
            out + 0x04,
            crate::game::layouts::Vec3 { addr: out as u32 }.y() + platform::read_f32(crate::platform::rel(0x807D_0164)),
        );
    }
}

/// Mirrors three scene sub-mode words into the `0x80832EB8` status table.
///
/// # Original
/// - Ghidra: `FUN_8079bd50` at `0x8079BD50` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079bd50_FUN_8079bd50.c`
/// - Raw words: `lwz r5,-0x6084(0x8043)`; `lwz r0,4/8/0xC(0x80354E60)` as
///   indices; `lwz r8,0x388/0x38C/0x390(r5)`; `cmpi r8,3`; `rlwinm r0,r0,2`;
///   `stwx r8,r3,r0` (value) else `stwx r4,r3,r0` with `r4=0`, base
///   `0x80832EB8`.
///
/// # Arguments
/// None; everything is read from the globals.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `3` (the observed sub-mode value) or `0` into
/// `0x80832EB8 + index[0..3] * 4`, where the indices are
/// `*(0x80354E64)`, `*(0x80354E68)` and `*(0x80354E6C)`.
///
/// # Safety
/// The table and the three index words must be writable/readable.
///
/// # Confidence
/// high - the three unrolled iterations are byte-identical apart from the
/// `+4` displacement step in both the source object and the index array.
pub unsafe fn da_wm_player_init_ply_connect_stage() {
    let state = platform::read_u32(0x8042_9F7C) as usize;
    for i in 0..3 {
        let value = WmIntCell::at(state + DInfo::OFFSET_UNK_388 + i * 4).value();
        let slot = GlobTbl80354e64::at(TBL_80354E64).unk_0(i) as usize;
        platform::write_u32(
            crate::platform::rel(0x8083_2EB8) + slot * 4,
            if value == 3 { 3 } else { 0 },
        );
    }
}

/// Re-initialises an object from another of the same shape (`+0x2E0` state copy).
///
/// # Original
/// - Ghidra: `FUN_8079c230` at `0x8079C230` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079c230_FUN_8079c230.c`
/// - Raw words: `li r0,0x12` + `stw r0,0x2E0(r3)`; three `lfs`/`stfs` pairs at
///   `+0xAC/+0xB0/+0xB4`; three `lha`/`sth` pairs at `+0x100/+0x102/+0x104`;
///   `bl 0x80100200` with `r3=r1+8`, `r4=scene`, `r5=*(r3+0x22C)`; six
///   `lfs`/`stfs` into `+0x1FC/+0x200/+0x204`.
///
/// # Arguments
/// * `this` - object being re-initialised.
/// * `source` - object copied from; only the listed fields are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `+0x2E0`, copies position and the three `s16` angles, and
/// re-samples the `+0x22C` node through `0x80100200` into `+0x1FC`.
///
/// # Safety
/// Both objects must be live; `this` writable.
///
/// # Confidence
/// high - the field list and the sampling call are literal; the `lha`/`sth`
/// pairs reproduce exactly through `read_u16`/`write_u16`.
pub unsafe fn copy_state_from_source_8079c230(this: usize, source: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    player.set_unk_2e0(0x12);
    body.pos().set_x(RecCopyStateFromSourceSource::at(source).unk_ac());
    body.pos().set_y(RecCopyStateFromSourceSource::at(source).unk_b0());
    body.pos().set_z(RecCopyStateFromSourceSource::at(source).unk_b4());
    body.angle().set_x((RecCopyStateFromSourceSource::at(source).unk_100()) as i16);
    body.angle().set_y((RecCopyStateFromSourceSource::at(source).unk_102()) as i16);
    body.angle().set_z((RecCopyStateFromSourceSource::at(source).unk_104()) as i16);
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        position.as_mut_ptr() as u32,
        platform::read_u32(0x8042_A18C),
        player.unk_22c()
    );
    player.set_unk_1fc(position[0]);
    player.set_unk_200(position[1]);
    player.set_unk_204(position[2]);
}

/// Spawns an effect at the current scene and posts its two byte parameters.
///
/// # Original
/// - Ghidra: `FUN_8079ee70` at `0x8079EE70` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079ee70_FUN_8079ee70.c`
/// - Raw words: `lis r7,0x8043` + `lwz r31,-0x5D94(r7)`, `mr r28,r4`,
///   `mr r29,r5`, `mr r30,r6`; `bl 0x80100AA0` with the untouched `r3`;
///   `mr r4,r3` then `bl 0x80103390(manager, handle, r28, 0, 0)`;
///   `lfs f1,0x160(0x807D)` + `lwz r3,-0x5D84(0x8043)` + `li r4,8` +
///   `mr r5,r29` + `mr r6,r30` + `bl 0x80105060`.
///
/// # Arguments
/// * `this` - forwarded to `0x80100AA0` in `r3` (the callee returns a handle).
/// * `first` - third argument of `0x80103390`.
/// * `second` - fourth argument of `0x80105060` (`r5`).
/// * `third` - fifth argument of `0x80105060` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two effect-manager calls: `0x80103390` on `0x8042A26C` and `0x80105060` on
/// `0x8042A27C` with kind `8` and the `0.0` scalar.
///
/// # Safety
/// The two effect managers must be initialised.
///
/// # Confidence
/// high - both call shapes and the `0.0` constant are literal; `0x80105060`
/// takes the same `(lfs`-loaded constant, manager, kind, a, b) shape the other
/// translated sites use, so the float is passed as the promoted `f64` those
/// sites already assume.
pub unsafe fn spawn_effect_and_play_sound_8079ee70(this: u32, first: u32, second: u32, third: u32) {
    let handle = abi_call1!(0x8010_0AA0, this);
    abi_call5!(
        D_WM_EFFECT_MANAGER_PLAY_EFFECT,
        platform::read_u32(0x8042_A26C),
        handle,
        first,
        0,
        0
    );
    call_f64_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807D_0160)) as f64,
        platform::read_u32(0x8042_A27C),
        8,
        second,
        third,
    );
}

/// Selects the connection side from a bit field after a timed ramp.
///
/// While `active` is non-zero and the counter `+0x300` is still at most `30`,
/// the counter is incremented and the side word `+0x288` is taken from
/// `+0x259`; otherwise it is taken from `+0x258` without touching the counter.
/// Bit `0` selects side `0`, bit `1` side `1`, bit `2` side `2`, and bit `3`
/// side `3`; when none is set the word is left alone.
///
/// # Original
/// - Ghidra: `FUN_80796cf0` at `0x80796CF0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80796cf0_FUN_80796cf0.c`
///
/// # Arguments
/// * `this` - object; counter `+0x300`, side word `+0x288`, masks `+0x258`/`+0x259`.
/// * `active` - non-zero enables the `+0x259` ramp.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May increment `+0x300` and write the side word `+0x288`.
///
/// # Safety
/// `this` must point at the writable mask/counter fields.
///
/// # Confidence
/// high - `cmpi r4,30` + `bc 4,1` is "branch if count <= 30", so the increment
/// path is `active != 0 && count < 0x1F` exactly as Ghidra prints; the two
/// identical bit ladders and the `beqlr` fall-through are literal.
pub unsafe fn da_wm_player_undef_80904370(this: usize, active: i32) {
    let player = DaWmPlayer::at(this);
    let bits = if active != 0 && player.unk_300() < 0x1F {
        let bits = player.unk_259();
        player.set_unk_300(player.unk_300() + 1);
        bits
    } else {
        player.unk_258()
    };

    if bits & 1 != 0 {
        player.set_unk_288((0) as i32);
    } else if bits & 2 != 0 {
        player.set_unk_288((1) as i32);
    } else if bits & 4 != 0 {
        player.set_unk_288((2) as i32);
    } else if bits & 8 != 0 {
        player.set_unk_288((3) as i32);
    }
}

/// Advances the course actor's ride anchor and settles it on arrival.
///
/// Builds the anchor position from the spawned actor at `+0x2A0` with a `60.0`
/// height bias, arms the audio anchor and effect record, forces state `5` when
/// the `+0x250` word is `5` and the `+0xEC` speed is negative, and on a
/// successful `0x8079F320` probe places the actor, copies `+0x230` to `+0x22C`
/// and runs [`record_map_object_position_and_enter_state_eight_807986b0`].
///
/// # Original
/// - Ghidra: `FUN_807985c0` at `0x807985C0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807985c0_FUN_807985c0.c`
///
/// # Arguments
/// * `this` - course actor; anchor object `+0x2A0`, mode `+0x250`, speed `+0xEC`,
///   ids `+0x22C`/`+0x230`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the audio/effect bookkeeping, may write state `5`, and on arrival moves
/// the actor and reinstalls its ride effect.
///
/// # Safety
/// `this` must be live, `+0x2A0` a valid actor with a readable `+0xAC..+0xB4`
/// position, and the audio manager initialised.
///
/// # Confidence
/// high - the `60.0` `+0x1A4` bias, the `0.0` comparisons, the `1, 1, 0` flag
/// triple and the `+0x230 -> +0x22C` copy are literal. `0x8006CC00` is emitted
/// as `call0` per this file's convention (the raw `r3` still holds `this`), and
/// the `0x8079AFB0`/`0x8079F320`/`0x807980F0` call shapes match their
/// already-translated bodies.
pub unsafe fn advance_ride_anchor_807985c0(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let anchor = player.unk_2a0() as usize;
    let anchor_obj = WmPlayerUnk2a0::at(anchor);
    let point = crate::platform::GuestLocal::new( [
        anchor_obj.unk_ac(),
        anchor_obj.unk_b0() + platform::read_f32(crate::platform::rel(0x807D_01A4)),
        anchor_obj.unk_b4(),
    ]);

    platform::call1(D_BASE_ACTOR_CALC_SPEED, this as u32);
    abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
    crate::platform::in_frame(crate::platform::rel(0x8079_AFB0u32), || apply_course_node_value_8079afb0(this, point.as_ptr() as usize, 6));

    if (player.unk_250() as u32) == 5
        && body.speed().y() < platform::read_f32(crate::platform::rel(0x807D_0160))
    {
        set_player_animation_80799960(this, 5, 0xFFFF_FFFF);
    }

    if crate::platform::in_frame(crate::platform::rel(0x8079_F320u32), || check_collision_allowed_at_position_8079f320(this, point.as_ptr() as usize)) != 0 {
        let zero = platform::read_f32(crate::platform::rel(0x807D_0160));
        crate::platform::in_frame(crate::platform::rel(0x8079_80F0u32), || place_course_actor_807980f0(
            this,
            point.as_ptr() as usize,
            zero,
            zero,
            1,
            1,
            0,
        ));
        player.set_unk_22c(player.unk_230());
        crate::platform::in_frame(crate::platform::rel(0x8079_86B0u32), || record_map_object_position_and_enter_state_eight_807986b0(this));
    }
}

/// Applies the ride mode's speed and angle limits to the actor.
///
/// Modes `2..=5` solve the motion limit through `0x800FDF90` with the `7.0`
/// coefficient and install `-7.0`/`-20.0` as the two direction limits. Mode `0`
/// uses `0.5 * 7.0 = 3.5` as the forward speed with a zero angle, and mode `1`
/// uses `-0.5 * 7.0 = -3.5` for both the speed and the second angle. Other modes
/// are ignored.
///
/// # Original
/// - Ghidra: `FUN_80798e20` at `0x80798E20` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80798e20_FUN_80798e20.c`
///
/// # Arguments
/// * `this` - actor; speed `+0xEC`, angles `+0x10C`/`+0x114`/`+0x118`, ids
///   `+0x22C`/`+0x230`.
/// * `mode` - motion mode.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to four float fields on `this`.
///
/// # Safety
/// `this` must be live and the main.dol transform block at `0x8031D39C` loaded.
///
/// # Confidence
/// high - `param_2 - 2U < 4` is the unsigned `2..=5` range; the `7.0` coefficient
/// at `0x8031D3A0`, `-7.0` at `0x8031D3A8`, `-20.0` at `0x8031D3AC`, `0.5` at
/// `0x807D01BC` and `-0.5` at `0x807D01C0` were read from the images. Mode `0`
/// stores the bias constant (not the product) at `+0x118`, as the raw `stfs r2`
/// shows. Signature used by `FUN_80799200`: `set_motion_by_direction_80798e20(this: usize, mode: i32)`.
pub unsafe fn set_motion_by_direction_80798e20(this: usize, mode: i32) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    if (mode as u32).wrapping_sub(2) < 4 {
        // observed: 0x800FDF90 returns a single-precision motion limit in f1.
        let solve = crate::platform::guest_fn!(0x800F_DF90usize, fn(f32, u32, u32, u32) -> f32);
        let limit = solve(
            platform::read_f32(0x8031_D3A0),
            this as u32,
            player.unk_22c(),
            player.unk_230(),
        );
        body.set_forward_speed(limit);
        body.set_gravity(platform::read_f32(0x8031_D3A8));
        body.speed().set_y(platform::read_f32(crate::platform::rel(0x807D_0160)));
        body.set_fall_speed_limit(platform::read_f32(0x8031_D3AC));
    } else if mode == 0 {
        let zero = platform::read_f32(crate::platform::rel(0x807D_0160));
        body.set_forward_speed(zero);
        body.set_gravity(zero);
        body.speed().set_y(platform::read_f32(crate::platform::rel(0x807D_01BC)) * platform::read_f32(0x8031_D3A0));
        body.set_fall_speed_limit(zero);
    } else if mode == 1 {
        let zero = platform::read_f32(crate::platform::rel(0x807D_0160));
        body.set_forward_speed(zero);
        body.set_gravity(zero);
        let speed = platform::read_f32(crate::platform::rel(0x807D_01C0)) * platform::read_f32(0x8031_D3A0);
        body.speed().set_y(speed);
        body.set_fall_speed_limit(speed);
    }
}

/// Re-initialises the mode-dependent course state of the `W1X0` node.
///
/// Clears `+0x284`, applies the `0x807D0178` mode table to the node
/// (`0x807D0178[0..4] = {3, 2, 4, 5}`), clears the child byte `+0x6C` of the
/// record at `+0x29C`, arms the `0x80774FA0` effect with the mode's key
/// (`3/2/4/5`), then stores [`map_state_word_to_effect_id_807972e0`]'s result in `+0x240` and sets
/// `+0x228 = 6`.
///
/// # Original
/// - Ghidra: `FUN_80797190` at `0x8079_7190` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80797190_FUN_80797190.c`
/// - Raw words: `lis r4,0x807D` + `addi r4,r4,0x178` is the `0x807D0178`
///   table; `rlwinm r0,r0,2,0,29` + `lwzx` is `table[*(this + 0x288)]`;
///   `lwz r3,-0x5E74(r3)` is the scene `0x8042A18C`; the four arms pass
///   `li r5,3/2/4/5`; `stw r0,0x228(r30)` is the final state `6`.
///
/// # Arguments
/// * `this` - `W1X0` course node: mode `+0x288`, handle `+0x22C`, record
///   `+0x29C`, effect `+0x230`/`+0x240`, state `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80798CC0(this, mode_value)`, `0x80774FA0` and [`map_state_word_to_effect_id_807972e0`];
/// writes `+0x284`, `+0x230`, `+0x240`, `+0x228` and the record's `+0x6C`.
///
/// # Safety
/// `this`, the record at `+0x29C` and the scene at `0x8042A18C` must be live.
///
/// # Confidence
/// high - the table, the four keys, the `+0x6C` byte and the two state writes
/// are literal; `0x80798CC0` officially takes `(this, mode)`, but its translated
/// body ignores the second argument, so it is called by address to keep `r4`.
pub unsafe fn da_wm_player_undef_80904810(this: usize) {
    let player = DaWmPlayer::at(this);
    let mode = player.unk_288();
    player.set_unk_284(0);
    abi_call2!(
        crate::platform::rel(0x8079_8CC0),
        this,
        platform::read_u32(crate::platform::rel(TBL_807D0178) + mode as u32 as usize * 4)
    );

    let scene = platform::read_u32(0x8042_A18C);
    let record = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(record);
    member_29c.set_unk_6c(0);

    let key = match mode {
        0 => Some(3u32),
        1 => Some(2u32),
        2 => Some(4u32),
        3 => Some(5u32),
        _ => None,
    };
    if let Some(key) = key {
        let effect = crate::platform::in_frame(crate::platform::rel(0x8077_4FA0u32), || get_point_link_field_4c_80774fa0(scene as usize, player.unk_22c(), key));
        player.set_unk_230(effect);
        player.set_unk_240(key);
    }

    let state = map_state_word_to_effect_id_807972e0(this);
    player.set_unk_240(state);
    player.set_unk_228((6) as i32);
}

/// Resolves the neighbour node id the route ring reports for `(node, kind)`.
///
/// Validates the scene with `0x80772280`/`0x80772370`, resolves the record with
/// `0x80772300`, then walks the ring up to six links per step, preferring a
/// candidate whose id satisfies `0x80775150`/`0x8079A4B0` and skipping the node
/// it came from.
///
/// # Original
/// - Ghidra: `FUN_80799B00` at `0x8079_9B00` (288 bytes), declared `void`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80799b00_FUN_80799b00.c`
/// - Raw words: `bl 0x802DCD70` is `_savegpr_26` (`r3`/`r4`/`r5` survive, so
///   `r26/r27/r28` are the three real arguments); `lwz r30,-0x5E74(r6)` is the
///   scene `0x8042A18C`; `lwz r29,0x4C(r3)` reads the record id; `cmp
///   cr0,r27,r31` compares the candidate with the node the walk came from
///   (`mr r27,r29` before `mr r29,r31`); `cmpi cr0,28,r28,6` bounds the inner
///   scan; `3860FFFF` is the `-1` failure value.
///
/// # Arguments
/// * `this` - scene tree object forwarded to `0x80772280`/`0x80772370`/
///   `0x8079A4B0`.
/// * `node` - route node id; also the initial "came from" key.
/// * `kind` - record selector forwarded to the three `0x80772300`/`0x80772370`
///   helpers.
///
/// # Returns
/// The neighbour id, or `-1` when the scene or the kind lookup fails.
///
/// # Side effects
/// Calls `0x80772280`, `0x80772370`, `0x80772300`, `0x80775150` and
/// `0x8079A4B0`. The nested `while` re-enters with the accepted id, so the
/// original can loop indefinitely on a ring that yields no new candidate.
///
/// # Safety
/// `this` must be live and the scene `0x8042A18C` initialised.
///
/// # Confidence
/// high - all offsets, the `0x4C` id field, the six-link bound and both failure
/// exits are literal; `0x80772300`'s translated body drops its result, so the
/// three calls go through `abi_call3!` to keep the returned record.
pub unsafe fn resolve_neighbour_node_80799b00(this: usize, node: u32, kind: u32) -> i32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;

    if abi_call3!(crate::platform::rel(0x8077_2280), scene, node, kind) == 0 {
        return -1;
    }
    if abi_call3!(crate::platform::rel(0x8077_2370), scene, node, kind) == 0 {
        return -1;
    }

    let record = abi_call3!(crate::platform::rel(0x8077_2300), scene, node, kind) as usize;
    let mut id = RecResolveNeighbourNodeRecord::at(record).unk_4c();

    if abi_call2!(crate::platform::rel(0x8077_5150), scene, id) != 0
        && abi_call2!(crate::platform::rel(0x8079_A4B0), this, id) == 0
    {
        let mut previous = node;
        loop {
            let mut index = 0u32;
            loop {
                let entry =
                    abi_call3!(crate::platform::rel(0x8077_2300), scene, id, index) as usize;
                if entry != 0 {
                    let candidate = RecResolveNeighbourNodeEntry::at(entry).unk_4c();
                    if previous != candidate {
                        previous = id;
                        id = candidate;
                        if abi_call2!(crate::platform::rel(0x8077_5150), scene, candidate) == 0
                            || abi_call2!(crate::platform::rel(0x8079_A4B0), this, candidate) != 0
                        {
                            return candidate as i32;
                        }
                        break;
                    }
                }
                index += 1;
                if index >= 6 {
                    break;
                }
            }
        }
    }

    id as i32
}

/// Runs the rider's per-frame gate test and drives the node state.
///
/// Requires every child of the `+0x184` chain that sets `+0x124` to pass
/// [`advance_world_map_walker_8077d340`]; then, when `0x800F6AB0` reports the node is live and the
/// `+0x250` id is not `0xA9`, either drops through the `+0xB0 < +0xBC` landing
/// test or emits the `0x8079EE70`/`0x80798CC0` state pair and the `0` effect,
/// finally clearing the manager's `+0x370`.
///
/// # Original
/// - Ghidra: `FUN_8079E1E0` at `0x8079_E1E0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079e1e0_FUN_8079e1e0.c`
/// - Raw words: `li r30,1` seeds the accumulator and `and` + the `srawi`-style
///   fold at `0x8079E21C..0x8079E228` re-normalise `acc & result` to `0`/`1`;
///   `lwz r31,0x184(r3)` walks the chain; `cmpi cr0,0,r0,169` is the `0xA9`
///   test; `lwz r6,0x1D0(r29)` feeds the `+0x151`/`+0x152` bytes; `li r4,5`
///   with `li r4,3` on the failed `0x800FC040` gate; `lwz r4,-0x6084(r4)` is
///   the manager `0x80429F7C` whose `+0x370` is cleared.
///
/// # Arguments
/// * `this` - rider node: child chain `+0x184`, id `+0x250`, position `+0xB0`,
///   floor `+0xBC`, handle `+0x22C`, config `+0x1D0`.
///
/// # Returns
/// `1` only when both the child accumulator and the `0x800F6AB0` result are
/// non-zero, otherwise `0`.
///
/// # Side effects
/// Calls [`advance_world_map_walker_8077d340`], `0x800F6AB0`, `0x800FC040`, [`spawn_effect_and_play_sound_8079ee70`],
/// `0x80798CC0`, [`set_player_animation_80799960`] and clears `0x80429F7C + 0x370`.
///
/// # Safety
/// `this`, its child chain and the `0x1D0` config must be live.
///
/// # Confidence
/// high - the chain walk, the `0xA9` id, the two `+0x151`/`+0x152` bytes, both
/// effect ids and the cleared manager word are literal; `0x80798CC0` takes
/// `(this, mode)`, so it is called by address.
pub unsafe fn update_player_group_jump_8079e1e0(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let mut ok = 1u32;
    let mut child = player.unk_184() as usize;
    while child != 0 {
        if Rec8079e1e0Child::at(child).unk_124() != 0 {
            ok = ((ok & crate::platform::in_frame(crate::platform::rel(0x8077_D340u32), || advance_world_map_walker_8077d340(child))) != 0) as u32;
        }
        child = Rec8079e1e0Child::at(child).unk_184() as usize;
    }

    let active = abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this);
    if active == 0 || player.unk_250() == 0xA9 {
        if body.pos().y() < body.prev_pos().y()
            && call0_ret(0x800F_C040) != 0
        {
            set_player_animation_80799960(this, 5, 0xFFFF_FFFF);
        }
    } else {
        let config = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(config);
        crate::platform::in_frame(crate::platform::rel(0x8079_EE70u32), || spawn_effect_and_play_sound_8079ee70(
            player.unk_22c(),
            body.pos().addr,
            member_1d0.unk_151() as u32,
            member_1d0.unk_152() as u32,
        ));
        let state = if call0_ret(0x800F_C040) == 0 {
            3u32
        } else {
            5u32
        };
        abi_call2!(crate::platform::rel(0x8079_8CC0), this, state);
        set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
    }

    platform::write_u32(platform::read_u32(0x8042_9F7C) as usize + 0x370, 0);
    ((ok & active) != 0) as u32
}

/// Enters the riding state: snapshots the current pose and spawns the ride
/// effect from the `0x8031D39C` table.
///
/// Copies `+0xAC..+0xB4` into `+0x264..+0x26C` and `+0x1FC..+0x204`, runs
/// [`play_voice_for_actor_and_children_8079edd0`] with effect `7`, samples the `+0x240` handle with
/// `0x800FC2D0`, and - when `0x800FC7F0` passes - resamples the node position
/// with [`sample_node_position_8079bb60`] and reloads the effect origin from `0x80377DEC`.
/// Finally selects effect `4`, places it through `0x800F69F0` and clears
/// `+0x2C0`.
///
/// # Original
/// - Ghidra: `FUN_8079E550` at `0x8079_E550` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8079e550_FUN_8079e550.c`
/// - Raw words: `lis r31,0x8032` + `addi r31,r31,-11364` is the `0x8031D39C`
///   table, with the two records `+0x1BC` (default) and `+0x1E4` (sampled
///   branch); `lfs r2,0x7DEC(r4)` copies `0x80377DEC..0x80377DF4`; the
///   placement is `lfs r1,0x4(r30)`, `fmuls f2,f1,f3` with
///   `f3 = *(0x8031D39C + 0x18)`, `fmuls f3,f0,f3` and `lha r6,0x8(r30)`;
///   Ghidra's `0x8031D3B4`/`0x8031D558` labels are `table + 0x18` and
///   `table + 0x1BC`, i.e. the two records this body reads - `addi`
///   sign-extends `-11364`, so the base is `0x8031D39C`, not `0x8032D39C`.
///
/// # Arguments
/// * `this` - rider object: pose `+0xAC..+0xB4`, mirrors `+0x264..+0x26C` and
///   `+0x1FC..+0x204`, handle `+0x240`, node `+0x22C`, stamp `+0x2C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`play_voice_for_actor_and_children_8079edd0`], `0x800FC2D0`, `0x800FC7F0`, [`sample_node_position_8079bb60`],
/// [`set_player_animation_80799960`] and `0x800F69F0`; writes the pose mirrors and `+0x2C0`.
///
/// # Safety
/// `this` must be live and the `0x8031D39C` table / `0x80377DEC` vector must be
/// mapped.
///
/// # Confidence
/// high - both table records, the `0x18` scale, the `+0x4`/`+0xC`/`+0x10`
/// floats, the signed halfword at `+0x8` and both effect ids are literal and
/// match the translated sibling [`start_jump_from_current_position_8079e310`].
pub unsafe fn start_jump_from_position_8079e550(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let x = body.pos().x().to_bits();
    let y = body.pos().y().to_bits();
    let z = body.pos().z().to_bits();
    player.set_unk_264(f32::from_bits(x));
    player.set_unk_268(f32::from_bits(y));
    player.set_unk_26c(f32::from_bits(z));
    player.set_unk_1fc(f32::from_bits(x));
    player.set_unk_200(f32::from_bits(y));
    player.set_unk_204(f32::from_bits(z));

    crate::platform::in_frame(crate::platform::rel(0x8079_EDD0u32), || play_voice_for_actor_and_children_8079edd0(this, 7));

    let mut tint = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(
        0x800F_C2D0,
        tint.as_mut_ptr() as u32,
        player.unk_240()
    );

    let table: usize = 0x8031_D39C;
    let mut record = table + 0x1BC;
    if call0_ret(0x800F_C7F0) != 0 {
        let mut sampled = crate::platform::GuestLocal::new( [0.0f32; 3]);
        crate::platform::in_frame(crate::platform::rel(0x8079_BB60u32), || sample_node_position_8079bb60(
            sampled.as_mut_ptr() as usize,
            this as u32,
            player.unk_22c(),
        ));
        player.set_unk_1fc(sampled[0]);
        player.set_unk_200(sampled[1]);
        player.set_unk_204(sampled[2]);
        record = table + 0x1E4;
        tint[0] = platform::read_u32(0x8037_7DEC);
        tint[1] = platform::read_u32(0x8037_7DF0);
        tint[2] = platform::read_u32(0x8037_7DF4);
    }

    set_player_animation_80799960(this, 4, 0xFFFF_FFFF);

    let scale = RecEnterRidingStateTable::at(table).unk_18();
    call_f32x3_u32x5(
        0x800F_69F0,
        Rec8079e550Record::at(record).unk_4(),
        Rec8079e550Record::at(record).unk_c() * scale,
        Rec8079e550Record::at(record).unk_10() * scale,
        this as u32,
        (this + 0x1FC) as u32,
        0,
        Rec8079e550Record::at(record).unk_8() as i16 as i32 as u32,
        tint.as_mut_ptr() as u32,
    );

    player.set_unk_2c0((0) as i32);
}

/// Starts the `Yoshi` egg's camera/effect presentation and resets its state.
///
/// The body first gates on `0x8079B260(this)`. When that query is non-zero it
/// re-arms the camera presentation pair (`0x80105060`/`0x80104FD0`) for the
/// player record at `+0x1D0`, publishes the roll frame
/// (`0x80105240(camera, 100, &this+0xAC, 1)`), converts the effect rotation at
/// `+0x240` into the 12-byte scratch matrix `0x800FC2D0`, and spawns the effect
/// through `0x800F69F0` with the actor position lowered by `100.0`. It then
/// leaves state `0xC` (`0x80799960`), clears the `+0x2F4` word and seeds
/// `+0x2C0` from the signed halfword at `0x8031D5B4`.
///
/// # Original
/// - Ghidra: `FUN_8079ef20` at `0x8079EF20` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079ef20_FUN_8079ef20.c`
/// - Raw words: `bl 0x8079B260`; `lwz r6,0x1D0(r30)`; `bl 0x80105060` with
///   `lfs f1,0x160(0x807D)`; `bl 0x80104FD0`; `bl 0x80105240`;
///   `c05E00B0`/`c0030238` + `fsubs`; `bl 0x800FC2D0(r1+8,[r30+0x240])`;
///   `c03F0018`/`c05F01DC`/`c01F01E0` + two `fmuls`; `lha r5,0x1D0(r31)`,
///   `lha r6,0x1D8(r31)`, `lfs f1,0x1D4(r31)`; `bl 0x800F69F0`;
///   `bl 0x80799960(r30,0xC,-1)`; `bl 0x80100F90(r30,0)`;
///   `lha r3,0x218(r31)` stored to `+0x2C0`.
///
/// # Arguments
/// * `this` - live egg/effect actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Camera presentation calls, an effect spawn at `(x, y-100, z)`, the state
/// change through `0x80799960`, and writes to `+0x2C0`/`+0x2F4`.
///
/// # Safety
/// `this`, its `+0x1D0` player record and the `0x8042A27C` camera manager must
/// be live; `0x8079B260`, `0x800FC2D0` and `0x800F69F0` must follow their
/// observed ABIs.
///
/// # Confidence
/// high - every offset, the `5`/`100`/`1`/`0xC`/`-1` literals, the two `lha`
/// widenings and the two `fmuls` scale products are literal. `0x807D0160` is
/// `0.0f32` and `0x807D0238` is `100.0f32` in the shipped REL. The bounded
/// stack matrix (12 bytes) and the position triple are the only inferred types.
pub unsafe fn start_player_jump_with_voice_8079ef20(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) == 0 {
        return;
    }

    let camera = player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(camera);
    // observed: `0x80105060` is reached with `f1` and four integer registers;
    // the translated twin `record_map_object_position_and_enter_state_eight_807986b0` models the same helper as `f64` in f1.
    call_f64_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807D_0160)) as f64,
        platform::read_u32(0x8042_A27C),
        5,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32,
    );
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        1,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32
    );
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        100,
        body.pos().addr,
        1
    );

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    position[0] = body.pos().x();
    position[1] = body.pos().y() - platform::read_f32(crate::platform::rel(0x807D_0238));
    position[2] = body.pos().z();

    let mut scratch = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(
        0x800F_C2D0,
        scratch.as_mut_ptr() as u32,
        player.unk_240()
    );

    let scale = platform::read_f32(0x8031_D3B4);
    call_f32x3_u32x5(
        0x800F_69F0,
        platform::read_f32(0x8031_D570),
        platform::read_f32(0x8031_D578) * scale,
        platform::read_f32(0x8031_D57C) * scale,
        this as u32,
        position.as_ptr() as u32,
        platform::read_u16(0x8031_D56C) as i16 as i32 as u32,
        platform::read_u16(0x8031_D574) as i16 as i32 as u32,
        scratch.as_ptr() as u32,
    );

    set_player_animation_80799960(this, 0xC, 0xFFFF_FFFF);
    abi_call2!(0x8010_0F90, this, 0);
    player.set_unk_2c0(platform::read_u16(0x8031_D5B4) as i16 as i32);
    player.set_unk_2f4((0) as i32);
}

/// Loads the course record selected by the `+0x22C` id and hands it to
/// `0x8079F790`.
///
/// `0x80775100` maps the id to an index; a negative answer aborts. On success
/// the id is copied to `+0x44` of the course manager (`0x80429F7C`), the
/// record is resolved through `0x800F56B0` at
/// `scene + [scene+0x338C] * 0x16518 + 0x3394`, the three floats at
/// `+0x24..+0x2C` of `[this+0x29C]` are published to `0x80C71158..0x80C71160`,
/// and `0x8079F790` receives the low byte of `[scene+0x3388]`, the low byte of
/// the index and the tag `0xFF`.
///
/// # Original
/// - Ghidra: `FUN_8079f390` at `0x8079F390` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f390_FUN_8079f390.c`
/// - Raw words: `bl 0x802DCD74` (save helper, dropped); `mr r28,r3`;
///   `lwz r27,-0x5E74(0x8043)`; `bl 0x80775100`; `cmpi`/`bge`;
///   `stw r0,0x44(r4)`; `rlwinm r31,r0,0,24,31`;
///   `mullw r0,r5,0x6518` + `addi r3,r3,0x3394`; `bl 0x800F56B0`;
///   `lwz r8,0x29C(r28)` + three `stfs`; `bl 0x8079F790`.
///
/// # Arguments
/// * `this` - session/actor object; the course id lives at `+0x22C`.
///
/// # Returns
/// `0` when `0x80775100` reports a negative index, otherwise the value
/// returned by `0x8079F790`.
///
/// # Side effects
/// Writes the course `+0x44` word, the three `0x80C7115x` floats, and runs
/// `0x8079F790`.
///
/// # Safety
/// The scene `0x8042A18C`, the course manager `0x80429F7C` and the record at
/// `[this+0x29C]` must be live.
///
/// # Confidence
/// high - the gate, the `0x16518` stride, the `0x3394` base, the three floats
/// and the four `0x8079F790` arguments are literal. The byte ladder between
/// the record lookup and the float publish is dead code: every arm executes
/// `li r29,0xFF`, and `r29` is initialised to `0xFF`, so the tag is provably
/// `0xFF`. The export types the function `void`, but the early exit writes
/// `r3 = 0` and the tail leaves `r3` as the callee result, so the real return
/// is `u32`.
pub unsafe fn start_course_from_node_8079f390(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let id = player.unk_22c();

    if abi_call2!(crate::platform::rel(0x8077_5100), scene, id) as i32 >= 0 {
        let course = platform::read_u32(0x8042_9F7C) as usize;
        let info = DInfo::at(course);
        info.set_unk_44(id);

        let record_id = world_scene.unk_3388() & 0xFF;
        let selection = abi_call2!(crate::platform::rel(0x8077_5100), scene, id) & 0xFF;
        let index = (world_scene.unk_338c() as u32) as usize;
        let _record = abi_call2!(D_CSV_DATA_GET_POINT_NAME, scene + index * 0x16518 + 0x3394, id);

        let source = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(source);
        platform::write_f32(crate::platform::rel(0x80C7_1158), member_29c.unk_24());
        platform::write_f32(crate::platform::rel(0x80C7_115C), member_29c.unk_28());
        platform::write_f32(crate::platform::rel(0x80C7_1160), member_29c.unk_2c());

        abi_call4!(crate::platform::rel(0x8079_F790), this, record_id, selection, 0xFF)
    } else {
        0
    }
}

/// Offsets a world-map marker by the current area's per-mode anchor.
///
/// Writes the scene anchor into `out` through [`write_route_start_point_position_80775860`], then, when the
/// actor is in the matching state, adds the three `0x8031D5BC` offsets selected
/// by `0x800FC040` and the height row `0x8031D5D4`.
///
/// # Original
/// - Ghidra: `FUN_8079b300` at `0x8079B300` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079b300_FUN_8079b300.c`
/// - Raw words: `mr r28,r3` / `mr r29,r4`; `bl 0x80775860` with
///   `r4 = *(0x8042A18C)`; the `0x8079B1D0`/`0x8079B700`/`0x8079B240` gates;
///   `bl 0x800FC040`, `mulli r0,r3,12`, `addi r31,r31,-11364` (= `0x8031D39C`),
///   three `lfs`/`fadds`/`stfs` triples at `0x220`/`0x224`/`0x228`, then the
///   `rlwinm r0,r30,2` + `lfs 0x238(r3)` height add.
///
/// # Arguments
/// * `out` - writable three-float marker position.
/// * `actor` - the actor whose state gates the offset.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Overwrites `out[0..3]` and adds the selected offsets.
///
/// # Safety
/// `out` must be a live three-float buffer, `0x8042A18C` must be a live scene
/// object and the `0x8031D39C` anchor tables must be mapped.
///
/// # Confidence
/// high - both table bases, the `0xC` record stride and the three gate calls
/// are literal. The meaning of the `0x800FC040` mode index is `// inferred:`
/// from its use as a row selector.
pub unsafe fn offset_marker_by_area_anchor_8079b300(out: usize, actor: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8077_5860u32), || write_route_start_point_position_80775860(out, platform::read_u32(0x8042_A18C)));
    if crate::platform::in_frame(crate::platform::rel(0x8079_B1D0u32), || is_state_5_or_flag_370_or_check_clear_8079b1d0(actor)) != 0 || is_manager_state_2_8079b700() != 0 || is_manager_state_3_8079b240() != 0 {
        let index = call0_ret(0x800F_C040) as usize;
        platform::write_f32(
            out,
            platform::read_f32(out) + GlobTbl8031d5bc::at(TBL_8031D5BC).unk_0(index),
        );
        platform::write_f32(
            out + 4,
            platform::read_f32(out + 4) + GlobTbl8031d5c0::at(TBL_8031D5C0).unk_0(index),
        );
        platform::write_f32(
            out + 8,
            platform::read_f32(out + 8) + GlobTbl8031d5c4::at(TBL_8031D5C4).unk_0(index),
        );
        if is_manager_state_3_8079b240() != 0 {
            platform::write_f32(
                out + 4,
                platform::read_f32(out + 4) + GlobTbl8031d5d4::at(TBL_8031D5D4).unk_0(index),
            );
        }
    }
}

/// Re-poses the ghost-house root and every live child for one side.
///
/// # Original
/// - Ghidra: `FUN_8079bc10` at `0x8079BC10` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079bc10_FUN_8079bc10.c`
/// - Raw words: `cmpi` chain setting `r30 = 0x1B` for `0`, `0x1C` for `1`;
///   `lwz r31,-0x5E60(0x8043)` (`0x8042A1A0`), `lwz r29,0x184(r31)`;
///   `bl 0x800F6410(root, 0x80377DEC)`; `bl 0x80799960(root, r30, -1)`;
///   `lwz r6,0x1D0(r31)` + `bl 0x80104FD0(0x8042A27C, 12, b1, b2)`; the
///   `+0x184` walk guarded by `lbz 0x124` and `bl 0x80781d10`.
///
/// # Arguments
/// * `kind` - side selector; `0` maps to state `0x1B`, `1` to `0x1C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Re-poses the root through `0x80799960`, posts sound `0xC`, and re-poses each
/// live child through [`face_and_animate_with_voice_80781d10`].
///
/// # Safety
/// `0x8042A1A0` must hold the live root and each `+0x184` link must be valid.
///
/// # Confidence
/// high - every comparison, the two state values, the sound kind and the two
/// loops are literal. The `else` arm of the state selector is unreachable in
/// the shipped caller (`step_seven_phase_event_8078e9a0` passes `+0x1CC`, always `0` or `1`); the
/// raw words leave `r30` untouched there, and `0x1B` is used as the fallback.
pub unsafe fn face_players_and_play_voice_8079bc10(kind: u32) {
    face_players_and_play_voice_with_r30(kind, 0x1B);
}

/// Entry for the native hook when the caller's r30 is available.
///
/// # Safety
/// Same as [`face_players_and_play_voice_8079bc10`].
pub unsafe fn face_players_and_play_voice_with_r30(kind: u32, r30: u32) {
    let index = if kind == 0 {
        0x1B
    } else if kind == 1 {
        0x1C
    } else {
        r30
    };
    let root = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(root);
    let mut node = wm_player.unk_184() as usize;
    abi_call2!(0x800F_6410, root, 0x8037_7DEC);
    abi_call3!(crate::platform::rel(0x8079_9960), root, index, 0xFFFF_FFFFu32);
    let interface = wm_player.unk_1d0() as usize;
    let member_1d0 = WmPlayerUnk1d0::at(interface);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        0xC,
        member_1d0.unk_151() as u32,
        member_1d0.unk_152() as u32
    );
    while node != 0 {
        if Rec8079bc10Node::at(node).unk_124() != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8078_1D10u32), || face_and_animate_with_voice_80781d10(node, index as usize));
        }
        node = Rec8079bc10Node::at(node).unk_184() as usize;
    }
}

/// The player on the world map goes into a course: state `0x12`, with the voice
/// and sound of course entry.
///
/// # Original
/// - Ghidra: `FUN_8079c150` at `0x8079C150` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079c150_FUN_8079c150.c`
/// - Raw words: `sth 0`/`sth 0x7FFF` pairs at `+0x100..+0x10A`; three
///   `lfs`/`stfs` copies from the peer's `+0xAC/+0xB0/+0xB4` into
///   `+0x1FC/+0x200/+0x204`; three self-copies into `+0x264/+0x268/+0x26C`;
///   `li r0,18` + `stw r0,0x2E0(r3)`; `bl 0x80100B40` on `+0x22C` and the
///   `0x80104FD0`/`0x80105060` effect pair with kind `4`.
///
/// # Arguments
/// * `this` - child being initialised.
/// * `peer` - object copied from; only `+0xAC`, `+0xB0`, `+0xB4` are read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears the six halfword angle slots, copies both positions, sets state
/// `0x12`, and posts one effect through the two `0x8042A27C` managers.
///
/// # Safety
/// Both objects must be live; `this` writable.
///
/// # Confidence
/// high - the six halfword stores, the six float moves, the `0x12` state and
/// both effect calls are literal; `0x80100B40` is an unknown handle producer.
pub unsafe fn init_child_from_peer_8079c150(this: usize, peer: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    body.angle().set_x(0);
    body.angle().set_y(0x7FFF);
    body.angle().set_z(0);
    body.move_angle().set_x(0);
    body.move_angle().set_y(0x7FFF);
    body.move_angle().set_z(0);

    player.set_unk_1fc(Rec8079c150Peer::at(peer).unk_ac());
    player.set_unk_200(Rec8079c150Peer::at(peer).unk_b0());
    player.set_unk_204(Rec8079c150Peer::at(peer).unk_b4());
    player.set_unk_264(body.pos().x());
    player.set_unk_268(body.pos().y());
    player.set_unk_26c(body.pos().z());
    player.set_unk_2e0(0x12);

    let interface = player.unk_1d0() as usize;
    let interface_obj = WmPlayerUnk1d0::at(interface);
    let handle = abi_call1!(0x8010_0B40, player.unk_22c());
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_PLY_VOICE,
        platform::read_u32(0x8042_A27C),
        handle,
        interface_obj.unk_151() as u32,
        interface_obj.unk_152() as u32
    );
    let interface = player.unk_1d0() as usize;
    let interface_obj2 = WmPlayerUnk1d0::at(interface);
    call_f32_u32x4(
        D_WM_SE_MANAGER_PLAY_PLY_SOUND,
        platform::read_f32(crate::platform::rel(0x807D_0160)),
        platform::read_u32(0x8042_A27C),
        4,
        interface_obj2.unk_151() as u32,
        interface_obj2.unk_152() as u32,
    );
}

/// Selects this world's ghost record and posts it to the board.
///
/// # Original
/// - Ghidra: `FUN_8079f500` at `0x8079F500` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f500_FUN_8079f500.c`
/// - Raw words: `bl 0x802dcd74` (`_savegpr`); `lwz r4,0x3388(scene)` +
///   `rlwinm r28,r4,0,24,31`; `stw r0,0x44(board)`; `bl 0x8079FA10`;
///   `bl 0x800BBBB0(board, mode, *(board+0x9C))` and the four-word copy into
///   `r1+8..r1+0x14` with `stb r0,0x14(r1)` (top byte cleared);
///   `bl 0x800BBB70` with `&local`; `stw r5,0x58(board)`;
///   `lfs/stfs` copies of `+0x24/+0x28/+0x2C` to `0x80C71158..60`;
///   `bl 0x8079F790(r3, r4, r5, 0xFF)`.
///
/// # Arguments
/// * `this` - the ghost-house owner; `+0x22C` is the course node, `+0x29C` the
///   object whose `+0x24/+0x28/+0x2C` become the shared camera anchor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `board+0x44`, `board+0x58`, the three `0x80C71158..60` floats and the
/// 16-byte record, then runs [`da_wm_player_start_game`] with tag `0xFF`.
///
/// # Safety
/// `0x8042A18C`, `0x80429F7C`, `+0x29C` and the `0x800BBBB0` record must be
/// live.
///
/// # Confidence
/// high - the `0x3388` world byte, the `0x58` slot, the three floats and the
/// four `da_wm_player_start_game` arguments are literal; `0x800BBBB0`/`0x800BBB70` are an
/// unexported get/put pair whose record layout is read out of the raw copy.
pub unsafe fn start_map_enemy_course_8079f500(this: usize) -> u32 {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(board);
    let world = (world_scene.unk_3388() & 0xFF) as u32;
    info.set_unk_44(player.unk_22c());
    let selection = crate::platform::in_frame(crate::platform::rel(0x8079_FA10u32), || {
        // The callee saves r27..r29 at r1+0x1C, just above its course table.
        let saved = crate::platform::GuestLocal::at_frame(0x1C, [this as u32, world, board as u32]);
        let _ = saved.as_ptr();
        pick_enemy_course_number_8079fa10(this, world)
    });

    let source = abi_call3!(
        D_INFO_GET_WORLD_MAP_ENEMY,
        board,
        platform::read_u8(0x8042_A24D) as u32,
        Rec8079f500Board::at(board).unk_9c()
    ) as usize;
    let mut record = crate::platform::GuestLocal::at_frame(8, [0u32; 4]);
    for i in 0..4usize {
        record[i] = WmWordCell::at(source + RecSelectWorldGhostRecordSource::OFFSET_UNK_0 + i * 4).value();
    }
    // observed: `stb r0,0x14(r1)` clears the record's most significant byte.
    record[3] &= 0x00FF_FFFF;
    abi_call4!(
        D_INFO_SET_WORLD_MAP_ENEMY,
        board,
        platform::read_u8(0x8042_A24D) as u32,
        Rec8079f500Board::at(board).unk_9c(),
        record.as_ptr() as u32
    );
    info.set_unk_58(selection & 0xFF);

    let anchor = player.unk_29c() as usize;
    let member_29c = WmPlayerUnk29c::at(anchor);
    platform::write_f32(crate::platform::rel(0x80C7_1158), member_29c.unk_24());
    platform::write_f32(crate::platform::rel(0x80C7_115C), member_29c.unk_28());
    platform::write_f32(crate::platform::rel(0x80C7_1160), member_29c.unk_2c());
    crate::platform::in_frame(crate::platform::rel(0x8079_F790u32), || da_wm_player_start_game(this, world, selection & 0xFF, 0xFF))
}

/// Large `daHatenaSwitch_c` state dispatcher: runs the handler for `state`.
///
/// The routine is one `switch` over `state - 6` (`0 <= state - 6 <= 0x9E`, jump
/// table at `0x8081B884`), so it handles states `6..=0xA4` and returns silently
/// for everything else. Each arm is the concrete `execute`-style step of one
/// state: interface events (`0x80104FD0`/`0x80105060`), particle/actor spawns
/// (`0x800F69F0`), position snapshots (`+0x1FC`), state timers (`+0x2C0`) and
/// the target-selection bookkeeping (`+0x22C`/`+0x230`/`+0x23C`).
///
/// # Original
/// - Ghidra: `FUN_8079c330` at `0x8079C330` (4232 bytes) - the largest body in
///   `d_basesNP`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079c330_FUN_8079c330.c`
///
/// # Arguments
/// * `this` - live `daHatenaSwitch_c` actor (`r3`; Ghidra lost it because the
///   prologue is the `_savegpr` thunk `0x802DCD6C`).
/// * `state` - state id from `r4`; the dispatcher indexes `state - 6` into the
///   table at `0x8081B884` after the `cmpli`/`0x9E` bound check.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Per state: writes the position snapshot `+0x1FC`, rotation `+0x10C`/`+0x114`/
/// `+0x118`, halfword angles `+0x100`/`+0x102`/`+0x108`, timers `+0x2C0`,
/// scores `+0x288`/`+0x28C`, target ids `+0x22C`/`+0x230`/`+0x23C`, spawns
/// actors through `0x800F9BE0`/`0x800F69F0`, and drives the HUD globals
/// `0x80429F7C`, `0x8042A284` and `0x80832EB0`.
///
/// # Safety
/// `this` must be live; `*(0x8042A1AC)` (player manager), `*(0x8042A18C)`
/// (scene), `*(0x8042A284)` (HUD object) and `*(0x80429F7C)` (board) must be
/// initialised, as the prologue loads all of them unconditionally.
///
/// # Confidence
/// high - the dispatch is a verified jump table and every arm was read back
/// from the raw words (the Ghidra output loses `r3` and mislabels FPR names).
/// Notes: `start_map_enemy_course_8079f500`'s existing Rust body discards the `r3` result that
/// states `0x4B`/`0x4D`/`0x57` branch on, so those three sites call the raw
/// entry with `abi_call1!`; state `0x4C` leaves its `"Fk0?"`/`"Ka0?"` name
/// buffer undefined when both selector probes return zero, which Rust cannot
/// express and is materialised as an empty string.
pub unsafe fn dispatch_state_handler_8079c330(this: usize, state: i32) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    // Hoisted at entry by the prologue: the manager object and its two fields.
    let manager = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(manager);
    let peer = seq_mng.unk_1b0();
    let child = seq_mng.unk_1ac();
    match state {
        6 => {
            let mode = platform::read_u8(0x8042_A24D);
            if mode == 7 {
                abi_call3!(D_SC_W_MAP_SET_NEXT_WORLD_SCENE, 0, 0, 0);
            } else {
                // observed: `rlwinm r0,r0,2,22,29` is `mode * 4` for a byte.
                let sample = platform::read_u32(crate::platform::rel(TBL_807D0080) + mode as usize * 4) & 0xFF;
                abi_call3!(D_SC_W_MAP_SET_NEXT_WORLD_SCENE, sample, 0, 0);
            }
            let board = platform::read_u32(0x8042_9F7C) as usize;
            let board_obj = DInfo::at(board);
            board_obj.set_unk_44(0);
            board_obj.set_unk_40(0);
            board_obj.set_unk_60(0);
        }
        0xA => {
            body.move_angle().set_x((body.angle().x()) as i16);
            body.move_angle().set_y((body.angle().y()) as i16);
            body.move_angle().set_z((body.angle().z()) as i16);
            body.set_forward_speed(platform::read_f32(0x8031_D3A4));
            body.set_gravity(platform::read_f32(crate::platform::rel(0x807D_0160)));
            body.set_fall_speed_limit(platform::read_f32(crate::platform::rel(0x807D_0160)));
            set_player_animation_80799960(this, 1, 0xFFFF_FFFF);
            player.set_unk_264(body.pos().x());
            player.set_unk_268(body.pos().y());
            player.set_unk_26c(body.pos().z());
        }
        0xB => {
            let mut carrier = abi_call2!(0x8010_1630, manager, peer);
            if abi_call2!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x84), this as u32, carrier) == 0 {
                carrier = abi_call1!(0x8010_1630, manager);
                abi_call3!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x70), this as u32, carrier, 0);
            } else {
                carrier = abi_call1!(0x8010_1630, manager);
                abi_call2!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x78), this as u32, carrier);
            }
        }
        0xC => {
            platform::in_frame(crate::platform::rel(0x8079_F390u32), || {
                start_course_from_node_8079f390(this);
            });
        }
        0x1A => {
            player.set_unk_1fc(body.pos().x());
            player.set_unk_200(body.pos().y() - platform::read_f32(0x8042_D0C0));
            player.set_unk_204(body.pos().z());
        }
        0x1D => {
            body.set_draw_enabled(true);
            let carrier = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
            let mut spawn = crate::platform::GuestLocal::new( [0f32; 3]);
            if carrier != 0 {
                spawn[0] = Rec8079c330Carrier::at(carrier).unk_ac();
                spawn[1] = Rec8079c330Carrier::at(carrier).unk_b0();
                spawn[2] = Rec8079c330Carrier::at(carrier).unk_b4();
            } else {
                let hud = platform::read_u32(0x8042_A284) as usize;
                let hud_obj = DWCamera::at(hud);
                hud_obj.set_unk_604((3) as i32);
                hud_obj.set_unk_5f4((0) as i32);
                hud_obj.set_unk_5f0((0) as i32);
                hud_obj.set_unk_624(0);
                hud_obj.set_unk_608((0) as i32);
                spawn[0] = body.pos().x() + platform::read_f32(crate::platform::rel(0x807D_01F8));
                spawn[1] = body.pos().y();
                spawn[2] = body.pos().z();
            }
            call_f32_u32x3(
                D_WM_DEMO_ACTOR_INIT_JUMP_BASE,
                platform::read_f32(crate::platform::rel(0x807D_01FC)),
                this as u32,
                spawn.as_mut_ptr() as u32,
                0x3C,
            );
            player.set_unk_1fc(spawn[0]);
            player.set_unk_200(spawn[1]);
            player.set_unk_204(spawn[2]);
        }
        0x1E => {
            set_player_animation_80799960(this, 0xA, 0xFFFF_FFFF);
        }
        0x23 => {
            player.set_unk_1fc(body.pos().x());
            player.set_unk_200(body.pos().y() - platform::read_f32(0x8042_D0BC));
            player.set_unk_204(body.pos().z());
        }
        0x24 => {
            body.pos().set_x(player.unk_1fc());
            body.pos().set_y(player.unk_200());
            body.pos().set_z(player.unk_204());
            let rider = abi_call2!(0x800F_9BE0, 0x282, player.unk_22c()) as usize;
            player.set_unk_2a0(rider as u32);
            if rider != 0 {
                player.set_unk_200(Rec8079c330Rider::at(rider).unk_b0() + platform::read_f32(crate::platform::rel(0x807D_01A4)));
                crate::platform::in_frame(crate::platform::rel(0x8079_87E0u32), || enter_state_nine_at_map_object_807987e0(this));
            }
        }
        0x25 => {
            let reference = abi_call2!(0x800F_9BE0, 0x282, player.unk_22c()) as usize;
            let reference_obj = Ret800F9BE0::at(reference);
            let mut candidate = 0usize;
            loop {
                candidate = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x282, candidate as u32) as usize;
                if candidate != 0
                    && candidate != reference
                    && (Rec8079c330Candidate::at(candidate).unk_4() >> 16) & 0xF
                        == (reference_obj.unk_4() >> 16) & 0xF
                {
                    break;
                }
            }
            let drop = platform::read_f32(0x8042_D0BC);
            player.set_unk_1fc(Rec8079c330Candidate::at(candidate).unk_ac());
            player.set_unk_200(Rec8079c330Candidate::at(candidate).unk_b0());
            player.set_unk_204(Rec8079c330Candidate::at(candidate).unk_b4());
            player.set_unk_200(Rec8079c330Candidate::at(candidate).unk_b0() - drop);
            player.set_unk_264(reference_obj.unk_ac());
            player.set_unk_268(reference_obj.unk_b0() - drop);
            player.set_unk_26c(reference_obj.unk_b4());
            player.set_unk_230((Rec8079c330Candidate::at(candidate).unk_4() >> 8) & 0xFF);
            let mut delta = crate::platform::GuestLocal::new( [
                Rec8079c330Candidate::at(candidate).unk_ac() - body.pos().x(),
                (Rec8079c330Candidate::at(candidate).unk_b0() - drop) - body.pos().y(),
                Rec8079c330Candidate::at(candidate).unk_b4() - body.pos().z(),
            ]);
            abi_call2!(0x800F_6410, this, delta.as_mut_ptr() as u32);
            body.set_forward_speed(platform::read_f32(0x8031_D460));
            body.set_gravity(platform::read_f32(0x8042_D0B4));
            body.set_fall_speed_limit(platform::read_f32(0x8042_D0B8));
            player.set_unk_1a8(0);
            let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                player.unk_22c()
            );
            let mut copy = crate::platform::GuestLocal::new( *point);
            let handle = player.unk_29c() as usize;
            let flags = abi_call2!(crate::platform::rel(0x80C5_6B90), handle, 0x0040_0000);
            abi_call3!(crate::platform::rel(0x80C5_65A0), handle, flags, copy.as_mut_ptr() as u32);
            abi_call3!(crate::platform::rel(0x80C5_61E0), handle, 0x10, 1);
        }
        0x26 => {
            abi_call1!(D_FADER_SET_FADER, 1);
            commit_course_selection_8079f900(this, 1);
        }
        0x30 => {
            if abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) != 0 {
                let slot = player.unk_1d0() as usize;
                let slot_obj = WmPlayerUnk1d0::at(slot);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    3,
                    slot_obj.unk_151() as u32,
                    slot_obj.unk_152() as u32
                );
            }
            player.set_unk_200(body.pos().y());
            player.set_unk_204(body.pos().z());
            player.set_unk_1fc(body.pos().x() + platform::read_f32(crate::platform::rel(0x807D_0200)));
            body.set_forward_speed(platform::read_f32(0x8042_D0B0));
            body.set_gravity(platform::read_f32(crate::platform::rel(0x807D_0160)));
            body.set_fall_speed_limit(platform::read_f32(crate::platform::rel(0x807D_0160)));
            body.speed().set_y(platform::read_f32(crate::platform::rel(0x807D_0160)));
            body.angle().set_y(0x4000);
            body.move_angle().set_y(0x4000);
            set_player_animation_80799960(this, 2, 0xFFFF_FFFF);
            let hud = platform::read_u32(0x8042_A284) as usize;
            let hud_obj2 = DWCamera::at(hud);
            hud_obj2.set_unk_604((3) as i32);
            hud_obj2.set_unk_5f4((0) as i32);
            hud_obj2.set_unk_5f0((0) as i32);
            hud_obj2.set_unk_624(0);
            hud_obj2.set_unk_608((0) as i32);
            platform::write_u32(platform::read_u32(0x8042_9F7C) as usize + 0x370, 1);
            let scene = platform::read_u32(0x8042_A18C) as usize;
            player.set_unk_2e0(crate::platform::in_frame(crate::platform::rel(0x8077_5080u32), || get_first_valid_link_80775080(scene, player.unk_22c())) as u32);
            if player.unk_1ac() < 0 {
                let mut mode = platform::call1(0x8010_0970, player.unk_2e0()); // observed: r3 is 0x80775080's result, stored at +0x2E0
                if platform::read_u8(0x8042_A24D) == 2 {
                    mode = 5;
                }
                let slot = player.unk_1d0() as usize;
                let slot_obj2 = WmPlayerUnk1d0::at(slot);
                let kind = slot_obj2.unk_151();
                let info = vmethod0(slot, 0x28);
                let names = abi_call1!(0x8010_0A50, kind as u32);
                let spawned = abi_call6!(
                    0x8010_3410,
                    platform::read_u32(0x8042_A26C),
                    mode,
                    info,
                    names,
                    0,
                    this + 0x2E4
                );
                player.set_unk_1ac((spawned) as i32);
            }
        }
        0x31 | 0x33 | 0x35 => {
            crate::platform::in_frame(crate::platform::rel(0x8079_C150u32), || init_child_from_peer_8079c150(this, peer as usize));
        }
        0x32 | 0x34 | 0x36 => {
            crate::platform::in_frame(crate::platform::rel(0x8079_C230u32), || copy_state_from_source_8079c230(this, child as usize));
        }
        0x37 => {
            let slot = player.unk_1d0() as usize;
            let slot_obj3 = WmPlayerUnk1d0::at(slot);
            call_f32_u32x4(
                D_WM_SE_MANAGER_PLAY_PLY_SOUND,
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_u32(0x8042_A27C),
                6,
                slot_obj3.unk_151() as u32,
                slot_obj3.unk_152() as u32,
            );
            let mut rider = player.unk_184() as usize;
            while rider != 0 {
                Rec8079c330Rider::at(rider).set_unk_ac(body.pos().x().to_bits());
                Rec8079c330Rider::at(rider).set_unk_b0(body.pos().y());
                Rec8079c330Rider::at(rider).set_unk_b4(body.pos().z().to_bits());
                rider = Rec8079c330Rider::at(rider).unk_184() as usize;
            }
        }
        0x39 => {
            RecDispatchStateHandlerCrateRel0x80834470::at(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize).set_unk_50a(1);
            let mut effect = crate::platform::GuestLocal::new( [
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_f32(crate::platform::rel(0x807D_00C4)),
            ]);
            abi_call2!(0x800F_6410, this, effect.as_mut_ptr() as u32);
            set_player_animation_80799960(this, 0xB, 0xFFFF_FFFF);
            let slot = player.unk_1d0() as usize;
            let slot_obj4 = WmPlayerUnk1d0::at(slot);
            let event = abi_call1!(0x8010_0B40, player.unk_22c());
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                platform::read_u32(0x8042_A27C),
                event,
                slot_obj4.unk_151() as u32,
                slot_obj4.unk_152() as u32
            );
            let slot = player.unk_1d0() as usize;
            let slot_obj5 = WmPlayerUnk1d0::at(slot);
            call_f32_u32x4(
                D_WM_SE_MANAGER_PLAY_PLY_SOUND,
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_u32(0x8042_A27C),
                4,
                slot_obj5.unk_151() as u32,
                slot_obj5.unk_152() as u32,
            );
        }
        0x3D => {
            let carrier = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
            if carrier == 0 {
                let mut effect = crate::platform::GuestLocal::new( [
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    platform::read_f32(crate::platform::rel(0x807D_00C4)),
                ]);
                abi_call2!(0x800F_6410, this, effect.as_mut_ptr() as u32);
                set_player_animation_80799960(this, 0xB, 0xFFFF_FFFF);
            } else {
                set_player_animation_80799960(this, 4, 0xFFFF_FFFF);
                player.set_unk_23c((3) as i32);
                let drop = platform::read_f32(crate::platform::rel(0x807D_018C));
                let mut spawn = crate::platform::GuestLocal::new( [
                    Rec8079c330Carrier::at(carrier).unk_ac(),
                    Rec8079c330Carrier::at(carrier).unk_b0() - drop,
                    Rec8079c330Carrier::at(carrier).unk_b4() - drop,
                ]);
                let scale = platform::read_f32(0x8031_D3B4);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(0x8031_D46C),
                    platform::read_f32(0x8031_D474) * scale,
                    platform::read_f32(0x8031_D478) * scale,
                    this as u32,
                    spawn.as_mut_ptr() as u32,
                    0,
                    (platform::read_u16(0x8031_D470) as i16) as u32,
                    0x8037_7DE0,
                );
                let mut effect = crate::platform::GuestLocal::new( [
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    platform::read_f32(crate::platform::rel(0x807D_0204)),
                ]);
                abi_call2!(0x800F_6410, this, effect.as_mut_ptr() as u32);
            }
            let slot = player.unk_1d0() as usize;
            let slot_obj6 = WmPlayerUnk1d0::at(slot);
            let event = abi_call1!(0x8010_0B40, player.unk_22c());
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                platform::read_u32(0x8042_A27C),
                event,
                slot_obj6.unk_151() as u32,
                slot_obj6.unk_152() as u32
            );
            let slot = player.unk_1d0() as usize;
            let slot_obj7 = WmPlayerUnk1d0::at(slot);
            call_f32_u32x4(
                D_WM_SE_MANAGER_PLAY_PLY_SOUND,
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_u32(0x8042_A27C),
                4,
                slot_obj7.unk_151() as u32,
                slot_obj7.unk_152() as u32,
            );
        }
        0x40 => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B1D0u32), || is_state_5_or_flag_370_or_check_clear_8079b1d0(this)) != 0 {
                crate::platform::in_frame(crate::platform::rel(0x8079_B3F0u32), || seed_actor_pose_8079b3f0(this));
            }
        }
        0x41 => {
            set_save_mode_and_reselect_world_8079f4b0();
        }
        0x42 => {
            let mut frame = crate::platform::GuestLocal::new( [0u32; 3]);
            crate::platform::in_frame(crate::platform::rel(0x8077_5860u32), || write_route_start_point_position_80775860(
                frame.as_mut_ptr() as usize,
                platform::read_u32(0x8042_A18C),
            ));
            crate::platform::in_frame(crate::platform::rel(0x8079_E030u32), || place_player_at_position_8079e030(this, this + 0xAC, frame.as_mut_ptr() as usize));
        }
        0x44 => {
            player.set_unk_288((3) as i32);
            player.set_unk_28c(3);
            player.set_unk_238(player.unk_22c());
            crate::platform::in_frame(crate::platform::rel(0x8079_7190u32), || da_wm_player_undef_80904810(this));
        }
        0x45 => {
            let mut effect = crate::platform::GuestLocal::new( [
                platform::read_f32(crate::platform::rel(0x807D_00C4)),
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_f32(crate::platform::rel(0x807D_0160)),
            ]);
            abi_call2!(0x800F_6410, this, effect.as_mut_ptr() as u32);
        }
        0x46 => {
            player.set_unk_2c0((5) as i32);
        }
        0x49 => {
            crate::platform::in_frame(crate::platform::rel(0x8079_EF20u32), || start_player_jump_with_voice_8079ef20(this));
        }
        0x4B => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) == 0 {
                player.set_unk_2c0((0) as i32);
            } else if abi_call1!(crate::platform::rel(0x8079_F500), this) == 0 {
                player.set_unk_2c0((0) as i32);
            } else {
                player.set_unk_2c0((100) as i32);
            }
        }
        0x4C => {
            let slot = player.unk_1d0() as usize;
            let slot_obj8 = WmPlayerUnk1d0::at(slot);
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                platform::read_u32(0x8042_A27C),
                1,
                slot_obj8.unk_151() as u32,
                slot_obj8.unk_152() as u32
            );
            let slot = player.unk_1d0() as usize;
            let slot_obj9 = WmPlayerUnk1d0::at(slot);
            call_f32_u32x4(
                D_WM_SE_MANAGER_PLAY_PLY_SOUND,
                platform::read_f32(crate::platform::rel(0x807D_0160)),
                platform::read_u32(0x8042_A27C),
                5,
                slot_obj9.unk_151() as u32,
                slot_obj9.unk_152() as u32,
            );
            abi_call2!(0x8010_0F90, this, 0);
            let mut name = crate::platform::GuestLocal::new( [0u8; 5]);
            if call0_ret(0x800F_C810) != 0 {
                name[0] = b'F';
                name[1] = b'k';
                name[2] = b'0';
                name[3] = (platform::read_u32(crate::platform::rel(0x8083_273C)) + 48) as u8;
            } else if call0_ret(0x800F_C830) != 0 {
                name[0] = b'K';
                name[1] = b'a';
                name[2] = b'0';
                name[3] = (platform::read_u32(crate::platform::rel(0x8083_2610)) + 48) as u8;
            }
            let scene = platform::read_u32(0x8042_A18C) as usize;
            let selected = abi_call2!(DA_WM_MAP_GET_INDEX, scene, name.as_ptr() as u32);
            let current = player.unk_22c();
            if current != selected {
                platform::write_u32(crate::platform::rel(0x8083_2EB0), current);
                player.set_unk_22c(selected);
            } else {
                let mut index = 0u32;
                while index < 6 {
                    if index != (player.unk_23c() as u32) {
                        let found =
                            crate::platform::in_frame(crate::platform::rel(0x8077_4FA0u32), || get_point_link_field_4c_80774fa0(scene, player.unk_22c(), index));
                        if (found as i32) >= 0 {
                            platform::write_u32(crate::platform::rel(0x8083_2EB0), found);
                        }
                    }
                    index += 1;
                }
            }
            crate::platform::in_frame(crate::platform::rel(0x8079_E310u32), || start_jump_from_current_position_8079e310(this));
        }
        0x4D => {
            let value = abi_call1!(crate::platform::rel(0x8079_F500), this);
            player.set_unk_2c0((if value == 0 { 0 } else { 100 }) as i32);
        }
        0x56 => {
            noop_8079ef00();
        }
        0x57 => {
            let board = platform::read_u32(0x8042_9F7C) as usize;
            let board_obj2 = DInfo::at(board);
            Rec8079c330Board::at(board).set_unk_9c(Rec8079c330Child::at(child as usize).unk_4() & 0xF);
            if player.unk_2fc() == 0 {
                player.set_unk_22c(player.unk_230());
            }
            abi_call1!(crate::platform::rel(0x8079_F500), this);
        }
        0x59 => {
            crate::platform::in_frame(crate::platform::rel(0x8079_E550u32), || start_jump_from_position_8079e550(this));
        }
        0x5B => {
            if platform::read_u8(0x8042_A24D) == 3 {
                let value = (platform::read_u16(0x8031_D5B2) as i16) as i32;
                player.set_unk_2c0(value);
            } else {
                player.set_unk_2c0((1) as i32);
            }
        }
        100 => {
            let value = (platform::read_u16(0x8031_D5B0) as i16) as i32;
            player.set_unk_2c0(value);
        }
        0x65 => {
            player.set_unk_23c((4) as i32);
            player.set_unk_240(4);
            player.set_unk_288((2) as i32);
            player.set_unk_28c(2);
            player.set_unk_238(player.unk_22c());
            let scene = platform::read_u32(0x8042_A18C) as usize;
            player.set_unk_230(crate::platform::in_frame(crate::platform::rel(0x8077_4FA0u32), || get_point_link_field_4c_80774fa0(scene, player.unk_22c(), 4)));
            crate::platform::in_frame(crate::platform::rel(0x8079_7190u32), || da_wm_player_undef_80904810(this));
            player.set_unk_264(body.pos().x());
            player.set_unk_268(body.pos().y());
            player.set_unk_26c(body.pos().z());
            let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                player.unk_230()
            );
            player.set_unk_1fc(point[0]);
            player.set_unk_200(point[1]);
            player.set_unk_204(point[2]);
            abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
        }
        0x66 => {
            abi_call2!(0x8010_0F90, this, 1);
        }
        0x6C => {
            let carrier = abi_call2!(0x8010_1630, manager, peer);
            crate::platform::in_frame(crate::platform::rel(0x8079_EC40u32), || set_animation_and_facing_by_mode_8079ec40(this, carrier as i32));
            abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
        }
        0x6E => {
            let carrier = abi_call2!(0x8010_1630, manager, peer);
            crate::platform::in_frame(crate::platform::rel(0x8079_ED20u32), || spawn_variant_actor_8079ed20(this, carrier as i32));
        }
        0x70 => {
            if call0_ret(0x800F_C9F0) != 0 {
                // observed: the vtable pointer lives at `obj + 0`, slot 0x5C,
                // and the method takes (f1..f3, obj, 0).
                let object = player.unk_1d0() as usize;
                let vtable = ptr_at(object);
                let method = ptr_at(vtable + 0x5C);
                call_f32x3_u32x2(
                    method,
                    platform::read_f32(crate::platform::rel(0x807D_00C4)),
                    platform::read_f32(crate::platform::rel(0x807D_0208)),
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    object as u32,
                    0,
                );
                player.set_unk_240(4);
                player.set_unk_23c((4) as i32);
                // observed: `li r4,4`.
                crate::platform::in_frame(crate::platform::rel(0x8079_8CC0u32), || refresh_and_copy_angle_halfwords_80798cc0(this, 4));
            }
        }
        0x72 => {
            abi_call3!(crate::platform::rel(0x80C5_6270), player.unk_29c(), 0x10, 0);
        }
        0x73 => {
            abi_call3!(crate::platform::rel(0x80C5_6270), player.unk_29c(), 0x10, 1);
        }
        0x7A => {
            body.set_draw_enabled(true);
            crate::platform::in_frame(crate::platform::rel(0x8079_5620u32), || da_wm_player_player_entry_update(this));
            player.set_unk_240(2);
            let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(0x800F_C2D0, first.as_mut_ptr() as u32, 2);
            abi_call2!(0x800F_6410, this, first.as_mut_ptr() as u32);
            let mut counts = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(
                0x800F_C2D0,
                counts.as_mut_ptr() as u32,
                player.unk_240()
            );
            let scale = platform::read_f32(0x8031_D3B4);
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(0x8031_D5F4),
                platform::read_f32(0x8031_D5FC) * scale,
                platform::read_f32(0x8031_D600) * scale,
                this as u32,
                body.pos().addr,
                (platform::read_u16(0x8031_D5F0) as i16) as u32,
                (platform::read_u16(0x8031_D5F8) as i16) as u32,
                counts.as_mut_ptr() as u32,
            );
        }
        0x7B => {
            let mut counts = crate::platform::GuestLocal::new( [0u32; 3]);
            abi_call2!(
                0x800F_C2D0,
                counts.as_mut_ptr() as u32,
                player.unk_240()
            );
            let scale = platform::read_f32(0x8031_D3B4);
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(0x8031_D5E0),
                platform::read_f32(0x8031_D5E8) * scale,
                platform::read_f32(0x8031_D5EC) * scale,
                this as u32,
                body.pos().addr,
                (platform::read_u16(0x8031_D5DC) as i16) as u32,
                (platform::read_u16(0x8031_D5E4) as i16) as u32,
                counts.as_mut_ptr() as u32,
            );
        }
        0x7F => {
            let carrier = abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) as usize;
            body.pos().set_x(Rec8079c330Carrier::at(carrier).unk_ac());
            body.pos().set_y(Rec8079c330Carrier::at(carrier).unk_b0());
            body.pos().set_z(Rec8079c330Carrier::at(carrier).unk_b4());
        }
        0x82 => {
            body.prev_pos().set_x(body.pos().x());
            body.prev_pos().set_y(body.pos().y());
            body.prev_pos().set_z(body.pos().z());
            let mut level = 6u32;
            let carrier = abi_call2!(0x8010_1630, manager, peer);
            if carrier == 1 {
                level = 3;
            }
            player.set_unk_240(level);
            player.set_unk_23c((level) as i32);
        }
        0x87 => {
            if call0_ret(0x800F_DF40) != 0 {
                abi_call2!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x78), this as u32, 4u32);
                let slot = player.unk_1d0() as usize;
                let slot_obj10 = WmPlayerUnk1d0::at(slot);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    10,
                    slot_obj10.unk_151() as u32,
                    slot_obj10.unk_152() as u32
                );
            }
        }
        0x8E => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) != 0 {
                abi_call2!(0x8010_0F90, this, 0);
                crate::platform::in_frame(crate::platform::rel(0x8079_E550u32), || start_jump_from_position_8079e550(this));
            }
        }
        0x8F => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) != 0 {
                player.set_unk_2c0((0x3C) as i32);
            }
        }
        0x91 => {
            let value = (platform::read_u16(0x8031_D452) as i16) as i32;
            player.set_unk_2c0(value);
        }
        0x97 => {
            if call0_ret(0x800F_CB50) == 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
            } else {
                let mode = platform::read_u8(0x8042_A24D);
                let board = platform::read_u32(0x8042_9F7C) as usize;
                let board_obj3 = DInfo::at(board);
                let character = WmByteCell::at(board + DInfo::OFFSET_UNK_395 + mode as usize).value();
                if character == b'*' {
                    abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
                } else {
                    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
                    abi_call3!(
                        D_WM_LIB_MAKE_POINT_NAME_FROM_COURSE_NO,
                        mode as u32,
                        character as u32,
                        record.as_mut_ptr() as u32
                    );
                    let mut frame = crate::platform::GuestLocal::new( [0u8; 56]);
                    let mut out = crate::platform::GuestLocal::new( [0f32; 3]);
                    let handle = abi_call1!(DA_WM_MAP_GET_START_POINT_NAME, platform::read_u32(0x8042_A18C));
                    crate::platform::in_frame(crate::platform::rel(0x8079_6180u32), || build_route_for_point_pair_80796180(
                        this as u32,
                        frame.as_mut_ptr() as u32,
                        handle,
                        record.as_ptr() as u32,
                    ));
                    // observed: the vtable pointer lives at `handle + 4`.
                    let anchor = player.unk_29c() as usize;
                    let vtable = ptr_at(anchor + 4);
                    let method = ptr_at(vtable + 0x38);
                    abi_call3!(
                        method,
                        out.as_mut_ptr() as u32,
                        anchor as u32,
                        frame.as_ptr() as u32
                    );
                    player.set_unk_1fc(out[0]);
                    player.set_unk_200(out[1]);
                    player.set_unk_204(out[2]);
                    abi_call1!(D_CSV_DATA_DESTROY_ROUTE_STRUCT, frame.as_mut_ptr() as u32);
                    let hud = platform::read_u32(0x8042_A284) as usize;
                    let hud_obj3 = DWCamera::at(hud);
                    hud_obj3.set_unk_604((2) as i32);
                    hud_obj3.set_unk_5f4(((this + 0x1FC) as u32) as i32);
                    hud_obj3.set_unk_5f0((0) as i32);
                    hud_obj3.set_unk_624(0);
                    hud_obj3.set_unk_608((0) as i32);
                    hud_obj3.set_unk_71c(0x8031_D628);
                    player.set_unk_2c0((0x3C) as i32);
                }
            }
        }
        0x98 => {
            let mode = platform::read_u8(0x8042_A24D);
            let board = platform::read_u32(0x8042_9F7C) as usize;
            let board_obj4 = DInfo::at(board);
            if WmByteCell::at(board + DInfo::OFFSET_UNK_395 + mode as usize).value() == b'*' {
                abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
            } else if call0_ret(0x800F_CB50) == 0 {
                abi_call1!(ptr_at(ptr_at(this + DaWmPlayer::OFFSET_VPTR) + 0x68), this as u32);
            } else {
                let hud = platform::read_u32(0x8042_A284) as usize;
                let hud_obj4 = DWCamera::at(hud);
                hud_obj4.set_unk_604((7) as i32);
                hud_obj4.set_unk_5f4(((this + 0x1FC) as u32) as i32);
                hud_obj4.set_unk_5f0((0) as i32);
                hud_obj4.set_unk_624(0);
                hud_obj4.set_unk_608((0) as i32);
                hud_obj4.set_unk_71c(0x8031_D628);
            }
        }
        0x9E => {
            if call0_ret(0x800F_DF40) != 0 {
                set_player_animation_80799960(this, 4, 0xFFFF_FFFF);
                crate::platform::in_frame(crate::platform::rel(0x8079_EDD0u32), || play_voice_for_actor_and_children_8079edd0(this, 7));
                player.set_unk_240(2);
                let mut first = crate::platform::GuestLocal::new( [0u32; 3]);
                abi_call2!(0x800F_C2D0, first.as_mut_ptr() as u32, 2);
                abi_call2!(0x800F_6410, this, first.as_mut_ptr() as u32);
                let mut counts = crate::platform::GuestLocal::new( [0u32; 3]);
                abi_call2!(
                    0x800F_C2D0,
                    counts.as_mut_ptr() as u32,
                    player.unk_240()
                );
                let scale = platform::read_f32(0x8031_D3B4);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(0x8031_D4F8),
                    platform::read_f32(0x8031_D500) * scale,
                    platform::read_f32(0x8031_D504) * scale,
                    this as u32,
                    body.pos().addr,
                    0,
                    (platform::read_u16(0x8031_D4FC) as i16) as u32,
                    counts.as_mut_ptr() as u32,
                );
            }
        }
        0x9F => {
            player.set_unk_2c0((0) as i32);
            if call0_ret(0x800F_DF40) != 0 {
                player.set_unk_2c0((0x1E) as i32);
            }
        }
        0xA0 => {
            player.set_unk_22c(abi_call2!(
                    DA_WM_MAP_GET_INDEX,
                    platform::read_u32(0x8042_A18C),
                    crate::platform::rel(0x8081_B874u32)
                ));
        }
        0xA2 => {
            set_player_animation_80799960(this, 0xD, 0xFFFF_FFFF);
            player.set_unk_2c0((0) as i32);
            if (player.unk_27c() as u32) == 8 && call0_ret(0x800F_C830) != 0 {
                player.set_unk_2c0((0x1E) as i32);
            }
        }
        0xA4 => {
            let carrier = abi_call2!(0x8010_1630, manager, peer) as i32;
            // 0x8079D388..0x8079D398: `neg`/`or`/`rlwinm 1,31,31` is
            // `carrier != 0`.
            abi_call3!(
                crate::platform::rel(0x80C5_6270),
                player.unk_29c(),
                1,
                (carrier != 0) as u32
            );
        }
        _ => {}
    }
}

/// Runs one step of the world-map screen's state machine (`state` is the
/// `param_2` selector of `0x8079C2C0`).
///
/// The body is a single 157-entry table dispatch at `0x8081BB00` indexed by
/// `state - 6`; every index outside `0..=0x9C` and every unmapped entry lands on
/// `0x8079E008`, which raises the `+0x139` finish flag. The mapped entries are
/// translated below; the remaining blocks are the `0x8079E010` plain return.
/// Most entries are one of four shapes: poll `0x800F6AB0`/`0x800FDF40` and
/// finish, drive the `+0x2C0` countdown, forward to a virtual slot of the
/// `+0x60` vtable, or refresh the `+0xAC` position from the `+0x1FC` source.
///
/// # Original
/// - Ghidra: `FUN_8079d3c0` at `0x8079D3C0` (3176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079d3c0_FUN_8079d3c0.c`
/// - Jump table: `0x8081BB00`, 157 words, read out of the REL data segment.
///
/// # Arguments
/// * `this` - actor/screen object (`r3`; `r30` after the prologue).
/// * `state` - new state id (`r4`); the dispatch uses `state - 6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x2C0` countdown, the `+0x139` finish flag, `+0x124`, `+0x1A8`,
/// `+0x102`, the `+0xDC..+0xE4` colour triple, the `+0xB8..+0xC0` snapshot and
/// the `+0x23C`/`+0x240`/`+0x22C`/`+0x298` words; calls the `+0x60` vtable
/// slots `0x64`, `0x68`, `0x70`, `0x74`, `0x7C`, `0x84`, plus `0x8042`-relative
/// globals and the actor helpers listed per arm.
///
/// # Safety
/// `this` must be a live world-map actor: `+0x60` must hold a vtable, `+0x1D0`
/// an interface pointer, `+0x29C` a model handle, and the `0x8042A1xx`/
/// `0x8042A2xx` globals must be initialised.
///
/// # Confidence
/// high - the switch table is in the shipped data segment (only the entry base
/// `lis/addi r4,0x8082,-17664` = `0x8081BB00` had to be recomputed; the earlier
/// reading `0x8082BB00` was an addi sign error), every one of the 40 real case
/// blocks was disassembled and matched arm by arm, and the float constants
/// `0x807D00C4 = 1.0`, `0x807D0160 = 0.0`, `0x807D016C = 0.01`,
/// `0x807D0208 = 5.0`, `0x807D020C = 200.0`, `0x807D0210 = 2^52` were read from
/// the ELF. The `0x30` arm's `0x43300000` pair is the standard unsigned-16 to
/// double conversion (subtract `2^52`), so it is written as `count as f32`.
/// Arms `0x24`, `0x5A` and the default write the same `+0x139 = 1` byte and are
/// folded into `_`. Dead stores to the unused stack slots `r1+0x08`,
/// `r1+0x14`, `r1+0x2C` are omitted.
pub unsafe fn handle_player_cut_command_8079d3c0(this: usize, state: u32) {
    let player = DaWmPlayer::at(this);
    let demo = DWmDemoActor::at(this);
    let body = DBaseActor::at(this);
    match state {
        // 0x8079E010: plain return.
        6 | 0x0C | 0x26 | 0x41 | 0x57 => {}

        // 0x8079D404: rebuild the position from the `+0x264`/`+0x1FC` pair.
        0x0A => {
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            if abi_call4!(0x800F_DC30, this, this + 0x264, this + 0x1FC, 0) != 0 {
                abi_call1!(0x800F_6CB0, this);
                body.pos().set_x(player.unk_1fc());
                body.pos().set_y(player.unk_200());
                body.pos().set_z(player.unk_204());
                set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D468: three virtual queries gated by `0x80101630`.
        0x0B => {
            let arg = abi_call1!(0x8010_1630, platform::read_u32(0x8042_A1AC));
            let mut answer = actor_method1(this, 0x84, arg);
            if answer == 0 {
                answer = actor_method0(this, 0x74);
            } else {
                answer = actor_method0(this, 0x7C);
            }
            if answer != 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079D4E0: distance test against the `0x8031D45C` radius.
        0x1A => {
            if call_f32_u32x2(
                C_LIB_CHASE_POS,
                platform::read_f32(0x8031_D45C),
                body.pos().addr,
                (this + 0x1FC) as u32,
            ) != 0
            {
                body.set_draw_enabled(false);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D6B8: same rebuild as `0x0A` with the `1` mode flag.
        0x1E => {
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            if abi_call4!(0x800F_DC30, this, this + 0x264, this + 0x1FC, 1) != 0 {
                abi_call1!(0x800F_6CB0, this);
                body.set_draw_enabled(false);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D514: the `0x1A` gate without the `+0x124` clear.
        0x23 => {
            if call_f32_u32x2(
                C_LIB_CHASE_POS,
                platform::read_f32(0x8031_D45C),
                body.pos().addr,
                (this + 0x1FC) as u32,
            ) != 0
            {
                demo.set_unk_139(1);
            }
        }

        // 0x8079D540: collision hand-off, local delta and the `0x80C56xxx` burst.
        0x25 => {
            body.set_draw_enabled(false);
            let interface = player.unk_1d0() as usize;
            let interface_obj = WmPlayerUnk1d0::at(interface);
            vmethod0(interface, 0x4C);
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            let kind = abi_call2!(D_WM_LIB_GET_POINT_DIR, body.pos().addr, this + 0x1FC);
            crate::platform::in_frame(crate::platform::rel(0x8079_AFB0u32), || apply_course_node_value_8079afb0(this, this + 0x1FC, kind as i32));

            // observed: the three-float stack record is (x - x2, 0.0, z - z2).
            let delta = crate::platform::GuestLocal::new( [
                body.pos().x() - player.unk_1fc(),
                0.0,
                body.pos().z() - player.unk_204(),
            ]);
            let length = call_f32_1(0x801C_14C0, delta.as_ptr() as u32);
            if length < platform::read_f32(crate::platform::rel(0x807D_0208)) {
                player.set_unk_22c(player.unk_230());
                body.set_draw_enabled(true);
                if call0_ret(0x8010_1090) != 0 {
                    vmethod0(interface, 0x48);
                }
                player.set_unk_298(platform::read_f32(crate::platform::rel(0x807D_00C4)));
                let colour = platform::read_f32(0x8031_D3B4);
                body.scale().set_x(colour);
                body.scale().set_y(colour);
                body.scale().set_z(colour);
                // observed: r3 = this in the image at the call.
                crate::platform::in_frame(crate::platform::rel(0x8079_87E0u32), || enter_state_nine_at_map_object_807987e0(this));

                let model = player.unk_29c();
                abi_call1!(crate::platform::rel(0x80C5_60B0), model);
                abi_call3!(crate::platform::rel(0x80C5_61E0), model, 0x10, 0);
                let mut record = crate::platform::GuestLocal::new( [0f32; 3]);
                abi_call3!(
                    0x8010_0200,
                    record.as_mut_ptr() as u32,
                    platform::read_u32(0x8042_A18C),
                    player.unk_22c()
                );
                let handle = abi_call2!(crate::platform::rel(0x80C5_6B90), model, 0x40_0000);
                abi_call3!(crate::platform::rel(0x80C5_6600), model, handle, record.as_ptr() as u32);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D6FC: compare the sampled height against `200 + u16` at `+4`.
        0x30 => {
            abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
            abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
            let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(D_WM_LIB_PROJECT_SCREEN_POS, sample.as_mut_ptr() as u32, body.pos().addr);
            let count =
                // observed 0x8079D71C/0x8079D724/0x8079D72C: two loads before the
                // `lhz 0x4(r3)`.
                platform::read_u16(
                    platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize + 4,
                ) as u32;
            // observed: `lis 0x4330` + the unsigned halfword, minus the 2^52
            // double at 0x807D0210, then added to the 200.0 float.
            let limit = platform::read_f32(crate::platform::rel(0x807D_020C)) + count as f32;
            if limit < sample[0] {
                set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D76C
        0x39 => {
            if forward_to_fanm_is_stop_8079b1c0(this) != 0 {
                demo.set_unk_139(1);
            }
        }

        // 0x8079D784
        0x3D => {
            if abi_call2!(F_MANAGER_SEARCH_BASE_BY_PROF_NAME, 0x284, 0) == 0 {
                if forward_to_fanm_is_stop_8079b1c0(this) != 0 {
                    demo.set_unk_139(1);
                }
            } else if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                crate::platform::in_frame(crate::platform::rel(0x8077_0AA0u32), || broadcast_to_ship_actors_80770aa0(0));
                let colour = platform::read_f32(crate::platform::rel(0x807D_016C));
                body.scale().set_x(colour);
                body.scale().set_y(colour);
                body.scale().set_z(colour);
                body.set_draw_enabled(false);
                demo.set_unk_139(1);
            }
        }

        // 0x8079D7FC
        0x40 => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B1D0u32), || is_state_5_or_flag_370_or_check_clear_8079b1d0(this)) == 0 {
                actor_method0(this, 0x68);
            } else {
                abi_call1!(D_BASE_ACTOR_CALC_SPEED, this);
                abi_call1!(D_BASE_ACTOR_POS_MOVE, this);
                let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
                crate::platform::in_frame(crate::platform::rel(0x8079_B300u32), || offset_marker_by_area_anchor_8079b300(record.as_mut_ptr() as usize, this));
                crate::platform::in_frame(crate::platform::rel(0x8079_B060u32), || apply_value_from_source_8079b060(
                    this,
                    record.as_ptr() as u32,
                    this + 0x1FC,
                    player.unk_23c() as u32,
                ));
                if crate::platform::in_frame(crate::platform::rel(0x8079_F320u32), || check_collision_allowed_at_position_8079f320(this, this + 0x1FC)) != 0 {
                    abi_call1!(0x800F_DC80, this);
                    set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
                    platform::write_u32(platform::read_u32(0x8042_9F7C) as usize + 0x370, 0);
                    actor_method0(this, 0x68);
                }
            }
        }

        // 0x8079D8A4
        0x42 => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_E1E0u32), || update_player_group_jump_8079e1e0(this)) != 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DA60 / 0x8079D8C8: unconditional finish.
        0x44 | 0x45 => {
            actor_method0(this, 0x68);
        }

        // 0x8079D8DC: two-stage entrance sequence with a `+0x2C0` countdown.
        0x46 => {
            let count = player.unk_2c0();
            if count > 0 {
                player.set_unk_2c0(count - 1);
            } else if count == 0 {
                let interface = player.unk_1d0() as usize;
                let interface_obj2 = WmPlayerUnk1d0::at(interface);
                abi_call4!(
                    D_WM_SE_MANAGER_PLAY_PLY_VOICE,
                    platform::read_u32(0x8042_A27C),
                    0x0B,
                    interface_obj2.unk_151() as u32,
                    interface_obj2.unk_152() as u32
                );
                set_player_animation_80799960(this, 4, 0xFFFF_FFFF);

                let scale = platform::read_f32(0x8031_D3B4);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(0x8031_D534),
                    platform::read_f32(0x8031_D53C) * scale,
                    platform::read_f32(0x8031_D540) * scale,
                    this as u32,
                    body.pos().addr,
                    0,
                    platform::read_u16(0x8031_D538) as i16 as u32,
                    0x8037_7DE0,
                );

                let delta = crate::platform::GuestLocal::new( [
                    platform::read_f32(crate::platform::rel(0x807D_00C4)),
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                    platform::read_f32(crate::platform::rel(0x807D_0160)),
                ]);
                abi_call2!(0x800F_6410, this, delta.as_ptr() as u32);
                player.set_unk_2c0(-2);
            } else if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                abi_call5!(
                    D_WM_EFFECT_MANAGER_PLAY_EFFECT,
                    platform::read_u32(0x8042_A26C),
                    0,
                    body.pos().addr,
                    0,
                    0
                );
                if player.unk_2c0() == -2 {
                    actor_method0(this, 0x68);
                } else {
                    player.set_unk_2c0(player.unk_2c0() - 1);

                    let scale = platform::read_f32(0x8031_D3B4);
                    call_f32x3_u32x5(
                        0x800F_69F0,
                        platform::read_f32(0x8031_D534),
                        platform::read_f32(0x8031_D53C) * scale,
                        platform::read_f32(0x8031_D540) * scale,
                        this as u32,
                        body.pos().addr,
                        0,
                        platform::read_u16(0x8031_D538) as i16 as u32,
                        0x8037_7DE0,
                    );

                    let delta = crate::platform::GuestLocal::new( [
                        platform::read_f32(crate::platform::rel(0x807D_00C4)),
                        platform::read_f32(crate::platform::rel(0x807D_0160)),
                        platform::read_f32(crate::platform::rel(0x807D_0160)),
                    ]);
                    abi_call2!(0x800F_6410, this, delta.as_ptr() as u32);
                }
            }

            if body.pos().y() < body.prev_pos().y() {
                set_player_animation_80799960(this, 2, 0xFFFF_FFFF);
            }
        }

        // 0x8079DA74
        0x47 => {
            if (player.unk_228() as u32) == 0 {
                platform::write_u32(
                    platform::read_u32(0x8042_9F7C) as usize + 0x44,
                    player.unk_238(),
                );
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DAAC
        0x49 => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_F040u32), || run_arrival_state_machine_8079f040(this)) != 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DAD0
        0x4B | 0x4D => {
            if player.unk_2c0() <= 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DAA4
        0x4C => {
            crate::platform::in_frame(crate::platform::rel(0x8079_E4E0u32), || advance_to_state_d_on_target_8079e4e0(this));
        }

        // 0x8079DE10
        0x56 => {
            if return_1_8079ef10() != 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DBC0
        0x59 => {
            crate::platform::in_frame(crate::platform::rel(0x8079_E680u32), || advance_air_state_8079e680(this));
            if actor_method0(this, 0x64) != 0
                && (call0_ret(0x800F_C810) != 0 || call0_ret(0x800F_C830) != 0)
            {
                crate::platform::in_frame(crate::platform::rel(0x8079_9340u32), || move_to_adjacent_node_80799340(this, (this + 0xAC) as *const [f32; 3]));
                crate::platform::in_frame(crate::platform::rel(0x8079_BE80u32), || reset_proximity_latches_8079be80(this, player.unk_23c() as u32));
                arm_rotation_interpolation_807970a0(this);
            }
        }

        // 0x8079DAF0
        0x5B => {
            let count = player.unk_2c0();
            if count > 1 {
                player.set_unk_2c0(count - 1);
            } else if count == 1 {
                abi_call2!(DA_WM_PLAYER_ATTACK_MAP_ENEMY, this, 0);
                crate::platform::in_frame(crate::platform::rel(0x8079_E310u32), || start_jump_from_current_position_8079e310(this));
                set_field_228_807984f0(this);
                player.set_unk_2c0(player.unk_2c0() - 1);
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8079_E4E0u32), || advance_to_state_d_on_target_8079e4e0(this));
            }
        }

        // 0x8079DC28
        0x64 => {
            let count = player.unk_2c0();
            if count > 0 {
                player.set_unk_2c0(count - 1);
            } else if count == 0 {
                let vtable = platform::read_u32(this + DaWmPlayer::OFFSET_VPTR) as usize;
                let method = platform::read_u32(vtable + 0x70) as usize;
                abi_call3!(method, this, 3, 0);
                player.set_unk_2c0(player.unk_2c0() - 1);
            } else if actor_method0(this, 0x74) != 0 {
                player.set_unk_23c((4) as i32);
                player.set_unk_240(4);
                body.prev_pos().set_x(body.pos().x());
                body.prev_pos().set_y(body.pos().y());
                body.prev_pos().set_z(body.pos().z());
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DCC0
        0x70 => {
            let model = player.unk_29c() as usize;
            if Rec8079d3c0Model::at(model).unk_74() == 0 {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DD28
        0x7A => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
                let colour = platform::read_f32(0x8031_D3B4);
                body.scale().set_x(colour);
                body.scale().set_y(colour);
                body.scale().set_z(colour);
                if call0_ret(0x800F_C040) == 0 {
                    player.set_unk_240(5);
                } else {
                    player.set_unk_240(2);
                }
                body.prev_pos().set_x(body.pos().x());
                body.prev_pos().set_y(body.pos().y());
                body.prev_pos().set_z(body.pos().z());
                actor_method0(this, 0x68);
            }
            if body.pos().y() < body.prev_pos().y() {
                player.set_unk_1a8(1);
            }
        }

        // 0x8079DCE4
        0x7B => {
            if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                body.set_draw_enabled(false);
                actor_method0(this, 0x68);
            }
            if body.pos().y() < body.prev_pos().y() {
                player.set_unk_1a8(0);
            }
        }

        // 0x8079DDD0
        0x7E => {
            let model = player.unk_29c() as usize;
            // observed: 0x801C1650 returns the squared distance in f1, and
            // 0x802BE470 (a square root) takes it straight from f1.
            let squared = call_u32x2_f32(0x801C_1650, (model + 0x0C) as u32, (model + 0x30) as u32);
            let elapsed = call_f32_f32(MATH_FLOAT_SQRT, squared);
            if elapsed < platform::read_f32(crate::platform::rel(0x807D_016C)) {
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DEE0
        0x87 => {
            if abi_call1!(0x800F_DF40, this) == 0 {
                actor_method0(this, 0x68);
            } else if actor_method0(this, 0x7C) != 0 {
                body.angle().set_y(0);
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DB90
        0x8E => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) == 0 {
                actor_method0(this, 0x68);
            } else {
                crate::platform::in_frame(crate::platform::rel(0x8079_E680u32), || advance_air_state_8079e680(this));
            }
        }

        // 0x8079DB3C
        0x8F => {
            if crate::platform::in_frame(crate::platform::rel(0x8079_B260u32), || find_and_select_node_record_8079b260(this)) == 0 {
                actor_method0(this, 0x68);
            } else if player.unk_2c0() <= 0 {
                actor_method0(this, 0x68);
            } else {
                player.set_unk_2c0(player.unk_2c0() - 1);
            }
        }

        // 0x8079DE34
        0x91 => {
            if player.unk_2c0() <= 0 {
                crate::platform::in_frame(crate::platform::rel(0x8079_B5B0u32), || move_player_to_w1x0_node_8079b5b0(this));
                actor_method0(this, 0x68);
            } else {
                player.set_unk_2c0(player.unk_2c0() - 1);
            }
        }

        // 0x8079DE68: only advance once the world transform has settled.
        0x97 | 0x98 => {
            let world = platform::read_u32(0x8042_A284) as usize;
            let wm_camera = DWCamera::at(world);
            let settled = wm_camera.unk_4ec() == wm_camera.unk_4e0()
                && wm_camera.unk_4f0() == wm_camera.unk_4e4()
                && wm_camera.unk_4f4() == wm_camera.unk_4e8();
            if settled {
                if player.unk_2c0() <= 0 {
                    actor_method0(this, 0x68);
                } else {
                    player.set_unk_2c0(player.unk_2c0() - 1);
                }
            }
        }

        // 0x8079DF40
        0x9E => {
            if abi_call1!(0x800F_DF40, this) == 0 {
                actor_method0(this, 0x68);
            } else if abi_call1!(D_WM_DEMO_ACTOR_PROC_DEMO_JUMP_BASE, this) != 0 {
                set_player_animation_80799960(this, 0, 0xFFFF_FFFF);
                player.set_unk_240(6);
                body.prev_pos().set_x(body.pos().x());
                body.prev_pos().set_y(body.pos().y());
                body.prev_pos().set_z(body.pos().z());
                body.angle().set_y(0);
                let interface = player.unk_1d0() as usize;
                let interface_obj3 = WmPlayerUnk1d0::at(interface);
                platform::in_frame(crate::platform::rel(0x8079_EE70u32), || {
                    spawn_effect_and_play_sound_8079ee70(
                        player.unk_22c(),
                        body.pos().addr,
                        interface_obj3.unk_151() as u32,
                        interface_obj3.unk_152() as u32,
                    );
                });
                actor_method0(this, 0x68);
            }
        }

        // 0x8079DFDC
        0x9F | 0xA2 => {
            if player.unk_2c0() <= 0 {
                actor_method0(this, 0x68);
            } else {
                player.set_unk_2c0(player.unk_2c0() - 1);
            }
        }

        // 0x8079E008: default table entries, plus `0x24` (0x8079D6AC) and
        // `0x5A` (0x8079DC1C) which store the same byte.
        _ => {
            demo.set_unk_139(1);
        }
    }
}

/// Start-up for a course-tree record actor: resolves the record id, places the
/// actor, picks the handler state `+0x27C` from the character/area ladder and
/// publishes the previous position and the `0x80775080` record.
///
/// # Original
/// - Ghidra: `FUN_807962b0` at `0x807962B0` (1428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807962b0_FUN_807962b0.c`,
///   re-read word by word from `work/rels/elf/d_basesNP.elf`
///   (`0x807962B0..0x80796840`, `blr` at `0x80796840`).
///
/// # Arguments
/// * `this` - record actor; `+0x22C` record id, `+0x27C` state, `+0xAC..+0xB4`
///   position, `+0x384..+0x38C` target, `+0x3D4` camera-axis selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the id/state/position words, clears the halfword at `0x8042A19E`,
/// re-arms the scene effect through `0x807C3B00`/`0x807C3AC0`/`0x807C3A40`, and
/// stores the `0x80775080` record at `+0x2E0`.
///
/// # Safety
/// `this` must be a live actor and `0x8042A18C`/`0x80429F7C` must hold live
/// singletons; `0x80100200` writes three floats through the pointer given here.
///
/// # Confidence
/// high - every store offset, comparison and table stride is literal in the raw
/// words. The only soft spot is the role of `0x801002C0`: its Rust body returns
/// `()`, so the caller-visible `r3` (the `0x800F53A0` result) is taken from
/// `abi_call2!`'s return value, which is exactly the `stw r3` the original
/// emits at `0x80796328`.
pub unsafe fn da_wm_player_init_start_point(this: usize) {
    let player = DaWmPlayer::at(this);
    let body = DBaseActor::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let save = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(save);
    let mut scale = platform::read_f32(crate::platform::rel(0x807D_00C4));

    player.set_unk_2f8(-1);
    platform::write_u16(0x8042_A19E, 0);

    if platform::read_u8(0x8042_A248) == 0 {
        player.set_unk_22c(info.unk_44());
    } else {
        // unknown: 0x801002C0 is `void` in Rust; the caller keeps the r3 left
        // by its tail call 0x800F53A0, which is what the ABI wrapper returns.
        let id = abi_call2!(DA_WM_MAP_GET_INDEX, scene, 0x8042_A248u32);
        player.set_unk_22c(id);
        let table = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
        if abi_call3!(0x800F_57A0, table, id, 0x400) != 0 {
            player.set_unk_27c((2) as i32);
        } else if crate::platform::in_frame(crate::platform::rel(0x8077_5150u32), || get_point_field_50_80775150(scene, id)) != 0 {
            player.set_unk_27c((1) as i32);
        }
    }

    if platform::read_u8(0x8042_A24D) == 7
        && abi_call2!(DA_WM_MAP_GET_INDEX, scene, crate::platform::rel(0x8081_B7CCu32)) == player.unk_22c()
    {
        player.set_unk_240(3);
    }

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        position.as_mut_ptr() as u32,
        scene,
        player.unk_22c()
    );
    body.pos().set_x(position[0]);
    body.pos().set_y(position[1]);
    body.pos().set_z(position[2]);

    let table = scene + world_scene.unk_338c() as usize * 0x16518 + 0x3394;
    if abi_call3!(
        0x800F_57A0,
        table,
        player.unk_22c(),
        0x800
    ) != 0
    {
        let y = body.pos().y() + platform::read_f32(crate::platform::rel(0x807D_0164));
        body.pos().set_y(y);
    }

    // unknown: 0x800F9840 maps a route node to a character kind, 0x800FA9C0 to
    // an area/node classifier; both verdicts are literal.
    let character = abi_call1!(
        D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO,
        crate::platform::in_frame(crate::platform::rel(0x8077_5100u32), || get_point_field_48_80775100(scene, player.unk_22c()))
    ) as i32;
    if character != 11 {
        let area = platform::read_u8(0x8042_A24D) as u32;
        let kind = abi_call3!(
            D_WM_LIB_GET_CURRENT_PLAY_RESULT_STATUS,
            area,
            crate::platform::in_frame(crate::platform::rel(0x8077_5100u32), || get_point_field_48_80775100(scene, player.unk_22c())),
            player.unk_22c()
        ) as i32;
        if kind != 8 && kind != 0 {
            if (1..=3).contains(&character) || character == 10 {
                let z = body.pos().z() - platform::read_f32(crate::platform::rel(0x807D_0168));
                body.pos().set_z(z);
            } else if character == 8 {
                if call0_ret(0x800F_BFB0) == 0 {
                    scale = platform::read_f32(crate::platform::rel(0x807D_016C));
                } else {
                    let crew = get_global_8042a24d_807714f0();
                    let verdict = abi_call1!(0x800F_B320, crew as u32);
                    if verdict == 0 && kind != 0 {
                        player.set_unk_27c((3) as i32);
                        scale = platform::read_f32(crate::platform::rel(0x807D_016C));
                    } else if (kind as u32).wrapping_sub(2) <= 2 {
                        player.set_unk_27c((4) as i32);
                        scale = platform::read_f32(crate::platform::rel(0x807D_016C));
                    } else if kind == 5 {
                        player.set_unk_27c((4) as i32);
                        scale = platform::read_f32(crate::platform::rel(0x807D_016C));
                    } else if kind != 0 && kind != 8 {
                        player.set_unk_27c((3) as i32);
                        scale = platform::read_f32(crate::platform::rel(0x807D_016C));
                    }
                }
            } else if character != 4 && character != 9 && character != 6 {
                scale = platform::read_f32(crate::platform::rel(0x807D_016C));
            }
        }
    }

    if crate::platform::in_frame(crate::platform::rel(0x8079_B1D0u32), || is_state_5_or_flag_370_or_check_clear_8079b1d0(this)) != 0 {
        player.set_unk_27c((5) as i32);
    } else if is_manager_state_2_8079b700() != 0 {
        player.set_unk_27c((6) as i32);
    } else if is_manager_state_3_8079b240() != 0 {
        player.set_unk_27c((7) as i32);
    }

    if abi_call1!(D_WM_LIB_GET_COURSE_TYPE_FROM_COURSE_NO, info.unk_54()) == 5 {
        let kind = abi_call3!(
            D_WM_LIB_GET_CURRENT_PLAY_RESULT_STATUS,
            info.unk_50(),
            info.unk_54(),
            player.unk_22c()
        ) as i32;
        if kind == 1 || kind == 6 {
            player.set_unk_27c((9) as i32);
        }
        if (call0_ret(0x800F_C810) != 0 || call0_ret(0x800F_C830) != 0)
            && kind != 1
            && kind != 6
            && kind != 8
            && kind != 0
        {
            let table = scene + world_scene.unk_338c() as usize * 0x3F08 + 0x5C7F4;
            let effect = abi_call3!(
                D_WM_CONNECT_GET_DIR,
                table,
                platform::read_u32(crate::platform::rel(0x8083_2EB0)),
                player.unk_22c()
            );
            player.set_unk_23c((effect) as i32);

            let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call3!(
                0x8010_0200,
                anchor.as_mut_ptr() as u32,
                scene,
                info.unk_48()
            );
            // observed: the local handed to 0x800F6410 is {delta, anchor}.
            let mut record = crate::platform::GuestLocal::new( [0f32; 6]);
            record[0] = body.pos().x() - anchor[0];
            record[1] = body.pos().y() - anchor[1];
            record[2] = body.pos().z() - anchor[2];
            record[3] = anchor[0];
            record[4] = anchor[1];
            record[5] = anchor[2];
            abi_call2!(0x800F_6410, this, record.as_mut_ptr() as u32);
            player.set_unk_27c((8) as i32);
        }
        if call0_ret(0x800F_C7F0) != 0 {
            player.set_unk_27c((0x0B) as i32);
            if kind == 1 || kind == 6 {
                player.set_unk_27c((0x0C) as i32);
            }
            scale = platform::read_f32(crate::platform::rel(0x807D_016C));
        }
    }

    if info.unk_50() == 7
        && info.unk_54() == 0x25
        && abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, 7, 0x25) != 0
    {
        player.set_unk_27c((0x0A) as i32);
        scale = platform::read_f32(crate::platform::rel(0x807D_016C));
    }

    body.set_gravity(platform::read_f32(0x8042_D0B4));
    body.set_fall_speed_limit(platform::read_f32(0x8042_D0B8));
    player.set_unk_1ac(-1);
    player.set_unk_1b0(-1);
    if abi_call2!(D_WM_LIB_IS_COURSE_FIRST_CLEAR, 0, 2) != 0 {
        abi_call5!(0x800F_2A00, 0x2AA, this, 0, 0, 0);
    }

    let size = scale * platform::read_f32(0x8031_D3B4);
    body.scale().set_x(size);
    body.scale().set_y(size);
    body.scale().set_z(size);

    let effect = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
    if get_guide_unk_438_807c3b00(effect) == 0 {
        open_guide_second_half_raise_flag_807c3ac0(effect);
    }
    if character != 11 && info.unk_50() == platform::read_u8(0x8042_A24D) as u32
    {
        let kind = abi_call3!(
            D_WM_LIB_GET_CURRENT_PLAY_RESULT_STATUS,
            platform::read_u8(0x8042_A24D) as u32,
            crate::platform::in_frame(crate::platform::rel(0x8077_5100u32), || get_point_field_48_80775100(scene, player.unk_22c())),
            player.unk_22c()
        );
        if kind == 0 || kind == 1 || kind == 6 || kind == 8 {
            open_guide_state_raise_flag_807c3a40(effect);
        }
    }

    body.prev_pos().set_x(body.pos().x());
    body.prev_pos().set_y(body.pos().y());
    body.prev_pos().set_z(body.pos().z());
    da_wm_player_init_ply_connect_stage();
    player.set_unk_2e0(crate::platform::in_frame(crate::platform::rel(0x8077_5080u32), || get_first_valid_link_80775080(scene, player.unk_22c())) as u32);
}

/// Commits the selected course through the movie-scene transition path.
///
/// Resolves `0x80100030(scene, [this+0x22C], stack5)` and copies its five bytes
/// to `0x8042A248` (`0x802E19F8`), sets the three course-select fields
/// (`+0x50 = 0xFF`, `+0x54 = 0xFF`, `+0x60 = 0`), projects the course camera
/// point with `0x80100200` and turns it into the transition pair stored at
/// `[0x80429C30]+0x1B4/+0x1B8` (`0x80100DA0`), raises the `+0x1C2` byte, runs
/// the `0x800B0DB0(5)`/`0x800B0A20(0x3C)` pair and finally calls
/// `0x80102690(world, resolved & 0xFF, param & 0xFF)`.
///
/// # Original
/// - Ghidra: `FUN_8079f900` at `0x8079F900` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079f900_FUN_8079f900.c`
/// - Raw words: `mr r5,r4` then `lwz r4,0x22C(r3)` in the four-instruction
///   thunk at `0x8079F900`; `bl 0x80100030`; `bl 0x802E19F8(...,5)`;
///   `li r3,0xFF` twice into `+0x50`/`+0x54`; `stw r0,0x60`;
///   `bl 0x80100200(r1+0x24,scene,[r27+0x22C])`; three `lfs`/`stfs` copies;
///   `bl 0x80100DA0`; `stfs` to `+0x1B4`/`+0x1B8`; `stb r0,0x1C2` with
///   `li r0,1`; `bl 0x800B0DB0(5)`; `bl 0x800B0A20(0x3C)`;
///   `bl 0x80102690`.
///
/// # Arguments
/// * `this` - session object; the course id lives at `+0x22C`.
/// * `mode` - incoming `r4`, masked to a byte for the final call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites `0x8042A248[0..5]`, the course `+0x50`/`+0x54`/`+0x60` words, the
/// transition `+0x1B4`/`+0x1B8` floats and `+0x1C2` byte, and calls the four
/// helpers listed above.
///
/// # Safety
/// The scene `0x8042A18C`, the course `0x80429F7C` and the transition
/// `0x80429C30` objects must be live.
///
/// # Confidence
/// high - all offsets, the `5`/`0xFF`/`1`/`5`/`0x3C` literals and the two
/// output buffers are literal. Ghidra binds the save-helper return to `r3` and
/// the incoming `r4` to a 64-bit half, which is why its `+0x22C` base prints as
/// `param_2 + 0x22C`; the raw words read `[r27+0x22C]` with `r27 = r3`.
pub unsafe fn commit_course_selection_8079f900(this: usize, mode: u32) {
    let player = DaWmPlayer::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(course);

    let mut resolved = crate::platform::GuestLocal::new( [0u8; 8]);
    let selector = abi_call3!(
        0x8010_0030,
        scene,
        player.unk_22c(),
        resolved.as_mut_ptr() as u32
    );
    abi_call3!(
        0x802E_19F8,
        0x8042_A248,
        resolved.as_ptr() as u32,
        5
    );

    info.set_unk_50(0xFF);
    info.set_unk_54(0xFF);
    info.set_unk_60(0);

    let mut point = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call3!(
        0x8010_0200,
        point.as_mut_ptr() as u32,
        scene,
        player.unk_22c()
    );

    let mut projected = crate::platform::GuestLocal::new( [point[0], point[1], point[2]]);
    let mut pair = crate::platform::GuestLocal::new( [0f32; 2]);
    abi_call3!(
        0x8010_0DA0,
        pair.as_mut_ptr() as u32,
        this,
        projected.as_mut_ptr() as u32
    );

    let transition = platform::read_u32(0x8042_9C30) as usize;
    let transition_obj = Obj80429C30::at(transition);
    transition_obj.set_unk_1b4(pair[0]);
    transition_obj.set_unk_1b8(pair[1]);
    transition_obj.set_unk_1c2(1);

    abi_call1!(D_FADER_SET_FADER, 5);
    abi_call1!(D_FADER_START_FADE_IN, 0x3C);
    abi_call3!(
        D_SC_W_MAP_SET_NEXT_WORLD_SCENE,
        platform::read_u8(0x8042_A24D) as u32,
        selector & 0xFF,
        mode & 0xFF
    );
}

/// Picks this world's ghost record id out of `{0x20, 0x21, 0x22}`.
///
/// # Original
/// - Ghidra: `FUN_8079fa10` at `0x8079FA10` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8079fa10_FUN_8079fa10.c`
/// - Raw words: `bl 0x802dcd74` (`_savegpr`); `rlwinm r29,r4,2,22,29`;
///   `lwzu r6,0x26C(r7)` + two `lwz` (`0x20`/`0x21`/`0x22`) into the
///   `r1+8`..`r1+0x10` locals; `lwz r28,0x70(r3)` off the board pointer;
///   the `cmpi cr0,28,r28,0` / `blt` retry loop calling `0x800B2EE0(3)`;
///   `stw r28,0x70(r3)`; the three-trip scan over `0x800FAE40`; and
///   `rlwinm r3,r28,0,24,31` before `_restgpr`.
///
/// # Arguments
/// * `this` - forwarded untouched as `r3` to `0x800FAE40`.
/// * `index` - board slot; its low byte scales the `+0x70` cell.
///
/// # Returns
/// The selected record id, truncated to its low byte.
///
/// # Side effects
/// May roll `0x800B2EE0(3)` until the pick differs from `board+0x58` and store
/// it into `board + index*4 + 0x70`; up to three `0x800FAE40` probes.
///
/// # Safety
/// `0x80429F7C` must hold a live board and the three ids must be readable.
///
/// # Confidence
/// high - the three ids, the `0x70` cell, the `< 0` sentinel and the three-trip
/// scan are literal. The board (not `this`) is the object indexed by `+0x70`,
/// which the raw `lwz r0,-0x6084` + `add r3,r0,r29` makes explicit.
pub unsafe fn pick_enemy_course_number_8079fa10(this: usize, index: u32) -> u32 {
    let offset = ((index & 0xFF) as usize) * 4;
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let table = crate::platform::rel(TBL_807D026C);
    let courses = crate::platform::GuestLocal::at_frame(
        8,
        [
            platform::read_u32(table),
            platform::read_u32(table + 4),
            platform::read_u32(table + 8),
        ],
    );
    let mut entry = WmWordCell::at(board + DInfo::OFFSET_UNK_70 + offset).value();
    if (entry as i32) < 0 {
        loop {
            let pick = abi_call1!(D_GAME_COM_RND_INT, 3);
            entry = if pick < 3 {
                courses[pick as usize]
            } else if cfg!(feature = "guest-memory") {
                platform::read_u32(courses.as_ptr() as usize + pick.wrapping_mul(4) as usize)
            } else {
                platform::read_u32(table + pick.wrapping_mul(4) as usize)
            };
            let board = platform::read_u32(0x8042_9F7C) as usize;
            if entry != DInfo::at(board).unk_58() {
                WmWordCell::at(board + DInfo::OFFSET_UNK_70 + offset).set_value(entry);
                break;
            }
        }
    }
    let mut result = entry;
    for i in 0..3usize {
        let candidate = courses[i];
        if abi_call2!(D_WM_LIB_IS_COURSE_CLEAR, index, candidate) == 0 {
            result = candidate;
            break;
        }
    }
    result & 0xFF
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;
    use crate::game::layouts::RecWmModelRecordApplySource;
    use crate::game::layouts::RecWmEffectTransitionSpawnDescriptor;
    use crate::game::layouts::RecWmModelRecordApplyManager;
    use crate::game::layouts::RecWmEffectTransitionSpawnObject;
    use crate::game::layouts::RetFun800bbbb0;


/// Applies a world-map model record to the active object mode.
///
/// When the mode byte at `r13-0x5433` is not `3`, the transition helper
/// [`wm_effect_transition_spawn`] runs first with `when = 1`. The function then
/// stores `0x2A` into the manager's `+0x54`, copies the four-word record
/// selected by `0x800BBBB0(manager, mode, flags)` into a 16-byte stack block,
/// and submits it through `0x800BBB70`. `0x800FC190(mode, flags, 3)` closes the
/// update.
///
/// # Original
/// - Ghidra: `FUN_80101170` at `0x80101170` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80101170_FUN_80101170.c`
///
/// # Arguments
/// * `object` - world-map object whose model record is being switched.
/// * `source` - source record; only its `+4` flag word is read here.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May spawn the transition effect, writes `manager+0x54`, and writes the packed
/// record through `0x800BBB70`.
///
/// # Safety
/// `object`, `source`, the SDA manager pointer, and the record returned by
/// `0x800BBBB0` must be valid.
///
/// # Confidence
/// medium - the call order and stores are explicit; the mode/record semantics
/// are inferred from the neighbouring WorldMap effect code.
pub unsafe fn wm_model_record_apply(object: usize, source: usize) {
    if platform::read_u8(SDA_5433_BYTE) != 3 {
        wm_effect_transition_spawn(object, 1);
    }
    platform::call1(FUN_800F7970, source as u32);
    let manager = platform::read_u32(SDA_5704_PTR) as usize;
    RecWmModelRecordApplyManager::at(manager).set_unk_54(0x2A);
    let mode = platform::read_u8(SDA_5433_BYTE) as u32;
    let flags = RecWmModelRecordApplySource::at(source).unk_4() & 0xF;
    let record = platform::call3(FUN_800BBBB0, manager as u32, mode, flags) as usize;
    let record_obj = RetFun800bbbb0::at(record);
    // observed: the C stacks three copied words plus
    // `CONCAT13(1, (int3)record[3])`, i.e. a leading 1 byte and the low three
    // bytes of the fourth word in big-endian order.
    let mut block = crate::platform::GuestLocal::new( [0u8; 16]);
    block[0..4].copy_from_slice(&platform::read_u32(record).to_be_bytes());
    block[4..8].copy_from_slice(&record_obj.unk_4().to_be_bytes());
    block[8..12].copy_from_slice(&record_obj.unk_8().to_be_bytes());
    let word = record_obj.unk_c();
    block[12] = 1;
    block[13] = (word >> 16) as u8;
    block[14] = (word >> 8) as u8;
    block[15] = word as u8;
    platform::call4(
        FUN_800BBB70,
        manager as u32,
        mode,
        flags,
        block.as_ptr() as u32,
    );
    platform::call3(FUN_800FC190, mode, flags, 3);
}

/// Spawns the `0xF` world-map transition effect and its two sound records.
///
/// Builds the position `(+0xAC, +0xB0 + 50.0, +0xB4)`, calls
/// `0x80103390(effect table, 0xF, position, 0, 0)`, then `0x80100F90(object, 0)`.
/// A zero `when` also plays record `1`; record `5` is always played with `0.0`.
/// The two per-record selector bytes come from the descriptor at `+0x1D0`.
///
/// # Original
/// - Ghidra: `FUN_80101230` at `0x80101230` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80101230_FUN_80101230.c`
///
/// # Arguments
/// * `object` - world-map object being left.
/// * `when` - when non-zero, record `1` is skipped.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect, calls the object reset helper, and plays up to two sound
/// records.
///
/// # Safety
/// `object` and its `+0x1D0` descriptor must be live; the SDA effect table and
/// pool pointers must be initialised.
///
/// # Confidence
/// high - the position fields, branches, and record arguments are explicit.
pub unsafe fn wm_effect_transition_spawn(object: usize, when: i32) {
    let mut position = crate::platform::GuestLocal::new( [0u8; 12]);
    position[0..4].copy_from_slice(&RecWmEffectTransitionSpawnObject::at(object).unk_ac().to_be_bytes());
    let height = RecWmEffectTransitionSpawnObject::at(object).unk_b0() + read_f32(R2_5F90_50);
    position[4..8].copy_from_slice(&height.to_bits().to_be_bytes());
    position[8..12].copy_from_slice(&RecWmEffectTransitionSpawnObject::at(object).unk_b4().to_be_bytes());
    platform::call5(
        FUN_80103390,
        platform::read_u32(SDA_5414_WORD),
        0xF,
        position.as_ptr() as u32,
        0,
        0,
    );
    platform::call2(FUN_80100F90, object as u32, 0);
    let descriptor = RecWmEffectTransitionSpawnObject::at(object).unk_1d0() as usize;
    if when == 0 {
        platform::call4(
            FUN_80104FD0,
            platform::read_u32(SDA_5404_WORD),
            1,
            RecWmEffectTransitionSpawnDescriptor::at(descriptor).unk_151() as u32,
            RecWmEffectTransitionSpawnDescriptor::at(descriptor).unk_152() as u32,
        );
    }
    // observed: 0x801012B0 reads `+0x1D0` again.
    let descriptor = RecWmEffectTransitionSpawnObject::at(object).unk_1d0() as usize;
    call_f64_u32_u32_u32_u32(
        FUN_80105060,
        read_f32(R2_5F9C_ZERO) as f64,
        platform::read_u32(SDA_5404_WORD),
        5,
        RecWmEffectTransitionSpawnDescriptor::at(descriptor).unk_151() as u32,
        RecWmEffectTransitionSpawnDescriptor::at(descriptor).unk_152() as u32,
    );
}
}

