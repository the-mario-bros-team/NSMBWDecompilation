//! `daStrongBox_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SStrongBoxTargetS;
use crate::game::layouts::{DActor, DActorMng, DActorState, DBaseActor, DaStrongBox, SPeachCastlePoolS, SSceneStepManagerS, SValueObjectS};
use crate::game::bases::*;


/// Waits for the scene to reach step `8`, then opens the box.
///
/// # Original
/// - Ghidra: `FUN_8073db80` at `0x8073DB80` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073db80_FUN_8073db80.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; scene manager `0x80429F10`, timer
///   `+0xEC`, landing byte `+0x902`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when the scene field `+0x134` equals `8`: stores `1.5`
/// (`DAT_807cde94`) in `+0xEC`, clears `+0x902`, queues sound `0x253` at the
/// actor position and switches the state object to descriptor `0x80831348`
/// (`daStrongBox_c::StateID_AppearWai...`).
///
/// # Safety
/// The scene manager and sound manager must be live.
///
/// # Confidence
/// high - the guard, the constant, the id and the descriptor are literal.
pub unsafe fn da_strong_box_execute_state_coin_wait(actor: usize) {
    if SSceneStepManagerS::at(platform::read_u32(0x8042_9F10) as usize).unk_134() == 8 {
        crate::game::layouts::RecDaStrongBoxExecuteStateCoinWaitActor::at(actor as usize).set_speed( platform::read_u32(crate::platform::rel(0x807C_DE94)));
        DaStrongBox::at(actor).set_unk_902(0);
        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x253,
            sample.as_ptr() as u32,
            0
        );
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1348));
    }
}

/// Per-frame coin-wait body: landing smoke, timer and the collect hand-off.
///
/// # Original
/// - Ghidra: `FUN_8073dc50` at `0x8073DC50` (528 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073dc50_FUN_8073dc50.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; ground probe `+0x1EC`, variant `+0x8E0`,
///   reader count `+0x8E8`, item index `+0x8DC`, player byte `+0x8FF`, flags
///   `+0x902`/`+0x905`.
///
/// # Returns
/// Nothing (the early `return` is the "player has no collect input" path).
///
/// # Side effects
/// Runs the per-frame prelude `0x8006CDE0`/`0x8006CD40`, emits
/// `Wm_en_landsmoke` once on the first grounded frame, stops the `+0x410`
/// animation and advances [`strong_box_advance_open_flicker`] when the variant is `1`; otherwise
/// clears `+0x905` unless the global at `0x80428730` is `0x2EE`. On a collect it
/// writes the player state (`0x80429C94`/`0x80429CA8`/`0x80429CD4`/
/// `0x80429F10`/`0x8042A070`/`0x80429D40`), plays cue `0xB8` or `0x255` and
/// switches to descriptor `0x80831388` (`StateID_Open`).
///
/// # Safety
/// The player/sound/scene managers and the effect factory must be live.
///
/// # Confidence
/// medium - every guard, id and store is literal, but the meaning of
/// `0x8006CDE0`/`0x8006CD40` and of the six main.dol globals written here is
/// `// inferred:` from the surrounding code.
pub unsafe fn da_strong_box_execute_state_appear_wait(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    // unknown: 0x8006CDE0/0x8006CD40 are the shared per-frame prelude pair
    // (matrix/camera scope plus the actor update).
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + DActor::OFFSET_BC) != 0 {
        if strong_box.unk_902() == 0 {
            let smoke = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x807C_DEB4)); 3]);
            abi_call5!(
                0x8016_C890,
                crate::platform::rel(0x8080_EFC8u32),
                0,
                actor + DaStrongBox::OFFSET_UNK_8C0,
                0,
                smoke.as_ptr() as u32
            );
        }
        strong_box.set_unk_902(1);
    }

    if strong_box.unk_8e0() == 1 {
        if strong_box.unk_902() != 0 {
            vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
            strong_box_advance_open_flicker(actor);
        }
    // observed 0x8073DCD8 `lhz r0,0xffff8730(r3)` + `cmpli 0x2EE`: a halfword.
    } else if platform::read_u16(0x8042_8730) as u32 != 0x2EE {
        strong_box.set_unk_905(0);
    }

    if strong_box.unk_905() != 0 && strong_box.unk_902() != 0 {
        let player_slot = strong_box.unk_8ff();
        if strong_box.unk_8e0() == 1 {
            // `slw` takes a six-bit count: a slot of 0xFF (63) gives 0.
            if (platform::read_u8(0x8042_9CA8) as u32 & ((1u64 << (player_slot & 63)) as u32)) == 0 {
                return;
            }
            abi_call2!(
                0x8005_D6B0,
                platform::read_u32(0x8042_9C94),
                strong_box.unk_8ff() as i8 as i32 as u32
            );
            SSceneStepManagerS::at(platform::read_u32(0x8042_9F10) as usize).set_unk_15c(1);
            SValueObjectS::at(platform::read_u32(0x8042_A070) as usize).set_unk_c(1);
            DActorMng::at(platform::read_u32(0x8042_9D40) as usize).set_unk_38(0);

            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0xB8,
                sample.as_ptr() as u32,
                0
            );
        } else {
            let item = strong_box.unk_8dc();
            if item < 7 {
                // unknown: 0x800BB2E0 plays a sound by index; the table at
                // 0x807CDE98 maps the item index to the cue.
                abi_call2!(
                    0x800B_B2E0,
                    platform::read_u32(0x8042_9F7C),
                    crate::game::layouts::RecDaStrongBoxExecuteStateAppearWaitBlock::at(crate::platform::rel(0x807C_DE98)).unk_0(item as usize)
                );
            }
            let player = platform::read_u32(0x8042_9C94) as usize;
            SPeachCastlePoolS::at(player as usize).set_unk_94(1);
            SPeachCastlePoolS::at(player as usize).set_unk_58(1);
            platform::write_u32(0x8042_9CD4, 1);
        }

        let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x255,
            sample.as_ptr() as u32,
            0
        );
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1388));
    }
}

