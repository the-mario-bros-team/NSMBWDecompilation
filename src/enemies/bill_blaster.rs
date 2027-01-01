//! `daEnKanon_c`: 21 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;

/// Module data at `0x80B2_F2F4`.
const F32_80B2F2F4: usize = 0x80B2_F2F4;
/// Module data at `0x80B7_4988`.
const TOKEN_80B74988: u32 = 0x80B7_4988;
/// Module data at `0x80B2_F354`.
const F32_80B2F354: usize = 0x80B2_F354;
/// Module data at `0x80B2_F380`.
const F32_80B2F380: usize = 0x80B2_F380;
/// Module data at `0x80B2_F384`.
const F32_80B2F384: usize = 0x80B2_F384;
/// Module data at `0x80B7_4688`.
const CLIP_80B74688: u32 = 0x80B7_4688;
/// Module data at `0x80B7_46C8`.
const CLIP_80B746C8: u32 = 0x80B7_46C8;
/// Module data at `0x80B7_4648`.
const CLIP_80B74648: u32 = 0x80B7_4648;
/// Module data at `0x80B7_4788`.
const CLIP_80B74788: u32 = 0x80B7_4788;
/// Module data at `0x80B2_F2E0`.
const F32_80B2F2E0: usize = 0x80B2_F2E0;
use super::common_ag::*;
use crate::game::layouts::{AgOwnerChainNode, DActor, DBaseActor, DaEnKanon, FBase};

/// daEnKanon_c Walk state record (states.txt).
const STATE_WALK: usize = 0x80B7_4648;
/// daEnKanon_c Turn state record (states.txt).
const STATE_TURN: usize = 0x80B7_4688;
/// daEnKanon_c FumiStop state record (states.txt).
const STATE_FUMI_STOP: usize = 0x80B7_46C8;
/// daEnKanon_c Wait state record (states.txt).
const STATE_WAIT: usize = 0x80B7_4748;
/// daEnKanon_c GetUp state record (states.txt).
const STATE_GET_UP: usize = 0x80B7_4788;
/// Module data at `0x80B5_28F0`.
const PTR_80B528F0: usize = 0x80B5_28F0;
/// Module data at `0x80B2_F340`.
const DATA_80B2F340: usize = 0x80B2_F340;
/// Module data at `0x80B2_F2E0`.
const DATA_80B2F2E0: usize = 0x80B2_F2E0;
/// Module data at `0x80B2_F2F4`.
const DATA_80B2F2F4: usize = 0x80B2_F2F4;
/// Module data at `0x80B2_F354`.
const DATA_80B2F354: usize = 0x80B2_F354;
/// Module data at `0x80B2_F2FC`.
const DATA_80B2F2FC: usize = 0x80B2_F2FC;


/// `daEnKanon_c` FumiStop entry: select the side speed and clear the timer.
///
/// The body calls `0x80A9FD50(actor, 0)`, writes the side speed
/// (`0.5`/`-0.5` from `0x80B2F240`) to `+0xE8`, and clears `+0x838`.
///
/// # Original
/// - Ghidra: `FUN_80aa04c0` at `0x80AA04C0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa04c0_FUN_80aa04c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Calls the clip helper and writes two fields.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - the side table index and both stores are explicit.
pub unsafe fn da_en_kanon_initialize_state_walk(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 0);
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(crate::game::layouts::AgTbl80b2f240::at(crate::platform::rel(0x80B2_F240)).item_0((side) as usize)));
    kanon.set_unk_838(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
}

/// `daEnKanon_c` Walk step: landing-frame effect and Walk/Turn transitions.
///
/// The body runs the base updates and `0x80A9FF20`, clears the airborne flag
/// `+0x86E` and restores the pre-jump X when it was set, then asks
/// `0x80097B30` about the ground halves at `0x80B2F234`/`0x80B2F238`; a
/// positive answer switches to `Walk` (`0x80B74648`). It finishes with the
/// `+0x54C` holder tick and [`kanon_emit_landing_smoke_on_frame_80aa00a0`].
///
/// # Original
/// - Ghidra: `FUN_80aa0700` at `0x80AA0700` (204 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0700_FUN_80aa0700.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x86E`/`+0xAC`, may switch state, ticks `+0x54C`, and may spawn a
/// landing effect.
///
/// # Safety
/// The holders, the ground tables and the class vtable must be valid.
///
/// # Confidence
/// high - the flag restore, the ground query and the state switch are explicit.
pub unsafe fn da_en_kanon_execute_state_turn(actor: usize) {
    let act = DActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    // observed: the export prints this base update with no argument; the actor
    // is still in r3, as in the neighbouring handlers.
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    let flags = call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if flags & 1 == 0 {
        if kanon.landed_latch() != 0 {
            kanon.set_landed_latch(0);
            crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
            call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
        }
    } else {
        kanon.set_landed_latch(1);
    }

    if call3(
        FN_80097B30,
        actor as u32,
        crate::platform::rel(0x80B2_F234),
        crate::platform::rel(0x80B2_F238),
    ) != 0
    {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_WALK as u32),
        );
    }

    let holder_vtable = platform::read_u32(kanon.holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        kanon.holder_addr(),
    );
    platform::in_frame(crate::platform::rel(0x80AA_00A0u32), || kanon_emit_landing_smoke_on_frame_80aa00a0(actor));
}

/// `daEnKanon_c` impact entry: zero the motion and start clip `3`.
///
/// The body writes `+0xE8 = +0xEC = 0.0`, sets `+0x879 = 1`, clears
/// `+0x874`, calls `0x80A9FD50(actor, 3)` and clears `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa07d0` at `0x80AA07D0` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa07d0_FUN_80aa07d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes four fields and calls the clip helper.
///
/// # Safety
/// The clip holder must be valid.
///
/// # Confidence
/// high - all five stores and the clip index are explicit.
pub unsafe fn da_en_kanon_initialize_state_fumi_stop(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    kanon.set_unk_879(1);
    kanon.set_unk_874(0);
    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 3);
    kanon.set_reaction_angle(0);
}

/// `daEnKanon_c` Damage step: return to the saved state when the clip ends.
///
/// The body zeroes `+0xE8`, ticks the `+0x54C` holder, runs the two base
/// updates and `0x80A9FF20`, and switches to the saved state word `+0x844`
/// once `0x80169020` reports the `+0x70C` clip finished. It always clears
/// `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa0840` at `0x80AA0840` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0840_FUN_80aa0840.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xE8`/`+0x85C` and may switch to `+0x844`.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the saved-state load and the finished query are explicit.
pub unsafe fn da_en_kanon_execute_state_fumi_stop(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));

    let holder_vtable = platform::read_u32(kanon.holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        kanon.holder_addr(),
    );
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if call1(FANM_IS_STOP, kanon.anim_driver_addr()) != 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            kanon.cached_state(),
        );
    }

    kanon.set_reaction_angle(0);
}

