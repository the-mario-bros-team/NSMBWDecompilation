//! `daChukanPoint_c`: 26 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DAcPy, DActor, DActorState, DBaseActor, DBg, DCcStageFieldsS, DaChukanPoint, DaPlBase, FBase, FBaseStageFieldsS, SDisplayOwnerS, SFStateMgr, SStageInfoS};
use crate::game::bases::*;


/// Selects the midway-flag actor's animation set from the interface tag.
///
/// Queries the tag `0x80829F18` through the `+0x394` interface; when present it
/// selects `0x80829F58`, otherwise `0x80829ED8`, and hands the choice to the
/// interface's virtual `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_806751f0` at `0x806751f0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806751f0_FUN_806751f0.c`
///
/// # Arguments
/// * `this` - live midway-flag actor.
/// * `_player` - second call-site argument; the export never reads it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the player-interface virtuals `+0x28`, `+0x14` and `+0x18`.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// medium - the tag addresses and branch direction are literal; the tag
/// meanings are inferred from the midway-flag names at the call sites.
pub unsafe fn chukan_point_select_anim_set(this: usize, _player: usize) {
    let interface = crate::game::layouts::RecChukanPointSelectAnimSetThis::at(this as usize).state_mgr() as usize;
    let target = abi_call1!(
        SFStateMgr::at(interface as usize).unk_28() as usize,
        this + DActorState::OFFSET_STATE_MGR
    ) as usize;
    let target_vtable = SVtableObjectS::at(target as usize).vtable() as usize;
    let selected: u32 = if abi_call2!(
        platform::read_u32(target_vtable + 0x14) as usize,
        target,
        crate::platform::rel(0x8082_9F18u32)
    ) != 0
    {
        crate::platform::rel(0x8082_9F58)
    } else {
        crate::platform::rel(0x8082_9ED8)
    };
    let interface = crate::game::layouts::RecChukanPointSelectAnimSetThis::at(this as usize).state_mgr() as usize;
    abi_call2!(
        SFStateMgr::at(interface as usize).unk_18() as usize,
        this + DActorState::OFFSET_STATE_MGR,
        selected
    );
}

/// Begins the flag-capture animation for one player.
///
/// Reads the player slot byte from the player's `+0x6C` accessor, arms the
/// `+0x4D4` timer with `0x1E`, seeds the `+0x46C` clip from the player's
/// `+0x14D4` value, records the capture in the global player manager, spawns
/// the visual with `0x800B1100` and forwards the capture flags to `0x8008EF30`.
///
/// # Original
/// - Ghidra: `FUN_806752a0` at `0x806752a0` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806752a0_FUN_806752a0.c`
///
/// # Arguments
/// * `this` - live midway-flag actor.
/// * `player` - player object with the slot accessor at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4D4`, `+0x46C` and the global player flag; calls
/// `0x80060090`/`0x80056CF0`/`0x800B1100`/`0x8008EF30`.
///
/// # Safety
/// Both actors and the global player manager must be live.
///
/// # Confidence
/// medium - every call and store is literal; the byte-to-float conversion is
/// Ghidra's `CONCAT44(0x43300000, ...)` widening.
pub unsafe fn chukan_point_begin_capture_anim(this: usize, player: usize) {
    let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    // observed: the C reads the slot as a signed `char` and rejects negatives.
    let slot = platform::read_u8(slot_pointer) as i8 as i32;
    if slot < 0 {
        return;
    }

    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_4d4(0x1E);
    let handle = abi_call1!(0x8005_F900, slot as u32) as usize;
    let frame = DaPlBase::at(handle as usize).unk_14d4().wrapping_add(1) as i32 as f32;
    call_f32_u32x2(0x8016_6EF0, frame, (this + DaChukanPoint::OFFSET_UNK_46C) as u32, 0);

    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let other = call0_ret(0x8006_0090) as usize;
    if other != 0 && abi_call2!(0x8005_6CF0, other, 0xB6) == 0 {
        SDisplayOwnerS::at(manager as usize).set_flag_24(1);
    }

    call_f32x2_u32x3(
        0x800B_1100,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_u32(0x8042_9F30),
        SStageInfoS::at(platform::read_u32(0x8042_A1C8) as usize).stage_index() as u32,
        (slot as u32).wrapping_add(1) & 0xFFFF,
    );

    let flags = FBase::at(this).params();
    abi_call5!(
        0x8008_EF30,
        platform::read_u32(0x8042_9F7C) + 8,
        flags & 1,
        (flags >> 0x10) & 0xFF,
        slot as u32,
        (flags >> 4) & 1
    );
}

