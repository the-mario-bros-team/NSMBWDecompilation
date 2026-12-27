//! `daIntermittent_c`: 30 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SResLookupEntryS;
use crate::game::layouts::{DActor, DActorState, DBaseActor, DCc, DCcStageFieldsS, DaIntermittent, FBase, SActorListNodeS, SIntermittentSlotS};
use crate::game::bases::*;


/// Resets every ring slot and re-creates the `Wm_ob_spillarsign01` effect.
///
/// Clears the ten records, the live count and the cached height, sets the
/// countdown to `0x3C`, restores the actor's height fields at `+0xE0`/`+0x530`,
/// and spawns the sign at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80695830` at `0x80695830` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695830_FUN_80695830.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears 30 words of the ring, releases the `+0x129C` effect, and spawns
/// `Wm_ob_spillarsign01` at `+0xAC`.
///
/// # Safety
/// `actor` must be live and its `+0x129C` effect object valid.
///
/// # Confidence
/// high - the loop bound, the constant stores and the spawn call are literal.
pub unsafe fn da_intermittent_initialize_state_appear(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let intermittent = DaIntermittent::at(actor);
    actor_method0(actor, 0x98);
    abi_call1!(0x800D_AED0, actor + DaIntermittent::OFFSET_UNK_129C);

    intermittent.set_unk_544(0);
    let zero = platform::read_u32(crate::platform::rel(0x807C_9E90));
    let maximum = platform::read_u32(crate::platform::rel(0x807C_9E94));
    for index in 0..10usize {
        let slot = actor + DaIntermittent::OFFSET_UNK_548 + index * 0x154;
        SIntermittentSlotS::at(slot).set_unk_0(0);
        crate::game::layouts::RecDaIntermittentInitializeStateAppearSlot::at(slot as usize).set_age( zero);
        crate::game::layouts::RecDaIntermittentInitializeStateAppearSlot::at(slot as usize).set_limit( maximum);
    }

    base_actor.scale().set_y(platform::read_f32(crate::platform::rel(0x807C_9E90)));
    intermittent.set_unk_530(platform::read_f32(crate::platform::rel(0x807C_9E90)));
    crate::game::layouts::RecDaIntermittentInitializeStateAppearActor::at(actor as usize).set_unk_534( 0x3C);

    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_07B4u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Releases the `+0x129C` effect and runs the base-class virtual `+0x9C`.
///
/// # Original
/// - Ghidra: `FUN_80695990` at `0x80695990` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695990_FUN_80695990.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Frees the `+0x129C` effect object and calls the actor virtual.
///
/// # Safety
/// `actor` and the effect object must be live.
///
/// # Confidence
/// high - two calls, both explicit.
pub unsafe fn da_intermittent_finalize_state_wait(actor: usize) {
    abi_call1!(0x800D_AE80, actor + DaIntermittent::OFFSET_UNK_129C);
    actor_method0(actor, 0x9C);
}

/// Counts down the sign timer and updates or retires the sign effect.
///
/// `+0x534` is decremented. On reaching zero the actor switches to the
/// `0x8082B2A0` state; while it is in `1..0x3C` the sign is redrawn and, on the
/// first frame, a `0x307` event and one `Wm_ob_spillarsign01` burst are fired.
///
/// # Original
/// - Ghidra: `FUN_80695a20` at `0x80695A20` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695a20_FUN_80695a20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x534`, fires the `+0x394` state switch, the `0x307` event and the
/// `Wm_ob_spillarsign02` spawn.
///
/// # Safety
/// `actor`, `+0x394` and the `+0x1548` interface must be live.
///
/// # Confidence
/// high - the three-way timer split, event id and strings are literal.
pub unsafe fn da_intermittent_execute_state_wait(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let base_actor = DBaseActor::at(actor);
    let remaining = intermittent.unk_534() - 1;
    intermittent.set_unk_534(remaining);

    if remaining < 1 {
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_B2A0));
        return;
    }
    if remaining >= 0x3D {
        return;
    }

    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    if remaining == 0x3C {
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_07B4u32),
            0,
            position.as_mut_ptr() as u32,
            0,
            0
        );

        // unknown: 0x80198C30 raises one event (id 0x307) at the actor
        // position; it consumes the 40-byte sample built by 0x8006A4B0.
        let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x307,
            sample.as_mut_ptr() as u32,
            0
        );
    }

    let vtable = intermittent.unk_1548() as usize;
    let spawn = platform::read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        spawn,
        actor + DaIntermittent::OFFSET_UNK_1548,
        crate::platform::rel(0x807F_07C8u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Binds the `sandpillar` clip and the `sandpillar_end` animation.
///
/// The clip is fetched by name at `+0x430` and bound at `+0x434`; the end
/// animation is bound at `+0x460`. Both start at rate `0x807C9E90`, and the
/// record at `+0x538..+0x540` is seeded from `0x807C9E9C`/`0x807C9EA0`.
///
/// # Original
/// - Ghidra: `FUN_80695b20` at `0x80695B20` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695b20_FUN_80695b20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor with resource accessor at `+0x3EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds two NW4R animations and writes four floats.
///
/// # Safety
/// `actor` and its resource container must be live.
///
/// # Confidence
/// high - both strings, the binding calls and the four stores are literal.
pub unsafe fn da_intermittent_initialize_state_splush_begin(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let clip = abi_call2!(0x8023_A270, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0764u32));
    intermittent.set_unk_430(clip);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DaIntermittent::OFFSET_UNK_434,
        actor + DaIntermittent::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + DaIntermittent::OFFSET_UNK_3F0) as u32,
        (actor + DaIntermittent::OFFSET_UNK_434) as u32,
    );

    let end_anim = abi_call2!(0x8023_A190, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0770u32));
    let mut end_slot = crate::platform::GuestLocal::new( [end_anim]);
    abi_call5!(
        0x8016_5FD0,
        actor + DaIntermittent::OFFSET_UNK_460,
        actor + DaIntermittent::OFFSET_UNK_3F0,
        end_slot.as_mut_ptr() as u32,
        0,
        1
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_9E90)),
        (actor + DaIntermittent::OFFSET_UNK_460) as u32,
        0,
    );
    call_f32_u32x2(
        0x8016_62F0,
        platform::read_f32(crate::platform::rel(0x807C_9E90)),
        (actor + DaIntermittent::OFFSET_UNK_460) as u32,
        0,
    );

    intermittent.set_unk_540(platform::read_f32(crate::platform::rel(0x807C_9E9C)));
    DBaseActor::at(actor).scale().set_y(platform::read_f32(crate::platform::rel(0x807C_9E90)));
    intermittent.set_unk_53c(platform::read_f32(crate::platform::rel(0x807C_9EA0)));
    intermittent.set_unk_538(platform::read_f32(crate::platform::rel(0x807C_9E9C)));
}