/// `daEnKanon_c` hit/knockback entry: choose the `+0x877` speed row.
///
/// The body zeroes `+0xE8/+0xEC/+0xF0`; when `+0x876` is set it writes the
/// side speed from `0x80B2F370` (`+2.0`/`-2.0`) to `+0xE8`. It then calls
/// `0x80A9FD50(actor, 1)`, runs `0x8008C380` on `+0x148`, and clears `+0x85C`.
///
/// # Original
/// - Ghidra: `FUN_80aa08d0` at `0x80AA08D0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa08d0_FUN_80aa08d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes four fields and calls the clip/effect helpers.
///
/// # Safety
/// The clip holder and the `+0x148` effect object must be valid.
///
/// # Confidence
/// high - the side table and all three zeroing stores are explicit.
pub unsafe fn da_en_kanon_initialize_state_damage(actor: usize) {
    let act = DActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));

    if kanon.unk_876() != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
        let row = kanon.speed_row() as usize;
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F370) + row * 4)));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    }

    call2(crate::platform::rel(0x80A9_FD50), actor as u32, 1);
    call1(D_CC_RELEASE, act.cc().addr);
    kanon.set_reaction_angle(0);
}

/// `daEnKanon_c` Wait step: brake, wait for the clip, switch to Wait.
///
/// The body runs the base updates and `0x80A9FF20`; with `+0x876` set it
/// brakes `+0xE8` through `0x8015F470(0.0, 0.0625, &+0xE8)` and snaps it to
/// zero below `0.1`. It then tests the `+0x70C` clip against `7.0` (calls
/// `0x80AA0300`) and `13.0` (calls [`kanon_spawn_landsmoke_at_actor_80aa01d0`]), and finally switches to
/// `Wait` (`0x80B74748`) when the clip finishes.
///
/// # Original
/// - Ghidra: `FUN_80aa0970` at `0x80AA0970` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0970_FUN_80aa0970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Brakes `+0xE8`, may spawn a landing effect, may switch state, and clears
/// `+0x85C`.
///
/// # Safety
/// The holders and the class vtable must be valid.
///
/// # Confidence
/// high - both frame thresholds and every branch are explicit.
pub unsafe fn da_en_kanon_execute_state_damage(actor: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if kanon.unk_876() != 0 {
        call3_f64_f64(S_LIB_CHASE, 0.0, 0.0625, body.speed().addr);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() < read_f32(crate::platform::rel(0x80B2_F368)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
        }
    }

    if call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr()) == read_f32(crate::platform::rel(0x80B2_F37C)) {
        call1(crate::platform::rel(0x80AA_0300), actor as u32);
    }

    if call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr()) == read_f32(crate::platform::rel(0x80B2_F2E4)) {
        platform::in_frame(crate::platform::rel(0x80AA_01D0u32), || kanon_spawn_landsmoke_at_actor_80aa01d0(actor));
    }

    if call1(FANM_IS_STOP, kanon.anim_driver_addr()) != 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_WAIT as u32),
        );
    }

    let holder_vtable = platform::read_u32(kanon.holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        kanon.holder_addr(),
    );
    kanon.set_reaction_angle(0);
}

/// `daEnKanon_c` GetUp step: brake, countdown and GetUp switch.
///
/// The body runs the base updates and `0x80A9FF20`, brakes `+0xE8` when
/// `+0x876` is set, then either switches to `GetUp` (`0x80B74788`) when the
/// timer `+0x86A` is zero or decrements it.
///
/// # Original
/// - Ghidra: `FUN_80aa0ac0` at `0x80AA0AC0` (208 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0ac0_FUN_80aa0ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Brakes `+0xE8`, decrements `+0x86A` or switches state, ticks `+0x54C`.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the timer branch and the brake are explicit.
pub unsafe fn da_en_kanon_execute_state_wait(actor: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(crate::platform::rel(0x80A9_FF20), actor as u32);

    if kanon.unk_876() != 0 {
        call3_f64_f64(S_LIB_CHASE, 0.0, 0.0625, body.speed().addr);
        if crate::game::layouts::DBaseActor::at(actor as usize).speed().x().abs() < read_f32(crate::platform::rel(0x80B2_F368)) {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(0.0);
        }
    }

    if kanon.wait_timer() == 0 {
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_GET_UP as u32),
        );
    } else {
        let remaining = kanon.wait_timer().wrapping_sub(1);
        kanon.set_wait_timer(remaining);
    }

    let holder_vtable = platform::read_u32(kanon.holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + 0x1C) as usize,
        kanon.holder_addr(),
    );
}

/// `daEnKanon_c` death entry: release the effect and possibly retire.
///
/// The body clears `+0x848`/`+0x868`, releases `+0x148` when `+0x872 == 1`
/// (otherwise it sets bit `2` of `+0x17C`), and calls `0x80162510` with the
/// actor when [`forward_to_f_base_get_connect_child_80aa0340`] answers non-zero.
///
/// # Original
/// - Ghidra: `FUN_80aa0bb0` at `0x80AA0BB0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0bb0_FUN_80aa0bb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes three fields, may release an effect, and may retire the actor.
///
/// # Safety
/// The effect object and the retire helper must accept the actor.
///
/// # Confidence
/// medium - the export prints `0x80162510()` without an argument; the actor is
/// inferred from the surrounding death path.
pub unsafe fn da_en_kanon_finalize_state_get_up(actor: usize) {
    let act = DActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    kanon.set_target_locked(0);
    kanon.set_contact_latch(0);

    if kanon.variant() == 1 {
        call1(D_CC_ENTRY, act.cc().addr);
    } else {
        let flags = crate::game::layouts::DActor::at(actor as usize).cc().unk_34() | 4;
        crate::game::layouts::DActor::at(actor as usize).cc().set_unk_34(flags);
    }

    // observed 0x80AA0BFC/0x80AA0C04: `0x80162510` receives the value
    // `0x80AA0340` returned in r3 (a linked child via 0x801625B0), with no reload.
    let target = platform::in_frame(crate::platform::rel(0x80AA_0340u32), || forward_to_f_base_get_connect_child_80aa0340(actor));
    if target != 0 {
        call1(F_BASE_DELETE_REQUEST, target);
    }
}