/// Runs the flag-capture sequence when a player touches the midway flag.
///
/// Checks the player state (`+0x38C` must be `1` or `2`) and whether the actor
/// already owns the `0x80829ED8`/`0x80829F58` tags. It then spawns the capture
/// (`0x80675620`), updates the actor (`0x806752A0`), plays
/// `Wm_ob_flagget`, sets the global captured flag, and refreshes the animation
/// selection with [`chukan_point_select_anim_set`].
///
/// # Original
/// - Ghidra: `FUN_806753b0` at `0x806753b0` (616 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806753b0_FUN_806753b0.c`
///
/// # Arguments
/// * `event` - event wrapper whose `+0x04` word is the midway-flag actor.
/// * `other` - event wrapper whose `+0x04` word is the touching player.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the `Wm_ob_flagget` effect, plays sound `0xAC`, sets the global
/// `0x80429DD0 + 0x90124` flag and calls five helper routines.
///
/// # Safety
/// Both wrappers and their `+0x04` actors must be live; the vtable slots used
/// here must be valid.
///
/// # Confidence
/// medium - the guards, tags and stores are literal; two arguments dropped by
/// Ghidra (`0x8005F900`) are restored from the surrounding slot byte.
pub unsafe fn chukan_point_run_capture_sequence(event: usize, other: usize) {
    let player = DCcStageFieldsS::at(other).unk_4() as usize;
    let state = DActor::at(player as usize).kind();
    if state.wrapping_sub(1) >= 2 {
        return;
    }

    let actor = DCcStageFieldsS::at(event).unk_4() as usize;

    let mut allowed = true;
    let interface = crate::game::layouts::RecChukanPointRunCaptureSequenceActor::at(actor as usize).state_mgr() as usize;
    let target = abi_call1!(
        SFStateMgr::at(interface as usize).unk_28() as usize,
        actor + DActorState::OFFSET_STATE_MGR
    ) as usize;
    let target_vtable = SVtableObjectS::at(target as usize).vtable() as usize;
    if abi_call2!(
        platform::read_u32(target_vtable + 0x14) as usize,
        target,
        crate::platform::rel(0x8082_9ED8u32)
    ) == 0
    {
        let interface = crate::game::layouts::RecChukanPointRunCaptureSequenceActor::at(actor as usize).state_mgr() as usize;
        let target = abi_call1!(
            SFStateMgr::at(interface as usize).unk_28() as usize,
            actor + DActorState::OFFSET_STATE_MGR
        ) as usize;
        let target_vtable = SVtableObjectS::at(target as usize).vtable() as usize;
        if abi_call2!(
            platform::read_u32(target_vtable + 0x14) as usize,
            target,
            crate::platform::rel(0x8082_9F58u32)
        ) == 0
        {
            allowed = false;
        }
    }
    if allowed {
        return;
    }

    let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    let player_slot = platform::read_u8(slot_pointer);
    if player_slot == 0xFF {
        return;
    }
    let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
    if abi_call1!(platform::read_u32(vtable + vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize, player) != 0 {
        return;
    }
    let actor_vtable = platform::read_u32(actor + DaChukanPoint::OFFSET_VPTR) as usize;
    let actor_slot = abi_call1!(
        platform::read_u32(actor_vtable + 0x6C) as usize,
        actor
    ) as usize;
    if platform::read_u8(actor_slot) != 0xFF {
        return;
    }

    if DActor::at(player as usize).kind() == 1 {
        if abi_call2!(0x8005_6CF0, player, 0x45) != 0 {
            return;
        }
        abi_call2!(crate::platform::rel(0x8067_5620), actor, player);
    } else if DActor::at(player as usize).kind() == 2 {
        let rider = abi_call1!(0x8014_E9B0, player) as usize;
        if rider != 0 {
            let rider_vtable = platform::read_u32(rider + DActor::OFFSET_VPTR) as usize;
            if abi_call1!(platform::read_u32(rider_vtable + crate::game::vslot::DA_PL_BASE_IS_ITEM_KINOPIO) as usize, rider) != 0 {
                return;
            }
        }
        let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
        let slot_pointer =
            abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
        if platform::read_u8(slot_pointer) < 4 {
            // inferred: Ghidra prints `func_0x8005f900()` without the slot
            // argument that the neighbouring callers pass.
            let captured = abi_call1!(0x8005_F900, platform::read_u8(slot_pointer) as u32);
            abi_call2!(crate::platform::rel(0x8067_5620), actor, captured);
        }
    }

    if player_slot < 4 {
        abi_call6!(
            0x800D_8B00,
            platform::read_u32(0x8042_A008),
            (player_slot as i8 as i32) as u32,
            6,
            2,
            0,
            0
        );
    }
    crate::platform::in_frame(crate::platform::rel(0x8067_52A0u32), || chukan_point_begin_capture_anim(actor, player));
    let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
    abi_call1!(platform::read_u32(vtable + vslot::DA_PL_BASE_SET_FLAG_GET_EFFECT) as usize, player);
    crate::game::layouts::RecChukanPointRunCaptureSequenceActor::at(actor as usize).set_owner_player( player_slot);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807E_B0D4u32),
        0,
        actor + DaChukanPoint::OFFSET_UNK_4C8,
        0,
        0
    );
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xAC, 1);
    let global = platform::read_u32(0x8042_9DD0) as usize;
    DBg::at(global as usize).set_unk_90124(1);
    crate::platform::in_frame(crate::platform::rel(0x8067_51F0u32), || chukan_point_select_anim_set(actor, player));
}

