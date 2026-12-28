//! `daMiniGameWireMesh_c`: 25 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DaMiniGameWireMesh, FBase};
use crate::game::layouts::{DaMiniGameWireMeshFlag, DaMiniGameWireMeshOffset, DaMiniGameWireMeshSlot, DaMiniGameWireMeshTarget, DaPlBase, Unk8082F078};


/// Loads `g3d/MG_RotatePanel.brres` and its rotating-panel animation.
///
/// # Original
/// `FUN_806FB3E0`, `0x806FB3E0`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/806fb3e0_FUN_806fb3e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - mini-game panel object; accessor `+0x524`, resource `+0x540`,
///   model `+0x544`, animation `+0x8D0`, number `+0x8CC`, motion `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `MG_RotatePanel`, attaches the number animation,
/// starts the clip at `0x807CC3B8` and starts the actor motion with
/// `0x8008C440(..., 3)`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the strings, the animation block and the tail motion call are
/// explicit.
pub unsafe fn load_rotate_panel_806fb3e0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_2D10u32),
        crate::platform::rel(0x8080_2CF4u32)
    );
    DaMiniGameWireMesh::at(actor).set_unk_540(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaMiniGameWireMesh::OFFSET_UNK_540, crate::platform::rel(0x8080_2D10u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x544,
        model_binding.as_mut_ptr() as u32,
        actor + 0x524,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x544);

    let number = abi_call2!(0x8023_A200, actor + DaMiniGameWireMesh::OFFSET_UNK_540, crate::platform::rel(0x8080_2D10u32));
    DaMiniGameWireMesh::at(actor).set_unk_8cc(number);
    let mut number_model = crate::platform::GuestLocal::new( [model]);
    let mut number_source = crate::platform::GuestLocal::new( [number]);
    abi_call6!(
        0x8016_6830,
        actor + 0x8D0,
        number_model.as_mut_ptr() as u32,
        number_source.as_mut_ptr() as u32,
        actor + 0x524,
        0,
        1
    );
    let mut number_slot = crate::platform::GuestLocal::new( [number]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x8D0,
        actor + 0x544,
        number_slot.as_mut_ptr() as u32,
        0,
        1
    );
    vmethod1(actor + 0x544, 0x18, (actor + 0x8D0) as u32);

    call_f32_u32x2(
        0x8016_6EF0,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, actor + 0x524);
    abi_call4!(0x8008_C440, actor + DActor::OFFSET_CC, actor, crate::platform::rel(0x807C_C38Cu32), 3);
}

/// Records one player's panel offset when its capture probe succeeds.
///
/// Looks up the player object with `0x8005F900(index)` and runs the probe
/// `0x801336E0(player, actor + 0xAC)`. On success it stamps the panel scale
/// word `0x807CC3B8` into the player's `+0x10C` and `+0xE8..+0xF0`, stores the
/// relative position `player - actor` for each axis into the `0x10`-stride
/// component arrays at `+0x744`/`+0x754`/`+0x764`, and copies the player's
/// character byte `+0x1035` into `+0x8C0` together with the active flag
/// `+0x8C4 = 1`.
///
/// # Original
/// - Ghidra: `FUN_806fb130` at `0x806FB130` (204 bytes)
/// - Symbol: `daMiniGameWireMesh_c::updatePlayerAmiRoll(int index)`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb130_FUN_806fb130.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
/// * `index` - player slot, 0..3.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's scale/position fields and the panel's per-player flags.
///
/// # Safety
/// `index` must be a live player slot and both objects writable at the cited
/// offsets.
///
/// # Confidence
/// medium - every store is literal; the stride-`0x10` component arrays are
/// `// inferred:` from the three offsets `+0x744`/`+0x754`/`+0x764`.
pub unsafe fn update_player_ami_roll(actor: usize, index: u8) {
    let player = abi_call1!(0x8005_F900, index as i8 as i32 as u32) as usize;
    let accepted = abi_call2!(0x8013_36E0, player, actor + DBaseActor::OFFSET_POS);
    if accepted == 0 {
        return;
    }

    let scale = platform::read_f32(crate::platform::rel(0x807C_C3B8));
    DBaseActor::at(player).set_forward_speed(scale);
    DBaseActor::at(player).speed().set_x(scale);
    DBaseActor::at(player).speed().set_y(scale);
    DBaseActor::at(player).speed().set_z(scale);

    let slot = index as i8 as isize;
    let offset = actor.wrapping_add_signed(slot * 4);
    DaMiniGameWireMeshOffset::at(offset)
        .set_unk_744(DBaseActor::at(player).pos().x() - DBaseActor::at(actor).pos().x());
    DaMiniGameWireMeshOffset::at(offset)
        .set_unk_754(DBaseActor::at(player).pos().y() - DBaseActor::at(actor).pos().y());
    DaMiniGameWireMeshOffset::at(offset)
        .set_unk_764(DBaseActor::at(player).pos().z() - DBaseActor::at(actor).pos().z());

    let flag = actor.wrapping_add_signed(slot);
    DaMiniGameWireMeshFlag::at(flag).set_unk_8c0(DaPlBase::at(player).unk_1035());
    DaMiniGameWireMeshFlag::at(flag).set_unk_8c4(1);
}