/// `daEnKanon_c` damage entry: seed the six motion words from `+0x87A`.
///
/// The body releases the `+0x148` effect, picks `+1.0`/`-1.0` from
/// `0x80B2F388` using the byte at `+0x87A` for `+0xE8`, then writes
/// `+0xEC = 3.0`, `+0xF0 = +0xF4 = +0xFC = 0.0`, `+0xF8 = -4.0` and
/// `+0x114 = -0.1875`.
///
/// # Original
/// - Ghidra: `FUN_80aa0f90` at `0x80AA0F90` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0f90_FUN_80aa0f90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Releases one effect and writes seven `f32` fields.
///
/// # Safety
/// The `+0x148` effect object must be valid.
///
/// # Confidence
/// high - the two-entry table and all six constant stores are explicit.
pub unsafe fn da_en_kanon_initialize_state_spin_die(actor: usize) {
    let act = DActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    call1(D_CC_RELEASE, act.cc().addr);

    // observed: the two words are copied to `r1+8` and `lfsx` reads
    // `r1 + 8 + (+0x87A) * 4` with no bounds check.
    let direction = crate::platform::GuestLocal::at_frame(8, [
        platform::read_u32(crate::platform::rel(0x80B2_F388)), // +1.0
        platform::read_u32(crate::platform::rel(0x80B2_F38C)), // -1.0
    ]);
    let index = kanon.direction_index() as u32;
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(
        platform::read_f32((direction.as_ptr() as u32).wrapping_add(index << 2) as usize),
    );
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F390))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F8))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F4))));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F2F0))));
}

// --- 127b.12 `0x80AA0C20` learner approach/attack step ----------------------

/// Arms the approach latch and selects one of the four `+0x844` clips.
///
/// The body runs the three base steps and resolves a target with
/// `0x80AA0340`. A resolved target gives the vertical delta and a
/// `+0x394`-sub-object name probe; a positive probe (with `+0x854 == 0`) arms
/// the `+0x848`/`+0x17C` latch and, when `+0x872 == 0`, registers the
/// `+0x148` collision slot. The latch is also armed when the delta reaches
/// `16.0` or when the animation length is exactly `55.0` with no probe.
/// Otherwise `+0x870` turns on once, broadcasts SE `0x1D6`/`0x1D3` and starts
/// clip `2`. An animation length of `112.0` clears the target's `+0x124` and
/// `+0x848`. Finally the clip ladder tests the `+0x844` object against
/// `0x80B74688`, `0x80B746C8` and `0x80B74788` and picks `0x80B74648`,
/// `0x80B74688` or the object itself depending on the facing side. The
/// `+0x54C` holder's `+0x1C` slot runs last when the latch is still off.
///
/// # Original
/// - Ghidra: `FUN_80aa0c20` at `0x80AA0C20` (872 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0c20_FUN_80aa0c20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x70C` the animation holder, `+0x844` the clip
///   object, `+0x848`/`+0x854`/`+0x870`/`+0x872` the latch words.
///
/// # Side effects
/// May register the `+0x148` collision slot, write `+0x848`, `+0x854`,
/// `+0x870`, `+0x17C`, the target's `+0x124`, emit one SE and switch the clip.
///
/// # Safety
/// The target record, both sub-objects and the `+0x844` object must be live.
///
/// # Confidence
/// medium - the complete flow and every token address are literal, but the
/// four `0x80B746xx` objects are BSS slots filled by the constructor, so their
/// clip names are external to this body.
pub unsafe fn da_en_kanon_execute_state_get_up(this: usize) {
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let kanon = DaEnKanon::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    platform::in_frame(crate::platform::rel(0x80A9_FF20u32), || kanon_update_foot_head_wall_flags_80a9ff20(this));
    let target = platform::in_frame(crate::platform::rel(0x80AA_0340u32), || forward_to_f_base_get_connect_child_80aa0340(this)) as usize;
    let target_body = DBaseActor::at(target as usize);

    let mut delta = read_f32(crate::platform::rel(F32_80B2F2F4));
    let mut probed = false;
    if target != 0 {
        delta = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - target_body.pos().y();
        let record = w141_vcall0((target + STATE_MGR) as u32, 0x28) as usize;
        probed = w141_vcall1(record as u32, 0x14, crate::platform::rel(TOKEN_80B74988)) != 0;
        if probed && kanon.probe_latched() == 0 {
            if kanon.variant() == 0 {
                call1(D_CC_ENTRY, act.cc().addr);
                kanon.set_target_locked(1);
                crate::game::layouts::DActor::at(this as usize).cc().set_unk_34(crate::game::layouts::DActor::at(this as usize).cc().unk_34() & 0xFFFF_FFFB);
            }
            kanon.set_probe_latched(1);
        }
    }

    let mut armed = !(delta < read_f32(crate::platform::rel(F32_80B2F354)));
    if !armed && !probed {
        armed = call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr())
            == read_f32(crate::platform::rel(F32_80B2F380));
    }

    if !armed && kanon.alert_played() == 0 {
        // 0x80AA0D50: the variant is loaded before the store and the conversion.
        let id = if kanon.variant() == 1 {
            0x1D6
        } else {
            0x1D3
        };
        kanon.set_alert_played(1);
        let sound = platform::read_u32(DAT_80429D5C);
        let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
        call2(
            D_AUDIO_CVT_SND_OBJCT_POS,
            position.as_mut_ptr() as u32,
            body.pos().addr,
        );
        call4(
            SND_OBJCT_CMN_EMY_START_SOUND,
            sound,
            id,
            position.as_mut_ptr() as u32,
            0,
        );
        platform::in_frame(crate::platform::rel(0x80A9_FD50u32), || kanon_bind_clip_by_index_80a9fd50(this, 2));
    }

    if call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr())
        >= read_f32(crate::platform::rel(F32_80B2F384))
        && target != 0
    {
        target_body.set_draw_enabled(false);
        kanon.set_target_locked(0);
    }

    if kanon.alert_played() != 0
        && call1(FANM_IS_STOP, kanon.anim_driver_addr()) != 0
    {
        if w141_vcall1(kanon.cached_state(), 0x10, crate::platform::rel(CLIP_80B74688)) != 0 {
            let _ = w144_actor_vcall1(this as u32, 0xD4, kanon.cached_state());
        } else if w141_vcall1(kanon.cached_state(), 0x10, crate::platform::rel(CLIP_80B746C8)) != 0 {
            let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr);
            let chosen = if side == crate::game::layouts::DActor::at(this as usize).facing() as u32 {
                crate::platform::rel(CLIP_80B74648)
            } else {
                crate::platform::rel(CLIP_80B74688)
            };
            let _ = w144_actor_vcall1(this as u32, 0xD4, chosen);
        } else {
            let side = call2(D_EN_GET_PL_L_RFLAG, this as u32, body.pos().addr);
            if side == crate::game::layouts::DActor::at(this as usize).facing() as u32 {
                if w141_vcall1(kanon.cached_state(), 0x10, crate::platform::rel(CLIP_80B74788)) != 0 {
                    let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(CLIP_80B74648));
                } else {
                    let _ = w144_actor_vcall1(this as u32, 0xD4, kanon.cached_state());
                }
            } else {
                let _ = w144_actor_vcall1(this as u32, 0xD4, crate::platform::rel(CLIP_80B74688));
            }
        }
    }

    if !armed && kanon.alert_played() != 0 {
        let holder = kanon.holder_addr() as usize;
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x1C) as usize, holder as u32);
    }
}