/// Switches the touched player onto the midway-flag capture pose.
///
/// Runs only while the low byte of the player's `+0x1090` word is clear. It sets
/// the player's controller slot to `1` (`0x80145AC0`), refreshes the player
/// (`0x801474D0`), reads the player's slot id through the `+0x60` vtable slot
/// `+0x6C`, and forwards `(manager, slot, 0, 0, 0)` to `0x800D8D30` with the
/// manager word at `0x8042A008`.
///
/// # Original
/// - Ghidra: `FUN_80675620` at `0x80675620` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675620_FUN_80675620.c`
///
/// # Arguments
/// * `_actor` - midway-flag actor; unused by the export.
/// * `player` - captured player; capture flag `+0x1090`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the player's controller slot, runs the player refresh and emits the
/// `0x800D8D30` event for the player slot.
///
/// # Safety
/// `player` must be live and `player + 0x60` must hold a valid vtable.
///
/// # Confidence
/// medium - every call and the guard are literal; the role of `+0x1090` and of
/// `0x800D8D30` is `// inferred:` from the flag-capture caller
/// [`chukan_point_run_capture_sequence`].
pub unsafe fn chukan_point_switch_player_pose(_actor: usize, player: usize) {
    if (DaPlBase::at(player).powerup() & 0xFF) != 0 {
        return;
    }
    abi_call2!(0x8014_5AC0, player, 1);
    abi_call1!(0x8014_74D0, player);
    let vtable = platform::read_u32(player + DAcPy::OFFSET_VPTR) as usize;
    let slot_pointer = abi_call1!(platform::read_u32(vtable + 0x6C) as usize, player) as usize;
    // observed: the export dereferences the accessor result as a signed `char`.
    let slot = platform::read_u8(slot_pointer) as i8 as i32;
    abi_call5!(
        0x800D_8D30,
        platform::read_u32(0x8042_A008),
        slot as u32,
        0,
        0,
        0
    );
}

/// Binds one named clip into the midway-flag actor's first animation block.
///
/// Looks the clip up with `0x8023A0B0` on the `+0x3EC` archive, installs it into
/// the `+0x430` material block over the `+0x3F0` model with `0x801651F0`, and
/// attaches the pair with the `f32` time argument through `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_806756B0` at `0x806756B0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806756b0_FUN_806756b0.c`
///
/// # Arguments
/// * `this` - midway-flag actor; archive `+0x3EC`, model `+0x3F0`, block `+0x430`.
/// * `time` - frame time handed to `0x80169F80` (`f1` in the export).
/// * `name` - clip-name pointer resolved by `0x8023A0B0`.
/// * `flag` - fourth argument of `0x801651F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the clip and rewrites the `+0x430` binding.
///
/// # Safety
/// The archive, model and block must be live NW4R objects.
///
/// # Confidence
/// high - the four call arguments and the two object fields are literal.
pub unsafe fn chukan_point_bind_clip(this: usize, time: f32, name: usize, flag: u32) {
    let clip = abi_call2!(0x8023_A0B0, this + DaChukanPoint::OFFSET_UNK_3EC, name);
    let mut binding = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + DaChukanPoint::OFFSET_UNK_430,
        this + DaChukanPoint::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        flag
    );
    call_f32_u32x2(0x8016_9F80, time, (this + DaChukanPoint::OFFSET_UNK_3F0) as u32, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
}

/// Binds one named pane into the midway-flag actor's second animation block.
///
/// Resolves the pane with `0x8023A270`, caches it at `+0x498`, installs it into
/// the `+0x49C` block over the `+0x3F0` model with `0x80167800`, and attaches
/// the pair with the constant at `0x807C924C` through `0x80169F80`.
///
/// # Original
/// - Ghidra: `FUN_80675720` at `0x80675720` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675720_FUN_80675720.c`
///
/// # Arguments
/// * `this` - midway-flag actor; archive `+0x3EC`, model `+0x3F0`, block `+0x49C`.
/// * `name` - pane-name pointer; the export never reads it, but every caller
///   passes the same name it gives [`chukan_point_bind_clip`], so it is `// inferred:` to
///   be the dropped argument of `0x8023A270`.
/// * `flag` - fifth argument of `0x80167800`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the pane word at `+0x498` and rewrites the `+0x49C` binding.
///
/// # Safety
/// The archive, model and block must be live NW4R objects.
///
/// # Confidence
/// medium - every field, constant and call is literal; only the dropped `name`
/// argument and the `+0x498` cache role are inferred.
pub unsafe fn chukan_point_bind_pane(this: usize, name: usize, flag: u32) {
    // observed: the export prints `func_0x8023a270(param_1 + 0x3ec)` with one
    // argument although the neighbouring 0x8023A0B0 call takes the name.
    let pane = abi_call2!(0x8023_A270, this + DaChukanPoint::OFFSET_UNK_3EC, name);
    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_498(pane);
    let mut binding = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_7800,
        this + DaChukanPoint::OFFSET_UNK_49C,
        this + DaChukanPoint::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        0,
        flag
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_924C)),
        (this + DaChukanPoint::OFFSET_UNK_3F0) as u32,
        (this + DaChukanPoint::OFFSET_UNK_49C) as u32,
    );
}

/// Enters the midway flag's plain eight-frame swing pose.
///
/// # Original
/// - Ghidra: `FUN_80675790` at `0x80675790` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675790_FUN_80675790.c`
///
/// # Arguments
/// * `this` - midway-flag actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`chukan_point_bind_clip`] and [`chukan_point_bind_pane`] with the unnamed clip `0x807EAE68`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two calls are literal; `4503601774854152.0 - DAT_807C9270` is
/// Ghidra's signed-int-to-float bias for the literal `8.0`.
pub unsafe fn da_chukan_point_initialize_state_wait(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8067_56B0u32), || chukan_point_bind_clip(this, 8.0, crate::platform::rel(0x807E_AE68), 0));
    crate::platform::in_frame(crate::platform::rel(0x8067_5720u32), || chukan_point_bind_pane(this, crate::platform::rel(0x807E_AE68), 0));
}