/// Applies the per-player panel angles for every captured player.
///
/// For each of the four slots with `+0x8C4 != 0` it evaluates the angle
/// scaling helper `0x806FB540(offset_x, actor, angle)` and pushes the result
/// into that player's `0x80133860(player, +0x8B4)` call.
///
/// # Original
/// - Ghidra: `FUN_806fb880` at `0x806FB880` (144 bytes)
/// - Symbol: `daMiniGameWireMesh_c::setAmiRollPos()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb880_FUN_806fb880.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806FB540` and `0x80133860` once per active player.
///
/// # Safety
/// `actor` must be live; the callee `0x806FB540` is the paired-single angle
/// helper whose own decompilation is unreadable, so it stays an address call
/// with the `f32` ABI the call site uses.
///
/// # Confidence
/// medium - the loop and both call sites are literal; the first argument of
/// `0x806FB540` is the `f32` at `+0x744` and its result is discarded.
pub unsafe fn set_ami_roll_pos(actor: usize) {
    // observed: 0x806FB540 takes (f32, panel, s16 angle) and returns f32; the
    // export declares it `double` only because the REL has no prototype.
    let scale_angle = crate::platform::guest_fn!(crate::platform::rel(0x806F_B540usize), fn(f32, u32, u32) -> f32);
    for index in 0..4usize {
        if platform::read_u8(actor + index + 0x8C4) == 0 {
            continue;
        }
        let player = abi_call1!(0x8005_F900, index as u32);
        let scaled = scale_angle(
            crate::game::layouts::DBaseActor::at(actor).arr_744(index),
            actor as u32,
            DBaseActor::at(actor).angle().y() as i32 as u32,
        );
        // observed: 0x806FB540's f1 result is still in f1 for 0x80133860.
        crate::platform::guest_fn!(0x8013_3860usize, fn(u32, u32, f32) -> u32)(
            player,
            DaMiniGameWireMesh::at(actor).unk_8b4() as i16 as i32 as u32,
            scaled,
        );
    }
}

/// Clears the per-player angle override for every captured player.
///
/// # Original
/// - Ghidra: `FUN_806fb910` at `0x806FB910` (96 bytes)
/// - Symbol: `daMiniGameWireMesh_c::endAmiRollAction()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb910_FUN_806fb910.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801339E0(player, +0x8B4)` for each slot whose `+0x8C4` flag is set.
///
/// # Safety
/// `actor` must be live and the player table initialised.
///
/// # Confidence
/// high - the loop bound, the flag test and the call are literal.
pub unsafe fn end_ami_roll_action(actor: usize) {
    for index in 0..4usize {
        if platform::read_u8(actor + index + 0x8C4) == 0 {
            continue;
        }
        let player = abi_call1!(0x8005_F900, index as u32);
        abi_call2!(
            0x8013_39E0,
            player,
            DaMiniGameWireMesh::at(actor).unk_8b4() as i16 as i32 as u32
        );
    }
}

/// Starts a panel round: clears the timer and flags, plays cue `0x5EA` and
/// notifies the global panel manager.
///
/// # Original
/// - Ghidra: `FUN_806fb9d0` at `0x806FB9D0` (172 bytes)
/// - Symbol: `daMiniGameWireMesh_c::initializeState_PlayMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb9d0_FUN_806fb9d0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x8B0`, `+0x8B4` and the four `+0x8BC..+0x8BF` flag bytes, plays
/// sound `0x5EA` at the panel position, and (when `0x8082F078` is set) marks
/// the manager slot `player * 0x10 + 0x7D` and calls `0x806FD440(manager, 0)`.
///
/// # Safety
/// `actor` must be live and the sound manager and panel manager initialised.
///
/// # Confidence
/// high - every store, the cue id and the manager writes are literal.
pub unsafe fn initialize_state_play_move(actor: usize) {
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b4(0);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b0(0);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bc(0);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bd(0);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8be(0);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bf(0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    // 0x806FBA10: the sound object is loaded before the conversion.
    let sound_object = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, (actor + DBaseActor::OFFSET_POS) as u32);
    abi_call4!(
        0x8019_8C30,
        sound_object,
        0x5EA,
        sample.as_ptr() as u32,
        0
    );

    let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
    if manager != 0 {
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8fc(1);
        let slot = manager + (FBase::at(actor).params() & 0xFF) as usize * 0x10;
        DaMiniGameWireMeshSlot::at(slot as usize).set_unk_7d(1);
        crate::platform::in_frame(crate::platform::rel(0x806F_D440u32), || start_panel_fade_806fd440(manager, 0));
    }
}