/// Runs the open animation and the `open` cue once the variant matches.
///
/// # Original
/// - Ghidra: `FUN_8073de60` at `0x8073DE60` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073de60_FUN_8073de60.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; variant `+0x8E0`, countdown `+0x8F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the variant is `1`: seeds the countdown with `0x1B`, calls
/// `0x8019C150(0x8042A4A8, 1)` and re-binds the `open` clip through
/// [`strong_box_rebind_open_clip`].
///
/// # Safety
/// `actor` must be live and the `0x8042A4A8` manager initialised.
///
/// # Confidence
/// high - the guard and all three actions are literal.
pub unsafe fn da_strong_box_initialize_state_open(actor: usize) {
    if DaStrongBox::at(actor).unk_8e0() == 1 {
        crate::game::layouts::RecDaStrongBoxInitializeStateOpenActor::at(actor as usize).set_unk_8f4( 0x1B);
        abi_call2!(0x8019_C150, platform::read_u32(0x8042_A4A8), 1);
        crate::platform::in_frame(crate::platform::rel(0x8073_D6B0u32), || strong_box_rebind_open_clip(actor));
    }
}

/// Ends the open animation by scale, or switches state on the wait side.
///
/// # Original
/// - Ghidra: `FUN_8073ded0` at `0x8073DED0` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ded0_FUN_8073ded0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; animation block `+0x490`, variant
///   `+0x8E0`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the `+0x490` animation scale through `0x80168080`. At or above `4.0`
/// (`DAT_807cde40`) it plays cue `0x256` and switches to `0x80831448` for the
/// open variant or cue `0x43D` and `0x808313C8` for the wait variant, then runs
/// [`strong_box_decrement_sound_counter`] by address, [`strong_box_start_treasurebox_effect`] and stops `+0x410`.
///
/// # Safety
/// The animation block and sound manager must be live.
///
/// # Confidence
/// medium - the constants and descriptors are literal; the shared tail
/// `0x8073DA10` was recovered from its raw words in wave 167.
pub unsafe fn da_strong_box_execute_state_open(actor: usize) {
    let scale = call_f32_1(0x8016_8080, (actor + DaStrongBox::OFFSET_UNK_490) as u32) as f64;
    let sound = platform::read_u32(0x8042_9D60);
    if platform::read_f32(crate::platform::rel(0x807C_DE40)) as f64 <= scale {
        if DaStrongBox::at(actor).unk_8e0() == 0 {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(0x8019_8C30, sound, 0x256, sample.as_ptr() as u32, 0);
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1448));
        } else {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
            abi_call4!(0x8019_8C30, sound, 0x43D, sample.as_ptr() as u32, 0);
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_13C8));
        }
    }
    // partial: 0x8073DA10 only recovers its two guards before `halt_baddata`.
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    strong_box_start_treasurebox_effect(actor);
    vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
}

/// Arms the box's opening rise and searches for the ground below it.
///
/// # Original
/// - Ghidra: `FUN_8073dfe0` at `0x8073DFE0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073dfe0_FUN_8073dfe0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; rise word `+0x380`, flags `+0x120`,
///   position `+0xAC..+0xB4`, ground offset `+0x8D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x380`, sets bit `8` in `+0x120`, probes effect/actor id `0x24` at
/// the lowered position and, when a record comes back, stores its first word in
/// `+0x8D4`.
///
/// # Safety
/// The probe callee `0x80064610` must be live.
///
/// # Confidence
/// high - the flag bit, the id, the position record and the conditional store
/// are literal.
pub unsafe fn da_strong_box_initialize_state_kinopio_appear(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let strong_box = DaStrongBox::at(actor);
    DActor::at(actor).set_unk_380(0);

    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[2] = crate::game::layouts::RecDaStrongBoxInitializeStateKinopioAppearActor::at(actor as usize).pos();
    base_actor.set_flags_120(base_actor.flags_120() | 8);
    position[0] = crate::game::layouts::RecDaStrongBoxInitializeStateKinopioAppearActor::at(actor as usize).unk_ac();
    position[1] = (base_actor.pos().y() - strong_box.unk_8d8()).to_bits();

    let record = abi_call5!(
        0x8006_4610,
        0x24,
        0,
        position.as_ptr() as u32,
        0,
        0
    );
    if record != 0 {
        strong_box.set_unk_8d4(platform::read_u32(record as usize));
    }
}

/// Waits for the spawned `0x24` record to reach state `2`.
///
/// # Original
/// - Ghidra: `FUN_8073e080` at `0x8073E080` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e080_FUN_8073e080.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; spawned handle `+0x8D4`, state object
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `+0x8D4` with `0x80162D00`; when that object's `+0x498` is `2` it
/// switches to descriptor `0x80831408`. Always stops the `+0x410` animation,
/// then runs [`strong_box_decrement_sound_counter`] by address and [`strong_box_start_treasurebox_effect`].
///
/// # Safety
/// `+0x8D4` must be zero or a live handle.
///
/// # Confidence
/// medium - the two-field test and the descriptor are literal; the tail
/// `0x8073DA10` is translated in wave 167.
pub unsafe fn da_strong_box_execute_state_kinopio_appear(actor: usize) {
    let target = abi_call1!(0x8016_2D00, DaStrongBox::at(actor).unk_8d4());
    if target != 0 && SStrongBoxTargetS::at(target as usize).unk_498() == 2 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1408));
    }
    vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    strong_box_start_treasurebox_effect(actor);
}