/// Advances the swing pose and hands the normalised time to both clip blocks.
///
/// Reads the current progress with `0x801680C0`, clamps the actor's `+0x4D8`
/// scale against the limit at `0x807C9278` with `0x8015F470`, then writes the
/// clamped value into `+0x430` (`0x801680E0`) and `+0x49C` (`0x80167B40`), and
/// advances both interface objects (`+0x1C` and `+0x14`).
///
/// # Original
/// - Ghidra: `FUN_80675820` at `0x80675820` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675820_FUN_80675820.c`
///
/// # Arguments
/// * `this` - midway-flag actor; scale `+0x4D8`, blocks `+0x430`/`+0x49C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the progress of both blocks and advances the two interfaces.
///
/// # Safety
/// Both blocks and the `+0x3F0` model must be live.
///
/// # Confidence
/// medium - the call chain is literal; the clamp direction and the `0x807C9278`
/// limit role are `// inferred:` from the two-argument float call.
pub unsafe fn da_chukan_point_execute_state_wait(this: usize) {
    let progress = call_f32_1(0x8016_80C0, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    let mut clamped = crate::platform::GuestLocal::new( [progress]);
    call_f32x2_u32(
        0x8015_F470,
        crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8(),
        platform::read_f32(crate::platform::rel(0x807C_9278)),
        clamped.as_mut_ptr() as u32,
    );
    call_f32_u32(0x8016_80E0, clamped[0], (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    call_f32_u32x2(0x8016_7B40, clamped[0], (this + DaChukanPoint::OFFSET_UNK_49C) as u32, 0);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_3F0, 0x1C);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_49C, 0x14);
}

/// Enters the four-frame swing pose used by the `swing` clip.
///
/// # Original
/// - Ghidra: `FUN_806758B0` at `0x806758B0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806758b0_FUN_806758b0.c`
///
/// # Arguments
/// * `this` - midway-flag actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`chukan_point_bind_clip`] with the `swing` name and time `4.0`, calls
/// [`chukan_point_bind_pane`] with the same name and flag `1`, and resets both blocks to the
/// constant at `0x807C9248`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - both names, both constants and the flag are literal; the time is
/// `4503601774854148.0 - DAT_807C9270` = `4.0`.
pub unsafe fn da_chukan_point_initialize_state_swing(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8067_56B0u32), || chukan_point_bind_clip(this, 4.0, crate::platform::rel(0x807E_AE70), 1));
    crate::platform::in_frame(crate::platform::rel(0x8067_5720u32), || chukan_point_bind_pane(this, crate::platform::rel(0x807E_AE70), 1));
    let reset = platform::read_f32(crate::platform::rel(0x807C_9248));
    call_f32_u32(0x8016_80E0, reset, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    call_f32_u32x2(0x8016_7B40, reset, (this + DaChukanPoint::OFFSET_UNK_49C) as u32, 0);
}

/// Enters the `wait_sea` pose for thirty frames.
///
/// # Original
/// - Ghidra: `FUN_80675A60` at `0x80675A60` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675a60_FUN_80675a60.c`
///
/// # Arguments
/// * `this` - midway-flag actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`chukan_point_bind_clip`] and [`chukan_point_bind_pane`] with `wait_sea` and flag `0`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two calls are literal; the time is
/// `4503601774854174.0 - DAT_807C9270` = `30.0`.
pub unsafe fn da_chukan_point_initialize_state_sea_wait(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8067_56B0u32), || chukan_point_bind_clip(this, 30.0, crate::platform::rel(0x807E_AE78), 0));
    crate::platform::in_frame(crate::platform::rel(0x8067_5720u32), || chukan_point_bind_pane(this, crate::platform::rel(0x807E_AE78), 0));
}

/// Holds the current pose by copying the `+0x4D8` scale into both blocks.
///
/// # Original
/// - Ghidra: `FUN_80675AF0` at `0x80675AF0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675af0_FUN_80675af0.c`
///
/// # Arguments
/// * `this` - midway-flag actor; scale `+0x4D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the scale into `+0x430` and `+0x49C` and advances both interfaces.
///
/// # Safety
/// Both blocks and the `+0x3F0` model must be live.
///
/// # Confidence
/// high - the field reads, the two writes and the two virtual calls are literal.
pub unsafe fn da_chukan_point_execute_state_sea_wait(this: usize) {
    let scale = crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8();
    call_f32_u32(0x8016_80E0, scale, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    call_f32_u32x2(0x8016_7B40, scale, (this + DaChukanPoint::OFFSET_UNK_49C) as u32, 0);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_3F0, 0x1C);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_49C, 0x14);
}

/// Enters the `swing_sea` pose, reusing the plain `swing` name for the second
/// block.
///
/// # Original
/// - Ghidra: `FUN_80675B60` at `0x80675B60` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675b60_FUN_80675b60.c`
///
/// # Arguments
/// * `this` - midway-flag actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`chukan_point_bind_clip`] with `swing_sea` and time `4.0`, then
/// [`chukan_point_bind_pane`] with `swing` and flag `1`, and resets both blocks to
/// `0x807C9248`.
///
/// # Safety
/// The actor's archive, model and animation blocks must be live.
///
/// # Confidence
/// high - the two different names, the time and the flag are literal; the second
/// name really is `swing`, not `swing_sea`, in the export.
pub unsafe fn da_chukan_point_initialize_state_sea_swing(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x8067_56B0u32), || chukan_point_bind_clip(this, 4.0, crate::platform::rel(0x807E_AE84), 1));
    crate::platform::in_frame(crate::platform::rel(0x8067_5720u32), || chukan_point_bind_pane(this, crate::platform::rel(0x807E_AE70), 1));
    let reset = platform::read_f32(crate::platform::rel(0x807C_9248));
    call_f32_u32(0x8016_80E0, reset, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    call_f32_u32x2(0x8016_7B40, reset, (this + DaChukanPoint::OFFSET_UNK_49C) as u32, 0);
}