/// Advances the panel match: heading, timer, miss stage and round completion.
///
/// The per-player index `+0x8B8` selects a step from the `s16` table at
/// `0x807CC3F4`; that step is added to the panel angle `+0x8B4` and to the
/// heading `+0x102`, and its converted value advances the round timer at
/// `+0x8B0`. Crossing `0x3FFF` fires the one-shot [`play_panel_open_frame_806fbcc0`] animation;
/// crossing `0x71B`/`0x1FFF` sets miss stage `1`/`2` and writes the player
/// character byte `+0x1035` to `2`/`1` for the affected slots. The per-player
/// angles are then refreshed by [`set_ami_roll_pos`] and the 0x11 slot helpers by
/// [`reaim_child_slots_806fb740`].
///
/// When the timer passes `0xFFFE` the round is reset: timer, four flags and the
/// heading are cleared, the manager slot is resolved with
/// [`resolve_panel_match_806fcff0`], the `Wm_mg_panelopen` effect is spawned at the panel
/// position if the manager resolved nothing, and the class vtable slot `0xD4`
/// is dispatched with `0x8082EE48`.
///
/// # Original
/// - Ghidra: `FUN_806fba90` at `0x806FBA90` (560 bytes)
/// - Symbol: `daMiniGameWireMesh_c::executeState_PlayMove()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fba90_FUN_806fba90.c`
///
/// # Arguments
/// * `actor` - mini-game panel object. The export loses the incoming `this`
///   because the body opens with the `0x802DCD70` register-save helper.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, heading and timer words, the per-player character bytes,
/// the four miss flags and the round flags, spawns one effect and dispatches
/// one virtual call.
///
/// # Safety
/// `actor` must be live, the player table initialised, and the class vtable at
/// `+0x60` must contain slot `0xD4`.
///
/// # Confidence
/// medium - every branch and store is literal; the meaning of `0x802DE514` is
/// `// unknown:` (it is applied to the signed step and accumulated into the
/// timer), and `0x806FB7C0`/`0x806FE170` stay address calls because their own
/// bodies are not reconstructed in this pass.
pub unsafe fn execute_state_play_move(actor: usize) {
    let step = platform::read_u16(
        crate::platform::rel(0x807C_C3F4) + crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b8() as usize * 2,
    ) as i16;

    let angle = (crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16).wrapping_add(step);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b4(angle as u16);
    let heading = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading as u16) as i16);

    // unknown: 0x802DE514 converts the signed step; the C adds its result to
    // the u32 timer at +0x8B0.
    let delta = abi_call1!(0x802D_E514, step as i32 as u32) as i32;
    let timer = (crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b0() as i32).wrapping_add(delta) as u32;
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b0(timer);

    let mut stage = u8::from(0x71B < timer);
    if 0x1FFF < timer {
        stage = 2;
    }

    if 0x3FFF < timer && crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8fd() == 0 {
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8fd(1);
        crate::platform::in_frame(crate::platform::rel(0x806F_BCC0u32), || play_panel_open_frame_806fbcc0(actor));
    }

    if stage != 0 {
        for index in 0..4usize {
            if platform::read_u8(actor + index + 0x8C4) == 0
                || platform::read_u8(actor + index + 0x8BC) != 0
            {
                continue;
            }
            let player = abi_call1!(0x8005_F900, index as i8 as i32 as u32) as usize;
            if platform::read_u8(actor + index + 0x8C0) == 1 {
                DaPlBase::at(player).set_unk_1035(2);
                platform::write_u8(actor + index + 0x8BC, 1);
            } else if stage == 2 {
                DaPlBase::at(player).set_unk_1035(1);
                platform::write_u8(actor + index + 0x8BC, 1);
            }
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x806F_B880u32), || set_ami_roll_pos(actor));
    // unknown: 0x806FB740 (120 bytes) walks the 0x11 slot pointers and calls
    // 0x806FB610 per slot; it is not reconstructed in this pass, so the two
    // arguments of the call site are passed by address.
    abi_call2!(crate::platform::rel(0x806F_B740), actor as u32, crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16 as i32 as u32);

    if 0xFFFE < crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b0() {
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b4(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b0(0);
        crate::platform::in_frame(crate::platform::rel(0x806F_B910u32), || end_ami_roll_action(actor));
        // unknown: 0x806FB7C0 (272 bytes) also opens with the register-save
        // helper and its receiver cannot be recovered; call it by address.
        abi_call2!(
            crate::platform::rel(0x806F_B7C0),
            actor as u32,
            crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16 as i32 as u32
        );
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bc(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bd(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8be(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bf(0);

        // observed 0x806FBBF8: the heading passes through the branchless
        // abs at 0x802DE514 before the 0x4000 test.
        let heading = abi_call1!(0x802D_E514, (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16 as i32 as u32) as i32;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((if heading < 0x4000 { 0 } else { 0x8000 }) as i16);

        let mut resolved = 0u32;
        let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
        if manager != 0 {
            resolved = crate::platform::in_frame(crate::platform::rel(0x806F_CFF0u32), || resolve_panel_match_806fcff0(manager, (FBase::at(actor).params() & 0xFF) as usize));
            // unknown: 0x806FE170 resets the manager's round records.
            // 806FBC38, 806FBC40: the manager word is loaded again for each call.
            abi_call1!(crate::platform::rel(0x806F_E170), platform::read_u32(crate::platform::rel(0x8082_F078)) as usize);
            let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
            crate::platform::in_frame(crate::platform::rel(0x806F_D440u32), || start_panel_fade_806fd440(manager, 1));
        }

        if resolved == 0 {
            let position = crate::platform::GuestLocal::new( [
                crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits(),
                crate::game::layouts::DBaseActor::at(actor as usize).pos().y().to_bits(),
                platform::read_u32(crate::platform::rel(0x807C_C3F8)),
            ]);
            abi_call5!(
                0x8016_C890,
                crate::platform::rel(0x8080_2D20u32),
                0,
                position.as_ptr() as u32,
                0,
                0
            );
        }

        let dispatch = ptr_at(ptr_at(actor + 0x60) + vslot::D_ACTOR_HAND_OFF_TO_MEMBER);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EE48u32));
    }
}

/// Plays the panel-open animation frame for the current player.
///
/// Maps the player variant from [`get_player_param_nibble_806fc2a0`] to frames `1`..`9` (`0x13` when
/// the variant is unknown) and starts that frame on the pane animation at
/// `+0x8D0` with the speed `0x807CC3B8`.
///
/// # Original
/// - Ghidra: `FUN_806fbcc0` at `0x806FBCC0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbcc0_FUN_806fbcc0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80166EF0` with the converted frame index and `0x80166F10` with the
/// speed, both on `+0x8D0`.
///
/// # Safety
/// `actor` must be live and the `+0x8D0` animation initialised.
///
/// # Confidence
/// high - the nine-way mapping and both calls are literal. Ghidra prints the
/// frame conversion as the `0x43300000` double trick, which is a u32→f32 cast.
pub unsafe fn play_panel_open_frame_806fbcc0(actor: usize) {
    let variant = crate::platform::in_frame(crate::platform::rel(0x806F_C2A0u32), || get_player_param_nibble_806fc2a0(actor));
    let frame = match variant {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        7 => 8,
        8 => 9,
        _ => 0x13,
    };

    call_f32_u32x2(0x8016_6EF0, frame as f32, (actor + 0x8D0) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
}

/// Dispatches the panel's close command through the class vtable.
///
/// # Original
/// - Ghidra: `FUN_806fbda0` at `0x806FBDA0` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbda0_FUN_806fbda0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls vtable slot `0xD4` on the object at `+0x60` with `0x8082EEC8`.
///
/// # Safety
/// `actor` must be live and its class vtable initialised.
///
/// # Confidence
/// high - the single indirect call is literal. Ghidra warns that it treated an
/// indirect jump as a call, which is the ordinary tail dispatch through the
/// loaded slot.
pub unsafe fn call_indirect_806fbda0(actor: usize) {
    let dispatch = ptr_at(ptr_at(actor + 0x60) + 0xD4);
    abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EEC8u32));
}

/// Plays the panel-miss animation and its miss effect for the current player.
///
/// Frames `10`..`18` are selected from [`get_player_param_nibble_806fc2a0`] (`0x13` for an unknown
/// variant) and started on `+0x8D0`; [`spawn_panel_effect_806fbeb0`] then spawns the
/// `Wm_mg_panelmiss*` effect that belongs to that variant.
///
/// # Original
/// - Ghidra: `FUN_806fbdc0` at `0x806FBDC0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbdc0_FUN_806fbdc0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts an animation frame and spawns one `Wm_mg_panelmiss*` effect.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the nine-way mapping, the two animation calls and the tail call are
/// literal.
pub unsafe fn play_panel_animation_806fbdc0(actor: usize) {
    let variant = crate::platform::in_frame(crate::platform::rel(0x806F_C2A0u32), || get_player_param_nibble_806fc2a0(actor));
    let frame = match variant {
        0 => 10,
        1 => 11,
        2 => 12,
        3 => 13,
        4 => 14,
        5 => 15,
        6 => 16,
        7 => 17,
        8 => 18,
        _ => 0x13,
    };

    call_f32_u32x2(0x8016_6EF0, frame as f32, (actor + 0x8D0) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C3B8)),
        (actor + 0x8D0) as u32,
        0,
    );
    crate::platform::in_frame(crate::platform::rel(0x806F_BEB0u32), || spawn_panel_effect_806fbeb0(actor));
}