/// Advances the sign climb and spawns the two sand-pillar effects.
///
/// Refreshes the `+0x434` holder, fires the `0x308` event, spawns
/// `Wm_ob_sandpillar01/02` at `+0x1290`, steps the climb with
/// [`sand_pillar_step_sign_size`], adds `+0x538` to `+0xE0` and clamps it at `0x807C9E98`.
/// Crossing the first threshold arms `+0x540`; reaching the top switches to
/// the `0x8082B2E0` state.
///
/// # Original
/// - Ghidra: `FUN_80695c20` at `0x80695C20` (412 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695c20_FUN_80695c20.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `Wm_ob_sandpillar0*` spawns, one `0x308` event, and the climb fields
/// `+0xE0`/`+0x538`/`+0x540`.
///
/// # Safety
/// `actor`, `+0x434`, `+0x12F8`, `+0x1420` and `+0x1548` must be live.
///
/// # Confidence
/// medium - all calls and offsets are literal; the GQR prologue makes the
/// exact float/double conversions unprovable, and the effect roles are
/// inferred from their names.
pub unsafe fn da_intermittent_execute_state_splush_begin(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let intermittent = DaIntermittent::at(actor);
    vmethod0(actor + DaIntermittent::OFFSET_UNK_434, 0x14);

    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_9F10)),
    ]);
    let vtable = intermittent.unk_1548() as usize;
    let spawn = platform::read_u32(vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        spawn,
        actor + DaIntermittent::OFFSET_UNK_1548,
        crate::platform::rel(0x807F_07C8u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    // unknown: 0x80199390 raises one event (id 0x308) and takes the actor's
    // first word as its context argument.
    let mut sample = crate::platform::GuestLocal::new( [0u8; 40]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x308,
        FBase::at(actor).id(),
        sample.as_mut_ptr() as u32,
        0
    );

    let first_vtable = intermittent.unk_12f8() as usize;
    let first_spawn = platform::read_u32(first_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        first_spawn,
        actor + DaIntermittent::OFFSET_UNK_12F8,
        crate::platform::rel(0x807F_0A70u32),
        0,
        actor + DaIntermittent::OFFSET_UNK_1290,
        0,
        0
    );
    let second_vtable = intermittent.unk_1420() as usize;
    let second_spawn = platform::read_u32(second_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
    abi_call6!(
        second_spawn,
        actor + DaIntermittent::OFFSET_UNK_1420,
        crate::platform::rel(0x807F_0A5Cu32),
        0,
        actor + DaIntermittent::OFFSET_UNK_1290,
        0,
        0
    );

    sand_pillar_step_sign_size(actor);

    let height = base_actor.scale().y() + intermittent.unk_538();
    base_actor.scale().set_y(height);
    let ceiling = platform::read_f32(crate::platform::rel(0x807C_9E98));
    if height < ceiling {
        if platform::read_f32(crate::platform::rel(0x807C_9F34)) * ceiling <= height {
            intermittent.set_unk_540(platform::read_f32(crate::platform::rel(0x807C_9F38)) * platform::read_f32(crate::platform::rel(0x807C_9E9C)));
        }
    } else {
        base_actor.scale().set_y(ceiling);
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_B2E0));
    }
}

/// Binds the `sandpillar_end` clip into the `+0x434` holder.
///
/// This is the shorter sibling of [`da_intermittent_initialize_state_splush_begin`]: it reuses the existing
/// model at `+0x3F0`, fetches `sandpillar_end` at `+0x430`, binds it, sets the
/// blend time and starts the `+0x460` animation.
///
/// # Original
/// - Ghidra: `FUN_80696050` at `0x80696050` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696050_FUN_80696050.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds `+0x434` and restarts `+0x460`.
///
/// # Safety
/// `actor` and its resource container must be live.
///
/// # Confidence
/// high - the string, the binding call and both start calls are literal.
pub unsafe fn da_intermittent_initialize_state_splush_end(actor: usize) {
    let clip = abi_call2!(0x8023_A270, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0770u32));
    DaIntermittent::at(actor).set_unk_430(clip);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + DaIntermittent::OFFSET_UNK_434,
        actor + DaIntermittent::OFFSET_UNK_3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + DaIntermittent::OFFSET_UNK_3F0) as u32,
        (actor + DaIntermittent::OFFSET_UNK_434) as u32,
    );
    call_f32_u32x2(
        0x8016_6310,
        platform::read_f32(crate::platform::rel(0x807C_9F00)),
        (actor + DaIntermittent::OFFSET_UNK_460) as u32,
        0,
    );
}

/// Advances the sign animation and either respawns it or retires the actor.
///
/// When the `+0x460` animation has finished the ten-slot ring is released and
/// the actor switches to `0x8082B260`; a finished `+0x434` clip releases the
/// `+0x129C` effect and runs the base `+0x98` virtual; otherwise, while the
/// clip progress is below `0x807C9F40`, the two `Wm_ob_sandpillar` effects are
/// refreshed.
///
/// # Original
/// - Ghidra: `FUN_806960f0` at `0x806960F0` (472 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806960f0_FUN_806960f0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases the ring, calls the base virtual, or spawns both sand bursts.
///
/// # Safety
/// `actor`, its animations and the two effect interfaces must be live.
///
/// # Confidence
/// medium - the branch skeleton and every call are literal; the animation
/// return values are printed as doubles and the slot release is delegated to
/// the untranslated `0x806954C0`.
pub unsafe fn da_intermittent_execute_state_splush_end(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    call_u32x2_f32(0x8016_62E0, (actor + DaIntermittent::OFFSET_UNK_460) as u32, 0);
    vmethod0(actor + DaIntermittent::OFFSET_UNK_434, 0x14);
    vmethod0(actor + DaIntermittent::OFFSET_UNK_460, 0x14);

    if abi_call2!(0x8016_6320, actor + DaIntermittent::OFFSET_UNK_460, 0) != 0 {
        // unknown: 0x806954C0 releases every live ring slot; it is not
        // translated in this pass.
        abi_call1!(crate::platform::rel(0x8069_54C0), actor);

        intermittent.set_unk_544(0);
        let zero = platform::read_u32(crate::platform::rel(0x807C_9E90));
        let maximum = platform::read_u32(crate::platform::rel(0x807C_9E94));
        for index in 0..10usize {
            let slot = actor + DaIntermittent::OFFSET_UNK_548 + index * 0x154;
            SIntermittentSlotS::at(slot).set_unk_0(0);
            crate::game::layouts::RecDaIntermittentExecuteStateSplushEndSlot::at(slot as usize).set_age( zero);
            crate::game::layouts::RecDaIntermittentExecuteStateSplushEndSlot::at(slot as usize).set_limit( maximum);
        }
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_B260));
        return;
    }

    if call_f32_u32x2(
        0x8016_6330,
        platform::read_f32(crate::platform::rel(0x807C_9F3C)),
        (actor + DaIntermittent::OFFSET_UNK_460) as u32,
        0,
    ) != 0
    {
        actor_method0(actor, 0x98);
        abi_call1!(0x800D_AED0, actor + DaIntermittent::OFFSET_UNK_129C);
        return;
    }

    let progress = call_u32x2_f32(0x8016_62E0, (actor + DaIntermittent::OFFSET_UNK_460) as u32, 0);
    if progress < platform::read_f32(crate::platform::rel(0x807C_9F40)) {
        let first_vtable = intermittent.unk_12f8() as usize;
        let first_spawn = platform::read_u32(first_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
        abi_call6!(
            first_spawn,
            actor + DaIntermittent::OFFSET_UNK_12F8,
            crate::platform::rel(0x807F_0A70u32),
            0,
            actor + DaIntermittent::OFFSET_UNK_1290,
            0,
            0
        );
        let second_vtable = intermittent.unk_1420() as usize;
        let second_spawn = platform::read_u32(second_vtable + crate::game::vslot::M_EF_LEVEL_EFFECT_CREATE_EFFECT) as usize;
        abi_call6!(
            second_spawn,
            actor + DaIntermittent::OFFSET_UNK_1420,
            crate::platform::rel(0x807F_0A5Cu32),
            0,
            actor + DaIntermittent::OFFSET_UNK_1290,
            0,
            0
        );
    }
}

// ---------------------------------------------------------------------------
// Wave 156: the 584-to-576-byte band (0x80695E00..0x807C22C0)
// ---------------------------------------------------------------------------