/// Ends the sea pose once the block has finished and the collision area is free.
///
/// Unregisters the `+0x148` collision area, advances both animation interfaces,
/// and when `0x80169020` reports the first block finished and `0x8008C4B0`
/// reports the area free, raises the `0x80829F18` descriptor on the `+0x394`
/// interface and runs its `+0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_80675C10` at `0x80675C10` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675c10_FUN_80675c10.c`
///
/// # Arguments
/// * `this` - midway-flag actor; collision area `+0x148`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Unregisters the collision area, advances two interfaces and may raise the
/// `0x80829F18` state descriptor.
///
/// # Safety
/// The collision area and the `+0x394` interface must be live.
///
/// # Confidence
/// high - the guard pair and both virtual calls are literal; the state tag is
/// the same one wave 57 recorded in [`chukan_point_select_anim_set`].
pub unsafe fn da_chukan_point_execute_state_sea_swing(this: usize) {
    abi_call1!(0x8008_C380, this + DActor::OFFSET_CC);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_3F0, 0x1C);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_49C, 0x14);
    if abi_call1!(0x8016_9020, this + DaChukanPoint::OFFSET_UNK_430) != 0
        && abi_call2!(0x8008_C4B0, this + DActor::OFFSET_CC, 1) as u16 == 0
    {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_9F18));
        vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}

/// Stores which player took the checkpoint flag (`+0x38D`) and records it.
///
/// # Original
/// - Ghidra: `FUN_80675090` at `0x80675090` (348 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675090_FUN_80675090.c`
///
/// # Arguments
/// * `this` - object with the `+0x4` flag word, the `+0xAC`/`+0xB0` position
///   pair and the `+0x3F0`/`+0x46C` animation blocks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds `+0x38D` to `0xFF`, then either copies `0x8008F070`'s result into it
/// or derives it from `0x800B0FD0` clamped to `0..3`. When `+0x38D <= 3` it
/// reads the player's `+0x14D4` count, converts `count + 1` to a float and
/// calls `0x800B1100` with `+0x38D + 1`. Finally it feeds that float through
/// `0x80166EF0` on `+0x46C` after `0x80169F80(0.0, +0x3F0, +0x46C)`.
///
/// # Safety
/// `this` must be live; the globals `0x8042A1C8`, `0x80429F7C` and
/// `0x80429F30` must be initialised.
///
/// # Confidence
/// high - the `0xFF` seed, the `(value - 1) & 0xFFFF < 4` clamp, the
/// `2^52` integer-to-float conversion and the call shapes were all read from
/// the raw words; the `extsb` before `0x8005F900` is kept.
pub unsafe fn da_chukan_point_set_cyuukan_data(this: usize) {
    crate::game::layouts::DActor::at(this as usize).set_owner_player((0xFF as u8) as i8);

    let scene = platform::read_u32(0x8042_A1C8) as usize;
    let slot = SStageInfoS::at(scene as usize).stage_index() as u32;
    let base = platform::read_u32(0x8042_9F7C) as usize + 8;
    let flag = FBase::at(this).params() & 1;

    if abi_call4!(
        0x8008_F000,
        base,
        flag,
        SStageInfoS::at(scene as usize).stage_id(),
        SStageInfoS::at(scene as usize).area_id()
    ) != 0
    {
        crate::game::layouts::DActor::at(this as usize).set_owner_player((abi_call2!(0x8008_F070, base, flag) as u8) as i8);
    } else {
        // observed: 0x800B0FD0 returns a 16-bit lane id in r3.
        let lane = (call_f32x2_u32x2(
            0x800B_0FD0,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9F30),
            slot,
        ) as u16)
            .wrapping_sub(1);
        if lane < 4 {
            crate::game::layouts::DActor::at(this as usize).set_owner_player((lane as u8) as i8);
        }
    }

    let mut frame = platform::read_f32(crate::platform::rel(0x807C_924C));
    if (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) <= 3 {
        // observed: `extsb r3,r0` sign-extends the lane byte before the lookup.
        let lane = (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as u32;
        let player = abi_call1!(0x8005_F900, lane) as usize;
        let count = DaPlBase::at(player as usize).unk_14d4();
        frame = count.wrapping_add(1) as i32 as f32;
        call_f32x2_u32x3(
            0x800B_1100,
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
            platform::read_u32(0x8042_9F30),
            slot,
            lane.wrapping_add(1) & 0xFFFF,
        );
    }

    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_924C)),
        (this + DaChukanPoint::OFFSET_UNK_3F0) as u32,
        (this + DaChukanPoint::OFFSET_UNK_46C) as u32,
    );
    call_f32_u32x2(0x8016_6EF0, frame, (this + DaChukanPoint::OFFSET_UNK_46C) as u32, 0);
}