/// Spawns the `Wm_mg_itemget_*` / `Wm_mg_panelmiss*` effect for a player.
///
/// The effect name is selected from [`get_player_param_nibble_806fc2a0`]: variants `0`..`6` map to
/// the seven character item-get effects, variant `7` to `Wm_mg_panelmiss` and
/// variant `8` to `Wm_mg_panelmiss02`. The default (impossible for this class)
/// passes a null name, exactly as the export does.
///
/// # Original
/// - Ghidra: `FUN_806fbeb0` at `0x806FBEB0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbeb0_FUN_806fbeb0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the selected effect at `(+0xAC, +0xB0, 0x807CC3F8)`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - all nine names, the string table addresses and the spawn call are
/// literal.
pub unsafe fn spawn_panel_effect_806fbeb0(actor: usize) {
    let name = match crate::platform::in_frame(crate::platform::rel(0x806F_C2A0u32), || get_player_param_nibble_806fc2a0(actor)) {
        0 => crate::platform::rel(0x8080_2D78u32),
        1 => crate::platform::rel(0x8080_2D8C),
        2 => crate::platform::rel(0x8080_2DA0),
        3 => crate::platform::rel(0x8080_2DB4),
        4 => crate::platform::rel(0x8080_2DC8),
        5 => crate::platform::rel(0x8080_2DDC),
        6 => crate::platform::rel(0x8080_2DF0),
        7 => crate::platform::rel(0x8080_2E08),
        8 => crate::platform::rel(0x8080_2E18),
        _ => 0,
    };

    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_C3F8)),
    ]);
    abi_call5!(0x8016_C890, name, 0, position.as_ptr() as u32, 0, 0);
}

/// Spawns the panel-miss effect that matches a miss stage.
///
/// Stage `7` uses `Wm_mg_panelmiss` (`0x80802E50`); every other stage uses
/// `Wm_mg_panelmiss02` (`0x80802E64`).
///
/// # Original
/// - Ghidra: `FUN_806fbf90` at `0x806FBF90` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fbf90_FUN_806fbf90.c`
///
/// # Arguments
/// * `actor` - mini-game panel object that owns the spawn position.
/// * `stage` - miss stage, `7` or `8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect at `(+0xAC, +0xB0, 0x807CC3F8)`.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the branch, both names and the spawn call are literal.
pub unsafe fn spawn_panel_miss_effect_806fbf90(actor: usize, stage: u32) {
    let name = if stage == 7 {
        crate::platform::rel(0x8080_2E50u32)
    } else {
        crate::platform::rel(0x8080_2E64)
    };
    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x().to_bits(),
        DBaseActor::at(actor).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x807C_C3F8)),
    ]);
    abi_call5!(0x8016_C890, name, 0, position.as_ptr() as u32, 0, 0);
}

