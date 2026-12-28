//! Unit pokey: class daEnSanbo_c (src/enemies/pokey.rs), the parent actor of the enemy, derived from dEn_c (layouts/actor/dEn_c.json); 0x800 bytes, constructed by da_en_sanbo_c_class_init.
//! The body is a column of child segments of class daEnSanboEl_c (layouts/actor/daEnSanboEl_c.json, spawned with kind 0x93 by pokey_spawn_segment_column_80afa2e0); live_mask records which slots are alive.
//! Parent states: Move (initialize da_en_sanbo_initialize_state_move, update da_en_sanbo_execute_state_move), Damage (update da_en_sanbo_execute_state_damage), CriticalDie (initialize da_en_sanbo_initialize_state_critical_die, update da_en_sanbo_execute_state_critical_die), FreezeDie (update da_en_sanbo_execute_state_freeze_die).
//! The contact callbacks pokey_handle_child_contact_80afa680 and pokey_handle_contact_with_up_coin_by_count_80afa720 record the contact that the CriticalDie start reads; the child name test in pokey_are_all_live_children_jump_fin_80afb7f0 drives the return from Damage to Move.
//! The name "sanbo" (cactus) suggests the Pokey enemy; this is inferred from the name, not from the code.
//! Start with da_en_sanbo_c_class_init (construction), then pokey_spawn_segment_column_80afa2e0 (spawn) and pokey_rebuild_live_mask_80afa3f0 (live mask), then the state functions above.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use crate::game::layouts::{DaEnSanboEl};
use crate::game::layouts::{DActor, DaEnSanbo};
use crate::game::layouts::{DActorMultiState, DBaseActor, DEn, FBase};

/// `dActor_c::construct( unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*, unsigned char )`.
const D_ACTOR_CONSTRUCT_80064680: usize = 0x8006_4680;
/// `dAudio::isBgmAccentSign( unsigned char )`.
const D_AUDIO_IS_BGM_ACCENT_SIGN: usize = 0x8006_A200;
/// `dBc_c::getFootAttr( void )`.
const D_BC_GET_FOOT_ATTR: usize = 0x8007_0720;
/// `EffectManager_c::SetVsHitEffect( mVec3_c* )`.
const EFFECT_MANAGER_SET_VS_HIT_EFFECT: usize = 0x8009_43D0;
/// `dEnCombo_c::getQuakeScore( int ) const`.
const D_EN_COMBO_GET_QUAKE_SCORE: usize = 0x8009_F6F0;
/// `dEnemyMng_c::incQuakeComboCount( int )`.
const D_ENEMY_MNG_INC_QUAKE_COMBO_COUNT: usize = 0x800A_7C00;
/// `dEnemyMng_c::breakdownSE( int, const mVec3_c& )`.
const D_ENEMY_MNG_BREAKDOWN_SE: usize = 0x800A_7C60;
/// `fBase_c::getConnectChild( void ) const`.
const F_BASE_GET_CONNECT_CHILD: usize = 0x8016_25B0;
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_12: usize = W103_DAT_80B31704;
const F_16: usize = W103_DAT_80B31634;
const F_0: usize = W103_DAT_80B315E0;
const F_0_2: usize = W103_DAT_80B3163C;
const F_8: usize = W103_DAT_80B31690;
const F_4096: usize = W103_DAT_80B31700;
const STR_WM_EN_SANBOSMOKE: usize = W103_STR_WM_EN_SANBOSMOKE;
const STATE_MOVE: usize = W103_STATE_80B77DB8;
const STATE_MOVE_2: usize = W103_STATE_80B77F88;
const F_24: usize = W103_DAT_80B31708;
const F_5500: usize = W103_DAT_80B31658;
const STATE_DAMAGE: usize = W103_STATE_80B77DF8;
const F_0_3: usize = 0x80B3_1698;
const F_0_4: usize = 0x80B3_169C;
const F_1_25: usize = W103_DAT_80B3165C;
const F_0_25: usize = W103_DAT_80B3166C;
const STATE_DAMAGE_JUMP_FIN: usize = W103_NAME_TEST_80B78048;
const STR_WM_EN_SANBOSPILLSAND: usize = W103_STR_WM_EN_SANBOSPILLSAND;
const F_1: usize = W103_DAT_80B31640;
const F_0_5: usize = W103_DAT_80B316D8;


/// Move state start. Sets the walking speed from a table indexed by the facing side and the live
/// segment count, sets the height at eight units per live segment and zeroes the other speed and
/// offset fields. It then configures bc_params for the body collision; its limit span grows with
/// the live count.
///
/// # Original
/// - Ghidra: `FUN_80afbbe0` at `0x80AFBBE0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbbe0_FUN_80afbbe0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0xD0..+0xD8`, `+0x58C..+0x598` and calls the
/// five-argument binder `0x8006D090`.
///
/// # Safety
/// `actor` must be writable and the binder callable.
///
/// # Confidence
/// medium - the arithmetic, the pair table and the binder are literal; the
/// speed-pair role is inferred from the two-sided table layout.
pub unsafe fn da_en_sanbo_initialize_state_move(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let count = pokey_count_live_segments_80afa480(actor);
    let span = ro_f32(F_12)
        + ro_f32(F_16) * (count.wrapping_sub(1) as i32 as f32);
    let side = act.facing() as usize;
    let speed = read_f32(
        rel(F_0) + side * 4 + count.wrapping_sub(1) as usize * 8,
    );

    let zero = ro_f32(F_0_2);
    body.speed().set_x(speed);
    body.speed().set_y(zero);
    body.speed().set_z(zero);
    body.center_offset().set_x(zero);
    body.center_offset().set_y(ro_f32(F_8) * (count as i32 as f32));
    body.center_offset().set_z(zero);

    platform::write_u32(sanbo.bc_params_addr() as usize, 0xC1);
    platform::write_i32(actor + 0x590, (ro_f32(F_4096) * span) as i32);
    platform::write_u32(actor + 0x594, 0x4000);
    platform::write_u32(actor + 0x598, 0x8000);
    call5(
        D_BC_SET,
        act.bc().addr,
        actor as u32,
        rel(W103_DAT_80B315D0) as u32,
        0,
        sanbo.bc_params_addr(),
    );
}