// --- 131b.9 `0x80AA0530` `daEnKanon_c` dash/overlap state step --------------

/// Per-frame dash/overlap step of the `daEnKanon_c` actor.
///
/// The two shared integrators run first, then the [`kanon_update_foot_head_wall_flags_80a9ff20`] flag byte:
/// bit 0 starts the dash (`+0x86E = 1`, `+0x850 = 0`, `+0x86C = 0`, speed from
/// the `0x80B2F240` per-side table and the `+0x440` source saved to `+0x838`
/// behind `+0x86C`); the dash-end arm either resets the x position to `+0xB8`
/// and exits to `0x80B74688` or restores the saved speed; and bit 2 combined
/// with `|dx| >= 0.1` exits to `0x80B74688` as well. `+0x54C`'s `+0x1C` slot
/// and [`kanon_emit_landing_smoke_on_frame_80aa00a0`] close the frame.
///
/// # Original
/// - Ghidra: `FUN_80aa0530` at `0x80AA0530` (388 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0530_FUN_80aa0530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Kanon actor; `+0xAC`/`+0x238` the dx terms, `+0xE8` dash
///   speed, `+0x838` saved speed, `+0x440` speed source, `+0x348` side byte,
///   `+0x86C`/`+0x86E` the two latches, `+0x1EC` physics block.
///
/// # Side effects
/// Rewrites `+0xE8`, `+0x838`, `+0x86C`, `+0x86E`, `+0x850` and possibly
/// `+0xAC`; may dispatch state `0x80B74688`.
///
/// # Safety
/// The `+0x54C` holder and its vtable must be valid.
///
/// # Confidence
/// high - the flag bits, the `0x80B2F240` table, the strict `>= 0.1` magnitude
/// test (the `cror` rewrite includes equality) and both exit sites are literal;
/// the `+0xE8` write precedes the `+0x440` test exactly as in the stream.
pub unsafe fn da_en_kanon_execute_state_walk(this: usize) {
    let act = DActor::at(this);
    let kanon = DaEnKanon::at(this);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, this as u32);
    call1(D_EN_POS_MOVE, this as u32);
    // observed: read after the helpers, consumed only by the step-6 wall test.
    let dx = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - crate::game::layouts::DActor::at(this as usize).bc().unk_4c();
    let flags = platform::in_frame(crate::platform::rel(0x80A9_FF20u32), || kanon_update_foot_head_wall_flags_80a9ff20(this));

    if (flags & 1) != 0 {
        let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
        let speed = crate::game::layouts::AgTbl80b2f240::at(crate::platform::rel(0x80B2_F240)).item_0_f32((side) as usize);
        kanon.set_landed_latch(1);
        kanon.set_unk_850(0);
        kanon.set_unk_86c(0);
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
        if crate::game::layouts::DEn::at(this as usize).move_offset().x() != read_f32(crate::platform::rel(0x80B2_F2F4)) {
            kanon.set_unk_86c(1);
            kanon.set_unk_838(crate::game::layouts::DEn::at(this as usize).move_offset().x());
        }
    } else if kanon.landed_latch() != 0 {
        kanon.set_landed_latch(0);
        if kanon.unk_86c() == 0 {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).prev_pos().x().to_bits()));
            call1(D_BC_CHECK_FOOT_ENM, act.bc().addr);
            if kanon.unk_850() == 0 {
                call2(
                    vmethod(this, VPTR, 0xD4),
                    this as u32,
                    crate::platform::rel(STATE_TURN as u32),
                );
            }
        } else {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(kanon.unk_838());
        }
        kanon.set_unk_86c(0);
    }

    if (flags & 4) != 0 && read_f32(crate::platform::rel(0x80B2_F368)) <= dx.abs() {
        call2(
            vmethod(this, VPTR, 0xD4),
            this as u32,
            crate::platform::rel(STATE_TURN as u32),
        );
    }

    let vtable = platform::read_u32(kanon.holder_addr() as usize) as usize;
    call1(platform::read_u32(vtable + 0x1C) as usize, kanon.holder_addr());
    platform::in_frame(crate::platform::rel(0x80AA_00A0u32), || kanon_emit_landing_smoke_on_frame_80aa00a0(this));
}

// --- 134c.1 `0x80AA1030` base per-frame step ---------------------------------

/// Runs the two base per-frame updates and the `1.0` notice/probe dispatcher.
///
/// # Original
/// - Ghidra: `FUN_80aa1030` at `0x80AA1030` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1030_FUN_80aa1030.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the actor; `+0xAC` is its position.
///
/// # Side effects
/// Two base updates plus [`dispatch_on_params_bit0_to_callee_80aa0080`] with scale `1.0`.
///
/// # Safety
/// The actor and its vtable must be live.
///
/// # Confidence
/// high - the three calls and the `1.0` constant are literal; the export prints
/// the first call without its `r3`, which is still the actor.
pub unsafe fn da_en_kanon_execute_state_spin_die(actor: usize) {
    let body = DBaseActor::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);
    let _ = dispatch_on_params_bit0_to_callee_80aa0080(actor, body.pos().addr as usize, read_f32(crate::platform::rel(F32_80B2F2E0)));
}