/// Advances the `daIntermittent_c` Splush climb and steps its phase word.
///
/// Re-commits the `+0x434` clip, re-emits the two `Wm_ob_sandpillar` effects and
/// the `Wm_ob_spillarsign02` effect, fires SE `0x308`, integrates the climb
/// speed through [`sand_pillar_step_sign_size`], adds it to the height `+0xE0`, applies the two
/// `0.95`-crossing limit rules and runs the two-state phase word `+0x360`.
///
/// # Original
/// - Ghidra: `FUN_80695e00` at `0x80695E00` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695e00_FUN_80695e00.c`
///
/// # Arguments
/// * `actor` - the `daIntermittent_c` sand pillar; clip holder `+0x434`,
///   effect holders `+0x12F8`/`+0x1420`/`+0x1548`, effect anchor `+0x1290`,
///   height `+0xE0`, speed `+0x538`, acceleration `+0x53C`, limit `+0x540`,
///   phase `+0x360`, countdown `+0x534`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three named element emissions, one positional event through the sound
/// manager, the climb stores, and - only on the `+0x360 == 2` arm - a state
/// record dispatch through `+0x394`'s `+0x18` slot.
///
/// # Safety
/// `+0x434`, `+0x12F8`, `+0x1420`, `+0x1548` and `+0x394` must expose valid
/// vtables, and the manager cell `0x80429D60` must hold a live sound manager.
///
/// # Confidence
/// high - all 146 words decode; the only soft spot (the `flag` local the export
/// prints as an uninitialised `bool`) is the `li r4,0`/`li r4,1` pair at
/// `0x80695F2C`/`0x80695F54`, so the body has exactly one parameter.
pub unsafe fn da_intermittent_execute_state_splush(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let intermittent = DaIntermittent::at(actor);
    let actor_view = DActor::at(actor);
    vmethod0(actor + DaIntermittent::OFFSET_UNK_434, 0x14);

    // The element `+0xA0` slot emits (name, 0, position, 0, 0).
    vmethod5(actor + DaIntermittent::OFFSET_UNK_12F8, 0xA0, crate::platform::rel(0x807F_0A70), 0, (actor + DaIntermittent::OFFSET_UNK_1290) as u32, 0, 0);
    vmethod5(actor + DaIntermittent::OFFSET_UNK_1420, 0xA0, crate::platform::rel(0x807F_0A5C), 0, (actor + DaIntermittent::OFFSET_UNK_1290) as u32, 0, 0);

    // observed: the sign effect gets (x, y, 5500.0) built on the stack; z of the
    // actor is replaced by `*(f32*)0x807C9F10`.
    let mut sign_pos = crate::platform::GuestLocal::new( [0u32; 3]);
    sign_pos[0] = crate::game::layouts::RecDaIntermittentExecuteStateSplushActor::at(actor as usize).pos();
    sign_pos[1] = crate::game::layouts::RecDaIntermittentExecuteStateSplushActor::at(actor as usize).unk_b0();
    sign_pos[2] = platform::read_u32(crate::platform::rel(0x807C_9F10));
    vmethod5(
        actor + DaIntermittent::OFFSET_UNK_1548,
        0xA0,
        crate::platform::rel(0x807F_07C8),
        0,
        sign_pos.as_ptr() as u32,
        0,
        0,
    );

    // A 40-byte positional sample built from the actor position, then the
    // five-argument spawn `da_intermittent_execute_state_splush_begin` also uses for id `0x308`.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 10]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x308,
        FBase::at(actor).id(),
        sample.as_ptr() as u32,
        0
    );

    // Both values are read before the integrator and reused after it.
    let old_height = base_actor.scale().y();
    let old_speed = intermittent.unk_538();
    sand_pillar_step_sign_size(actor);

    let mut flag = false;
    let speed = intermittent.unk_538();
    base_actor.scale().set_y(old_height + speed);

    if speed == 0.0 {
        // observed: `0x807C9E9C` is 0.017f.
        if old_speed > 0.0 {
            intermittent.set_unk_540(-platform::read_f32(crate::platform::rel(0x807C_9E9C)));
            flag = true;
        } else if old_speed < 0.0 {
            intermittent.set_unk_540(platform::read_f32(crate::platform::rel(0x807C_9E9C)));
        }
    }

    // observed: `0x807C9E98` is 0.95f. The two arms are the upward and the
    // downward crossing, not a clamp; the else of the outer test is the
    // upward crossing, exactly as `0x80695FC8..0x8069600C` encodes it.
    let height = base_actor.scale().y();
    let threshold = platform::read_f32(crate::platform::rel(0x807C_9E98));
    if threshold <= old_height || height < threshold {
        if threshold < old_height && height <= threshold {
            intermittent.set_unk_540(0.0);
        }
    } else {
        intermittent.set_unk_540(0.0);
    }

    let phase = actor_view.action_state();
    if phase == 1 {
        let left = intermittent.unk_534() - 1;
        intermittent.set_unk_534(left);
        if left == 0 {
            actor_view.set_action_state(2);
        }
    } else if phase == 2 && flag {
        // `0x8082B320` is this REL's BSS: an opaque 0x40-byte state record
        // whose address is the argument.
        vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_B320));
    }
}


/// Loads the `sandpillar` model, its clip and the `sandpillar_end` animation.
///
/// # Original
/// `FUN_80694A70`, `0x80694a70`, 324 bytes,
/// `work/ghidra/rel-d_basesNP/export/80694a70_FUN_80694a70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_sandpillar_807f0764` from `s_g3d_sandpillar_brres_807f074c`,
/// stores the container at `+0x3EC`, binds the model at `+0x3F0` with priority
/// `0x32C`, creates the clip at `+0x430`, binds it at `+0x434`, then creates
/// the `s_sandpillar_end_807f0770` animation at `+0x460`, applies it through
/// vtable slot `+0x18` and calls `0x80166340`.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - all three strings and every binding are explicit.
pub unsafe fn sand_pillar_load_model(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaIntermittent::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_0764u32),
        crate::platform::rel(0x807F_074Cu32)
    );
    intermittent.set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0764u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaIntermittent::OFFSET_UNK_3F0,
        model_binding.as_mut_ptr() as u32,
        actor + DaIntermittent::OFFSET_UNK_3D0,
        0x32C,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaIntermittent::OFFSET_UNK_3F0);

    let clip = abi_call2!(0x8023_A270, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0764u32));
    intermittent.set_unk_430(clip);
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + DaIntermittent::OFFSET_UNK_434,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaIntermittent::OFFSET_UNK_3D0,
        0,
        1
    );

    let end_anim = abi_call2!(0x8023_A190, actor + DaIntermittent::OFFSET_UNK_3EC, crate::platform::rel(0x807F_0770u32));
    let mut anim_binding = crate::platform::GuestLocal::new( [model]);
    let mut anim_source = crate::platform::GuestLocal::new( [end_anim]);
    abi_call6!(
        0x8016_5C30,
        actor + DaIntermittent::OFFSET_UNK_460,
        anim_binding.as_mut_ptr() as u32,
        anim_source.as_mut_ptr() as u32,
        actor + DaIntermittent::OFFSET_UNK_3D0,
        0,
        1
    );
    vmethod1(actor + DaIntermittent::OFFSET_UNK_3F0, 0x18, (actor + DaIntermittent::OFFSET_UNK_460) as u32);
    abi_call3!(0x8016_6340, actor + DaIntermittent::OFFSET_UNK_460, 0, 0);
    abi_call1!(0x8006_90E0, actor + DaIntermittent::OFFSET_UNK_3D0);
}