/// Collects the spawned item once its rise animation reaches `1.0`.
///
/// # Original
/// - Ghidra: `FUN_8073e130` at `0x8073E130` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e130_FUN_8073e130.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; spawned handle `+0x8D4`, reader count
///   `+0x8E8`, collected counter `+0x8FA`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the spawned object's `+0x434` value equals `1.0` (`DAT_807cde1c`), runs
/// [`strong_box_play_coin_cue`], increments the `+0x8FA` counter and, once it reaches the
/// `+0x8E8` reader count, plays `0x8019C150(0x8042A4A8, 3)` and switches to
/// descriptor `0x80831488`. Always stops `+0x410`, then runs [`strong_box_decrement_sound_counter`]
/// by address and [`strong_box_start_treasurebox_effect`].
///
/// # Safety
/// `+0x8D4` must be zero or a live handle and the counter must stay in range.
///
/// # Confidence
/// medium - the comparison, the counter and the descriptor are literal; the
/// tail `0x8073DA10` is translated in wave 167.
pub unsafe fn da_strong_box_execute_state_item_appear(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    let target = abi_call1!(0x8016_2D00, strong_box.unk_8d4());
    let mut arrived = false;
    if target != 0 {
        let value = call_f32_1(0x8016_8080, (target as usize + 0x434) as u32);
        arrived = platform::read_f32(crate::platform::rel(0x807C_DE1C)) == value;
    }

    if arrived {
        crate::platform::in_frame(crate::platform::rel(0x8073_D8D0u32), || strong_box_play_coin_cue(actor));
        let next = strong_box.unk_8fa().wrapping_add(1);
        strong_box.set_unk_8fa(next);
        if strong_box.unk_8e8() <= next as i32 {
            abi_call2!(0x8019_C150, platform::read_u32(0x8042_A4A8), 3);
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1488));
        }
    }

    vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
    abi_call1!(crate::platform::rel(0x8073_DA10), actor);
    strong_box_start_treasurebox_effect(actor);
}

/// Advances the item's rise animation until the speed reaches zero.
///
/// # Original
/// - Ghidra: `FUN_8073e280` at `0x8073E280` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e280_FUN_8073e280.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; item height `+0x8AC`, speed `+0x8B8`,
///   item index `+0x8DC`, animations `+0x410`/`+0x450`, state object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`strong_box_accumulate_open_speed`] (which decays the speed), adds the new speed to `+0x8AC`
/// and, when the speed had already reached `0.0` (`DAT_807cde10`), switches to
/// descriptor `0x80831488`. Always stops `+0x410`; for item indices below `7` it
/// also stops `+0x450` and re-emits the `Wm_ob_itemteil` and
/// `Wm_ob_treasureboxwait` effects through [`strong_box_start_itemteil_effect`]/[`strong_box_start_treasureboxwait_effect`],
/// then runs [`strong_box_start_treasurebox_effect`].
///
/// # Safety
/// All three animation/effect owners and the state object must be live.
///
/// # Confidence
/// high - the order of the stores and the index guard are literal; the C prints
/// `FUN_8073d880()` with its argument dropped and the actor is passed here.
pub unsafe fn da_strong_box_execute_state_item_up(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    strong_box_accumulate_open_speed(actor);
    let stopped = platform::read_f32(crate::platform::rel(0x807C_DE10)) == strong_box.unk_8b8();
    strong_box.set_unk_8ac(strong_box.unk_8ac() + strong_box.unk_8b8());
    if stopped {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_1488));
    }

    vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
    if strong_box.unk_8dc() < 7 {
        vmethod0(actor + DaStrongBox::OFFSET_UNK_450, 0x1C);
        crate::platform::in_frame(crate::platform::rel(0x8073_D760u32), || strong_box_start_itemteil_effect(actor));
        crate::platform::in_frame(crate::platform::rel(0x8073_D7F0u32), || strong_box_start_treasureboxwait_effect(actor));
    }
    strong_box_start_treasurebox_effect(actor);
}

/// Runs the close countdown and its two effect/animation tails.
///
/// # Original
/// - Ghidra: `FUN_8073e360` at `0x8073E360` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073e360_FUN_8073e360.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; halfword countdown `+0x8F8`, variant
///   `+0x8E0`, item index `+0x8DC`, animations `+0x410`/`+0x450`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Counts `+0x8F8` down; at exactly `1` calls `0x80102260(3, 0, 0, 4)`. Always
/// runs [`strong_box_start_treasurebox_effect`] and stops `+0x410`; when the variant is not `1` and the
/// item index is below `7` it also stops `+0x450` and re-emits the
/// `Wm_ob_treasureboxwait` effect through [`strong_box_start_treasureboxwait_effect`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the countdown, the `1` test and both index guards are literal.
pub unsafe fn da_strong_box_execute_state_stop_wait(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    if strong_box.unk_8f8() != 0 {
        strong_box.set_unk_8f8(strong_box.unk_8f8() - 1);
    }
    if strong_box.unk_8f8() == 1 {
        abi_call4!(0x8010_2260, 3, 0, 0, 4);
    }

    strong_box_start_treasurebox_effect(actor);
    vmethod0(actor + DaStrongBox::OFFSET_UNK_410, 0x1C);
    if strong_box.unk_8e0() != 1 && strong_box.unk_8dc() < 7 {
        vmethod0(actor + DaStrongBox::OFFSET_UNK_450, 0x1C);
        crate::platform::in_frame(crate::platform::rel(0x8073_D7F0u32), || strong_box_start_treasureboxwait_effect(actor));
    }
}