/// Registers the nine `daEnKanon_c` (cannon) states.
///
/// States: `Walk`, `Turn`, `FumiStop`, `Damage`, `Wait`, `GetUp`, `SpinDie`,
/// `DieOther`, `DieFall`. This table is the cleanest evidence for a damage
/// state cluster: `Damage` is registered alongside `FumiStop` and the three
/// death variants. The last two states use a second vtable/callback pair and
/// an extra callback word.
///
/// # Original
/// - Ghidra: `FUN_80aa14e0` at `0x80AA14E0` (1,808 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa14e0_FUN_80aa14e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates nine `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; parameter blocks and names must be readable.
///
/// # Confidence
/// high - nine distinct `daEnKanon_c::StateID_*` strings, including `Damage`.
pub unsafe fn register_kanon_states() {
    register_state(
        crate::platform::rel(0x80B7_4638),
        crate::platform::rel(STATE_WALK),
        crate::platform::rel(0x80B5_2D24),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2BE0),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4678),
        crate::platform::rel(STATE_TURN),
        crate::platform::rel(0x80B5_2D40),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C04),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_46B8),
        crate::platform::rel(STATE_FUMI_STOP),
        crate::platform::rel(0x80B5_2D5C),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C28),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_46F8),
        crate::platform::rel(0x80B7_4708),
        crate::platform::rel(0x80B5_2D7C),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C4C),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4738),
        crate::platform::rel(STATE_WAIT),
        crate::platform::rel(0x80B5_2D98),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C70),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_4778),
        crate::platform::rel(STATE_GET_UP),
        crate::platform::rel(0x80B5_2DB4),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2C94),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_47B8),
        crate::platform::rel(0x80B7_47C8),
        crate::platform::rel(0x80B5_2DD0),
        crate::platform::rel(0x80B5_2E64),
        crate::platform::rel(0x80B5_2CB8),
        crate::platform::rel(0x80AA_1BF0),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_47F8),
        crate::platform::rel(0x80B7_4804),
        crate::platform::rel(0x80B5_2DF0),
        crate::platform::rel(0x80B5_2E30),
        crate::platform::rel(0x80B5_2CDC),
        crate::platform::rel(0x80AA_1C50),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_1CC0))),
    );
    register_state(
        crate::platform::rel(0x80B7_4838),
        crate::platform::rel(0x80B7_4844),
        crate::platform::rel(0x80B5_2E10),
        crate::platform::rel(0x80B5_2E30),
        crate::platform::rel(0x80B5_2D00),
        crate::platform::rel(0x80AA_1C50),
        Some(call0_ret_u32(crate::platform::rel(0x80AA_1CB0))),
    );
}

// ===========================================================================
// 33. Wave 33: the `daEnKanon_c` tail and the `0xA58`-byte plant family head
//
// The first block closes the `daEnKanon_c` class (constructor
// [`alloc_kanon_actor`] at `0x80AA1FB0`, size `0x5E0`) from the two node-arm
// callbacks its state table installs (`0x80AA1BF0`/`0x80AA1C50`) through the
// `karon_head` model binder (`0x80AA2310`), the model transform
// (`0x80AA21E0`) and the aim/move steps `0x80AA28C0..0x80AA2CB0`. Those bodies
// read the `+0x500..+0x5E0` block that the constructor allocates.
//
// The second block is the head of the `0xA58`-byte plant family allocated by
// `0x80AA3310` and bound to `g3d/keronpa.brres` by `0x80AA3340`: its node-arm
// callback, two destructor forwarders, the allocator, the binder, the per-side
// clip binder and the two position-trail samplers at `0x80AA3780`/`0x80AA37B0`.
//
// Every handler here switches state through the class vtable slot `+0xD4`
// (helper [`switch_state`]) and ticks the `+0x544` holder through slot `+0x1C`,
// exactly like the adjacent wave-30 and wave-32 handlers.
// ===========================================================================

/// First `daEnKanon_c` state node-arm callback.
///
/// A null node is returned untouched. Otherwise the detach helper
/// `0x8015F800(node, 0)` runs, and a positive `count` also runs the arm helper
/// `0x802B9280(node)`.
///
/// # Original
/// - Ghidra: `FUN_80aa1bf0` at `0x80AA1BF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1bf0_FUN_80aa1bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the null guard, the two calls and the identity return are literal.
pub unsafe fn s_f_state_id_da_en_kanon_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Second `daEnKanon_c` state node-arm callback.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_kanon_destruct`]; [`register_kanon_states`]
/// installs it on the two death records (`DieOther` and `DieFall`).
///
/// # Original
/// - Ghidra: `FUN_80aa1c50` at `0x80AA1C50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1c50_FUN_80aa1c50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - identical to the first copy; the same two guards are literal.
pub unsafe fn s_f_state_virtual_id_da_en_kanon_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// Extra callback word of the `daEnKanon_c` `DieFall` record.
///
/// [`register_kanon_states`] reads this value while building the ninth state,
/// so the returned address is the callback installed there.
///
/// # Original
/// - Ghidra: `FUN_80aa1cb0` at `0x80AA1CB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1cb0_FUN_80aa1cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` pointer `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only returns a constant.
///
/// # Confidence
/// high - the constant return is the whole body.
pub unsafe fn return_data_80357bf4_80aa1cb0() -> u32 {
    0x8035_7BF4
}

/// Extra callback word of the `daEnKanon_c` `DieOther` record.
///
/// [`register_kanon_states`] reads this value while building the eighth state.
///
/// # Original
/// - Ghidra: `FUN_80aa1cc0` at `0x80AA1CC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1cc0_FUN_80aa1cc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The `main.dol` pointer `0x80357D74`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body only returns a constant.
///
/// # Confidence
/// high - the constant return is the whole body.
pub unsafe fn return_data_80357d74_80aa1cc0() -> u32 {
    0x8035_7D74
}

/// Walks at most five `+0x30` chain links looking for a live child.
///
/// Each step asks the child at `+0x30` for its virtual `+0xC` predicate, with
/// the child itself as receiver. The first child that answers non-zero ends the
/// walk and its *parent* is returned. When all five links answer zero the walk
/// recurses once on the fifth link, so a longer chain is followed to its end.
///
/// # Original
/// - Ghidra: `FUN_80aa1db0` at `0x80AA1DB0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1db0_FUN_80aa1db0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - first chain node.
///
/// # Returns
/// The last node whose child answered zero, or the recursive result.
///
/// # Side effects
/// Calls one virtual predicate per link.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable, and the chain must end.
///
/// # Confidence
/// high - the five unrolled probes and the recursive tail are literal.
pub unsafe fn s_f_state_virtual_id_da_en_kanon_super_id(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0xC) as usize;
        if call1(predicate, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
    platform::in_frame(crate::platform::rel(0x80AA_1DB0u32), || s_f_state_virtual_id_da_en_kanon_super_id(current))
}