/// Allocates `0x1678` bytes and constructs an unnamed actor with a ten-entry
/// callback table, a two-stage helper chain and three clip blocks.
///
/// # Original
/// `FUN_80694640`, `0x80694640`, 384 bytes,
/// `work/ghidra/rel-d_basesNP/export/80694640_FUN_80694640.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Writes the vtable `0x807F07E0` at `+0x60`, builds the helper pair at
/// `+0x434`/`+0x460`, initialises `0x8008C200` at `+0x48C`, copies
/// `DAT_807c9e90` to `+0x530`, builds the `0x154`-stride callback table at
/// `+0x548` (10 entries, `0x806947C0`/`0x80694860`), initialises
/// `0x800DB450` at `+0x129C`, and creates the three clip/transform blocks at
/// `+0x12F8`, `+0x1420` and `+0x1548`.
///
/// # Safety
/// The allocator, base constructor, table builder and helpers must be ready.
///
/// # Confidence
/// high - every table, vtable and block is explicit; the class name is
/// `// unknown:`.
pub unsafe fn da_intermittent_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x1678) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x807F_07E0));
        abi_call1!(0x8006_9020, object + DaIntermittent::OFFSET_UNK_3D0);
        DaIntermittent::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaIntermittent::OFFSET_UNK_3F0);
        DaIntermittent::at(object as usize).set_unk_430(0);
        DaIntermittent::at(object as usize).set_unk_434(0x8032_95D8);
        DaIntermittent::at(object as usize).set_unk_438(0);
        DaIntermittent::at(object as usize).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, object + DaIntermittent::OFFSET_UNK_440);
        DaIntermittent::at(object as usize).set_unk_434(0x8032_9578);
        DaIntermittent::at(object as usize).set_unk_45c(0);
        DaIntermittent::at(object as usize).set_unk_460(0x8032_95D8);
        DaIntermittent::at(object as usize).set_unk_464(0);
        DaIntermittent::at(object as usize).set_unk_468(0);
        abi_call1!(0x8016_A5E0, object + DaIntermittent::OFFSET_UNK_46C);
        DaIntermittent::at(object as usize).set_unk_460(0x8032_9518);
        DaIntermittent::at(object as usize).set_unk_488(0);
        abi_call1!(0x8008_C200, object + DaIntermittent::OFFSET_UNK_48C);
        crate::game::layouts::RecDaIntermittentCClassInitObject::at(object as usize).set_unk_530( platform::read_u32(crate::platform::rel(0x807C_9E90)));
        DaIntermittent::at(object as usize).set_unk_544(0);
        abi_call5!(
            0x802D_C9A0,
            object + DaIntermittent::OFFSET_UNK_548,
            crate::platform::rel(0x8069_47C0u32),
            crate::platform::rel(0x8069_4860u32),
            0x154,
            10
        );
        abi_call1!(0x800D_B450, object + DaIntermittent::OFFSET_UNK_129C);
        abi_call1!(0x802D_7AA0, object + DaIntermittent::OFFSET_UNK_12F8);
        DaIntermittent::at(object as usize).set_unk_12f8(0x8032_9958);
        DaIntermittent::at(object as usize).set_unk_140c(0);
        DaIntermittent::at(object as usize).set_unk_1410(0);
        DaIntermittent::at(object as usize).set_unk_1414(0);
        DaIntermittent::at(object as usize).set_unk_1415(0);
        DaIntermittent::at(object as usize).set_unk_1418(0);
        DaIntermittent::at(object as usize).set_unk_141c(0);
        abi_call1!(0x802D_7AA0, object + DaIntermittent::OFFSET_UNK_1420);
        DaIntermittent::at(object as usize).set_unk_1420(0x8032_9958);
        DaIntermittent::at(object as usize).set_unk_1534(0);
        DaIntermittent::at(object as usize).set_unk_1538(0);
        DaIntermittent::at(object as usize).set_unk_153c(0);
        DaIntermittent::at(object as usize).set_unk_153d(0);
        DaIntermittent::at(object as usize).set_unk_1540(0);
        DaIntermittent::at(object as usize).set_unk_1544(0);
        abi_call1!(0x802D_7AA0, object + DaIntermittent::OFFSET_UNK_1548);
        DaIntermittent::at(object as usize).set_unk_1548(0x8032_9958);
        DaIntermittent::at(object as usize).set_unk_165c(0);
        DaIntermittent::at(object as usize).set_unk_1660(0);
        DaIntermittent::at(object as usize).set_unk_1664(0);
        DaIntermittent::at(object as usize).set_unk_1665(0);
        DaIntermittent::at(object as usize).set_unk_1668(0);
        DaIntermittent::at(object as usize).set_unk_166c(0);
    }
    object
}

/// Tears down the sub-object at `+0x1C` and optionally frees the owner.
///
/// # Original
/// - Ghidra: `FUN_80694860` at `0x80694860` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694860_FUN_80694860.c`
///
/// # Arguments
/// - `owner`: object owning the sub-object, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// Installs the sub-vtable `0x80329958` at `+0x1C`, runs `0x8016D4B0` and
/// `0x802D7B20` on it, then `0x802B9280(owner)` for `free > 0`.
///
/// # Safety
/// `owner` must be live or `0`; the sub-object must be constructed.
///
/// # Confidence
/// high - the vtable constant, both destructor calls and the free are
/// literal; the C's second null test on `owner + 0x1C` is always true.
pub unsafe fn sand_pillar_teardown_sub_object(owner: usize, free: i32) -> usize {
    if owner != 0 {
        let part = owner + 0x1C;
        platform::write_u32(part, 0x8032_9958);
        abi_call1!(0x8016_D4B0, part);
        abi_call2!(0x802D_7B20, part, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Destroys an object through `0x800DAE00` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806948F0` at `0x806948F0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806948f0_FUN_806948f0.c`
///
/// # Arguments
/// - `owner`: object to tear down, or `0`.
/// - `free`: when greater than zero the storage is released too.
///
/// # Returns
/// `owner`, as the C does.
///
/// # Side effects
/// `0x800DAE00(owner, 0)` and, for `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be live or `0`; `free` must match the allocation state.
///
/// # Confidence
/// high - the guard, destructor call and free are literal.
pub unsafe fn sand_pillar_destroy_object(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x800D_AE00, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

// ---------------------------------------------------------------------------
// Wave 88: sand-pillar actor and its release/RTTI neighbours (0x8069 bucket)
//
// The actor at `0x80694A70..0x806960F0` loads `g3d/sandpillar.brres` and owns
// a ten-entry record ring at `+0x548` (stride `0x154`). Each record keeps the
// target actor pointer at `+0x00`, the cached position at `+0x04`/`+0x08`, a
// timer at `+0x0C` and its maximum at `+0x10`; `+0x544` counts the live
// entries. The same object also drives a "spillar" sign model and two sand
// burst effects. The class name never appears in the exports, so it stays
// `// inferred:` throughout.
//
// The remaining bodies in this section are shared infrastructure that the
// bucket reuses: seven identical two-argument release wrappers and seven
// twelve-byte RTTI/name getters.
// ---------------------------------------------------------------------------

/// Rebuilds the model transform from the actor position and rotation.
///
/// Copies the position at `+0xAC..+0xB4` and the three `s16` angles at
/// `+0x100..+0x104`, lets `0x80064AF0` adjust the pair, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, applies the three rotation components, hands the
/// result to the model holder at `+0x3F0`, and refreshes the effect transform
/// through [`sand_pillar_snapshot_transform_height`].
///
/// # Original
/// - Ghidra: `FUN_80694dc0` at `0x80694DC0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694dc0_FUN_80694dc0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the model transforms at `+0x3F0`, and the
/// effect position snapshot taken by [`sand_pillar_snapshot_transform_height`] at `+0x1290`.
///
/// # Safety
/// `actor` and the model holder at `+0x3F0` must be live.
///
/// # Confidence
/// high - identical instruction shape to [`kazan_rock_rebuild_model_transform_806b1970`], every call and
/// offset literal.
pub unsafe fn sand_pillar_rebuild_model_transform(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaIntermittent::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaIntermittent::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaIntermittent::OFFSET_UNK_3F0, 0);
    crate::platform::in_frame(crate::platform::rel(0x8069_4EB0u32), || sand_pillar_snapshot_transform_height(actor));
}

/// Snapshots the model transform into the sand-burst alias and derives the
/// actor height above it.
///
/// The effect record named `ef_sandpillar` is looked up from the model handle
/// at `+0x3F0`; its animation handle (`+0x0C`) selects a 60-byte transform,
/// which `0x8016F130` copies to `+0x1290`. The actor height at `+0x530` is then
/// `snapshot.y - actor.y`.
///
/// # Original
/// - Ghidra: `FUN_80694eb0` at `0x80694EB0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694eb0_FUN_80694eb0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 60-byte effect position at `+0x1290` and the height at `+0x530`.
///
/// # Safety
/// The model holder `+0x3F0` must contain a resource with an
/// `ef_sandpillar` record.
///
/// # Confidence
/// medium - the string and the two helper calls are explicit, but the role of
/// record `+0x0C` and the second stack word of the lookup are inferred.
pub unsafe fn sand_pillar_snapshot_transform_height(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let mut model = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + DaIntermittent::OFFSET_UNK_3F0)]);
    // unknown: 0x8023B200 resolves a named record inside the resource.
    let entry = abi_call2!(0x8023_B200, model.as_mut_ptr() as u32, crate::platform::rel(0x807F_0780u32));
    let handle = if entry == 0 {
        0
    } else {
        SResLookupEntryS::at(entry as usize).unk_c()
    };

    let mut transform = crate::platform::GuestLocal::new( [0u8; 60]);
    abi_call3!(
        0x8016_8180,
        actor + DaIntermittent::OFFSET_UNK_3F0,
        handle,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, transform.as_mut_ptr() as u32, actor + DaIntermittent::OFFSET_UNK_1290);
    intermittent.set_unk_530(intermittent.unk_1294() - DBaseActor::at(actor).pos().y());
}