/// Ends the midway-flag sea pose once the clip finished and the area is free.
///
/// Unregisters the `+0x148` collision area, advances the `+0x3F0` and `+0x49C`
/// interfaces, and when the `+0x430` clip has passed frame `60.0` restarts it at
/// the `+0x4D8` scale. Finally, when `0x80169020` reports the clip finished and
/// `0x8008C4B0` reports the area free, it raises the `0x80829E98` descriptor on
/// the `+0x394` interface and runs its `+0x1C` slot.
///
/// # Original
/// - Ghidra: `FUN_80675960` at `0x80675960` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675960_FUN_80675960.c`
///
/// # Arguments
/// * `this` - midway-flag actor; collision area `+0x148`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Unregisters the collision area, advances three interfaces, may restart both
/// animation blocks, and may raise the `0x80829E98` descriptor (the empty
/// string, read from the REL).
///
/// # Safety
/// The collision area, the three animation blocks and the `+0x394` interface
/// must be live.
///
/// # Confidence
/// high - the `60.0` window, the four calls and the guard pair are literal and
/// match [`da_chukan_point_execute_state_sea_swing`], which uses the same tail with `0x80829F18`.
pub unsafe fn da_chukan_point_execute_state_swing(this: usize) {
    abi_call1!(0x8008_C380, this + DActor::OFFSET_CC);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_3F0, 0x1C);
    vmethod0(this + DaChukanPoint::OFFSET_UNK_49C, 0x14);

    let frame = call_f32_1(0x8016_8080, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
    if platform::read_f32(crate::platform::rel(0x807C_927C)) < frame {
        abi_call1!(0x8016_80C0, this + DaChukanPoint::OFFSET_UNK_430);
        let scale = crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d8();
        call_f32_u32(0x8016_80E0, scale, (this + DaChukanPoint::OFFSET_UNK_430) as u32);
        call_f32_u32x2(0x8016_7B40, scale, (this + DaChukanPoint::OFFSET_UNK_49C) as u32, 0);
    }

    if abi_call1!(0x8016_9020, this + DaChukanPoint::OFFSET_UNK_430) != 0
        && abi_call2!(0x8008_C4B0, this + DActor::OFFSET_CC, 1) as u16 == 0
    {
        vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_9E98));
        vmethod0(this + DActorState::OFFSET_STATE_MGR, 0x1C);
    }
}


/// Loads the `middle_flag` BRRES and binds its model, tag and panes.
///
/// # Original
/// `FUN_80674C00`, `0x80674C00`, 396 bytes,
/// `work/ghidra/rel-d_basesNP/export/80674c00_FUN_80674c00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_middle_flag_807eae5c` from `s_g3d_middle_flag_brres_807eae44` and
/// writes `+0x3EC`, `+0x3F0`, `+0x430`, `+0x468`, `+0x46C`, `+0x498` and
/// `+0x49C`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - every string, getter and binding call is explicit.
pub unsafe fn chukan_point_load_middle_flag(actor: usize) {
    let chukan_point = DaChukanPoint::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaChukanPoint::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_AE5Cu32),
        crate::platform::rel(0x807E_AE44u32)
    );
    chukan_point.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaChukanPoint::OFFSET_UNK_3EC, crate::platform::rel(0x807E_AE5Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaChukanPoint::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaChukanPoint::OFFSET_UNK_3D0,
        0x227,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaChukanPoint::OFFSET_UNK_3F0);

    let animation = abi_call2!(0x8023_A0B0, actor + DaChukanPoint::OFFSET_UNK_3EC, crate::platform::rel(0x807E_AE68u32));
    let mut pair_model = crate::platform::GuestLocal::new( model);
    let mut pair_animation = crate::platform::GuestLocal::new( animation);
    abi_call5!(
        0x8016_50D0,
        actor + DaChukanPoint::OFFSET_UNK_430,
        (pair_model.as_mut_ptr() as *mut u32) as u32,
        (pair_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaChukanPoint::OFFSET_UNK_3D0,
        0
    );

    let animation2 = abi_call2!(0x8023_A200, actor + DaChukanPoint::OFFSET_UNK_3EC, crate::platform::rel(0x807E_AE5Cu32));
    chukan_point.set_unk_468(animation2);
    let mut tag_model = crate::platform::GuestLocal::new( model);
    let mut tag_animation = crate::platform::GuestLocal::new( animation2);
    abi_call6!(
        0x8016_6830,
        actor + DaChukanPoint::OFFSET_UNK_46C,
        (tag_model.as_mut_ptr() as *mut u32) as u32,
        (tag_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaChukanPoint::OFFSET_UNK_3D0,
        0,
        1
    );
    let mut clip = crate::platform::GuestLocal::new( [chukan_point.unk_468()]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaChukanPoint::OFFSET_UNK_46C,
        actor + DaChukanPoint::OFFSET_UNK_3F0,
        clip.as_mut_ptr() as u32,
        0,
        1
    );

    let pane = abi_call2!(0x8023_A270, actor + DaChukanPoint::OFFSET_UNK_3EC, crate::platform::rel(0x807E_AE68u32));
    chukan_point.set_unk_498(pane);
    let mut pane_model = crate::platform::GuestLocal::new( model);
    let mut pane_value = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        0x8016_7420,
        actor + DaChukanPoint::OFFSET_UNK_49C,
        (pane_model.as_mut_ptr() as *mut u32) as u32,
        (pane_value.as_mut_ptr() as *mut u32) as u32,
        actor + DaChukanPoint::OFFSET_UNK_3D0,
        0,
        1
    );
    let mut pane_clip = crate::platform::GuestLocal::new( [chukan_point.unk_498()]);
    abi_call5!(
        0x8016_7800,
        actor + DaChukanPoint::OFFSET_UNK_49C,
        actor + DaChukanPoint::OFFSET_UNK_3F0,
        pane_clip.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call1!(0x8006_90E0, actor + DaChukanPoint::OFFSET_UNK_3D0);
}

/// Allocates `0x4E0` bytes and constructs a Two-interface stage actor.
///
/// Installs vtable `0x807EAE90` at `+0x60`, initialises the helpers at
/// `+0x3D0` and `+0x3F0`, the clip block at `+0x430` (`0x807E3E98`) and the
/// two callback interfaces at `+0x46C` (`0x80329548`) and `+0x49C`
/// (`0x80329578`).
///
/// # Original
/// - Ghidra: `FUN_806749c0` at `0x806749c0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806749c0_FUN_806749c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x4E0` bytes and initialises five sub-objects.
///
/// # Safety
/// The allocator, base constructor and NW4R constructors must be ready.
///
/// # Confidence
/// high - the allocation size, vtables and offsets are literal.
pub unsafe fn da_chukan_point_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4E0) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DaChukanPoint::OFFSET_VPTR, crate::platform::rel(0x807E_AE90));
        abi_call1!(0x8006_9020, object + DaChukanPoint::OFFSET_UNK_3D0);
        DaChukanPoint::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaChukanPoint::OFFSET_UNK_3F0);
        abi_call1!(0x8016_8D10, object + DaChukanPoint::OFFSET_UNK_430);
        DaChukanPoint::at(object as usize).set_unk_430(crate::platform::rel(0x807E_3E98));
        DaChukanPoint::at(object as usize).set_unk_468(0);
        DaChukanPoint::at(object as usize).set_unk_46c(0x8032_95D8);
        DaChukanPoint::at(object as usize).set_unk_470(0);
        DaChukanPoint::at(object as usize).set_unk_474(0);
        abi_call1!(0x8016_A5E0, object + DaChukanPoint::OFFSET_UNK_478);
        DaChukanPoint::at(object as usize).set_unk_46c(0x8032_9548);
        DaChukanPoint::at(object as usize).set_unk_494(0);
        DaChukanPoint::at(object as usize).set_unk_498(0);
        DaChukanPoint::at(object as usize).set_unk_49c(0x8032_95D8);
        DaChukanPoint::at(object as usize).set_unk_4a0(0);
        DaChukanPoint::at(object as usize).set_unk_4a4(0);
        abi_call1!(0x8016_A5E0, object + DaChukanPoint::OFFSET_UNK_4A8);
        DaChukanPoint::at(object as usize).set_unk_49c(0x8032_9578);
        DaChukanPoint::at(object as usize).set_unk_4c4(0);
    }
    object
}