/// Compares the object's virtual `+0x20` name with a supplied name, suffix only.
///
/// Both strings are split at their first `:` (`0x802E1C40`) and the tails are
/// compared with `0x802E1AB4`. When the supplied name has no colon the whole
/// string is used; the original still adds one to the object's null search
/// result, and that oddity is preserved.
///
/// # Original
/// - Ghidra: `FUN_80aa1e90` at `0x80AA1E90` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1e90_FUN_80aa1e90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object with a `+0x20` name accessor in its vtable.
/// * `name` - full name, for example `daEnKanon_c::StateID_Wait`.
///
/// # Returns
/// `true` when the two name tails are equal.
///
/// # Side effects
/// None beyond the three string/helper calls.
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the three helper identities are inferred from
/// the identical body at [`s_f_state_id_da_en_buku_is_same_name`].
pub unsafe fn s_f_state_id_da_en_kanon_is_same_name(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(STRRCHR, name as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own = call1(get_name, object as u32) as usize;

    let own_colon = call2(STRRCHR, own as u32, 0x3A) as usize;
    call2(STRCMP, (own_colon + 1) as u32, suffix as u32) == 0
}

/// `0x802DCBFC` state-destructor forwarder (`daEnKanon_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa1f50` at `0x80AA1F50` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1f50_FUN_80aa1f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The stub reads its this-adjust pointer from the hidden `r12` register, which
/// Modelled through `interface_call` like [`call_interface_slot_24_80a6c810`].
///
/// # Confidence
/// medium - the three-argument call is literal, but the receiver shuffle the
/// stub performs through `r12` is outside the printed body.
pub unsafe fn s_f_state_id_da_en_kanon_execute_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder (`daEnKanon_c` copy).
///
/// # Original
/// - Ghidra: `FUN_80aa1f80` at `0x80AA1F80` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1f80_FUN_80aa1f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kanon_execute_state`].
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_kanon_execute_state`]; the call is literal.
pub unsafe fn s_f_state_id_da_en_kanon_finalize_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// `daEnKanon_c` clip selector: binds clip `index` and records it at `+0x84C`.
///
/// The clip name comes from the `0x80B528F0` pointer table and the flag word
/// from `0x80B2F340 + index * 4`. The clip is attached with that flag and the
/// `0x80B2F2E0` blend is applied to the `+0x54C`/`+0x70C` pair.
///
/// # Original
/// - Ghidra: `FUN_80a9fd50` at `0x80A9FD50` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9fd50_FUN_80a9fd50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
/// - `index`: clip index into both tables.
///
/// # Side effects
/// Rebinds the `+0x70C` clip and writes `+0x84C`.
///
/// # Safety
/// `index` must be inside both tables.
///
/// # Confidence
/// high - both table reads, the flag argument, the blend and the store are
/// literal.
pub unsafe fn kanon_bind_clip_by_index_80a9fd50(actor: usize, index: usize) {
    let kanon = DaEnKanon::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        (actor + DaEnKanon::OFFSET_BRRES) as u32,
        crate::game::layouts::AgTblPtr80b528f0::at(crate::platform::rel(PTR_80B528F0)).item_0(index),
    )]);
    call4(
        ANM_CHR_SET_ANM,
        kanon.anim_driver_addr(),
        kanon.holder_addr(),
        clip.as_mut_ptr() as u32,
        crate::game::layouts::AgTblData80b2f340::at(crate::platform::rel(DATA_80B2F340)).item_0(index),
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B2F2E0)) as f64,
        kanon.holder_addr(),
        kanon.anim_driver_addr(),
    );
    kanon.set_clip_index(index as u32);
}

/// `daEnKanon_c` box-vs-point test with the two per-side dimension pairs.
///
/// The first box is `(0x80B2F2F4, 0x80B2F2F4, 0x80B2F2E0, 0x80B2F2E0)` and
/// the second `(0x80B2F354, 0x80B2F354, 0x80B2F2FC, 0x80B2F2FC)`. A hit from
/// `0x800B56E0` or, failing that, from `0x80064DA0` reports `1`.
///
/// # Original
/// - Ghidra: `FUN_80a9fe70` at `0x80A9FE70` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9fe70_FUN_80a9fe70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
/// - `position`: point to test.
///
/// # Returns
/// `1` on either hit, `0` otherwise.
///
/// # Side effects
/// None; both calls are tests.
///
/// # Safety
/// `position` must be readable for the shape the callees expect.
///
/// # Confidence
/// high - both boxes, the side byte and the two calls are literal.
pub unsafe fn kanon_is_screen_culled_or_out_of_zone_80a9fe70(actor: usize, position: usize) -> u32 {
    let act = DActor::at(actor);
    let mut dimensions = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(DATA_80B2F2F4)),
        platform::read_u32(crate::platform::rel(DATA_80B2F2F4)),
        platform::read_u32(crate::platform::rel(DATA_80B2F2E0)),
        platform::read_u32(crate::platform::rel(DATA_80B2F2E0)),
    ]);
    let mut offsets = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(DATA_80B2F354)),
        platform::read_u32(crate::platform::rel(DATA_80B2F354)),
        platform::read_u32(crate::platform::rel(DATA_80B2F2FC)),
        platform::read_u32(crate::platform::rel(DATA_80B2F2FC)),
    ]);
    let side = act.unk_349() as u32;

    if call4(
        D_ACTOR_SCREEN_CULL_CHECK,
        position as u32,
        dimensions.as_mut_ptr() as u32,
        offsets.as_mut_ptr() as u32,
        side,
    ) != 0
    {
        return 1;
    }
    if call4(
        D_STAGE_ACTOR_OUT_OF_ZONE,
        actor as u32,
        position as u32,
        dimensions.as_mut_ptr() as u32,
        side,
    ) != 0
    {
        return 1;
    }
    0
}

/// `daEnKanon_c` contact flags and frame tail.
///
/// The `+0x1EC` block drives the flag byte: a contact sets bit `1`, the
/// `0x80072CB0` overlap tests set bit `4`, and the two results are or-ed into
/// the `+0x274` mask word. The side is chosen by comparing `+0xAC - +0x238`
/// against the zero word; the table at `0x8042C1A0` supplies the two signed
/// probe offsets. `0x80AA0080` closes the step with the `0x80B2F2E0` wide
/// blend.
///
/// # Original
/// - Ghidra: `FUN_80a9ff20` at `0x80A9FF20` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a9ff20_FUN_80a9ff20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnKanon_c` actor.
///
/// # Returns
/// The flag byte (bit `0` contact, bit `1` animation, bit `2` overlap).
///
/// # Side effects
/// Writes `+0xEC`, or-s `+0x274` and runs the frame tail.
///
/// # Safety
/// The `+0x1EC` block and the `0x8042C1A0` table must be readable.
///
/// # Confidence
/// medium - the flag bits, the table index and the frame tail are literal; the
/// `2^52 + 2^31` magic constant at `0x80B2F338` is modelled as the signed-byte
/// conversion it performs.
pub unsafe fn kanon_update_foot_head_wall_flags_80a9ff20(actor: usize) -> u8 {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_EN_BG_CHECK_FOOT, actor as u32);
    let mut flags = if call1(D_BC_IS_FOOT, act.bc().addr) != 0 {
        1u8
    } else {
        0u8
    };
    if flags != 0 {
        body.speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DATA_80B2F2F4))));
    }
    if call2(D_BC_CHECK_HEAD, act.bc().addr, 0) != 0 {
        flags |= 2;
    }

    let side = if body.pos().x() - act.bc().unk_4c()
        < read_f32(crate::platform::rel(DATA_80B2F2F4))
    {
        1usize
    } else {
        0usize
    };

    // observed: `(double)CONCAT44(0x43300000, c ^ 0x80000000) - 0x80B2F338`
    // is the Metrowerks signed-byte-to-double idiom, i.e. the signed byte at
    // `0x8042C1A0 + side` widened to `f32`.
    let mut offset = crate::platform::GuestLocal::new( [(platform::read_u8(DAT_8042C1A0 + side) as i8 as f32).to_bits()]);
    let first = call2(
        D_BC_CHECK_WALL_ENM,
        act.bc().addr,
        offset.as_mut_ptr() as u32,
    );
    if first != 0 {
        flags |= 4;
    }

    let other_side = side ^ 1;
    let mut offset = crate::platform::GuestLocal::new( [(platform::read_u8(DAT_8042C1A0 + other_side) as i8 as f32).to_bits()]);
    let second = call2(
        D_BC_CHECK_WALL_ENM,
        act.bc().addr,
        offset.as_mut_ptr() as u32,
    );

    act.bc().set_unk_88(act.bc().unk_88() | first | second);
    call3_f64(
        crate::platform::rel(W118_FN_80AA0080),
        read_f32(crate::platform::rel(DATA_80B2F2E0)) as f64,
        actor as u32,
        body.pos().addr,
    );
    flags
}