/// Move state update. It runs the base position and vertical updates. Unless a foot check fires, it
/// turns the parent around: the side flips, the speed reverses and the x position is reset from a
/// saved value. When a foot check fires or the foot surface is special, it clears the vertical
/// speed and emits smoke from smoke_emitter. While damage_latch is clear, the first hit sets it,
/// resets the child timers and sets a shared counter to 100 when that counter is empty. It then
/// refreshes the sand emitter and flips the side once more when a second probe reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80afbd00` at `0x80AFBD00` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbd00_FUN_80afbd00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes the side byte, the three speed words, `+0xAC`, `+0x534`, `+0x36D`
/// and the shared `+0x174` counter; spawns one smoke effect and refreshes the
/// sand columns.
///
/// # Safety
/// The actor, its `+0x1EC` controller and the `+0x59C` effect holder must be
/// live.
///
/// # Confidence
/// medium - every branch, call and store is literal; the flag roles at
/// `+0x36D`/`+0x534` and the two base calls are inferred.
pub unsafe fn da_en_sanbo_execute_state_move(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);

    let mut turned = false;
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) == 0
        && (call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16) != 3
    {
        turned = true;
        let side = act.facing() ^ 1;
        act.set_facing(side);
        body.speed().set_x(-body.speed().x());
        body.pos().set_x(body.prev_pos().x());
    } else {
        body.speed().set_y(ro_f32(F_0_2));
        let mut position = GuestLocal::new([body.pos().x(), body.pos().y(), body.pos().z()]);
        let holder = sanbo.smoke_emitter_addr() as usize;
        call6(
            vmethod(holder, 0, 0xA0),
            holder as u32,
            rel(STR_WM_EN_SANBOSMOKE) as u32,
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }

    if sanbo.damage_latch() == 0 {
        act.set_unk_36d(2);
        if call1(D_AUDIO_IS_BGM_ACCENT_SIGN, 1) != 0 {
            let counters = platform::read_u32(W103_DAT_80429F10) as usize;
            if platform::read_i32(counters + 0x174) < 1 {
                platform::write_i32(counters + 0x174, 100);
            }
            sanbo.set_damage_latch(1);
            // observed: the export prints the live r3 as an argument.
            platform::in_frame(rel(0x80AF_B940u32), || {
                pokey_reset_child_timers_80afb940(actor)
            });
            act.set_unk_36d(3);
        }
    } else {
        act.set_unk_36d(3);
    }

    crate::platform::call1(crate::platform::rel(0x80AF_BAE0usize), actor as u32);

    if !turned && call2(D_BC_CHECK_WALL, act.bc().addr, 0) != 0 {
        let side = act.facing() ^ 1;
        act.set_facing(side);
        body.speed().set_x(-body.speed().x());
    }
}

/// Damage state update. It runs the base updates, clears the vertical speed when a foot check
/// reports contact or the foot surface is special, and refreshes the sand emitter. When every live
/// child passes the damage-jump finish test, the parent returns to Move and each live child
/// switches to its own Move state.
///
/// # Original
/// - Ghidra: `FUN_80afbeb0` at `0x80AFBEB0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbeb0_FUN_80afbeb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Writes `+0xEC`, may switch the parent state and one state per child.
///
/// # Safety
/// The actor, its controller and every child vtable must be live.
///
/// # Confidence
/// medium - the branch, the walk and both state descriptors are literal; the
/// descriptor names are `// unknown:`.
pub unsafe fn da_en_sanbo_execute_state_damage(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    call1(D_EN_POS_MOVE, actor as u32);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);

    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) != 0
        || (call1(D_BC_GET_FOOT_ATTR, act.bc().addr) as u16) == 3
    {
        body.speed().set_y(ro_f32(F_0_2));
    }

    crate::platform::call1(crate::platform::rel(0x80AF_BAE0usize), actor as u32);

    if platform::in_frame(rel(0x80AF_B7F0u32), || {
        pokey_are_all_live_children_jump_fin_80afb7f0(actor)
    }) != 0
    {
        call2(
            vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
            actor as u32,
            rel(STATE_MOVE) as u32,
        );
        let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
        while node != 0 {
            if FBase::at(node).profile_name() == 0x93 && DaEnSanboEl::at(node).alive() != 0 {
                call2(
                    vmethod(node, 0x60, 0xD4),
                    node as u32,
                    rel(STATE_MOVE_2) as u32,
                );
            }
            node = call1(W103_FN_801625D0, node as u32) as usize;
        }
    }
}