/// Notifies every recorded target that its sand pillar was hit.
///
/// Walks the singly linked list head at `+0x12AC` (`next` at `+0x0C`, target
/// at `+0x04`). Targets whose byte `+0x38C` is state 1 or 2 receive
/// `0x80056C70(target, 0x5B)`; state 3 is only counted. Returns whether any
/// target was visited.
///
/// # Original
/// - Ghidra: `FUN_806950f0` at `0x806950F0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806950f0_FUN_806950f0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor; list head at `+0x12AC`.
///
/// # Returns
/// `1` when at least one listed target was in state 1..3, otherwise `0`.
///
/// # Side effects
/// Calls `0x80056C70` once per state-1/2 target.
///
/// # Safety
/// Every list node and target pointer must be live.
///
/// # Confidence
/// high - the list walk, state test and call argument are literal.
pub unsafe fn sand_pillar_notify_targets_hit(actor: usize) -> u32 {
    let mut found = 0u32;
    let mut link = DaIntermittent::at(actor).unk_12ac() as usize;
    while link != 0 {
        let target = SActorListNodeS::at(link as usize).actor() as usize;
        let state = DActor::at(target as usize).kind();
        if state.wrapping_sub(1) < 2 {
            // unknown: 0x80056C70 is a per-target hit notification; 0x5B is
            // the sand-pillar hit kind.
            abi_call2!(0x8005_6C70, target, 0x5B);
            found = 1;
        } else if state == 3 {
            found = 1;
        }
        link = SActorListNodeS::at(link as usize).next() as usize;
    }
    found
}

/// Tests whether a target is not already recorded in the ten-entry ring.
///
/// Returns `0` when the ring is full (`+0x544 > 9`) or when the target pointer
/// equals any of the ten cached pointers at `+0x548 + 0x154 * index`.
///
/// # Original
/// - Ghidra: `FUN_80695170` at `0x80695170` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695170_FUN_80695170.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
/// * `target` - pointer to the candidate target actor.
///
/// # Returns
/// `1` when the target may be added, `0` when it is a duplicate or the ring is
/// full.
///
/// # Side effects
/// None.
///
/// # Safety
/// `target` must point to a readable pointer word.
///
/// # Confidence
/// high - the fullness guard and all ten comparisons are explicit.
pub unsafe fn sand_pillar_target_not_recorded(actor: usize, target: usize) -> u32 {
    if crate::game::layouts::RecSandPillarTargetNotRecordedActor::at(actor as usize).unk_544() > 9 {
        return 0;
    }

    let candidate = platform::read_u32(target);
    for index in 0..10usize {
        if candidate == crate::game::layouts::RecSandPillarTargetNotRecordedActor::at(actor as usize).unk_548(index) {
            return 0;
        }
    }
    1
}

/// Records a target in the first free ring slot.
///
/// Finds the first slot at `+0x548 + 0x154 * index` whose pointer word is
/// zero, stores the target pointer, its `+0xAC`/`+0xB0` position, the shared
/// zero constant at `+0x0C`, clears `+0x18`, and increments the live count at
/// `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80695260` at `0x80695260` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695260_FUN_80695260.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
/// * `target` - target actor whose pointer and position are cached.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one ring record and the live count.
///
/// # Safety
/// `target` must be live; the ring must have been reset.
///
/// # Confidence
/// high - every store and the ten-iteration bound are literal.
pub unsafe fn sand_pillar_record_target(actor: usize, target: usize) {
    let intermittent = DaIntermittent::at(actor);
    let mut slot = actor + DaIntermittent::OFFSET_UNK_548;
    let mut remaining = 10;
    loop {
        if SIntermittentSlotS::at(slot).unk_0() == 0 {
            SIntermittentSlotS::at(slot).set_unk_0(FBase::at(target).id());
            SIntermittentSlotS::at(slot as usize).set_pos_x(crate::game::layouts::RecSandPillarRecordTargetTarget::at(target as usize).pos());
            crate::game::layouts::RecSandPillarRecordTargetSlot::at(slot as usize).set_pos_y( crate::game::layouts::RecSandPillarRecordTargetTarget::at(target as usize).unk_b0());
            crate::game::layouts::RecSandPillarRecordTargetSlot::at(slot as usize).set_age( platform::read_u32(crate::platform::rel(0x807C_9E90)));
            SIntermittentSlotS::at(slot as usize).set_flag(0);
            intermittent.set_unk_544(intermittent.unk_544() + 1);
            return;
        }
        slot += 0x154;
        remaining -= 1;
        if remaining == 0 {
            return;
        }
    }
}