/// Dispatches to the notice trigger or the ground probe on bit 0 of `+4`.
///
/// `r3`, `r4` and `f1` are forwarded unchanged to the selected tail callee.
/// The `cmpli 1` / `bnelr` pair between the two branches is dead for a one-bit
/// value, so the port keeps the two-way select.
///
/// # Original
/// - Ghidra: `FUN_80aa0080` at `0x80AA0080` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0080_FUN_80aa0080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor (`r3`), `+0x004` bit 0 is the selector.
/// - `point`: the point record (`r4`).
/// - `scale`: the scale passed in `f1`.
///
/// # Returns
/// The selected callee's result.
///
/// # Side effects
/// Tail-branches to `0x80097170` (bit clear) or `0x80097250` (bit set), both as
/// `(f1 scale, r3 this, r4 point)`.
///
/// # Safety
/// Both `this` and `point` must be live for the selected probe.
///
/// # Confidence
/// high - both tail targets are module-0 import addends and the selector mask
/// is literal; the `bnelr` is retained as the `bit != 1` early return.
pub unsafe fn dispatch_on_params_bit0_to_callee_80aa0080(this: usize, point: usize, scale: f32) -> u32 {
    let fbase = FBase::at(this);
    let bit = fbase.params() & 1;
    if bit == 0 {
        return call3_f64(DO_STUFF_AND_MARK_DEAD, scale as f64, this as u32, point as u32);
    }
    // observed: `cmpli cr0,0,1` / `bnelr` - dead for a one-bit value.
    if bit != 1 {
        return 0;
    }
    call3_f64(D_EN_WATER_LINE_PROC, scale as f64, this as u32, point as u32)
}

/// Emits the landing smoke for a `daEnKanon_c` animation frame.
///
/// Only the airborne variant (`+0x872 == 1`) is handled. The body compares
/// the `+0x70C` clip frame with `15.0`/`48.0` (first snapshot at `+0x750`) and
/// then with `0.0`/`31.0` (second snapshot at `+0x744`). The resulting point
/// is offered to `0x80A9FE70`; when that returns `0`, the
/// `Wm_en_landsmoke_s` effect is spawned with a uniform `1.3` scale.
///
/// # Original
/// - Ghidra: `FUN_80aa00a0` at `0x80AA00A0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa00a0_FUN_80aa00a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// May spawn one `Wm_en_landsmoke_s` effect.
///
/// # Safety
/// The animation holder and the effect helper must be valid.
///
/// # Confidence
/// high - the four frame values, both snapshots and the effect call are
/// explicit.
pub unsafe fn kanon_emit_landing_smoke_on_frame_80aa00a0(actor: usize) {
    let kanon = DaEnKanon::at(actor);
    if kanon.variant() != 1 {
        return;
    }

    let mut found = false;
    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);

    let first = call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr());
    if first == read_f32(crate::platform::rel(0x80B2_F358)) {
        *position = [
            kanon.land_pos_x().to_bits(),
            kanon.land_pos_y().to_bits(),
            kanon.land_pos_z().to_bits(),
        ];
        found = true;
    } else {
        let second = call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr());
        if second == read_f32(crate::platform::rel(0x80B2_F35C)) {
            *position = [
                kanon.land_pos_x().to_bits(),
                kanon.land_pos_y().to_bits(),
                kanon.land_pos_z().to_bits(),
            ];
            found = true;
        } else {
            let third = call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr());
            if third == read_f32(crate::platform::rel(0x80B2_F2F4)) {
                *position = [
                    kanon.smoke_pos_x().to_bits(),
                    kanon.smoke_pos_y().to_bits(),
                    kanon.smoke_pos_z().to_bits(),
                ];
                found = true;
            } else {
                let fourth = call1_ret_f32(BANM_GET_FRAME, kanon.anim_driver_addr());
                if fourth == read_f32(crate::platform::rel(0x80B2_F360)) {
                    *position = [
                        kanon.smoke_pos_x().to_bits(),
                        kanon.smoke_pos_y().to_bits(),
                        kanon.smoke_pos_z().to_bits(),
                    ];
                    found = true;
                }
            }
        }
    }

    if call2(
        crate::platform::rel(0x80A9_FE70),
        actor as u32,
        position.as_mut_ptr() as u32,
    ) == 0
        && found
    {
        let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x80B2_F324)); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(0x80B5_2900), // "Wm_en_landsmoke_s"
            0,
            position.as_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    }
}