/// Registers the eight `daStrongBox_c` states.
///
/// `StateID_Wait`, `StateID_CoinWait`, `StateID_AppearWai...`, `StateID_Open`,
/// `StateID_KinopioAp...`, `StateID_ItemAppea...`, `StateID_ItemUp` and
/// `StateID_StopWait` share the state vtable `0x8080F300` and the destructor
/// `0x8073EB90`. Descriptors start at `0x808312C8` (stride `0x40`).
///
/// # Original
/// `FUN_8073E560`, `0x8073E560`, 1,576 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073e560_FUN_8073e560.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links eight state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - all eight parameters, names, descriptors and nodes are explicit.
pub unsafe fn da_strong_box_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_12C8),
        crate::platform::rel(0x8080_F1F0),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F0D0),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_12B8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1308),
        crate::platform::rel(0x8080_F210),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F0F4),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_12F8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1348),
        crate::platform::rel(0x8080_F230),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F118),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_1338),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1388),
        crate::platform::rel(0x8080_F254),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F13C),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_1378),
    );
    register_state_desc(
        crate::platform::rel(0x8083_13C8),
        crate::platform::rel(0x8080_F270),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F160),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_13B8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1408),
        crate::platform::rel(0x8080_F298),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F184),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_13F8),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1448),
        crate::platform::rel(0x8080_F2BC),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F1A8),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_1438),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1488),
        crate::platform::rel(0x8080_F2E0),
        crate::platform::rel(0x8080_F300),
        crate::platform::rel(0x8080_F1CC),
        crate::platform::rel(0x8073_EB90),
        crate::platform::rel(0x8083_1478),
    );
}

/// Destroys one registered `daStrongBox_c` state object.
///
/// # Original
/// `FUN_8073EB90`, `0x8073EB90`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073eb90_FUN_8073eb90.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn da_strong_box_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Constructs a `daStand_c` actor (`0x908` bytes).
///
/// Installs class vtable `0x8080EFD8` at `+0x60`, initialises the motion
/// holder at `+0x3D0`, the two holders at `+0x410`/`+0x450`, two
/// `0x807E3E98` sub-objects at `+0x490`/`+0x4C8`, and the 0x8032xxxx
/// sub-objects at `+0x4F0`, `+0x530`, `+0x658` and `+0x780`. The byte pairs
/// at `+0x64C`, `+0x64D`, `+0x774`, `+0x775`, `+0x89C` and `+0x89D` are
/// cleared.
///
/// # Original
/// `FUN_8073CC40`, `0x8073CC40`, 344 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073cc40_FUN_8073cc40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated pointer is not returned (the C signature is `void`).
///
/// # Side effects
/// Allocates memory, calls the base constructor `0x80066FC0` (Ghidra drops its
/// `this` argument), and initialises several embedded sub-objects. The
/// `0x802DCD74`/`0x802DCDC0` save/restore thunks are omitted because they have
/// no Rust-visible effect.
///
/// # Safety
/// The allocator and every called constructor must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `daStand_c` state table.
pub unsafe fn da_strong_box_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x908) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_EFD8));
        abi_call1!(0x8006_9020, actor + DaStrongBox::OFFSET_UNK_3D0);
        // unknown: 0x8016A740 initialises an embedded sub-object.
        abi_call1!(0x8016_A740, actor + DaStrongBox::OFFSET_UNK_3EC);
        DaStrongBox::at(actor as usize).set_unk_408(0);
        DaStrongBox::at(actor as usize).set_unk_40c(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + DaStrongBox::OFFSET_UNK_410);
        abi_call1!(0x8016_9CD0, actor + DaStrongBox::OFFSET_UNK_450);
        abi_call1!(0x8016_8D10, actor + DaStrongBox::OFFSET_UNK_490);
        DaStrongBox::at(actor as usize).set_unk_490(crate::platform::rel(0x807E_3E98));
        abi_call1!(0x8016_8D10, actor + DaStrongBox::OFFSET_UNK_4C8);
        DaStrongBox::at(actor as usize).set_unk_4c8(crate::platform::rel(0x807E_3E98));
        DaStrongBox::at(actor as usize).set_unk_500(0);
        DaStrongBox::at(actor as usize).set_unk_504(0x8032_95D8);
        DaStrongBox::at(actor as usize).set_unk_508(0);
        DaStrongBox::at(actor as usize).set_unk_50c(0);
        abi_call1!(0x8016_A5E0, actor + DaStrongBox::OFFSET_UNK_510);
        DaStrongBox::at(actor as usize).set_unk_504(0x8032_9548);
        DaStrongBox::at(actor as usize).set_unk_52c(0);
        abi_call1!(0x802D_7AA0, actor + DaStrongBox::OFFSET_UNK_530);
        DaStrongBox::at(actor as usize).set_unk_530(0x8032_9958);
        DaStrongBox::at(actor as usize).set_unk_644(0);
        DaStrongBox::at(actor as usize).set_unk_648(0);
        DaStrongBox::at(actor as usize).set_unk_64c(0);
        DaStrongBox::at(actor as usize).set_unk_64d(0);
        DaStrongBox::at(actor as usize).set_unk_650(0);
        DaStrongBox::at(actor as usize).set_unk_654(0);
        abi_call1!(0x802D_7AA0, actor + DaStrongBox::OFFSET_UNK_658);
        DaStrongBox::at(actor as usize).set_unk_658(0x8032_9958);
        DaStrongBox::at(actor as usize).set_unk_76c(0);
        DaStrongBox::at(actor as usize).set_unk_770(0);
        DaStrongBox::at(actor as usize).set_unk_774(0);
        DaStrongBox::at(actor as usize).set_unk_775(0);
        DaStrongBox::at(actor as usize).set_unk_778(0);
        DaStrongBox::at(actor as usize).set_unk_77c(0);
        abi_call1!(0x802D_7AA0, actor + DaStrongBox::OFFSET_UNK_780);
        DaStrongBox::at(actor as usize).set_unk_780(0x8032_9958);
        DaStrongBox::at(actor as usize).set_unk_894(0);
        DaStrongBox::at(actor as usize).set_unk_898(0);
        DaStrongBox::at(actor as usize).set_unk_89c(0);
        DaStrongBox::at(actor as usize).set_unk_89d(0);
        DaStrongBox::at(actor as usize).set_unk_8a0(0);
        DaStrongBox::at(actor as usize).set_unk_8a4(0);
    }
    actor // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Loads `g3d/treasure_box.brres` and either its `shake` or plain clip.