/// Advances the actor's `+0x3F0` model interface and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80674e00` at `0x80674e00` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674e00_FUN_80674e00.c`
///
/// # Arguments
/// * `this` - live actor from [`da_chukan_point_c_class_init`].
///
/// # Returns
/// Always `1`, matching the C.
///
/// # Side effects
/// Calls the interface virtual at `*(this + 0x3F0) + 0x14`.
///
/// # Safety
/// `this + 0x3F0` must hold a live vtable pointer.
///
/// # Confidence
/// high - the single virtual call and the constant return are literal.
pub unsafe fn chukan_point_advance_model_iface(this: usize) -> u32 {
    vmethod0(this + DaChukanPoint::OFFSET_UNK_3F0, 0x14);
    1
}

/// Rebuilds the actor's NW4R transform from its position and rotation fields.
///
/// Copies the position (`+0xAC..+0xB4`) and the three rotation shorts
/// (`+0x100`, `+0x102`, `+0x104`), runs `0x80064AF0`, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, installs the three rotation components with
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, attaches the matrix and the two
/// scale/translation blocks, then rebinds the animation frame.
///
/// # Original
/// - Ghidra: `FUN_80674e50` at `0x80674e50` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674e50_FUN_80674e50.c`
///
/// # Arguments
/// * `this` - live actor from [`da_chukan_point_c_class_init`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix/rotation blocks at `+0x7C`, `+0xDC` and the model at
/// `+0x3F0`; finally calls [`chukan_point_sample_frame4`].
///
/// # Safety
/// The actor and its model interface must be live.
///
/// # Confidence
/// medium - the sequence is literal; the float prototype of `0x801C0BD0` is
/// taken from its other call sites in this file.
pub unsafe fn chukan_point_rebuild_transform(this: usize) {
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let rotation = crate::platform::GuestLocal::at_frame(0x14, [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as usize,
        rotation.as_ptr() as usize,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let yaw = crate::platform::GuestLocal::at_frame(0x10, [rotation[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, yaw.as_ptr() as usize);
    let pitch = crate::platform::GuestLocal::at_frame(0xC, [rotation[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, pitch.as_ptr() as usize);
    let roll = crate::platform::GuestLocal::at_frame(8, [rotation[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, roll.as_ptr() as usize);
    abi_call2!(0x8016_A170, this + DaChukanPoint::OFFSET_UNK_3F0, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaChukanPoint::OFFSET_UNK_3F0, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaChukanPoint::OFFSET_UNK_3F0, 0);
    crate::platform::in_frame(crate::platform::rel(0x8067_4F40u32), || chukan_point_sample_frame4(this));
}

/// Samples animation frame `4` and copies it into the `+0x4C8` clip state.
///
/// # Original
/// - Ghidra: `FUN_80674f40` at `0x80674f40` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674f40_FUN_80674f40.c`
///
/// # Arguments
/// * `this` - live actor whose `+0x3F0` model interface is initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 52-byte stack sample into `+0x4C8`.
///
/// # Safety
/// `this + 0x3F0` and `this + 0x4C8` must be valid.
///
/// # Confidence
/// high - both call arguments and the frame index are literal.
pub unsafe fn chukan_point_sample_frame4(this: usize) {
    let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 13]); // 52-byte animation sample
    abi_call3!(
        0x8016_8180,
        this + DaChukanPoint::OFFSET_UNK_3F0,
        4,
        sample.as_mut_ptr() as usize
    );
    abi_call2!(0x8016_F130, sample.as_ptr() as usize, this + DaChukanPoint::OFFSET_UNK_4C8);
}

/// Recomputes the `+0x4D8` scale from the current player speed.
///
/// # Original
/// - Ghidra: `FUN_80674f90` at `0x80674f90` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674f90_FUN_80674f90.c`
///
/// # Arguments
/// * `this` - live actor with the scale field at `+0x4D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4D8`, clamped to the constant at `0x807C9260`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the three constants and the clamp are literal.
pub unsafe fn chukan_point_scale_from_speed(this: usize) {
    let speed = crate::platform::in_frame(crate::platform::rel(0x8067_4FF0u32), || chukan_point_player_forward_speed());
    let mut scale = platform::read_f32(crate::platform::rel(0x807C_9248))
        + platform::read_f32(crate::platform::rel(0x807C_925C)) * speed;
    let cap = platform::read_f32(crate::platform::rel(0x807C_9260));
    if cap < scale {
        scale = cap;
    }
    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_4d8(scale);
}

/// Returns the absolute forward speed of player `0x79`, or a fallback constant.
///
/// # Original
/// - Ghidra: `FUN_80674ff0` at `0x80674ff0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80674ff0_FUN_80674ff0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `ABS(player + 0x394)` when `0x80162D50(0x79, 0)` finds the player, otherwise
/// the constant at `0x807C924C`. The C prints a `double` return but the body
/// returns a single-precision value.
///
/// # Side effects
/// Calls `0x80162D50`.
///
/// # Safety
/// The player manager must be live.
///
/// # Confidence
/// medium - the load is literal; the `f32` return width is inferred from the
/// `(double)fVar1` conversion in the export.
pub unsafe fn chukan_point_player_forward_speed() -> f32 {
    let player = abi_call2!(0x8016_2D50, 0x79, 0) as usize;
    if player != 0 {
        FBaseStageFieldsS::at(player).unk_394().abs()
    } else {
        platform::read_f32(crate::platform::rel(0x807C_924C))
    }
}

/// Releases a `0x420`-byte actor and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_806760A0` at `0x806760A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806760a0_FUN_806760a0.c`
///
/// # Arguments
/// * `object` - object to release; zero is accepted.
/// * `count` - when positive the storage is freed with `0x802B9280`.
///
/// # Returns
/// The same `object`, so callers can chain the release.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// `object` must be a live object or zero.
///
/// # Confidence
/// high - the null test, the comma operator and the count test are literal.
pub unsafe fn chukan_point_release_actor(object: usize, count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Runs the `+0x4D4` countdown and, on reaching zero, emits the `0x800E20A0`
/// effect.
///
/// # Original
/// - Ghidra: `FUN_80675040` at `0x80675040` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80675040_FUN_80675040.c`
///
/// # Arguments
/// * `this` - the `Wm_`/effect object; signed counter `+0x4D4` and byte `+0x38D`.
///
/// # Returns
/// Nothing. The zero arm tail-branches (`b 0x800E20A0`), so the callee's
/// result, whatever it is, is this function's result.
///
/// # Side effects
/// Decrements `+0x4D4` while it is positive. When it reaches zero it calls
/// `0x800E20A0(*(0x8042A050), this, 5, 16.0f, 32.0f, (s8)*(u8*)(this + 0x38D))`.
///
/// # Safety
/// `this` must be live with readable `+0x4D4`/`+0x38D`; the audio manager word
/// at `0x8042A050` must be initialised.
///
/// # Confidence
/// high - the whole body is 68 bytes read from the raw words; Ghidra stops at
/// `halt_baddata` after the two `bclr` returns, but the fall-through arm
/// (`lbz r6,0x38d(r4)`, `lfs 16.0` at `0x807C_9264`, `lfs 32.0` at
/// `0x807C_9268`, `extsb r6,r6`, `li r5,5`, `lwz r3,-0x5fb0(0x8043)` =
/// `*(0x8042A050)`, `b 0x800E20A0`) is inside the declared size. The float
/// arguments are `lfs` loads, so the two-float/four-integer helper is used
/// rather than the `f64` form of [`da_castle_boss_key_initialize_state_demo_catch`].
pub unsafe fn chukan_point_countdown_emit_effect(this: usize) {
    if (crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d4() as i32) <= 0 {
        return;
    }
    let count = (crate::game::layouts::DaChukanPoint::at(this as usize).unk_4d4() as i32) - 1;
    crate::game::layouts::DaChukanPoint::at(this as usize).set_unk_4d4((count) as u32);
    if count != 0 {
        return;
    }
    call_f32x2_u32x4(
        0x800E_20A0,
        platform::read_f32(crate::platform::rel(0x807C_9264)), // 16.0
        platform::read_f32(crate::platform::rel(0x807C_9268)), // 32.0
        platform::read_u32(0x8042_A050),
        this as u32,
        5,
        (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806761c0` at `0x806761C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806761c0_FUN_806761c0.c`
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
/// - Ghidra: `FUN_806761c0` at `0x806761C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806761c0_FUN_806761c0.c`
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
pub unsafe fn call_interface_slot_18_806761c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806761f0` at `0x806761F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806761f0_FUN_806761f0.c`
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
/// - Ghidra: `FUN_806761f0` at `0x806761F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806761f0_FUN_806761f0.c`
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
pub unsafe fn call_interface_slot_24_806761f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