/// Advances the panel match without the miss-stage character writes.
///
/// Identical to [`execute_state_play_move`] except that the step table is `0x807CC3FC`,
/// the miss effects are not spawned, and a completed round notifies the global
/// manager by setting its slot flag instead of resolving a slot.
///
/// # Original
/// - Ghidra: `FUN_806fc020` at `0x806FC020` (348 bytes)
/// - Symbol: `daMiniGameWireMesh_c::executeState_ForceTurnUp()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc020_FUN_806fc020.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle, heading, timer and round flags, calls the two slot
/// helpers and (when the manager exists) marks `+0x8FC` and the manager slot.
///
/// # Safety
/// `actor` must be live and the class vtable at `+0x60` must contain slot
/// `0xD4`.
///
/// # Confidence
/// medium - every branch and store is literal; `0x802DE514` keeps its
/// `// unknown:` conversion role from [`execute_state_play_move`].
pub unsafe fn execute_state_force_turn_up(actor: usize) {
    let step = platform::read_u16(
        crate::platform::rel(0x807C_C3FC) + crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b8() as usize * 2,
    ) as i16;

    let angle = (crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16).wrapping_add(step);
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b4(angle as u16);
    let heading = ((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((heading as u16) as i16);

    let delta = abi_call1!(0x802D_E514, step as i32 as u32) as i32;
    let timer = (crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b0() as i32).wrapping_add(delta) as u32;
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b0(timer);

    if 0x3FFF < timer && crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8fd() == 0 {
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8fd(1);
        crate::platform::in_frame(crate::platform::rel(0x806F_BCC0u32), || play_panel_open_frame_806fbcc0(actor));
    }

    crate::platform::in_frame(crate::platform::rel(0x806F_B880u32), || set_ami_roll_pos(actor));
    // unknown: 0x806FB740 (120 bytes) walks the 0x11 slot pointers and calls
    // 0x806FB610 per slot; it is not reconstructed in this pass, so the two
    // arguments of the call site are passed by address.
    abi_call2!(crate::platform::rel(0x806F_B740), actor as u32, crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16 as i32 as u32);

    if 0xFFFE < crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b0() {
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b4(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b0(0);
        crate::platform::in_frame(crate::platform::rel(0x806F_B910u32), || end_ami_roll_action(actor));
        // unknown: 0x806FB7C0 keeps its address call; see execute_state_play_move.
        abi_call2!(
            crate::platform::rel(0x806F_B7C0),
            actor as u32,
            crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8b4() as i16 as i32 as u32
        );
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bc(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bd(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8be(0);
        crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8bf(0);

        // observed 0x806FBBF8: the heading passes through the branchless
        // abs at 0x802DE514 before the 0x4000 test.
        let heading = abi_call1!(0x802D_E514, (crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16) as i16 as i32 as u32) as i32;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((if heading < 0x4000 { 0 } else { 0x8000 }) as i16);

        let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
        if manager != 0 {
            crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8fc(1);
            let slot = manager + (FBase::at(actor).params() & 0xFF) as usize * 0x10;
            DaMiniGameWireMeshSlot::at(slot as usize).set_unk_7d(1);
        }

        let dispatch = ptr_at(ptr_at(actor + 0x60) + vslot::D_ACTOR_HAND_OFF_TO_MEMBER);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EF08u32));
    }
}

/// Waits for the manager to accept the panel and then closes it.
///
/// State `+0x360 == 1` hands the player id and variant to
/// [`publish_panel_slot_806fcf90`](0x806FCF90) and advances to state `2`; in state `2` the
/// manager's byte `+0x1D4` gates the close dispatch with `0x8082EE48`.
///
/// # Original
/// - Ghidra: `FUN_806fc1a0` at `0x806FC1A0` (184 bytes)
/// - Symbol: `daMiniGameWireMesh_c::executeState_ShowRuleWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc1a0_FUN_806fc1a0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object; state word `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806FCF90` once, writes `+0x360 = 2`, and may dispatch the close
/// command.
///
/// # Safety
/// `actor` must be live and the manager at `0x8082F078` initialised before the
/// second state is entered.
///
/// # Confidence
/// medium - the state tests and both calls are literal; the manager byte
/// `+0x1D4` is `// unknown:` beyond being a completion flag.
pub unsafe fn execute_state_show_rule_wait_806fc1a0(actor: usize) {
    let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        if manager != 0 {
            let player = FBase::at(actor).params() & 0xFF;
            let variant = crate::platform::in_frame(crate::platform::rel(0x806F_C2A0u32), || get_player_param_nibble_806fc2a0(actor));
            abi_call4!(crate::platform::rel(0x806F_CF90), manager, actor, player, variant);
            crate::game::layouts::DActor::at(actor as usize).set_action_state(2);
        }
    } else if crate::game::layouts::DActor::at(actor as usize).action_state() == 2
        && Unk8082F078::at(manager).unk_1d4() != 0
    {
        let dispatch = ptr_at(ptr_at(actor + 0x60) + vslot::D_ACTOR_HAND_OFF_TO_MEMBER);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_EE48u32));
    }
}

// ---------------------------------------------------------------------------
// Wave 136: class-B bodies of `docs/SPEC_WAVE135_BASES.md` (0x80608D10..0x8078B120)
// ---------------------------------------------------------------------------

/// Scales a damped "lean" factor around `1.0` from an absolute angle code.
///
/// Takes `|code|` through the `0x4000` half-period fold, converts the resulting
/// signed halfword to `f32`, scales it by `value * 0.1 / 16384 * 0.0625`, and
/// then either subtracts that from `1.0` (when the flag word at `+0x8B8` is
/// clear) or adds it.
///
/// # Original
/// - Ghidra: `FUN_806fb540` at `0x806FB540` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb540_FUN_806fb540.c`
///
/// # Arguments
/// * `this` - actor: only the `u16` flag at `+0x8B8` is read.
/// * `code` - signed angle code handed to the `abs` helper in `r3`.
/// * `value` - scale factor multiplied into the lean amount.
///
/// # Returns
/// The lean factor in `f1`: `1.0 - x` or `1.0 + x`.
///
/// # Side effects
/// One call to the compiler `abs` helper at `0x802DE514`; no memory writes.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - all 50 words decode; the fold, the `0x4330` ladder, both constants and
/// both arms are literal in the export.
pub unsafe fn compute_lean_factor_806fb540(this: usize, code: i32, value: f32) -> f32 {
    // observed: 0x802DE514 is the compiler's `abs(i32)` helper (`((x >> 31) ^ x)
    // - (x >> 31)`), re-decoded from main.elf.
    let absolute = abi_call1!(0x802D_E514, code) as i32;
    // observed: `extsh` narrows the result before the half-period fold.
    let mut folded = absolute as i16 as i32;
    if folded > 0x4000 {
        // observed: `lis 1` / `addi -0x8000` / `subf` / `extsh`.
        folded = (0x8000 - folded) as i16 as i32;
    }
    // observed: the 0x43300000 ladder is the signed-int -> double conversion;
    // the pool cell at 0x807CC3E8 is 2^52 + 2^31.
    let converted = f64::from_bits(0x4330_0000_0000_0000 | (folded as u32 as u64 ^ 0x8000_0000))
        - read_f64(crate::platform::rel(0x807C_C3E8));
    let mut scale = 0.1f32 * converted as f32; // observed: 0x807CC3DC
    scale /= 16384.0; // observed: 0x807CC3E0 (the half-period as a float)
    scale *= value;
    scale *= 0.0625; // observed: 0x807CC3E4

    if crate::game::layouts::DaMiniGameWireMesh::at(this as usize).unk_8b8() == 0 {
        1.0 - scale // observed: 0x807CC3B4
    } else {
        1.0 + scale
    }
}