/// Emits the landing smoke at the actor's current position.
///
/// The point is `(x, y, 5500.0)`. When `+0x872 == 1` the effect receives a
/// uniform `1.6` scale; otherwise it is spawned with the default scale.
///
/// # Original
/// - Ghidra: `FUN_80aa01d0` at `0x80AA01D0` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa01d0_FUN_80aa01d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Spawns one `Wm_en_landsmoke_s` effect.
///
/// # Safety
/// The effect helper must accept the three-word point.
///
/// # Confidence
/// high - the point, the height sentinel and both scale arms are explicit.
pub unsafe fn kanon_spawn_landsmoke_at_actor_80aa01d0(actor: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(0x80B2_F300)), // 5500.0, effect height sentinel
    ]);

    if kanon.variant() == 1 {
        let scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x80B2_F364)); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(0x80B5_2900), // "Wm_en_landsmoke_s"
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_ptr() as u32,
        );
    } else {
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(0x80B5_2900), // "Wm_en_landsmoke_s"
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }
}

/// Steps one `daEnKanon_c` joint towards its target with a maximum delta.
///
/// `+0x81C[index]` is the target and `+0x7B0 + index*0xC` the current value.
/// The body adds or subtracts `+0x83C` and clamps the result to the target.
///
/// # Original
/// - Ghidra: `FUN_80aa0270` at `0x80AA0270` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0270_FUN_80aa0270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
/// * `index` - joint index (`0..5`).
///
/// # Side effects
/// Writes one `f32` into the per-joint block.
///
/// # Safety
/// `index` must address an initialised joint.
///
/// # Confidence
/// high - the three-way clamp is explicit.
pub unsafe fn kanon_step_joint_toward_target_80aa0270(actor: usize, index: usize) {
    let kanon = DaEnKanon::at(actor);
    let joint = actor + index * 0xC;
    let target = crate::game::layouts::DaEnKanon::at(actor).unk_81c_at_f32(index);
    let mut value = read_f32(joint + DaEnKanon::OFFSET_UNK_7B0);

    if target <= value {
        if target < value {
            let stepped = value - kanon.joint_step();
            value = if stepped < target { target } else { stepped };
        }
    } else {
        let stepped = value + kanon.joint_step();
        value = if target < stepped { target } else { stepped };
    }

    write_f32(joint + DaEnKanon::OFFSET_UNK_7B0, value);
}

/// Integrates one `daEnKanon_c` vertical joint and clamps it to `+0x118`.
///
/// The body adds `+0x840` to `+0x7B4 + index*0xC` and raises the result to the
/// actor's floor at `+0x118`.
///
/// # Original
/// - Ghidra: `FUN_80aa02d0` at `0x80AA02D0` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa02d0_FUN_80aa02d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
/// * `index` - joint index.
///
/// # Side effects
/// Writes one `f32`.
///
/// # Safety
/// `index` must address an initialised joint.
///
/// # Confidence
/// high - the addition and the clamp are explicit.
pub unsafe fn kanon_integrate_vertical_joint_clamped_80aa02d0(actor: usize, index: usize) {
    let body = DBaseActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    let joint = actor + index * 0xC;
    let mut value = kanon.joint_base() + read_f32(joint + DaEnKanon::OFFSET_UNK_7B4);
    if value < body.fall_speed_limit() {
        value = body.fall_speed_limit();
    }
    write_f32(joint + DaEnKanon::OFFSET_UNK_7B4, value);
}

/// Spawn thunk: `0x80064680(0xA5, actor, flags, actor + 0x75C, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80aa0300` at `0x80AA0300` (52 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0300_FUN_80aa0300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the per-frame actor whose `+0x348`, `+0x872` and `+0x876` words
///   form the flag word.
///
/// # Side effects
/// Tail-branches to `0x80064680` with `r3 = 0xA5`, `r4 = actor`,
/// `r5 = u16[+0x872] | ((u8[+0x348] << 4) & 0xFFFFFFF0) |
/// ((u8[+0x876] << 8) & 0xFFFFFF00)`, `r6 = actor + 0x75C`, `r7 = 0`, `r8 = 0`.
///
/// # Safety
/// `actor` must be a live actor of the spawning class; the `main.dol` callee
/// must be mapped.
///
/// # Confidence
/// high - the thirteen words are decoded from the ELF (the Ghidra export is
/// `halt_baddata`), and the tail branch resolves to `0x80064680`, whose
/// six-argument shape is documented in `docs/COVERAGE_REL_d_basesNP.md`.
pub unsafe fn kanon_spawn_0xa5_with_flags_80aa0300(actor: usize) {
    let act = DActor::at(actor);
    let kanon = DaEnKanon::at(actor);
    let low = kanon.variant() as u32;
    let shift4 = (act.facing() as u32) << 4;
    let shift8 = (kanon.unk_876() as u32) << 8;

    // observed: the two ORs keep the overlapping nibble/byte ranges unchanged.
    let flags = low | (shift4 & 0xFFFF_FFF0) | (shift8 & 0xFFFF_FF00);

    call6(
        D_ACTOR_CONSTRUCT_80064680,
        0xA5,
        actor as u32,
        flags,
        kanon.unk_75c_addr(),
        0,
        0,
    );
}

/// Returns the current `0x801625B0` query result.
///
/// The export contains a redundant `if (result == 0) result = 0`, so the body
/// is a direct pass-through.
///
/// # Original
/// - Ghidra: `FUN_80aa0340` at `0x80AA0340` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa0340_FUN_80aa0340.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The word returned by `0x801625B0`.
///
/// # Side effects
/// One call.
///
/// # Safety
/// The callee must be callable without arguments.
///
/// # Confidence
/// high - the single call and the no-op guard are explicit.
pub unsafe fn forward_to_f_base_get_connect_child_80aa0340(this: usize) -> u32 {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    call1(F_BASE_GET_CONNECT_CHILD, this as u32)
}