/// Retires one target depending on its state.
///
/// For target states 1 and 2 the actor plays `Wm_en_spsmoke`; state 3 instead
/// retires the target through virtual slot `+0x240`. The smoke strength comes
/// from `+0xEA4` (`0x807C9F24` when set, `0x807C9F20` otherwise).
///
/// # Original
/// - Ghidra: `FUN_806955d0` at `0x806955D0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806955d0_FUN_806955d0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor, source of the effect position.
/// * `target` - target actor; state byte at `+0x38C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8004A350` call or one `Wm_en_spsmoke` spawn plus the `+0x240`
/// virtual.
///
/// # Safety
/// `actor` and `target` must be live, and `target` must have its class vtable
/// at `+0x60`.
///
/// # Confidence
/// medium - the state split and effect string are explicit; the meaning of
/// `+0xEA4` and of the two smoke constants is inferred.
pub unsafe fn sand_pillar_retire_target(actor: usize, target: usize) {
    let base_actor = DBaseActor::at(actor);
    let state = DActor::at(target).kind();
    if state.wrapping_sub(1) < 2 {
        let mut strength = platform::read_f32(crate::platform::rel(0x807C_9F20));
        // unknown: 0x8005E740 tests one target flag word at `+0xEA4`.
        if abi_call1!(0x8005_E740, target + 0xEA4) != 0 {
            strength = platform::read_f32(crate::platform::rel(0x807C_9F24));
        }
        call_f32_u32(0x8004_A350, strength, target as u32);
    } else if state == 3 {
        let mut position = crate::platform::GuestLocal::new( [
            base_actor.pos().x(),
            base_actor.pos().y(),
            platform::read_f32(crate::platform::rel(0x807C_9F10)),
        ]);
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807F_07A4u32),
            0,
            position.as_mut_ptr() as u32,
            0,
            0
        );
        actor_method0(target, 0x240);
    }
}

/// Initialises the two scale records used by the sign effect.
///
/// The vertical extent is `scale * 0x807C9F28 - 0x807C9E94`, the horizontal
/// one `scale - 0x807C9F2C`; both are published, biased by their offsets, at
/// `+0x164..+0x170` and `+0x4A8..+0x4B4`.
///
/// # Original
/// - Ghidra: `FUN_80695700` at `0x80695700` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695700_FUN_80695700.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor; source scale at `+0x530`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes eight words (`+0x164..+0x170`, `+0x4A8..+0x4B4`).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - arithmetic and offsets are literal; the two record roles are
/// inferred from their use by the sign spawners.
pub unsafe fn sand_pillar_init_sign_scales(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let zero = platform::read_u32(crate::platform::rel(0x807C_9E90));
    let one = platform::read_u32(crate::platform::rel(0x807C_9F08));
    let scale = intermittent.unk_530();
    let height = scale * platform::read_f32(crate::platform::rel(0x807C_9F28)) - platform::read_f32(crate::platform::rel(0x807C_9E94));
    let width = scale - platform::read_f32(crate::platform::rel(0x807C_9F2C));

    intermittent.set_unk_164(zero);
    intermittent.set_unk_16c(one);
    intermittent.set_unk_168(height - platform::read_f32(crate::platform::rel(0x807C_9F20)));
    intermittent.set_unk_170(height - platform::read_f32(crate::platform::rel(0x807C_9E94)));
    intermittent.set_unk_4a8(zero);
    intermittent.set_unk_4ac(width);
    intermittent.set_unk_4b0(one);
    intermittent.set_unk_4b4(platform::read_f32(crate::platform::rel(0x807C_9E94)));
}

/// Steps the sign-effect size toward its target and clamps it.
///
/// `+0x538` moves by `+0x53C` toward `+0x540`; a step that passes the target
/// snaps to it. The function is called from both sign spawners.
///
/// # Original
/// - Ghidra: `FUN_80695760` at `0x80695760` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695760_FUN_80695760.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x538` at most twice; the last value is the clamped one.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the two-way comparison and both clamps are literal.
pub unsafe fn sand_pillar_step_sign_size(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let current = intermittent.unk_538();
    let target = intermittent.unk_540();
    let step = intermittent.unk_53c();

    // observed: `fcmpo` + `bclr 4,1` / `bclr 4,0`: each test returns unless
    // the strict compare holds, so a NaN returns at the first test it meets.
    if current < target {
        let next = current + step;
        intermittent.set_unk_538(next);
        if !(next > target) {
            return;
        }
        intermittent.set_unk_538(target);
        return;
    }
    if !(current > target) {
        return;
    }
    let next = current - step;
    intermittent.set_unk_538(next);
    if !(next < target) {
        return;
    }
    intermittent.set_unk_538(target);
}

/// Publishes the four scale values of the `+0x12E8` effect block.
///
/// The two heights are `max(actor.y - 0x807C9F30, 0)`, written to `+0x12EC`
/// and `+0x12F4`; the surrounding words come from `0x807C9F04`/`0x807C9F08`.
/// The block is then refreshed through the virtual at `+0x0C` of the holder at
/// `+0x129C`.
///
/// # Original
/// - Ghidra: `FUN_806957b0` at `0x806957B0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806957b0_FUN_806957b0.c`
///
/// # Arguments
/// * `actor` - live sand-pillar actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words and one virtual call on the `+0x129C` holder.
///
/// # Safety
/// `actor + 0x129C` must hold a live effect object.
///
/// # Confidence
/// medium - every offset and clamp is literal; the effect-block role is
/// inferred from its neighbours.
pub unsafe fn sand_pillar_publish_scale_values(actor: usize) {
    let intermittent = DaIntermittent::at(actor);
    let mut height = intermittent.unk_530() - platform::read_f32(crate::platform::rel(0x807C_9F30));
    if height < platform::read_f32(crate::platform::rel(0x807C_9E90)) {
        height = platform::read_f32(crate::platform::rel(0x807C_9E90));
    }

    intermittent.set_unk_12e8(platform::read_u32(crate::platform::rel(0x807C_9F04)));
    intermittent.set_unk_12ec(height);
    intermittent.set_unk_12f0(platform::read_u32(crate::platform::rel(0x807C_9F08)));
    intermittent.set_unk_12f4(height);
    vmethod0(actor + DaIntermittent::OFFSET_UNK_129C, 0xC);
}