/// Positions slot `index` of a segmented base object and copies the derived
/// radius/height into the resolved child.
///
/// # Original
/// - Ghidra: `FUN_806fb610` at `0x806FB610` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb610_FUN_806fb610.c`
///
/// # Arguments
/// * `this` - parent table object; `+0x6E8`, `+0x884`, `+0x774`, `+0x7FC`,
///   `+0x738` and `+0x740` must be valid for the given index.
/// * `angle` - 1/65536-turn angle added to the slot's stored base angle.
/// * `index` - slot selector, expected `0..N`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162D00` (handle lookup) and [`compute_lean_factor_806fb540`] (lean scale), and
/// writes the child's `+0x102`, `+0xAC`, `+0xB4` and `+0xDC..+0xE4`.
///
/// # Safety
/// `this` must be a live table object and every looked-up handle must resolve to
/// a writable child.
///
/// # Confidence
/// high - all offsets, both trig calls and the save/restore helpers are literal;
/// `0x80162D00` and `0x806FB540` are already translated.
pub unsafe fn position_wire_slot_806fb610(this: usize, angle: i16, index: i32) {
    let word_offset = (index as u32).wrapping_mul(4) as usize;
    let handle = platform::read_u32(this + DaMiniGameWireMesh::OFFSET_UNK_6E8 + word_offset);
    let target = abi_call1!(0x8016_2D00, handle) as usize;
    if target == 0 {
        return;
    }

    // observed: `lha` at the halfword table then a 32-bit add; the store keeps
    // the low halfword.
    let base = platform::read_u16(this + DaMiniGameWireMesh::OFFSET_UNK_884 + (index as u32).wrapping_mul(2) as usize) as i16;
    DBaseActor::at(target).angle().set_y((base.wrapping_add(angle) as u16) as i16);

    let a = platform::read_f32(this + DaMiniGameWireMesh::OFFSET_UNK_774 + word_offset);
    let b = platform::read_f32(this + DaMiniGameWireMesh::OFFSET_UNK_7FC + word_offset);

    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_C3F0));
    let radians = (angle as u16) as f32 * inverse256;
    let cosine = f32_of_f32(0x8023_7C40, radians);
    let sine = f32_of_f32(0x8023_7BD0, radians);

    DBaseActor::at(target)
        .pos()
        .set_x(DaMiniGameWireMesh::at(this).unk_738() + (cosine * a + sine * b));
    DBaseActor::at(target)
        .pos()
        .set_z(DaMiniGameWireMesh::at(this).unk_740() + (cosine * b - sine * a));

    // observed: the lean helper is given `this`, not `target`, and the angle it
    // receives is `this[0x102]`.
    let code = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16 as i32;
    let value = crate::platform::in_frame(crate::platform::rel(0x806F_B540u32), || {
        compute_lean_factor_806fb540(this, code, a)
    });
    DBaseActor::at(target).scale().set_x(value);
    DBaseActor::at(target).scale().set_y(value);
    DBaseActor::at(target).scale().set_z(value);
}

/// Re-aims every live child slot of the table object.
///
/// Walks the 17 handle words at `this + 0x6E8` (stride 4). The first zero
/// handle stops the walk, otherwise [`position_wire_slot_806fb610`] is called for that slot.
///
/// # Original
/// - Ghidra: `FUN_806fb740` at `0x806F_B740` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fb740_FUN_806fb740.c`
///
/// # Arguments
/// * `this` - table object; handle array at `+0x6E8`.
/// * `angle` - angle forwarded unchanged to every live child.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 17 calls to [`position_wire_slot_806fb610`]; stops as soon as a handle word is zero.
///
/// # Safety
/// `this` must be live and the 17 handle words readable; each resolved handle
/// must satisfy [`position_wire_slot_806fb610`]'s requirements.
///
/// # Confidence
/// high - the loop bound `0x11`, the `+0x6E8` base, the 4-byte stride and the
/// zero-handle early exit are all read from the raw words; the callee is
/// already translated.
pub unsafe fn reaim_child_slots_806fb740(this: usize, angle: i16) {
    reaim_child_slots_806fb740_with_r4(this, angle as u32);
}

/// The REL forwards all of r4 before the child extracts the angle.
///
/// # Safety
/// The same handle table and live children are required as in the signed-angle entry.
pub unsafe fn reaim_child_slots_806fb740_with_r4(this: usize, angle: u32) {
    let mut index = 0u32;
    while index < 0x11 {
        if crate::game::layouts::DaMiniGameWireMesh::at(this).arr_6e8(index as usize) == 0 {
            return;
        }
        abi_call3!(platform::rel(0x806F_B610), this, angle, index);
        index += 1;
    }
}

/// Re-aims and re-colours every live child slot after a round reset.
///
/// Walks the 17 handle words at `+0x6E8` (stride 4); the matching signed base
/// angle is at `+0x884` (stride 2) and the slot scale is the float at `+0x840`
/// (stride 4). Every handle that resolves through `0x80162D00` gets its
/// `+0x102` angle set to `base + heading`, its `+0xB0` scale copied, its
/// `+0x524` word cleared, three `1.0` factors written to `+0xDC..+0xE4` and the
/// callback `0x80095950` installed at `+0x184`. The pass ends with the global
/// flush `0x80044AC0(0)`.
///
/// # Original
/// - Ghidra: `FUN_806fb7c0` at `0x806FB7C0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806fb7c0_FUN_806fb7c0.c`
///
/// # Arguments
/// * `this` - table object; handles `+0x6E8`, base angles `+0x884`, scales
///   `+0x840`.
/// * `heading` - 32-bit angle added to every slot's signed base angle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 17 child writes and the trailing `0x80044AC0(0)` flush.
///
/// # Safety
/// `this` must be live, the 17 handles readable, and each resolved child
/// writable.
///
/// # Confidence
/// high - the `0x11` bound, all three strides, the `1.0` constant at
/// `0x807CC3B4`, the callback address `0x80095950` and the flush call are read
/// from the raw words; the two arguments match both existing call sites in
/// [`execute_state_play_move`]/[`execute_state_force_turn_up`], which pass `this` and the `+0x8B4` angle.
pub unsafe fn reset_child_slots_806fb7c0(this: usize, heading: i32) {
    let one = platform::read_f32(crate::platform::rel(0x807C_C3B4));
    for index in 0..0x11usize {
        if crate::game::layouts::DaMiniGameWireMesh::at(this).arr_6e8(index) == 0 {
            continue;
        }
        let target = abi_call1!(0x8016_2D00, crate::game::layouts::DaMiniGameWireMesh::at(this).arr_6e8(index)) as usize;
        if target == 0 {
            continue;
        }
        let base = crate::game::layouts::DaMiniGameWireMesh::at(this).arr_884(index) as i16;
        DBaseActor::at(target).angle().set_y(((base as i32).wrapping_add(heading) as u16) as i16);
        DBaseActor::at(target).pos().set_y(crate::game::layouts::DaMiniGameWireMesh::at(this).arr_840(index));
        DaMiniGameWireMeshTarget::at(target).set_unk_524(0);
        DBaseActor::at(target).scale().set_x(one);
        DBaseActor::at(target).scale().set_y(one);
        DBaseActor::at(target).scale().set_z(one);
        DaMiniGameWireMeshTarget::at(target).set_unk_184(0x8009_5950);
    }
    abi_call1!(0x8004_4AC0, 0);
}