///
/// # Original
/// `FUN_8073D340`, `0x8073D340`, 396 bytes,
/// `work/ghidra/rel-d_basesNP/export/8073d340_FUN_8073d340.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - treasure-box object; accessor `+0x3D0`, resource `+0x408`,
///   model `+0x410`, clip object `+0x490`, variant `+0x8E0`, shake speed
///   `+0x4B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `treasure_box` at priority `0x20`. When `+0x8E0` is `1` it binds the
/// `shake` clip, starts it, applies the time `0x807CDE1C` and sets the speed
/// from `+0x4B8`; otherwise it binds the unnamed clip name at `0x8080EE34`
/// and applies the same time. Then it closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both branches, both clip names and all four animation calls are
/// explicit.
pub unsafe fn strong_box_load_model(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaStrongBox::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_EE1Cu32),
        crate::platform::rel(0x8080_EE04u32)
    );
    strong_box.set_unk_408(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaStrongBox::OFFSET_UNK_408, crate::platform::rel(0x8080_EE1Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaStrongBox::OFFSET_UNK_410,
        model_binding.as_mut_ptr() as u32,
        actor + DaStrongBox::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaStrongBox::OFFSET_UNK_410);

    if strong_box.unk_8e0() == 1 {
        let clip = abi_call2!(0x8023_A0B0, actor + DaStrongBox::OFFSET_UNK_408, crate::platform::rel(0x8080_EE2Cu32));
        let mut clip_model = crate::platform::GuestLocal::new( [model]);
        let mut clip_value = crate::platform::GuestLocal::new( [clip]);
        abi_call5!(
            0x8016_50D0,
            actor + DaStrongBox::OFFSET_UNK_490,
            clip_model.as_mut_ptr() as u32,
            clip_value.as_mut_ptr() as u32,
            actor + DaStrongBox::OFFSET_UNK_3D0,
            0
        );
        let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
        abi_call4!(
            0x8016_51F0,
            actor + DaStrongBox::OFFSET_UNK_490,
            actor + DaStrongBox::OFFSET_UNK_410,
            clip_slot.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_DE1C)),
            (actor + DaStrongBox::OFFSET_UNK_410) as u32,
            (actor + DaStrongBox::OFFSET_UNK_490) as u32,
        );
        call_f32_u32(
            0x8016_8FE0,
            strong_box.unk_4b8(),
            (actor + DaStrongBox::OFFSET_UNK_490) as u32,
        );
    } else {
        let clip = abi_call2!(0x8023_A0B0, actor + DaStrongBox::OFFSET_UNK_408, crate::platform::rel(0x8080_EE34u32));
        let mut clip_model = crate::platform::GuestLocal::new( [model]);
        let mut clip_value = crate::platform::GuestLocal::new( [clip]);
        abi_call5!(
            0x8016_50D0,
            actor + DaStrongBox::OFFSET_UNK_490,
            clip_model.as_mut_ptr() as u32,
            clip_value.as_mut_ptr() as u32,
            actor + DaStrongBox::OFFSET_UNK_3D0,
            0
        );
        let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
        abi_call4!(
            0x8016_51F0,
            actor + DaStrongBox::OFFSET_UNK_490,
            actor + DaStrongBox::OFFSET_UNK_410,
            clip_slot.as_mut_ptr() as u32,
            1
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_DE1C)),
            (actor + DaStrongBox::OFFSET_UNK_410) as u32,
            (actor + DaStrongBox::OFFSET_UNK_490) as u32,
        );
    }
    abi_call1!(0x8006_90E0, actor + DaStrongBox::OFFSET_UNK_3D0);
}

// ---------------------------------------------------------------------------
// Wave 71 - item model builder (0x8073D4D0)
//
// A slot-driven builder that resolves one of the seven item name / BRRES /
// animation tables at `0x8080EE84`, `0x8080EF24` and `0x8080EF54`, then builds
// the model, the `wait2` clip and, for the two switch items, the
// `I_kinoko_switch` sub-object.
// ---------------------------------------------------------------------------