/// Releases a destroyed sand-pillar object.
///
/// This is the bucket's standard two-argument release wrapper: the object is
/// invalidated with `0x8015F800(object, 0)` and, when `free` is positive, the
/// storage is returned with `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80696830` at `0x80696830` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696830_FUN_80696830.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the null guard and both calls are literal.
pub unsafe fn sand_pillar_release_object(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Retires one target depending on its `+0x38C` state byte.
///
/// Identical to [`sand_pillar_retire_target_copy`]; both are 64-byte twins of the larger
/// [`sand_pillar_retire_target`] path, with the smoke strength fixed at `0.0`.
///
/// # Original
/// - Ghidra: `FUN_80695580` at `0x80695580` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80695580_FUN_80695580.c`
///
/// # Arguments
/// * `_this` - unused first argument (`r3` is overwritten before use).
/// * `target` - target actor; state byte at `+0x38C`.
/// * `value` - `f1`; the caller passes the horizontal distance (`fmr f1,f26`
///   at `0x80695424`), and state `3` hands it on untouched to the virtual.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// States `1`/`2` run `0x8004A350(0.0, target)`; state `3` runs the `+0x240`
/// virtual with `value` still in `f1`.
///
/// # Safety
/// `target` must be live and hold its class vtable at `+0x60`.
///
/// # Confidence
/// high - the state split, the `0x807C9E90` (`0.0`) strength and the `+0x240`
/// slot are raw-byte verified.
pub unsafe fn sand_pillar_retire_target_by_state(_this: usize, target: usize, value: f32) {
    let state = DActor::at(target).kind();
    if state.wrapping_sub(1) < 2 {
        let _ = call_f32_u32(0x8004_A350, platform::read_f32(crate::platform::rel(0x807C_9E90)), target as u32);
    } else if state == 3 {
        // observed: `f1` is not touched on this path, so the virtual gets the caller's value.
        let vtable = platform::read_u32(target + crate::game::layouts::DBase::OFFSET_VPTR) as usize;
        let function = platform::read_u32(vtable + 0x240) as usize;
        let method = crate::platform::guest_fn!(function, fn(u32, f32));
        method(target as u32, value);
    }
}

/// Second copy of [`sand_pillar_retire_target_by_state`].
///
/// # Original
/// - Ghidra: `FUN_806956b0` at `0x806956B0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806956b0_FUN_806956b0.c`
///
/// # Arguments
/// * `_this` - unused first argument.
/// * `target` - target actor; state byte at `+0x38C`.
/// * `value` - `f1`, left by the only caller ([`sand_pillar_release_targets`]);
///   state `3` hands it on to the virtual.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`sand_pillar_retire_target_by_state`].
///
/// # Safety
/// Same as [`sand_pillar_retire_target_by_state`].
///
/// # Confidence
/// high - byte-for-byte identical to [`sand_pillar_retire_target_by_state`] apart from its address.
pub unsafe fn sand_pillar_retire_target_copy(_this: usize, target: usize, value: f32) {
    let state = DActor::at(target).kind();
    if state.wrapping_sub(1) < 2 {
        let _ = call_f32_u32(0x8004_A350, platform::read_f32(crate::platform::rel(0x807C_9E90)), target as u32);
    } else if state == 3 {
        // observed: `f1` is not touched on this path, so the virtual gets the caller's value.
        let vtable = platform::read_u32(target + crate::game::layouts::DBase::OFFSET_VPTR) as usize;
        let function = platform::read_u32(vtable + 0x240) as usize;
        let method = crate::platform::guest_fn!(function, fn(u32, f32));
        method(target as u32, value);
    }
}

/// Distance-gated target registration for the sand-pillar collision handler.
///
/// For an incoming contact whose other actor is in state `1`/`2` the body runs
/// the two `0x8008C550`/`0x8008C530` window probes on the two collision records
/// and, when both pass, notifies the other actor through `0x8004A210` and
/// appends it to the owner's ten-entry ring with [`sand_pillar_record_target`].
///
/// For state `3` the same two probes plus the ring duplicate test
/// [`sand_pillar_target_not_recorded`] guard a check of the other actor's virtual `+0x244`; when
/// that returns zero the body optionally spawns `Wm_en_sphitsmoke` (only for
/// hit kind `9`), runs the virtual `+0x23C` and appends the target.
///
/// # Original
/// - Ghidra: `FUN_80694f30` at `0x80694F30` (432 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80694f30_FUN_80694f30.c`
///
/// # Arguments
/// * `this` - the sand pillar's own collision record; `+0x4` is the owning
///   actor whose ring lives at `+0x544`/`+0x548`.
/// * `collision` - incoming collision record; `+0x4` is the other actor, whose
///   state byte is `+0x38C`, and `+0x2D` is the hit kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008C550`/`0x8008C530` (records, not actors), `0x8004A210` on the
/// other actor, the `+0x60` vtables at `+0x244`/`+0x23C`, and appends to the
/// ring through [`sand_pillar_target_not_recorded`]/[`sand_pillar_record_target`]. The state-3 hit kind `9` arm
/// also spawns the `Wm_en_sphitsmoke` effect at the other actor's position with
/// a `5500.0` z component.
///
/// # Safety
/// Both records and both actors must be live, and the other actor must expose a
/// class vtable at `+0x60`.
///
/// # Confidence
/// high - every branch, the two window predicates and both virtual slots were
/// re-read from the raw words; the `0x8008C550`/`0x8008C530` roles stay
/// unresolved addresses but their receivers are literal.
pub unsafe fn sand_pillar_register_target_in_range(this: usize, collision: usize) {
    let other = DCcStageFieldsS::at(collision).unk_4() as usize;
    let owner = FBase::at(this).params() as usize;
    let state = DActor::at(other as usize).kind();

    if state.wrapping_sub(1) < 2 {
        // observed: the two probes receive the collision records, not the
        // actors. The first pair folds `GT|EQ` (so the body needs
        // `first <= second`), the second pair folds `LT|EQ` (so it needs
        // `second <= first`); the operand order really does differ.
        if call_f32_1(0x8008_C550, this as u32) <= call_f32_1(0x8008_C550, collision as u32)
            && call_f32_1(0x8008_C530, collision as u32)
                <= call_f32_1(0x8008_C530, this as u32)
            && sand_pillar_target_not_recorded(owner, other) != 0
        {
            // unknown: 0x8004A210 notifies the other actor of the contact.
            abi_call1!(0x8004_A210, other);
            sand_pillar_record_target(owner, other);
        }
    } else if state == 3 {
        if call_f32_1(0x8008_C550, this as u32) <= call_f32_1(0x8008_C550, collision as u32)
            && call_f32_1(0x8008_C530, collision as u32)
                <= call_f32_1(0x8008_C530, this as u32)
            && sand_pillar_target_not_recorded(owner, other) != 0
            && actor_method0(other, 0x244) == 0
        {
            if DCc::at(collision).unk_2d() == 9 {
                let mut position = crate::platform::GuestLocal::new( [
                    DBaseActor::at(other as usize).pos().x(),
                    DBaseActor::at(other as usize).pos().y(),
                    platform::read_f32(crate::platform::rel(0x807C_9F10)), // 5500.0, same z as 0x806955D0
                ]);
                abi_call5!(
                    0x8016_C890,
                    crate::platform::rel(0x807F_0790u32), // "Wm_en_sphitsmoke"
                    0,
                    position.as_mut_ptr() as u32,
                    0,
                    0
                );
            }
            actor_method0(other, 0x23C);
            sand_pillar_record_target(owner, other);
        }
    }
}

/// Ages, ground-checks and retires the ten smoke records of the sand pillar.
///
/// Walks the `+0x548` ring (`0x154`-byte records: target handle `+0x00`,
/// cached position `+0x04`/`+0x08`, age `+0x0C`, limit `+0x10`). A record whose
/// handle resolves to null is retired immediately. Otherwise the age grows by
/// `0.3` (clamped to the limit), `0x800B2D20` is run on the record, and the
/// record target is retired with [`sand_pillar_retire_target`] when it sits at or above the
/// pillar top (`dy >= this[+0x530] - 2.0`), or with [`sand_pillar_retire_target_by_state`] when it is
/// horizontally farther than `30.72` from the pillar axis and `0x80070BA0`
/// reports ground at the pillar edge (`x - 48` left of the axis, `x + 48`
/// right of it) with bit `0` of the query result clear. Retirement clears the
/// handle, resets age/limit to `0.0`/`2.0` and decrements `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_806952d0` at `0x806952D0` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806952d0_FUN_806952d0.c`
///
/// # Arguments
/// * `this` - live sand-pillar actor; live count `+0x544`, ring at `+0x548`,
///   axis `+0xAC`/`+0xB0`, top scale `+0x530`, ground mask `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to ten `0x80162D00` lookups, ten `0x800B2D20` calls, zero to ten
/// `0x80070BA0` probes, and one retire call per completed record.
///
/// # Safety
/// `this` must be live; every stored handle must be resolvable and every
/// resolved target must be a live actor.
///
/// # Confidence
/// medium - the ring stride, the `0.3`/`2.0`/`30.72`/`48.0`/`0.0` constants
/// (`0x807C9F14`/`0x807C9E94`/`0x807C9F18`/`0x807C9F1C`/`0x807C9E90`), the
/// `+0x530 - 2.0` top test and the `& 1` ground-bit test are literal in
/// `0x806952D0..0x806954B4`; the role of `0x800B2D20` (`// unknown:`) and the
/// meaning of the age/limit pair are inferred from the ring records written by
/// [`sand_pillar_record_target`]. The export's `void FUN_806952d0(void)` is the
/// `_savegpr_26` prologue; the raw words keep `r3` in `r26` and address the
/// ring as `r3 + 0x548`, so the body takes one argument. The export also
/// inverts the `0x80070BA0` bit test: `0x8069541C` is `rlwinm rc` on `r3 & 1`
/// and `0x80695420` is `bc 4,2`, i.e. the retire runs when the bit is set, not
/// clear.
pub unsafe fn sand_pillar_age_smoke_records(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut record = this + DaIntermittent::OFFSET_UNK_548;
    let mut index = 0;
    while index < 10 {
        let handle = SIntermittentSlotS::at(record).unk_0();
        if handle != 0 {
            let target = abi_call1!(0x8016_2D00, handle) as usize;
            let mut retire = target == 0;
            if target != 0 {
                let age = SIntermittentSlotS::at(record as usize).age() + 0.3;
                SIntermittentSlotS::at(record as usize).set_age(age);
                let limit = SIntermittentSlotS::at(record as usize).limit();
                if age > limit {
                    SIntermittentSlotS::at(record as usize).set_age(limit);
                }

                // unknown: 0x800B2D20 is run on the ring record itself.
                abi_call1!(0x800B_2D20, record);

                let axis_x = base_actor.pos().x();
                let dx = crate::game::layouts::RecSandPillarAgeSmokeRecordsRecord::at(record as usize).pos_x() - axis_x;
                let dy = SIntermittentSlotS::at(record as usize).pos_y() - base_actor.pos().y();
                if dy >= DaIntermittent::at(this).unk_530() - 2.0 {
                    crate::platform::in_frame(crate::platform::rel(0x8069_55D0u32), || sand_pillar_retire_target(this, target));
                    retire = true;
                } else if dx.abs() >= 30.72 {
                    let probe_x = if dx < 0.0 {
                        axis_x - 48.0
                    } else {
                        axis_x + 48.0
                    };
                    let ground = call_f32x2_u32(
                        0x8007_0BA0,
                        probe_x,
                        SIntermittentSlotS::at(record as usize).pos_y(),
                        DActor::at(this).layer() as u32,
                    );
                    // observed 0x80695420: `rlwinm rc` + `bc 4,2` skips when bit 0
                    // is SET, so the retire runs only when it is clear.
                    if ground & 1 == 0 {
                        // observed 0x80695424: `fmr f1,f26`, the `dx` distance.
                        sand_pillar_retire_target_by_state(this, target, dx);
                        retire = true;
                    }
                }
            }

            if retire {
                SIntermittentSlotS::at(record).set_unk_0(0);
                SIntermittentSlotS::at(record as usize).set_age(0.0);
                SIntermittentSlotS::at(record as usize).set_limit(2.0);
                crate::game::layouts::RecSandPillarAgeSmokeRecordsThis::at(this as usize).set_unk_544( crate::game::layouts::RecSandPillarAgeSmokeRecordsThis::at(this as usize).unk_544() - 1);
            }
        }
        record += 0x154;
        index += 1;
    }
}

/// In-place constructor of one `0x154`-byte array element.
///
/// # Original
/// - Ghidra: `FUN_806947c0` at `0x806947C0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806947c0_FUN_806947c0.c`
///
/// # Arguments
/// * `this` - uninitialised element storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Zeroes `+0x0` and `+0x130..+0x140`, writes `+0x10 = 2.0`, initialises the
/// `+0x1C` sub-object through `0x802D7AA0`, installs vtable `0x8032989C` at
/// `+0x1C` and calls its slot `+0x98`.
///
/// # Safety
/// `this` must point to at least `0x154` writable bytes; the base initialiser
/// and the vtable must be valid.
///
/// # Confidence
/// high - the element size comes from the `0x802DC9A0` registration in
/// `80694640`; every store and the virtual call are literal.
pub unsafe fn sand_pillar_construct_element(this: usize) -> usize {
    let actor = DActor::at(this);
    let intermittent = DaIntermittent::at(this);
    FBase::at(this).set_id(0);
    crate::game::layouts::RecSandPillarConstructElementThis::at(this as usize).set_manager( platform::read_f32(crate::platform::rel(0x807C_9E94)));
    abi_call1!(0x802D_7AA0, this + DaIntermittent::OFFSET_UNK_1C);
    crate::game::layouts::RecSandPillarConstructElementThis::at(this as usize).set_unk_130( 0);
    actor.set_unk_134(0);
    crate::game::layouts::RecSandPillarConstructElementThis::at(this as usize).set_unk_138( 0);
    intermittent.set_unk_139(0);
    actor.set_unk_13c(0);
    crate::game::layouts::RecSandPillarConstructElementThis::at(this as usize).set_unk_140( 0);
    intermittent.set_unk_1c(0x8032_989C);
    vmethod0(this + DaIntermittent::OFFSET_UNK_1C, 0x98);
    this
}

/// Releases the ten tracked targets of the `+0x548` array.
///
/// # Original
/// - Ghidra: `FUN_806954c0` at `0x806954C0` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806954c0_FUN_806954c0.c`
///
/// # Arguments
/// * `this` - owner of the ten `0x154`-byte slots starting at `+0x548`.
/// * `value` - incoming `f1`; neither `0x80162D00` nor its helper `0x80162C30`
///   touches a float register, so the first [`sand_pillar_retire_target_copy`]
///   call gets it unchanged. A later call gets whatever the previous retire
///   left in `f1`; this body passes `value` to every call instead.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each non-null slot, resolves it with `0x80162D00`, calls
/// [`sand_pillar_retire_target_copy`] when the resolution succeeds, clears the handle and resets
/// the slot's `+0xC`/`+0x10` floats to `0.0`/`2.0`.
///
/// # Safety
/// `this` must be live; each stored handle must be resolvable or zero.
///
/// # Confidence
/// high - the stride `0x154`, the ten iterations, the constant addresses
/// `0x807C9E90`/`0x807C9E94` and the reset pattern are confirmed by the
/// caller `806960F0`, which restores the same `+0xC`/`+0x10` pair.
pub unsafe fn sand_pillar_release_targets(this: usize, value: f32) {
    for index in 0..10usize {
        let slot = this + DaIntermittent::OFFSET_UNK_548 + index * 0x154;
        let handle = SIntermittentSlotS::at(slot).unk_0();
        if handle == 0 {
            continue;
        }
        let target = abi_call1!(0x8016_2D00, handle) as usize;
        if target != 0 {
            sand_pillar_retire_target_copy(this, target, value);
        }
        SIntermittentSlotS::at(slot).set_unk_0(0);
        SIntermittentSlotS::at(slot as usize).set_age(platform::read_f32(crate::platform::rel(0x807C_9E90)));
        SIntermittentSlotS::at(slot as usize).set_limit(platform::read_f32(crate::platform::rel(0x807C_9E94)));
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80696950` at `0x80696950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696950_FUN_80696950.c`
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
/// - Ghidra: `FUN_80696950` at `0x80696950` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696950_FUN_80696950.c`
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
pub unsafe fn call_interface_slot_18_80696950(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80696980` at `0x80696980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696980_FUN_80696980.c`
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
/// - Ghidra: `FUN_80696980` at `0x80696980` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80696980_FUN_80696980.c`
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
pub unsafe fn call_interface_slot_24_80696980(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// State `Appear`, every frame: tail call of `0x80695A20`.
///
/// # Original
/// - Address: `0x80695960` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_intermittent_execute_state_appear(this: usize) {
    da_intermittent_execute_state_wait(this);
}

/// State `Appear`, leave: tail call of `0x80695990`.
///
/// # Original
/// - Address: `0x80695950` (`d_basesNP`), 4 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_intermittent_finalize_state_appear(this: usize) {
    da_intermittent_finalize_state_wait(this);
}