/// CriticalDie state start. If a contact was recorded with a non-negative score handle, it posts
/// the score effect for that contact kind; kind 50 uses the second effect. Then every live child is
/// given the number of live segments below its own slot.
///
/// # Original
/// - Ghidra: `FUN_80afbff0` at `0x80AFBFF0` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbff0_FUN_80afbff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Emits one damage effect and calls the untranslated slot writer once per
/// live child.
///
/// # Safety
/// The actor, the effect manager word at `0x8042A050` and every child must be
/// live.
///
/// # Confidence
/// medium - the two branches and the count loop are literal; the kind values
/// are `// inferred:` from the `+0x431` byte written by [`da_en_sanbo_set_death_info_quake`].
pub unsafe fn da_en_sanbo_initialize_state_critical_die(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    let en = DEn::at(actor);
    if (en.death_unk_428() as i32) >= 0 {
        let kind = en.death_killer_slot();
        let manager = platform::read_u32(W103_DAT_8042A050);
        // observed: r5 (`+0x428`) and r6 (`+0x431`, `extsb`) are left set for
        // the callees; `0x800E20A0` reads both, `0x800E23C0` passes r5 on.
        if kind < 4 {
            call6_f64x2(
                D_SCORE_MNG_SCORE_SET,
                read_f32(W103_DAT_8042CC88) as f64,
                read_f32(W103_DAT_8042CC8C) as f64,
                manager,
                actor as u32,
                en.death_unk_428(),
                kind as i8 as i32 as u32,
            );
        } else if kind == 0x32 {
            call5_f64x2(
                D_SCORE_MNG_UN_KNOWN_SCORE_SET,
                ro_f32(F_0_2) as f64,
                ro_f32(F_24) as f64,
                manager,
                actor as u32,
                en.death_unk_428(),
            );
        }
    }

    let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93
            && DaEnSanboEl::at(node).alive() != 0
        {
            let slot = (DaEnSanboEl::at(node).slot() as i32);
            let mut live = 0i32;
            let mut bit = 1u32;
            let mut remaining = slot;
            while remaining > 0 {
                // observed: `+0x528` is loaded on every pass (`0x80AFC0B0`).
                if sanbo.live_mask() & bit != 0 {
                    live += 1;
                }
                bit <<= 1;
                remaining -= 1;
            }
            call2(rel(W103_FN_80AFD590), node as u32, live as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// CriticalDie state update. Retires the parent once no child segment is left.
///
/// # Original
/// - Ghidra: `FUN_80afc110` at `0x80AFC110` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc110_FUN_80afc110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Calls `0x80064D10(actor, 1)` when no child of kind `0x93` is alive.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// medium - the guard and the retire call are literal; the call's role is
/// inferred from its use in [`da_en_sanbo_execute_state_freeze_die`].
pub unsafe fn da_en_sanbo_execute_state_critical_die(actor: usize) {
    if platform::in_frame(rel(0x80AF_B8A0u32), || pokey_has_no_child_segments_80afb8a0(actor)) != 0 {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}

/// FreezeDie state update. Copies the position of the segment in slot 0 onto the parent, then
/// retires the parent once no child segment is left.
///
/// # Original
/// - Ghidra: `FUN_80afc190` at `0x80AFC190` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc190_FUN_80afc190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Copies `+0xAC..+0xB4` from the child whose slot index is `0`, then calls
/// `0x80064D10(actor, 1)` when no child of kind `0x93` is alive.
///
/// # Safety
/// The actor list must be well formed and `actor` writable.
///
/// # Confidence
/// medium - the copy, the slot test and the retire call are literal; the
/// position role of `+0xAC..+0xB4` is the file-wide convention.
pub unsafe fn da_en_sanbo_execute_state_freeze_die(actor: usize) {
    let body = DBaseActor::at(actor);
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93 && (DaEnSanboEl::at(node).slot() as i32) == 0 {
            body.pos().set_x(DBaseActor::at(node).pos().x());
            body.pos().set_y(DBaseActor::at(node).pos().y());
            body.pos().set_z(DBaseActor::at(node).pos().z());
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    if platform::in_frame(rel(0x80AF_B8A0u32), || pokey_has_no_child_segments_80afb8a0(actor)) != 0 {
        call2(D_ACTOR_DELETE_ACTOR, actor as u32, 1);
    }
}


/// Allocates and constructs a parent actor; it takes no parameters. The base actor constructor
/// runs, the vtable is set, and the smoke and sand emitters are created and initialised. Returns
/// the new actor, or zero when allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80af9ef0` at `0x80AF9EF0` (212 bytes)
/// - Extent: `stwu` prologue at `0x80AF9EF0` to the final `blr` at
///   `0x80AF9FC0`, 212 bytes - matches `functions.tsv`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80af9ef0_FUN_80af9ef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - none.
///
/// # Returns
/// The new actor, or `0` when allocation fails.
///
/// # Side effects
/// Allocates `0x800` bytes and initialises both embedded helpers.
///
/// # Safety
/// Must run with the allocator (`0x801628C0`) available.
///
/// # Confidence
/// high - the allocation size, every offset and both helper vtables are
/// literal.
pub unsafe fn da_en_sanbo_c_class_init() -> usize {
    let this = call1(F_BASE_NW, 0x800) as usize;
    let sanbo = DaEnSanbo::at(this);
    if this != 0 {
        call1(D_EN_CT, this as u32);
        platform::write_u32(this + DActor::OFFSET_VPTR, rel(EN88_VT_80B64CB8) as u32);
        call1(EFFECT_CT, sanbo.smoke_emitter_addr());
        sanbo.set_unk_6b0(0);
        sanbo.set_unk_6b4(0);
        sanbo.set_unk_6b8(0);
        sanbo.set_unk_6b9(0);
        sanbo.set_unk_6bc(0);
        sanbo.set_unk_6c0(0);
        platform::write_u32(sanbo.smoke_emitter_addr() as usize, EN88_WORD_8032989C as u32);
        let helper_vtable = platform::read_u32(sanbo.smoke_emitter_addr() as usize) as usize;
        let helper_init = platform::read_u32(helper_vtable + vslot::M_EF_LEVEL_ONE_EFFECT_RESET) as usize;
        call1(helper_init, sanbo.smoke_emitter_addr());
        call1(EFFECT_CT, sanbo.sand_emitter_addr());
        platform::write_u32(sanbo.sand_emitter_addr() as usize, EN88_WORD_80329958 as u32);
        sanbo.set_unk_7e8(0);
        sanbo.set_unk_7ec(0);
        sanbo.set_unk_7f0(0);
        sanbo.set_unk_7f1(0);
        sanbo.set_unk_7f4(0);
        sanbo.set_unk_7f8(0);
    }
    this
}

/// Spawns the segment column for slot_count segments. The first segment is placed at the parent's
/// position with its y and z raised by one spacing per segment; each later segment is placed 16
/// units lower in y and z. Every segment is tagged with the parent's side. Returns 1 when all
/// spawns succeed and 0 at the first failure.
///
/// # Original
/// - Ghidra: `FUN_80afa2e0` at `0x80AFA2E0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa2e0_FUN_80afa2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnSanbo_c` parent with the slot table at `+0x524`/`+0x528`.
///
/// # Returns
/// `1` when all slots were spawned, `0` as soon as one spawn fails.
///
/// # Side effects
/// Creates `+0x524` actors and advances the engine actor list.
///
/// # Safety
/// `actor` must be writable and the spawner `0x80064680` must be usable.
///
/// # Confidence
/// medium - the loop, the tag and the `16.0` ladder are literal; the first
/// spawner argument `0x93` is only `// inferred:` to be the child kind.
pub unsafe fn pokey_spawn_segment_column_80afa2e0(actor: usize) -> u32 {
    let sanbo = DaEnSanbo::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let step = ro_f32(F_16);
    let count = sanbo.slot_count();
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x(),
        body.pos().y() + (step * count as f32 - step),
        body.pos().z() + step * count as f32,
    ]);
    let side = act.facing() as u32;
    let mut index = 0u32;
    while (index as i32) < count {
        let tag = (side << 4) | index;
        // inferred: 0x93 is the daEnSanboEl_c kind; the same spawner is called
        // with an effect kind elsewhere in this file.
        let spawned = call6(
            D_ACTOR_CONSTRUCT_80064680,
            0x93,
            actor as u32,
            tag,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
        if spawned == 0 {
            return 0;
        }
        index += 1;
        position[1] -= step;
        position[2] -= step;
    }
    1
}

/// Rebuilds live_mask from the child list: each child sets its own bit while it is alive and clears
/// it when it retires.
///
/// # Original
/// - Ghidra: `FUN_80afa3f0` at `0x80AFA3F0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa3f0_FUN_80afa3f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
///
/// # Side effects
/// Writes `+0x528` once per matching child.
///
/// # Safety
/// The actor list must be well formed and `actor` writable.
///
/// # Confidence
/// medium - the walk and the bit update are literal; `0x93` is `// inferred:`
/// to be the `daEnSanboEl_c` kind.
pub unsafe fn pokey_rebuild_live_mask_80afa3f0(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut child = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while child != 0 {
        if FBase::at(child).profile_name() == 0x93 {
            // observed: `slw` takes the low 6 bits of the shift; 32..63 give 0.
            let shift = (DaEnSanboEl::at(child).slot() as u32) & 0x3F;
            let bit = if shift < 32 { 1u32 << shift } else { 0 };
            let mask = sanbo.live_mask();
            if DaEnSanboEl::at(child).alive() == 0 {
                sanbo.set_live_mask(mask & !bit);
            } else {
                sanbo.set_live_mask(mask | bit);
            }
        }
        child = call1(W103_FN_801625D0, child as u32) as usize;
    }
}

/// Returns the number of live segments by counting the set bits of live_mask within slot_count.
///
/// # Original
/// - Ghidra: `FUN_80afa480` at `0x80AFA480` (56 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa480_FUN_80afa480.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
///
/// # Returns
/// The number of set slot bits, `0` when `+0x524` is not positive.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the count, the mask and the loop bound are literal.
pub unsafe fn pokey_count_live_segments_80afa480(actor: usize) -> u32 {
    let sanbo = DaEnSanbo::at(actor);
    let count = sanbo.slot_count();
    let mask = sanbo.live_mask();
    let mut live = 0u32;
    let mut bit = 1u32;
    for _ in 0..count {
        if mask & bit != 0 {
            live += 1;
        }
        bit <<= 1;
    }
    live
}

/// Tells each live child how many live segments sit above its slot and stores that count on the
/// child.
///
/// # Original
/// - Ghidra: `FUN_80afa4c0` at `0x80AFA4C0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa4c0_FUN_80afa4c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns the mask.
///
/// # Side effects
/// Writes `+0x608` on every live `0x93` actor.
///
/// # Safety
/// The actor list must be well formed.
///
/// # Confidence
/// medium - the two bounds and the store are literal; the kind is `// inferred:`.
pub unsafe fn pokey_store_live_above_count_80afa4c0(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    let count = sanbo.slot_count();
    let mask = sanbo.live_mask();
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut child = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while child != 0 {
        if FBase::at(child).profile_name() == 0x93
            && DaEnSanboEl::at(child).alive() != 0
        {
            let mut slot = (DaEnSanboEl::at(child).slot() as i32) + 1;
            let mut above = 0i32;
            while slot < count {
                if mask & 1u32.wrapping_shl(slot as u32) != 0 {
                    above += 1;
                }
                slot += 1;
            }
            DaEnSanboEl::at(child).set_above_count((above as u32) as i32);
        }
        child = call1(W103_FN_801625D0, child as u32) as usize;
    }
}

/// Fills a six-byte output with three fixed 16-bit values: two negative angles around a zero middle
/// word.
///
/// # Original
/// - Ghidra: `FUN_80afa570` at `0x80AFA570` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa570_FUN_80afa570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `out`: three writable `i16` slots.
///
/// # Side effects
/// Writes six bytes at `out`.
///
/// # Safety
/// `out` must be writable for six bytes.
///
/// # Confidence
/// high - the three literal stores are the whole body.
pub unsafe fn pokey_fill_fixed_angles_80afa570(out: usize) {
    platform::write_u16(out, 0xF800);
    platform::write_u16(out + 2, 0);
    platform::write_u16(out + 4, 0xFC00);
}

/// Contact callback for a child landing on the parent. It plays the hit effect at the other actor's
/// position, plays the combo slide sound for the child's contact code, reads the child's combo star
/// count and records the contact.
///
/// # Original
/// - Ghidra: `FUN_80afa680` at `0x80AFA680` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afa680_FUN_80afa680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `other`: the actor whose `+0x90`/`+0x94` position is copied.
/// - `contact`: contact record; its `+4` word is the child.
///
/// # Returns
/// Always `1`, the "handled" contact result.
///
/// # Side effects
/// Moves `actor`, applies the child code and writes the `+0x414` record.
///
/// # Safety
/// All three objects must be live and the child vtable slot `+0x3E8` callable.
///
/// # Confidence
/// medium - every call and offset is literal; the `+0x90` triple and the
/// signed code are only inferred to be position and animation from their use.
pub unsafe fn pokey_handle_child_contact_80afa680(actor: usize, other: usize, contact: usize) -> u32 {
    let mut position = GuestLocal::new([
        read_f32(other + 0x90),
        read_f32(other + 0x94),
        ro_f32(F_5500),
    ]);
    call2(D_EN_HITDAMAGE_EFFECT, actor as u32, position.as_mut_ptr() as u32);

    let child = platform::read_u32(contact + 4) as usize;
    let code = call1(vmethod(child, 0x60, 0x3E8), child as u32) as u8;
    call3(D_ACTOR_SLIDE_COMBO_SE, child as u32, code as i8 as u32, 0);
    let handle = call1(D_EN_COMBO_CALC_PL_STAR_CNT, child as u32);
    platform::in_frame(rel(0x80AF_B560u32), || pokey_set_death_info_from_child_80afb560(actor, child, handle));
    1
}

/// Second contact callback. The parent moves onto the other actor's position and takes its hit side
/// from the sign of the child's speed, and an up-coin effect is spawned at the contact. When the
/// other actor's count is zero the contact is recorded. Otherwise the score for the child's kind is
/// posted, the segments are respread with that count and the parent switches to its Damage state.
///
/// # Original
/// - Ghidra: `FUN_80afa720` at `0x80AFA720` (376 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80afa720_FUN_80afa720.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `other`: the actor that landed on it; its `+0x90`/`+0x94` is the pair
///   position and `+0x18` the contact count.
/// - `contact`: contact record; its `+4` word is the child and `+0x94` the
///   height used by the collision binder.
///
/// # Side effects
/// Moves `actor`, calls the class slot `+0x15C`, binds a collision, spawns
/// effect `0x800E20A0`, redistributes the slots and may switch state.
///
/// # Safety
/// All three objects must be live; the two class slots `+0x15C`/`+0xD4` and the
/// child slot `+0x6C` must be callable.
///
/// # Confidence
/// medium - the branch and every call are literal; the effect arguments and
/// the `+0x18` counter are inferred from their use.
pub unsafe fn pokey_handle_contact_with_up_coin_by_count_80afa720(actor: usize, other: usize, contact: usize) {
    let body = DBaseActor::at(actor);
    let child = platform::read_u32(contact + 4) as usize;
    let count = platform::read_i32(other + 0x18);
    // observed: `clz(0.0 <= speed) >> 5` is 1 only when the test fails.
    let side = if ro_f32(F_0_2) <= DBaseActor::at(child).speed().x() {
        0
    } else {
        1
    };

    let mut pair_position = GuestLocal::new([
        read_f32(other + 0x90),
        read_f32(other + 0x94),
        ro_f32(F_5500),
    ]);
    call2(
        D_EN_HITDAMAGE_EFFECT,
        actor as u32,
        pair_position.as_mut_ptr() as u32,
    );

    call1(vmethod(actor + DActor::OFFSET_VPTR, 0, 0x15C), actor as u32);

    let mut hit_position = GuestLocal::new([
        body.pos().x(),
        read_f32(contact + 0x94),
        body.pos().z(),
    ]);
    call5(
        D_ACTOR_MNG_CREATE_UP_COIN,
        platform::read_u32(PLAYER_MANAGER),
        hit_position.as_mut_ptr() as u32,
        side,
        1,
        0,
    );

    let manager = platform::read_u32(W103_DAT_8042A050);
    if count == 0 {
        let handle = call1(D_EN_COMBO_GET_DAMAGE_SCORE, (actor + 0x510) as u32);
        platform::in_frame(rel(0x80AF_B560u32), || pokey_set_death_info_from_child_80afb560(actor, child, handle));
    } else {
        let name = call1(vmethod(child, 0x60, 0x6C), child as u32) as usize;
        // `extsb r31,r0`, then `mr r6,r31`: the byte goes sign-extended.
        let kind = platform::read_u8(name) as i8 as i32 as u32;
        let handle = call1(D_EN_COMBO_GET_DAMAGE_SCORE, (actor + 0x510) as u32);
        call6_f64x2(
            D_SCORE_MNG_SCORE_SET,
            read_f32(W103_DAT_8042CC88) as f64,
            read_f32(W103_DAT_8042CC8C) as f64,
            manager,
            actor as u32,
            handle,
            kind,
        );
        platform::in_frame(rel(0x80AF_B670u32), || pokey_respread_segments_around_slot_80afb670(actor, child, count));
        call2(
            vmethod(actor + DActor::OFFSET_VPTR, 0, 0xD4),
            actor as u32,
            rel(STATE_DAMAGE) as u32,
        );
    }
}

/// Counts the live segments strictly below the given slot index.
///
/// # Original
/// - Ghidra: `FUN_80afad80` at `0x80AFAD80` (80 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afad80_FUN_80afad80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
/// - `index`: slot to stop at; the test starts at `index - 1`.
///
/// # Returns
/// The number of set bits in `+0x528` at slots `0..index - 1`.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the descending bit test and the bound are literal.
pub unsafe fn pokey_count_live_below_index_80afad80(actor: usize, index: i32) -> u32 {
    let sanbo = DaEnSanbo::at(actor);
    if index <= 0 {
        return 0;
    }
    let mask = sanbo.live_mask();
    let mut live = 0u32;
    let mut bit = 1u32.checked_shl((index - 1) as u32 & 63).unwrap_or(0);
    let mut remaining = index;
    while remaining != 0 {
        if mask & bit != 0 {
            live += 1;
        }
        bit = (bit as i32 >> 1) as u32;
        remaining -= 1;
    }
    live
}

/// Counts the live segments strictly above the given slot index; the last slot always gets zero.
///
/// # Original
/// - Ghidra: `FUN_80afadd0` at `0x80AFADD0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afadd0_FUN_80afadd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
/// - `index`: slot to start above.
///
/// # Returns
/// The number of set bits at slots `index + 1..+0x524 - 1`.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// high - the guard, the ascending bit test and the bound are literal.
pub unsafe fn pokey_count_live_above_index_80afadd0(actor: usize, index: i32) -> u32 {
    let sanbo = DaEnSanbo::at(actor);
    let count = sanbo.slot_count();
    if count - 1 <= index {
        return 0;
    }
    let mask = sanbo.live_mask();
    let start = index + 1;
    let mut live = 0u32;
    let mut bit = 1u32.wrapping_shl(start as u32);
    let mut remaining = count - start;
    while remaining != 0 {
        if mask & bit != 0 {
            live += 1;
        }
        bit <<= 1;
        remaining -= 1;
    }
    live
}

/// Counts the live segments between two slot indices, inclusive, walking down or up depending on
/// their order. Returns -1 when an index is out of range.
///
/// # Original
/// - Ghidra: `FUN_80afae30` at `0x80AFAE30` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afae30_FUN_80afae30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x524`/`+0x528`.
/// - `from`: first slot of the window.
/// - `to`: second slot of the window.
///
/// # Returns
/// The number of set bits in the window, or `-1` for an out-of-range index.
///
/// # Safety
/// `actor` must be readable.
///
/// # Confidence
/// medium - the span, the two sweeps and the `-1` result are literal; the
/// printed `&&` guard is a decompiler artefact that is flagged above.
pub unsafe fn pokey_count_live_in_range_80afae30(actor: usize, from: i32, to: i32) -> i32 {
    let sanbo = DaEnSanbo::at(actor);
    let count = sanbo.slot_count();
    if from < 0 && count <= from {
        return -1;
    }
    if to < 0 && count <= to {
        return -1;
    }

    let mask = sanbo.live_mask();
    let mut bit = 1u32.wrapping_shl(to as u32);
    let span = call1(ABS, from.wrapping_sub(to) as u32) as i32;
    let mut live = 0i32;
    let mut remaining = span + 1;
    if from < to {
        while remaining > 0 {
            if mask & bit != 0 {
                live += 1;
            }
            bit = (bit as i32 >> 1) as u32;
            remaining -= 1;
        }
    } else {
        while remaining > 0 {
            if mask & bit != 0 {
                live += 1;
            }
            bit <<= 1;
            remaining -= 1;
        }
    }
    live
}

/// Fills the default contact record for a state that is starting. It places an impact point above
/// the parent by the live count, plays the versus-hit effect when the mode is 0 or 1, runs the
/// breakdown sound and the combo counter, and stores the score handle, the side and the kind byte
/// 50.
///
/// # Original
/// - Ghidra: `FUN_80afb3d0` at `0x80AFB3D0` (392 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb3d0_FUN_80afb3d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
/// - `mode`: `0`/`1` also snap the built position through `0x800943D0`.
///
/// # Side effects
/// Reads the live-slot count, binds the manager, writes `+0x414..+0x432`.
///
/// # Safety
/// The actor, the manager pointer at `0x80429F10` and its `+0x154` field must
/// be valid.
///
/// # Confidence
/// medium - every store and call is literal; the export prints
/// `FUN_80afa480()` without its argument, so `actor` is passed back in
/// explicitly, and the two manager calls are untranslated.
pub unsafe fn da_en_sanbo_set_death_info_quake(actor: usize, mode: i32) {
    let en = DEn::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let count = pokey_count_live_segments_80afa480(actor);
    let mut position = GuestLocal::new([
        body.pos().x(),
        body.pos().y() + ro_f32(F_8) * count as f32,
        ro_f32(F_5500),
    ]);
    if mode == 0 || mode == 1 {
        call1(EFFECT_MANAGER_SET_VS_HIT_EFFECT, position.as_mut_ptr() as u32);
    }

    let engine = platform::read_u32(W103_DAT_80429F10) as usize;
    let field = platform::read_u32(engine + 0x154);
    call3(
        D_ENEMY_MNG_BREAKDOWN_SE,
        engine as u32,
        field,
        body.pos().addr,
    );
    call2(D_ENEMY_MNG_INC_QUAKE_COMBO_COUNT, engine as u32, 0);
    // observed 0x80AFB494: `+0x154` is read again, after the count went up.
    let field = platform::read_u32(platform::read_u32(W103_DAT_80429F10) as usize + 0x154);
    let handle = call2(D_EN_COMBO_GET_QUAKE_SCORE, (actor + 0x510) as u32, field);

    en.set_death_pending(1);
    // observed 0x80AFB4DC..0x80AFB500: `+0x414`/`+0x418` are zero words, while
    // `+0x41C` and `+0x420` are the main.dol words 0x8042C2D8 (-4.0) and
    // 0x8042C2D0 (-0.24375).
    en.set_death_speed_x(ro_f32(F_0_3));
    en.set_death_speed_y(ro_f32(F_0_4));
    en.set_death_fall_limit(f32::from_bits(platform::read_u32(DAT_8042C2D8)));
    en.set_death_accel(f32::from_bits(platform::read_u32(DAT_8042C2D0)));
    en.set_death_state(platform::read_u32(rel(W103_DAT_80B31680)));
    en.set_death_unk_428(handle);
    en.set_death_unk_42c(0xFFFF_FFFF);
    en.set_death_variant(act.facing());
    en.set_death_killer_slot((platform::read_u32(rel(W103_DAT_80B3168C)) >> 16) as u8);
}

/// Writes the contact record for a contact with a child. The side comes from the direction between
/// the parent and the child, and the kind byte is copied from the child's name.
///
/// # Original
/// - Ghidra: `FUN_80afb560` at `0x80AFB560` (260 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb560_FUN_80afb560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the record owner.
/// - `target`: the contacted actor; its class slot `+0x6C` names the record.
/// - `handle`: value stored at `+0x428`, taken from the caller's `+0x510`.
///
/// # Side effects
/// Writes `+0x414..+0x432`.
///
/// # Safety
/// Both actors must be live and the `target` vtable slot `+0x6C` callable.
///
/// # Confidence
/// medium - the call and all stores are literal; the `+0xD0` offsets and the
/// `+0x6C` byte are only inferred to be horizontal extent and name kind.
pub unsafe fn pokey_set_death_info_from_child_80afb560(actor: usize, target: usize, handle: u32) {
    let en = DEn::at(actor);
    let body = DBaseActor::at(actor);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (DBaseActor::at(target).pos().x() + DBaseActor::at(target).center_offset().x()) as f64,
    ) as u8;
    let name = call1(vmethod(target, 0x60, 0x6C), target as u32) as usize;

    en.set_death_pending(1);
    en.set_death_speed_x(ro_f32(F_0_2));
    en.set_death_speed_y(ro_f32(F_0_2));
    en.set_death_fall_limit(ro_f32(F_0_2));
    en.set_death_accel(ro_f32(F_0_2));
    en.set_death_state(platform::read_u32(rel(W103_DAT_80B316A8)));
    en.set_death_unk_428(handle);
    en.set_death_unk_42c(platform::read_u32(rel(W103_DAT_80B316B0)));
    en.set_death_variant(side);
    en.set_death_killer_slot(platform::read_u8(name));
}

/// Respreads the segments after a child lands on the parent. Live segments below the landing count
/// get a blend rate and the number of live segments under them; live segments above it get a rate
/// of zero; the segment at the count keeps the side value.
///
/// # Original
/// - Ghidra: `FUN_80afb670` at `0x80AFB670` (372 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb670_FUN_80afb670.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the parent that owns `+0x528`.
/// - `child`: the actor whose `+0xAC + +0xD0` supplies the second side test.
/// - `count`: the target slot number from the other actor's `+0x18`.
///
/// # Side effects
/// Calls the untranslated slot writers `0x80AFD500`/`0x80AFD550` on every live
/// child of kind `0x93`.
///
/// # Safety
/// The actor list must be well formed and both slot writers callable.
///
/// # Confidence
/// medium - the loop and the rate are literal; the export re-reads its first
/// two pointers through the `0x802DCD70` prologue thunk, which is modelled as
/// the two parameters, and the slot writers are untranslated.
pub unsafe fn pokey_respread_segments_around_slot_80afb670(actor: usize, child: usize, count: i32) {
    let sanbo = DaEnSanbo::at(actor);
    let body = DBaseActor::at(actor);
    let side = call2_f64_f64(
        D_ACTOR_GET_TRG_TO_SRC_DIR_MAIN,
        (body.pos().x() + body.center_offset().x()) as f64,
        (DBaseActor::at(child).pos().x() + DBaseActor::at(child).center_offset().x()) as f64,
    ) as u8;

    let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93
            && DaEnSanboEl::at(node).alive() != 0
        {
            let slot = (DaEnSanboEl::at(node).slot() as i32);
            if slot < count {
                let mut bit = 1u32;
                let mut live_before = -1i32;
                let mut index = 0i32;
                let mut remaining = count;
                while remaining > 0 {
                    if slot < index {
                        break;
                    }
                    // observed: `+0x528` is loaded on every pass (`0x80AFB730`).
                    if sanbo.live_mask() & bit != 0 {
                        live_before += 1;
                    }
                    bit <<= 1;
                    index += 1;
                    remaining -= 1;
                }
                let rate = ro_f32(F_1_25)
                    + ro_f32(F_0_25) * ((count - slot) - 1) as f32;
                call3_f64(
                    rel(W103_FN_80AFD500),
                    rate as f64,
                    node as u32,
                    live_before as u32,
                );
            } else if count < slot {
                call3_f64(
                    rel(W103_FN_80AFD500),
                    ro_f32(F_0_2) as f64,
                    node as u32,
                    0xFFFF_FFFF,
                );
            } else {
                call2(rel(W103_FN_80AFD550), node as u32, side as u32);
            }
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Returns 1 when every live child passes the damage-jump finish test, and 0 as soon as one live
/// child fails it. With no live children it returns 1.
///
/// # Original
/// - Ghidra: `FUN_80afb7f0` at `0x80AFB7F0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb7f0_FUN_80afb7f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` when a child answered the name test, `1` when none did.
///
/// # Safety
/// The actor list and the two class slots must be valid.
///
/// # Confidence
/// medium - the walk and both virtual calls are literal; the identity of the
/// `0x80B78048` BSS object is `// unknown:`.
pub unsafe fn pokey_are_all_live_children_jump_fin_80afb7f0(this: usize) -> u32 {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93
            && DaEnSanboEl::at(node).alive() != 0
        {
            let holder = DActorMultiState::at(node).state_mgr_addr();
            let object = call1(vmethod(DActorMultiState::at(node).state_mgr_addr() as usize, 0, 0x28), holder) as usize;
            let result = call2(
                vmethod(object, 0, 0x14),
                object as u32,
                rel(STATE_DAMAGE_JUMP_FIN) as u32,
            );
            if result == 0 {
                return 0;
            }
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    1
}

/// Returns 0 when any child segment is in the list and 1 when there is none.
///
/// # Original
/// - Ghidra: `FUN_80afb8a0` at `0x80AFB8A0` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb8a0_FUN_80afb8a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0` when at least one `0x93` actor is alive, `1` otherwise.
///
/// # Safety
/// The actor list must be well formed.
///
/// # Confidence
/// medium - the walk and the kind test are literal; the kind is `// inferred:`
/// to be `daEnSanboEl_c`.
pub unsafe fn pokey_has_no_child_segments_80afb8a0(this: usize) -> u32 {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93 {
            return 0;
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
    1
}

/// Sets a mark on every child segment. The meaning of the mark is not proven.
///
/// # Original
/// - Ghidra: `FUN_80afb8f0` at `0x80AFB8F0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb8f0_FUN_80afb8f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes `+0x5C4 = 1` on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - the walk and the store are literal; the flag role is
/// `// unknown:`.
pub unsafe fn pokey_set_child_model_index_1_80afb8f0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93 {
            DaEnSanboEl::at(node).set_model_index(1);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Resets the timer block of every child segment to its standard values: two timers at 24 and a
/// counter at zero.
///
/// # Original
/// - Ghidra: `FUN_80afb940` at `0x80AFB940` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb940_FUN_80afb940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the three words on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - the three literals are explicit; the timer role is `// inferred:`
/// from the matching update in [`da_en_sanbo_initialize_state_critical_die`].
pub unsafe fn pokey_reset_child_timers_80afb940(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93 {
            DaEnSanboEl::at(node).set_timer(0x18 as i32);
            DaEnSanboEl::at(node).set_timer_total((0x18) as i32);
            DaEnSanboEl::at(node).set_slot_latch(0);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Same as the child timer reset above; the export contains this identical copy.
///
/// # Original
/// - Ghidra: `FUN_80afb9a0` at `0x80AFB9A0` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afb9a0_FUN_80afb9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the three timer words on every matching actor.
///
/// # Safety
/// The actor list must be well formed and every actor writable.
///
/// # Confidence
/// medium - identical to [`pokey_reset_child_timers_80afb940`]; the duplicate exists in the export.
pub unsafe fn pokey_reset_child_timers_alt_80afb9a0(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93 {
            DaEnSanboEl::at(node).set_timer(0x18 as i32);
            DaEnSanboEl::at(node).set_timer_total((0x18) as i32);
            DaEnSanboEl::at(node).set_slot_latch(0);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Calls the first per-frame hook of every live child segment.
///
/// # Original
/// - Ghidra: `FUN_80afba00` at `0x80AFBA00` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afba00_FUN_80afba00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One virtual call per matching actor.
///
/// # Safety
/// The actor list and the `+0x60` vtable of every child must be valid.
///
/// # Confidence
/// medium - the walk and the slot offset are literal; the slot role is
/// `// unknown:`.
pub unsafe fn pokey_call_child_hook_98_80afba00(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93
            && DaEnSanboEl::at(node).alive() != 0
        {
            call1(vmethod(node, 0x60, 0x98), node as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Calls the second per-frame hook of every live child segment.
///
/// # Original
/// - Ghidra: `FUN_80afba70` at `0x80AFBA70` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afba70_FUN_80afba70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One virtual call per matching actor.
///
/// # Safety
/// The actor list and the `+0x60` vtable of every child must be valid.
///
/// # Confidence
/// medium - the walk and the slot offset are literal; the slot role is
/// `// unknown:`.
pub unsafe fn pokey_call_child_hook_9c_80afba70(this: usize) {
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, this as u32) as usize;
    while node != 0 {
        if FBase::at(node).profile_name() == 0x93
            && DaEnSanboEl::at(node).alive() != 0
        {
            call1(vmethod(node, 0x60, 0x9C), node as u32);
        }
        node = call1(W103_FN_801625D0, node as u32) as usize;
    }
}

/// Refreshes the sand emitter. When more than one segment is live, it emits the sand effect at the
/// parent's position raised by eight units per live segment, and sets the emitter scale from a
/// table entry chosen by the live count.
///
/// # Original
/// - Ghidra: `FUN_80afbae0` at `0x80AFBAE0` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afbae0_FUN_80afbae0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the sanbo parent.
///
/// # Side effects
/// Spawns `Wm_en_sanbospillsand` and writes the holder's scale.
///
/// # Safety
/// The `+0x6D4` holder and its two virtual slots must be valid; the count must
/// index inside the eleven-entry `0x80B316D8` table for a meaningful scale.
///
/// # Confidence
/// medium - every call, offset and table index is literal; the export prints
/// `FUN_80afa480()` without its argument, so `actor` is passed back in.
pub unsafe fn pokey_update_sand_emitter_80afbae0(actor: usize) {
    let sanbo = DaEnSanbo::at(actor);
    let body = DBaseActor::at(actor);
    let count = crate::platform::call1(crate::platform::rel(0x80AF_A480usize), actor as u32);
    if (count as i32) <= 1 {
        return;
    }

    let mut position = GuestLocal::at_frame(
        0x14,
        [
            body.pos().x(),
            body.pos().y() + ro_f32(F_8) * count as f32,
            ro_f32(F_5500),
        ],
    );
    let holder = sanbo.sand_emitter_addr() as usize;
    let vtable = platform::read_u32(holder) as usize;
    call6(
        platform::read_u32(vtable + vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize,
        holder as u32,
        rel(STR_WM_EN_SANBOSPILLSAND) as u32,
        0,
        position.as_mut_ptr() as u32,
        0,
        0,
    );

    let mut scale = GuestLocal::at_frame(
        8,
        [
            ro_f32(F_1),
            read_f32((rel(F_0_5) as u32).wrapping_add(count << 2) as usize),
            ro_f32(F_1),
        ],
    );
    call4(
        platform::read_u32(
            platform::read_u32(holder) as usize + vslot::M_EF_LEVEL_EFFECT_SET_VECTOR_80,
        ) as usize,
        holder as u32,
        scale.as_mut_ptr() as u32,
        0,
        3,
    );
}

/// Releases an object: it destroys the object, frees its storage when the count argument is
/// positive, and returns the same pointer.
///
/// # Original
/// - Ghidra: `FUN_80afc810` at `0x80AFC810` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc810_FUN_80afc810.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: object to detach, or `0` for a no-op.
/// - `count`: only a positive value triggers the free.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, for a positive `count`, `0x802B9280`.
///
/// # Safety
/// `actor` must be a live object when non-zero.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_sanbo_destruct(actor: usize, count: u32) -> usize {
    if actor != 0 {
        call2(S_STATE_ID_DT, actor as u32, 0);
        if (count as i32) > 0 {
            call1(DL, actor as u32);
        }
    }
    actor
}

/// Forwards a call to the first object's embedded interface, passing the second argument twice and
/// the first object last.
///
/// # Original
/// - Ghidra: `FUN_80afc930` at `0x80AFC930` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc930_FUN_80afc930.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: duplicated into the first two visible slots.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The callee adjusts `r12`; `interface_call` models the embedded descriptor.
///
/// # Confidence
/// medium - the three-argument call is literal and `interface_call` models the hidden `r12` value.
pub unsafe fn s_f_state_id_da_en_sanbo_execute_state(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards a call to the first object's embedded interface through a different slot, passing the
/// second argument twice and the first object last.
///
/// # Original
/// - Ghidra: `FUN_80afc960` at `0x80AFC960` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80afc960_FUN_80afc960.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: duplicated into the first two visible slots.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// The callee adjusts `r12`; `interface_call` models the embedded descriptor.
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_sanbo_execute_state`]; `interface_call` models the hidden `r12` value.
pub unsafe fn s_f_state_id_da_en_sanbo_finalize_state(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