/// Builds the model, clip and switch sub-object of the current item actor.
///
/// # Original
/// - Ghidra: `FUN_8073d4d0` at `0x8073D4D0` (476 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d4d0_FUN_8073d4d0.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` / `mr r27,r4` (with `cmpli cr0,r4,0x7` immediately
///   after) are the owner and the item slot, and the epilogue `bl` passes
///   nothing (`void` routine). The former `call_u64` split (high = owner, low =
///   slot) is replaced by the two parameters; the resulting values are
///   unchanged.
///
/// # Arguments
/// - `actor`: the item owner, incoming `r3`.
/// - `slot`: the item slot (`0..6`), incoming `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For slot `0..6`: builds the resource accessor at `+0x3EC`, loads the item
/// BRRES into `+0x40C`, creates the model at `+0x450` with the per-slot start
/// frame table `0x807CDE24`, binds the `wait2` clip into `+0x4C8` and finishes
/// the accessor. Slots `0` and `4` additionally build the
/// `I_kinoko_switch` sub-object at `+0x500`/`+0x504`, select the `2.0` rate for
/// slot `4`, apply the `0.0` and `0.0` rates and start the sub-animation.
///
/// # Safety
/// The item tables, the stage archive manager and the resource accessor must be
/// initialised; `actor` must have the full item layout.
///
/// # Confidence
/// medium - every table index, string and call is literal.
pub unsafe fn strong_box_build_item_actor(actor: usize, slot: usize) {
    let strong_box = DaStrongBox::at(actor);
    let index = slot & 0xFFFF;

    if slot < 7 {
        // unknown: 0x8016A7F0 builds a resource accessor (0x20 = alignment).
        abi_call6!(
            0x8016_A7F0,
            actor + DaStrongBox::OFFSET_UNK_3EC,
            0xFFFF_FFFF,
            platform::read_u32(0x8037_7C48),
            0,
            0x20,
            0,
        );

        // Item name table 0x8080EE84, BRRES table 0x8080EF24.
        let model_holder = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::game::layouts::RecStrongBoxBuildItemActorBlock::at(crate::platform::rel(0x8080_EE84)).unk_0(index),
            crate::game::layouts::RecStrongBoxBuildItemActorBlock::at(crate::platform::rel(0x8080_EF24)).unk_0(index),
        );
        strong_box.set_unk_40c(model_holder);

        // Animation-name table 0x8080EF54 and start-frame table 0x807CDE24.
        let mut model = crate::platform::GuestLocal::new( abi_call2!(
            0x8023_9E30,
            actor + DaStrongBox::OFFSET_UNK_40C,
            crate::game::layouts::RecStrongBoxBuildItemActorBlock::at(crate::platform::rel(0x8080_EF54)).unk_0(index),
        ));
        abi_call6!(
            0x8016_9D90,
            actor + DaStrongBox::OFFSET_UNK_450,
            (model.as_mut_ptr() as *mut u32) as u32,
            actor + DaStrongBox::OFFSET_UNK_3EC,
            crate::game::layouts::RecStrongBoxBuildItemActorBlock::at(crate::platform::rel(0x807C_DE24)).unk_0(index),
            1,
            0,
        );
        abi_call1!(0x8006_4C10, actor + DaStrongBox::OFFSET_UNK_450);

        let clip_name = abi_call2!(0x8023_A0B0, actor + DaStrongBox::OFFSET_UNK_40C, crate::platform::rel(0x8080_EF70u32));
        let mut pair = crate::platform::GuestLocal::new( [*model, clip_name]);
        abi_call5!(
            0x8016_50D0,
            actor + DaStrongBox::OFFSET_UNK_4C8,
            pair.as_mut_ptr() as u32,
            pair.as_ptr().add(1) as u32,
            actor + DaStrongBox::OFFSET_UNK_3EC,
            0,
        );
        let mut clip = crate::platform::GuestLocal::new( [clip_name, 0, 0, 0, 0, 0, 0, 0]);
        abi_call4!(
            0x8016_51F0,
            actor + DaStrongBox::OFFSET_UNK_4C8,
            actor + DaStrongBox::OFFSET_UNK_450,
            clip.as_mut_ptr() as u32,
            0,
        );
        call_f32_u32x2(
            0x8016_9F80,
            platform::read_f32(crate::platform::rel(0x807C_DE1C)),
            (actor + DaStrongBox::OFFSET_UNK_450) as u32,
            (actor + DaStrongBox::OFFSET_UNK_4C8) as u32,
        );

        if slot == 0 || slot == 4 {
            let pane = abi_call2!(0x8023_A200, actor + DaStrongBox::OFFSET_UNK_40C, crate::platform::rel(0x8080_EF78u32));
            strong_box.set_unk_500(pane);
            let mut pair = crate::platform::GuestLocal::new( [*model, pane]);
            abi_call6!(
                0x8016_6830,
                actor + DaStrongBox::OFFSET_UNK_504,
                pair.as_mut_ptr() as u32,
                pair.as_ptr().add(1) as u32,
                actor + DaStrongBox::OFFSET_UNK_3EC,
                0,
                1,
            );
            let mut pane_word = crate::platform::GuestLocal::new( strong_box.unk_500());
            abi_call5!(
                0x8016_6BD0,
                actor + DaStrongBox::OFFSET_UNK_504,
                actor + DaStrongBox::OFFSET_UNK_450,
                (pane_word.as_mut_ptr() as *mut u32) as u32,
                0,
                1,
            );
            vmethod1(actor + DaStrongBox::OFFSET_UNK_450, 0x18, (actor + DaStrongBox::OFFSET_UNK_504) as u32);

            // Slot 4 uses the 2.0 rate, every other switch slot 0.0.
            let mut rate = platform::read_f32(crate::platform::rel(0x807C_DE10));
            if slot == 4 {
                rate = platform::read_f32(crate::platform::rel(0x807C_DE08));
            }
            call_f32_u32x2(0x8016_6EF0, rate, (actor + DaStrongBox::OFFSET_UNK_504) as u32, 0);
            call_f32_u32x2(
                0x8016_6F10,
                platform::read_f32(crate::platform::rel(0x807C_DE10)),
                (actor + DaStrongBox::OFFSET_UNK_504) as u32,
                0,
            );
        }

        abi_call1!(0x8016_A8E0, actor + DaStrongBox::OFFSET_UNK_3EC);
    }
}

// ---------------------------------------------------------------------------
// Wave 71 - daStrongBox_c state handlers (0x8073D6B0..0x8073E360)
//
// Every body below switches on the same eight-descriptor table registered by
// [`da_strong_box_register_states`] (`0x808312C8..0x80831488`, stride 0x40). The actor keeps its
// model holder at `+0x408`, its two animation blocks at `+0x410`/`+0x490`, the
// `wait2`/`open` clip selector at `+0x8E0`, the item index at `+0x8DC`, the
// effect position at `+0x8A8..+0x8B4` and the landing/countdown bytes at
// `+0x8EC..+0x905`.
// ---------------------------------------------------------------------------

/// Rebinds the `open` clip to the actor's two animation blocks.
///
/// # Original
/// - Ghidra: `FUN_8073d6b0` at `0x8073D6B0` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d6b0_FUN_8073d6b0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; model holder `+0x408`, animation blocks
///   `+0x410` and `+0x490`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks the `open` clip up on the model, re-binds it with
/// `0x801651F0(block, base, clip, 1)`, then sets the 1.0 weight and 1.0 rate.
///
/// # Safety
/// `actor` must be live and both animation blocks constructed.
///
/// # Confidence
/// high - the string at `0x8080EE34` is `open`, and the four calls are the
/// standard bind/weight/rate idiom.
pub unsafe fn strong_box_rebind_open_clip(actor: usize) {
    let clip = crate::platform::GuestLocal::new( [abi_call2!(0x8023_A0B0, actor + DaStrongBox::OFFSET_UNK_408, crate::platform::rel(0x8080_EE34u32))]);
    abi_call4!(
        0x8016_51F0,
        actor + DaStrongBox::OFFSET_UNK_490,
        actor + DaStrongBox::OFFSET_UNK_410,
        clip.as_ptr() as u32,
        1,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_DE1C)),
        (actor + DaStrongBox::OFFSET_UNK_410) as u32,
        (actor + DaStrongBox::OFFSET_UNK_490) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_DE1C)),
        (actor + DaStrongBox::OFFSET_UNK_490) as u32,
    );
}