/// Constructs the 0x908-byte mini-game panel object.
///
/// Allocates through `0x801628C0`, runs the base `0x80094E80`, installs the
/// class vtable `0x80802E78` at `+0x60`, builds three NW4R animation blocks at
/// `+0x524`/`+0x544`/`+0x58C` (with the interface pair `0x80315BF8`/self
/// pointer at `+0x584`, and the second block's vtable replaced by
/// `0x80329548` after `0x8016A5E0`), the two fixed-stride rings at `+0x5F8`
/// (8 elements of `0xC`) and `+0x658` (6 elements of `0xC`), the number
/// animation at `+0x8D0` (`0x803295D8`) and the flag block at `+0x8F8`.
///
/// # Original
/// - Ghidra: `FUN_806fab30` at `0x806FAB30` (252 bytes)
/// - Symbol: `daMiniGameWireMesh_c_classInit()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fab30_FUN_806fab30.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value and the body never reads the incoming `r3` (`li r3,2312` overwrites
///   it at once); the epilogue `mr r3,r28` is the object `return`, not an
///   argument.
///
/// # Arguments
/// None; the object is heap allocated.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x908` bytes and initialises every sub-object listed above.
///
/// # Safety
/// The REL heap and the NW4R animation constructors must be initialised.
///
/// # Confidence
/// medium - every store is literal; the class name is `// unknown:`.
pub unsafe fn class_init_806fab30() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x908) as usize;
    if object != 0 {
        // unknown: 0x80094E80 is the common base constructor.
        platform::call1(0x8009_4E80, object as u32);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_2E78));

        abi_call1!(0x8006_9020, object + 0x524);
        DaMiniGameWireMesh::at(object).set_unk_540(0);
        abi_call1!(0x8016_9CD0, object + 0x544);
        DaMiniGameWireMesh::at(object).set_unk_584(0x8031_5BF8);
        DaMiniGameWireMesh::at(object).set_unk_588((object + DaMiniGameWireMesh::OFFSET_UNK_584) as u32);

        abi_call1!(0x8006_9020, object + 0x58C);
        DaMiniGameWireMesh::at(object).set_unk_5a8(0);
        abi_call1!(0x8016_9CD0, object + 0x5AC);

        // observed: 0x802DC9A0 builds a fixed ring of `count` elements of 0xC
        // bytes with the element constructor 0x80601CD0 and the block
        // descriptor 0x80601E60.
        abi_call5!(0x802D_C9A0, object + 0x5F8, crate::platform::rel(0x8060_1E60u32), crate::platform::rel(0x8060_1CD0u32), 0xC, 8);
        abi_call5!(0x802D_C9A0, object + 0x658, crate::platform::rel(0x8060_1E60u32), crate::platform::rel(0x8060_1CD0u32), 0xC, 6);

        DaMiniGameWireMesh::at(object).set_unk_8cc(0);
        DaMiniGameWireMesh::at(object).set_unk_8d0(0x8032_95D8);
        DaMiniGameWireMesh::at(object).set_unk_8d4(0);
        DaMiniGameWireMesh::at(object).set_unk_8d8(0);
        abi_call1!(0x8016_A5E0, object + 0x8DC);
        DaMiniGameWireMesh::at(object).set_unk_8d0(0x8032_9548);
        DaMiniGameWireMesh::at(object).set_unk_8f8(0);
    }
    object
}

/// Resets the panel to its initial state for one player.
///
/// Clears the halfword at `+0x8B6` and copies the one-shot flag `+0x8FF` into
/// `+0x8FE` (0 or 1) before clearing `+0x8FF`. The gate is `0x80095240`; when
/// it returns zero the function reports failure and writes nothing.
///
/// # Original
/// - Ghidra: `FUN_806fad30` at `0x806FAD30` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fad30_FUN_806fad30.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// `1` after the reset, `0` when the gate fails.
///
/// # Side effects
/// Writes `+0x8B6`, `+0x8FE` and `+0x8FF`.
///
/// # Safety
/// `actor` must be writable at those offsets.
///
/// # Confidence
/// high - the gate, the flag copy and the halfword clear are literal.
pub unsafe fn pre_execute_wire_mesh_806fad30(actor: usize) -> u32 {
    // unknown: 0x80095240 is a scene/actor readiness query.
    if platform::call1(0x8009_5240, actor as u32) == 0 {
        return 0;
    }

    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8b6(0);
    let pending = crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).unk_8ff();
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8fe(if pending == 0 { 0 } else { 1 });
    crate::game::layouts::DaMiniGameWireMesh::at(actor as usize).set_unk_8ff(0);
    1
}