/// Starts the `Wm_ob_treasurebox` effect from the box position.
///
/// # Original
/// - Ghidra: `FUN_8073d730` at `0x8073D730` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d730_FUN_8073d730.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; effect owner `+0x530`, position
///   `+0x8C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls slot `+0xA0` of the effect owner's vtable with
/// `(owner, "Wm_ob_treasurebox", 0, position, 0, 0)`.
///
/// # Safety
/// `+0x530` must be a live effect owner whose vtable slot `+0xA0` is a start
/// function with this argument list.
///
/// # Confidence
/// high - the string at `0x8080EF88`, the slot and all six arguments are
/// literal.
pub unsafe fn strong_box_start_treasurebox_effect(actor: usize) {
    let vtable = DaStrongBox::at(actor).unk_530() as usize;
    let start = platform::read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT);
    abi_call6!(
        start as usize,
        actor + DaStrongBox::OFFSET_UNK_530,
        crate::platform::rel(0x8080_EF88u32),
        0,
        actor + DaStrongBox::OFFSET_UNK_8C0,
        0,
        0,
    );
}

/// Starts the `Wm_ob_itemteil` effect above the box.
///
/// # Original
/// - Ghidra: `FUN_8073d760` at `0x8073D760` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d760_FUN_8073d760.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; effect owner `+0x658`, position
///   `+0x8A8..+0x8B4`, item index `+0x8DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a 12-byte position from `+0x8A8`/`+0x8B0`, raises its Y by `8.0`
/// (`DAT_807cde44`) or `4.0` when the item index is `4` (`DAT_807cde40`), and
/// calls slot `+0xA0` with `(owner, "Wm_ob_itemteil", 0, position, 0, 0)`.
///
/// # Safety
/// `+0x658` must be a live effect owner.
///
/// # Confidence
/// high - both constants, the index test and all six arguments are literal.
pub unsafe fn strong_box_start_itemteil_effect(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[2] = strong_box.unk_8b0();
    position[0] = strong_box.unk_8a8();
    let mut offset = platform::read_f32(crate::platform::rel(0x807C_DE44));
    if strong_box.unk_8dc() == 4 {
        offset = platform::read_f32(crate::platform::rel(0x807C_DE40));
    }
    position[1] = (strong_box.unk_8ac() + offset).to_bits();

    let vtable = strong_box.unk_658() as usize;
    let start = platform::read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT);
    abi_call6!(
        start as usize,
        actor + DaStrongBox::OFFSET_UNK_658,
        crate::platform::rel(0x8080_EF9Cu32),
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Starts the `Wm_ob_treasureboxwait` effect above the box.
///
/// # Original
/// - Ghidra: `FUN_8073d7f0` at `0x8073D7F0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d7f0_FUN_8073d7f0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; effect owner `+0x780`, position
///   `+0x8A8..+0x8B4`, item index `+0x8DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same position build as [`strong_box_start_itemteil_effect`], but emitted on owner `+0x780` with
/// the effect name `Wm_ob_treasureboxwait` (`0x8080EFAC`).
///
/// # Safety
/// `+0x780` must be a live effect owner.
///
/// # Confidence
/// high - the two bodies differ only in the owner offset and the name.
pub unsafe fn strong_box_start_treasureboxwait_effect(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    position[2] = strong_box.unk_8b0();
    position[0] = strong_box.unk_8a8();
    let mut offset = platform::read_f32(crate::platform::rel(0x807C_DE44));
    if strong_box.unk_8dc() == 4 {
        offset = platform::read_f32(crate::platform::rel(0x807C_DE40));
    }
    position[1] = (strong_box.unk_8ac() + offset).to_bits();

    let vtable = strong_box.unk_780() as usize;
    let start = platform::read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT);
    abi_call6!(
        start as usize,
        actor + DaStrongBox::OFFSET_UNK_780,
        crate::platform::rel(0x8080_EFACu32),
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Accumulates the box's opening speed down to zero.
///
/// # Original
/// - Ghidra: `FUN_8073d880` at `0x8073D880` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d880_FUN_8073d880.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; speed accumulator `+0x8B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `-0.1875` (`DAT_807cde18`) to `+0x8B8` and clamps the result at `0.0`
/// (`DAT_807cde10`).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both constants and the clamp are literal.
pub unsafe fn strong_box_accumulate_open_speed(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    let mut speed = platform::read_f32(crate::platform::rel(0x807C_DE18)) + strong_box.unk_8b8();
    if speed < platform::read_f32(crate::platform::rel(0x807C_DE10)) {
        speed = platform::read_f32(crate::platform::rel(0x807C_DE10));
    }
    strong_box.set_unk_8b8(speed);
}

/// Plays the coin-collect cue and the `0x25` effect at the box mouth.
///
/// # Original
/// - Ghidra: `FUN_8073d8d0` at `0x8073D8D0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d8d0_FUN_8073d8d0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; position `+0xAC..+0xB4`, ground offset
///   `+0x8D8`, reader count `+0x8E8`, slot counter `+0x8FA`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B2EE0(0x65)` and `0x800BB2E0(sound, 0)`, raises the collected
/// slot count by one when the reader count is `4`, spawns effect `0x25` with
/// the lowered position, and queues sound `0x256` through `0x80198FC0`.
///
/// # Safety
/// The sound manager at `0x80429F7C` and the effect factory must be live.
///
/// # Confidence
/// high - the ids, the antics of the position record and the two counters are
/// literal; the meaning of ids `0x65`/`0x25`/`0x256` is `// unknown:`.
pub unsafe fn strong_box_play_coin_cue(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    abi_call1!(0x800B_2EE0, 0x65);
    let mut slots = strong_box.unk_8fa() as u32;
    if strong_box.unk_8e8() == 4 {
        slots += 1;
    }
    abi_call2!(0x800B_B2E0, platform::read_u32(0x8042_9F7C), 0);

    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0u32; 3]);
    position[2] = crate::game::layouts::RecStrongBoxPlayCoinCueActor::at(actor as usize).pos();
    position[0] = crate::game::layouts::RecStrongBoxPlayCoinCueActor::at(actor as usize).unk_ac();
    position[1] = (DBaseActor::at(actor).pos().y() - strong_box.unk_8d8()).to_bits();
    // unknown: 0x80064610 spawns effect id 0x25; the second argument is the
    // packed slot number (count * 16).
    abi_call5!(
        0x8006_4610,
        0x25,
        slots << 4,
        position.as_ptr() as u32,
        0,
        0,
    );

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(
        0x8006_A4B0,
        sample.as_mut_ptr() as u32,
        position.as_ptr() as u32,
    );
    abi_call5!(
        0x8019_8FC0,
        platform::read_u32(0x8042_9D60),
        0x256,
        sample.as_ptr() as u32,
        0,
        0,
    );
}