/// Rebuilds the panel matrix from the stored position and angles.
///
/// Copies the live position `+0xAC..+0xB4`, resets the matrix at `+0x7C`
/// through `0x801C0BD0`, applies the three `s16` angles at
/// `+0x100`/`+0x102`/`+0x104` with `0x8016ECB0`/`0x8016EDD0`/`0x8016EEF0`,
/// then points the layout block at `+0x544` at that matrix and at the scale
/// block `+0xDC`, resets it with `0x8016A1A0(..., 0)` and flushes it through
/// vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_806fae40` at `0x806FAE40` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fae40_FUN_806fae40.c`
///
/// # Arguments
/// * `actor` - mini-game panel object.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Rewrites the `+0x7C` matrix and the `+0x544` layout transform.
///
/// # Safety
/// `actor` must be live and the `+0x544` block must be an initialised NW4R
/// transform object.
///
/// # Confidence
/// high - every call, offset and the return value are explicit. The C also
/// copies `+0xAC..+0xB4` into three stack slots it never reads; those dead
/// stores are omitted.
pub unsafe fn rebuild_panel_matrix_806fae40(actor: usize) -> u32 {
    call_f32x3_u32(
        0x801C_0BD0,
        crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(actor as usize).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut value = crate::platform::GuestLocal::new( [(crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16)]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, value.as_mut_ptr() as u32);
    value[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16;
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, value.as_mut_ptr() as u32);
    value[0] = crate::game::layouts::DBaseActor::at(actor as usize).angle().z() as u16;
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, value.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x544, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x544, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x544, 0);
    vmethod0(actor + 0x544, 0x14);
    1
}

/// Which item is behind a card of the mini game: one nibble of the actor's
/// parameter, chosen by the layout.
///
/// The manager selector from [`get_unk_1d0_806fcf80`] decides which four-bit field of
/// the packed word at `+0x04` is returned: shifts `8`, `0xC`, `0x10`, `0x14`,
/// `0x18` and `0x1C` for selectors `0`..`5`. With no manager, or a selector
/// outside `0..5`, the first nibble (shift `8`) is returned.
///
/// # Original
/// - Ghidra: `FUN_806fc2a0` at `0x806FC2A0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc2a0_FUN_806fc2a0.c`
///
/// # Arguments
/// * `actor` - mini-game panel object whose packed id word is at `+0x04`.
///
/// # Returns
/// A value in `0..0x0F` (the last field is not masked, matching the export).
///
/// # Side effects
/// None; the manager getter is a pure read.
///
/// # Safety
/// `actor` must be readable at `+0x04`.
///
/// # Confidence
/// medium - the shifts and the fall-through are literal; the getter's receiver
/// is not printed by Ghidra and is `// inferred:` as the manager global.
pub unsafe fn get_player_param_nibble_806fc2a0(actor: usize) -> u32 {
    let packed = FBase::at(actor).params();
    let manager = platform::read_u32(crate::platform::rel(0x8082_F078)) as usize;
    if manager == 0 {
        return (packed >> 8) & 0xF;
    }

    match get_unk_1d0_806fcf80(manager) {
        0 => (packed >> 8) & 0xF,
        1 => (packed >> 0xC) & 0xF,
        2 => (packed >> 0x10) & 0xF,
        3 => (packed >> 0x14) & 0xF,
        4 => (packed >> 0x18) & 0xF,
        5 => packed >> 0x1C,
        _ => (packed >> 8) & 0xF,
    }
}

/// Destroys the mini-game panel object and optionally frees it.
///
/// Stops the pane animation at `+0x8D0`, tears down the two fixed rings
/// `+0x658` and `+0x5F8`, the three animation blocks `+0x5AC`, `+0x58C`,
/// `+0x544` and the layout accessor `+0x524`, then runs the base destructor
/// `0x80095130`. The `+0x584` sub-object is skipped when its address would
/// wrap, matching the export's `param_1 != -0x584` guard.
///
/// # Original
/// - Ghidra: `FUN_806fc360` at `0x806FC360` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc360_FUN_806fc360.c`
///
/// # Arguments
/// * `object` - panel object, or `0`.
/// * `free` - when positive the object's storage is released.
///
/// # Returns
/// `object`, so the caller can chain the result.
///
/// # Side effects
/// Releases every sub-object and, when `free > 0`, calls `0x80162920`.
///
/// # Safety
/// `object` must be null or a live panel object.
///
/// # Confidence
/// high - every teardown call, the guard and the return value are literal.
pub unsafe fn destroy_panel_object_806fc360(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_6A70, object + 0x8D0, 0xFFFF_FFFF);
        if (object as u32).wrapping_add(0x584) != 0 {
            abi_call4!(
                0x802D_CA98,
                object + 0x658,
                crate::platform::rel(0x8060_1CD0u32),
                0xC,
                6
            );
            abi_call4!(
                0x802D_CA98,
                object + 0x5F8,
                crate::platform::rel(0x8060_1CD0u32),
                0xC,
                8
            );
            abi_call2!(0x8016_9D20, object + 0x5AC, 0xFFFF_FFFF);
            abi_call2!(0x8006_9060, object + 0x58C, 0xFFFF_FFFF);
        }
        abi_call2!(0x8016_9D20, object + 0x544, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Destroys one registered state object. Same template as [`destruct_and_free_when_flagged_806f8720`].
///
/// # Original
/// - Ghidra: `FUN_806fc840` at `0x806F_C840` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc840_FUN_806fc840.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015_F800(state, 0)` and, when `free > 0`, `0x802B_9280(state)`.
///
/// # Safety
/// `state` must be null or a live registered object.
///
/// # Confidence
/// high - standard registered-state destructor shape, byte-for-byte the same
/// sequence as [`destruct_and_free_when_flagged_806f9b40`] and [`destruct_and_free_when_flagged_806ff180`].
pub unsafe fn destruct_and_free_when_flagged_806fc840(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806fc960` at `0x806FC960` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc960_FUN_806fc960.c`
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
pub unsafe fn call_interface_slot_18_806fc960(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806fc990` at `0x806FC990` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806fc990_FUN_806fc990.c`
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
pub unsafe fn call_interface_slot_24_806fc990(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