/// Drops the model's animation weight to zero and plays cue `0x254`.
///
/// # Original
/// - Ghidra: `FUN_8073d9a0` at `0x8073D9A0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073d9a0_FUN_8073d9a0.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; animation block `+0x490`, position
///   `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the `+0x490` block weight to `0.0` (`DAT_807cde10`) and queues sound
/// `0x254` at the actor position.
///
/// # Safety
/// The sound manager at `0x80429D60` must be live.
///
/// # Confidence
/// high - the weight, the id and the position copy are literal.
pub unsafe fn strong_box_drop_anim_weight(actor: usize) {
    call_f32_u32(
        0x8016_8FE0,
        platform::read_f32(crate::platform::rel(0x807C_DE10)),
        (actor + DaStrongBox::OFFSET_UNK_490) as u32,
    );
    let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x254,
        sample.as_ptr() as u32,
        0
    );
}

/// Advances the four-step open flicker and re-emits cue `0x254` on each step.
///
/// # Original
/// - Ghidra: `FUN_8073da50` at `0x8073DA50` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073da50_FUN_8073da50.c`
///
/// # Arguments
/// * `actor` - live treasure-box actor; countdown `+0x8EC`, phase latch
///   `+0x8F0`, step index `+0x900`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x8EC`; at zero it reloads the countdown from the five-entry
/// table `0x807CDE80`, advances the step byte (wrapping after `4`) and calls
/// [`strong_box_drop_anim_weight`]. When the phase latch is still zero it instead resets the
/// step byte, sets the latch and calls [`strong_box_drop_anim_weight`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the table, the two guards and the wrap test are literal; the C prints
/// the tail call with its argument dropped, and the actor is passed here.
pub unsafe fn strong_box_advance_open_flicker(actor: usize) {
    let strong_box = DaStrongBox::at(actor);
    if strong_box.unk_8ec() != 0 {
        strong_box.set_unk_8ec(strong_box.unk_8ec() - 1);
    }
    if strong_box.unk_8ec() != 0 {
        return;
    }
    if strong_box.unk_8f0() != 0 {
        let step = strong_box.unk_900();
        let next = step.wrapping_add(1);
        crate::game::layouts::RecStrongBoxAdvanceOpenFlickerActor::at(actor as usize).set_unk_8ec(
            crate::game::layouts::RecStrongBoxAdvanceOpenFlickerBlock::at(crate::platform::rel(0x807C_DE80)).unk_0(step as usize),
        );
        strong_box.set_unk_900(next);
        if 4 < next {
            strong_box.set_unk_900(0);
        }
        strong_box_drop_anim_weight(actor);
        return;
    }
    strong_box.set_unk_900(0);
    crate::game::layouts::RecStrongBoxAdvanceOpenFlickerActor::at(actor as usize).set_unk_8f0( 1);
    strong_box_drop_anim_weight(actor);
}

/// Decrements the `+0x8F4` counter and requests sound action `2` at one.
///
/// # Original
/// - Ghidra: `FUN_8073da10` at `0x8073DA10` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073da10_FUN_8073da10.c`
///
/// # Arguments
/// * `this` - treasure-box actor with the `+0x8E0` variant and `+0x8F4` timer.
///
/// # Returns
/// The `0x8019C150` result, or `this` (the untouched `r3`).
///
/// # Side effects
/// The decrement and the conditional sound call.
///
/// # Safety
/// `+0x8E0` and `+0x8F4` must be initialised.
///
/// # Confidence
/// high - the variant test, the two counter reads, the `-1` and the `0x8042A4A8`
/// sound handle are literal.
pub unsafe fn strong_box_decrement_sound_counter(this: usize) -> u32 {
    let strong_box = DaStrongBox::at(this);
    // observed 0x8073DA18/0x8073DA38: the early `bclr`s leave `r3 = this`.
    if strong_box.unk_8e0() != 1 {
        return this as u32;
    }
    let mut counter = strong_box.unk_8f4();
    if counter != 0 {
        counter -= 1;
        strong_box.set_unk_8f4(counter);
    }
    if strong_box.unk_8f4() != 1 {
        return this as u32;
    }
    platform::call2(0x8019_C150, platform::read_u32(0x8042_A4A8), 2)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073ecb0` at `0x8073ECB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ecb0_FUN_8073ecb0.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8073ecb0` at `0x8073ECB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ecb0_FUN_8073ecb0.c`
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
pub unsafe fn call_interface_slot_18_8073ecb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073ece0` at `0x8073ECE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ece0_FUN_8073ece0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8073ece0` at `0x8073ECE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8073ece0_FUN_8073ece0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_8073ece0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
