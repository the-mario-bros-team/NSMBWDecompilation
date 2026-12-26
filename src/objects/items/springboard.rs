//! `daEnJumpdai_c`: 27 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a95e70ControllerVtable, ActUnk80a95e70StateVtable, ActUnk80a965d0State};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DaEnJumpdai};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaEnJumpdaiArrays, DaEnJumpdaiBase, DaEnJumpdaiCurrent, DaEnJumpdaiFlags, DaPlBase};
use crate::game::layouts::{DaEnJumpdaiExtent, DaEnJumpdaiOther, DaEnJumpdaiRecA, DaEnJumpdaiRecB};


/// Constructs the `0x670`-byte `jump_step` platform in place.
///
/// The class vtable [`VT_80B51274`] goes to `+0x60`. The embedded objects are
/// built in order: an owner pair at `+0x528` (vtable [`VT_80B51518`], back
/// pointer at `+0x52C`), a model holder at `+0x530`, a zeroed resource handle
/// at `+0x54C`, an animation holder at `+0x550`, the `0x8016A740` sub-object at
/// `+0x638`, and the animation controller at
/// `+0x654` (vtable [`VT_80317860`], words `+0x664..+0x66C`).
///
/// # Original
/// - Ghidra: `FUN_80a95d90` at `0x80A95D90` (148 bytes)
/// - Symbol: `daEnJumpdai_c::daEnJumpdai_c()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d90_FUN_80a95d90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - storage allocated by [`class_init_80a95d60`].
///
/// # Returns
/// `object`, so the allocation can be used as a constructor result.
///
/// # Side effects
/// Writes every vtable and sub-object listed above.
///
/// # Safety
/// `object` must be at least `0x670` bytes and writable.
///
/// # Confidence
/// high - all offsets, both REL vtables and the three helper calls are
/// explicit; only the base constructor `0x8009EB10` is unresolved.
pub unsafe fn da_en_jumpdai_c(object: usize) -> usize {
    // inferred: the base constructor takes the new object in `r3`.
    call1(FN_8009EB10, object as u32);
    platform::write_u32(object + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(VT_80B51274) as u32);
    platform::write_u32(object + DaEnJumpdai::OFFSET_OWNER_PAIR, crate::platform::rel(VT_80B51518) as u32);
    platform::write_u32(object + DaEnJumpdai::OFFSET_OWNER_PAIR_BACK, object as u32);
    call1(FN_80069020, (object + DaEnJumpdai::OFFSET_MODEL_HOLDER) as u32);
    DaEnJumpdai::at(object).set_resource_handle(0);
    call1(FN_80169CD0, (object + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32);
    call1(FN_8016A740, (object + 0x638) as u32);
    DaEnJumpdai::at(object).set_anim_controller(VT_80317860 as u32);
    DaEnJumpdai::at(object).set_unk_664(platform::read_u32(crate::platform::rel(DAT_80B2ECD4)));
    DaEnJumpdai::at(object).set_unk_668(0);
    DaEnJumpdai::at(object).set_unk_66c(0);
    object
}

/// Seeds the spawn state of the `jump_step` platform from its spawn flags.
///
/// The flag word at `+0x4` drives three choices: bits 28..31 become the mode
/// `+0x5F0`, bits 8..11 become the variant `+0x5F4`, and a non-zero bits 4..7
/// nibble nudges `+0xAC` by `8.0`. The body then binds the model, initialises
/// the hit record, seeds both scale triplets, registers the linked object,
/// clears the four player slots and enters the first state descriptor
/// [`STATE_80B741B8`].
///
/// # Original
/// - Ghidra: `FUN_80a95e70` at `0x80A95E70` (480 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95e70_FUN_80a95e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - freshly constructed platform; `+0x4` is its spawn flag word.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes roughly twenty fields, binds the model/animation assets through
/// [`bind_jumpdai_model_80a968d0`], registers `+0x148` with `0x8008C3E0`/`0x8008C330`, and
/// switches the actor state to [`STATE_80B741B8`] through vtable slot `+0xD4`.
///
/// # Safety
/// The actor, the three parameter blocks and the state descriptor must be
/// valid; `0x8006D090` and `0x8008C3E0` are called by address.
///
/// # Confidence
/// medium - every store is explicit, but the meaning of the three- and
/// four-word parameter blocks and of the `+0x5F0`/`+0x5F4` nibbles is inferred
/// from their later use.
pub unsafe fn init_jumpdai_spawn_80a95e70(actor: usize) -> u32 {
    DaEnJumpdai::at(actor).set_spawn_z(crate::game::layouts::DBaseActor::at(actor as usize).pos().z());
    crate::platform::in_frame(crate::platform::rel(0x80A9_68D0u32), || bind_jumpdai_model_80a968d0(actor));

    let flags = FBase::at(actor).params();
    crate::game::layouts::DActor::at(actor as usize).set_unk_364(8);
    DaEnJumpdai::at(actor).set_mode((flags >> 0x1C) as i32);
    DaEnJumpdai::at(actor).set_variant(((flags >> 8) & 0xF) as i32);
    if (flags >> 4) & 0xF != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + read_f32(crate::platform::rel(DAT_80B2ED34)));
    }

    let one = read_f32(crate::platform::rel(DAT_80B2ED38));
    DaEnJumpdai::at(actor).set_squash_scale(one);
    DaEnJumpdai::at(actor).set_squash_prev(one);
    if DaEnJumpdai::at(actor).variant() == 1 {
        let vtable = DaEnJumpdai::at(actor).anim_controller() as usize;
        call3(
            platform::read_u32(vtable + 8) as usize,
            (actor + DaEnJumpdai::OFFSET_ANIM_CONTROLLER) as u32,
            (actor + 0x638) as u32,
            2,
        );
    }

    call5(
        FN_8006D090,
        (actor + DActor::OFFSET_BC) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B2ECD8) as u32,
        crate::platform::rel(DAT_80B2ECE8) as u32,
        crate::platform::rel(DAT_80B2ED00) as u32,
    );

    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(one);
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(one);
    DaEnJumpdai::at(actor).set_unk_526(1);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_4c(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).pos().x().to_bits()));
    call3(
        FN_8008C3E0,
        (actor + DActor::OFFSET_CC) as u32,
        actor as u32,
        crate::platform::rel(DAT_80B2ED10) as u32,
    );

    let scale = read_f32(crate::platform::rel(DAT_80B2ED34));
    let y_scale = scale * crate::game::layouts::DBaseActor::at(actor as usize).scale().y();
    let x_scale = scale * crate::game::layouts::DBaseActor::at(actor as usize).scale().x();
    DaEnJumpdai::at(actor).set_cc_1c_copy(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    DaEnJumpdai::at(actor).set_squash_ref_a(y_scale);
    DaEnJumpdai::at(actor).set_squash_ref_b(y_scale);
    DaEnJumpdai::at(actor).set_cc_20_copy(y_scale);
    DaEnJumpdai::at(actor).set_cc_24_copy(x_scale);
    DaEnJumpdai::at(actor).set_cc_28_copy(y_scale);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(y_scale);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_24(x_scale);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_28(y_scale);
    call1(FN_8008C330, (actor + DActor::OFFSET_CC) as u32);

    let gravity = platform::read_u32(crate::platform::rel(DAT_80B2ED3C));
    let zero = platform::read_u32(crate::platform::rel(DAT_80B2ECD4));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_x(f32::from_bits(DaEnJumpdai::at(actor).cc_1c_copy().to_bits()));
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_y(scale);
    crate::game::layouts::DBaseActor::at(actor as usize).center_offset().set_z(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_x(f32::from_bits(zero));
    crate::game::layouts::DActor::at(actor as usize).visible_offset().set_y(f32::from_bits(zero));
    DaEnJumpdai::at(actor).set_mtx_y_row_0(crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
    DaEnJumpdai::at(actor).set_landing_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
    DaEnJumpdai::at(actor).set_mtx_y_row_2(crate::game::layouts::DBaseActor::at(actor as usize).pos().z());
    DaEnJumpdai::at(actor).set_base_height(f32::from_bits(zero));

    DaEnJumpdai::at(actor).set_collapse_timer(0);
    DaEnJumpdai::at(actor).set_countdown(0);
    DaEnJumpdai::at(actor).set_contact_counter(0);
    DaEnJumpdai::at(actor).set_anim_mode(0);
    DaEnJumpdai::at(actor).set_slot_armed(0);
    DaEnJumpdai::at(actor).set_slot_cooldown((0) as i16);
    DaEnJumpdai::at(actor).set_unk_60a(0);
    DaEnJumpdai::at(actor).set_unk_614((0) as i16);
    DaEnJumpdai::at(actor).set_unk_60c(0);
    DaEnJumpdai::at(actor).set_unk_616((0) as i16);
    DaEnJumpdai::at(actor).set_unk_60e(0);
    DaEnJumpdai::at(actor).set_unk_618((0) as i16);

    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(gravity));
    crate::game::layouts::DActor::at(actor as usize).set_unk_36d(1);
    let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    call2(
        platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        actor as u32,
        crate::platform::rel(STATE_80B741B8) as u32,
    );
    1
}

/// Per-frame step: ages the five timers, advances the controller, refreshes
/// the saved transform and runs the contact probe.
///
/// `+0x5FC` keeps the previous squash factor. The byte at `+0x631` and the
/// shorts at `+0x612`, `+0x614`, `+0x616`, `+0x618` each count down to zero.
/// Variant `1` (`+0x5F4`) copies the position to `+0x658..+0x660`, writes the
/// `250.0` timer and runs controller slot `+0x0C`. Mode `0` (`+0x5F0`) calls
/// `0x80064F50(actor, 0)`; every other mode runs the four-word contact probe
/// and retires the actor when it reports a hit.
///
/// # Original
/// - Ghidra: `FUN_80a96050` at `0x80A96050` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a96050_FUN_80a96050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0x5FC`, the five counters, the `+0x658` block, and possibly the
/// model state; may retire the actor through `0x80162510`.
///
/// # Safety
/// The state controller at `+0x394`, the controller at `+0x654` and the
/// parameter blocks must be valid.
///
/// # Confidence
/// medium - every branch and store is explicit; the controller slot `+0x10`
/// receiver is inferred from the load, and the probe block roles are unknown.
pub unsafe fn update_jumpdai_frame_80a96050(actor: usize) -> u32 {
    DaEnJumpdai::at(actor).set_squash_prev(DaEnJumpdai::at(actor).squash_scale());

    if DaEnJumpdai::at(actor).countdown() != 0 {
        DaEnJumpdai::at(actor).set_countdown(DaEnJumpdai::at(actor).countdown().wrapping_sub(1));
    }
    if DaEnJumpdai::at(actor).slot_cooldown() != 0 {
        DaEnJumpdai::at(actor).set_slot_cooldown((DaEnJumpdai::at(actor).slot_cooldown().wrapping_sub(1) as u16) as i16);
    }
    if DaEnJumpdai::at(actor).unk_614() != 0 {
        DaEnJumpdai::at(actor).set_unk_614((DaEnJumpdai::at(actor).unk_614().wrapping_sub(1) as u16) as i16);
    }
    if DaEnJumpdai::at(actor).unk_616() != 0 {
        DaEnJumpdai::at(actor).set_unk_616((DaEnJumpdai::at(actor).unk_616().wrapping_sub(1) as u16) as i16);
    }
    if DaEnJumpdai::at(actor).unk_618() != 0 {
        DaEnJumpdai::at(actor).set_unk_618((DaEnJumpdai::at(actor).unk_618().wrapping_sub(1) as u16) as i16);
    }

    // inferred: the virtual call receives the controller object in `r3`, which
    // Ghidra omitted from the printed argument list.
    let state_vtable = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
    call1(
        ActUnk80a95e70StateVtable::at(state_vtable).unk_10() as usize,
        (actor + DActorMultiState::OFFSET_STATE_MGR) as u32,
    );

    if DaEnJumpdai::at(actor).variant() == 1 {
        DaEnJumpdai::at(actor).set_saved_pos_x(crate::game::layouts::DBaseActor::at(actor as usize).pos().x());
        DaEnJumpdai::at(actor).set_saved_pos_y(crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
        DaEnJumpdai::at(actor).set_saved_pos_z(crate::game::layouts::DBaseActor::at(actor as usize).pos().z());
        DaEnJumpdai::at(actor).set_unk_664(platform::read_u32(crate::platform::rel(DAT_80B51244)));
        let controller_vtable = DaEnJumpdai::at(actor).anim_controller() as usize;
        call1(
            ActUnk80a95e70ControllerVtable::at(controller_vtable).unk_c() as usize,
            (actor + DaEnJumpdai::OFFSET_ANIM_CONTROLLER) as u32,
        );
    }

    if DaEnJumpdai::at(actor).mode() == 0 {
        call2(FN_80064F50, actor as u32, 0);
    } else {
        let probe = crate::platform::GuestLocal::new( [
            platform::read_u32(crate::platform::rel(DAT_80B2ECD4)),
            platform::read_u32(crate::platform::rel(DAT_80B2ED34)),
            platform::read_u32(crate::platform::rel(DAT_80B2ED40)),
            platform::read_u32(crate::platform::rel(DAT_80B2ED40)),
        ]);
        if call4(
            FN_80064DA0,
            actor as u32,
            (actor + DBaseActor::OFFSET_POS) as u32,
            probe.as_ptr() as u32,
            crate::game::layouts::DActor::at(actor as usize).unk_349() as u32,
        ) != 0
        {
            call1(FN_80162510, actor as u32);
        }
    }
    1
}

/// Snaps a falling player onto the platform when it is close enough.
///
/// The player must be descending (`+0xEC < 0.0`), pass a one-sided height test
/// against `2.0 * other[+0x28]` relative to the platform's `+0xB0`, and
/// `0x80049A40(player)` must report non-zero. On success the player's X and Z
/// are restored and its Y is replaced by the platform's `+0x5A4`.
///
/// # Original
/// - Ghidra: `FUN_80a96500` at `0x80A96500` (200 bytes)
/// - Symbol: `daEnRemoconCannon_c::UNDEF_80a964e0( short target )`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a96500_FUN_80a96500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance (`+0x5A4` is the landing height).
/// * `other` - object whose `+0x28` scales the height tolerance.
/// * `player` - the falling player object.
///
/// # Returns
/// `1` when the player was snapped, `0` otherwise.
///
/// # Side effects
/// Writes the player's `+0xAC`, `+0xB0` and `+0xB4`.
///
/// # Safety
/// `other` and `player` must be live; `0x80049A40` must be callable.
///
/// # Confidence
/// medium - the guards and stores are explicit; `0x80049A40` has no export so
/// its role is unknown.
pub unsafe fn da_en_remocon_cannon_c_undef_80a964e0(actor: usize, other: usize, player: usize) -> u32 {
    let mut result = 0;
    let z = DBaseActor::at(player).pos().z().to_bits();
    let x = DBaseActor::at(player).pos().x().to_bits();

    if DBaseActor::at(player).speed().y() < read_f32(crate::platform::rel(DAT_80B2ECD4)) {
        let tolerance = read_f32(crate::platform::rel(DAT_80B2ED44)) * DaEnJumpdaiOther::at(other).unk_28()
            - (DBaseActor::at(player).pos().y() - crate::game::layouts::DBaseActor::at(actor as usize).pos().y());
        if tolerance < read_f32(crate::platform::rel(DAT_80B2ED48))
            && call1(FN_80049A40, player as u32) != 0
        {
            let y = DaEnJumpdai::at(actor).landing_y().to_bits();
            result = 1;
            DBaseActor::at(player).pos().set_x(f32::from_bits(x));
            DBaseActor::at(player).pos().set_y(f32::from_bits(y));
            DBaseActor::at(player).pos().set_z(f32::from_bits(z));
        }
    }
    result
}

/// Tests whether the actor is in one of the platform's two ride states.
///
/// The state object is reached through the controller vtable at `+0x394`
/// (slot `+0x28`). The first state name is [`STATE_80B741B8`]; when it does not
/// match, the state is fetched again and compared with [`STATE_80B741F8`].
///
/// # Original
/// - Ghidra: `FUN_80a966f0` at `0x80A966F0` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a966f0_FUN_80a966f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Returns
/// `1` for either ride state, `0` for any other state.
///
/// # Side effects
/// None; both calls are queries.
///
/// # Safety
/// The `+0x394` controller and its state object must be valid.
///
/// # Confidence
/// high - both name comparisons and the re-fetch are explicit.
pub unsafe fn check_jumpdai_ride_state_80a966f0(actor: usize) -> u32 {
    if state_has_name(controller_state(actor + DActorMultiState::OFFSET_STATE_MGR), crate::platform::rel(STATE_80B741B8)) != 0 {
        return 1;
    }
    if state_has_name(controller_state(actor + DActorMultiState::OFFSET_STATE_MGR), crate::platform::rel(STATE_80B741F8)) != 0 {
        return 1;
    }
    0
}

/// Arms the `0x11` flash countdown once the platform has been hit.
///
/// `+0x62C` non-zero means the hit flag was set; `+0x632 == 0` means the
/// animation has not started yet, so it is seeded with `0x11`.
///
/// # Original
/// - Ghidra: `FUN_80a967b0` at `0x80A967B0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a967b0_FUN_80a967b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0x632` when both guards pass.
///
/// # Safety
/// `actor` must be a live platform object.
///
/// # Confidence
/// high - the two guards and the single store are explicit.
pub unsafe fn start_jumpdai_bounce_timer_80a967b0(actor: usize) -> u32 {
    if DaEnJumpdai::at(actor).hit_flag() != 0 && DaEnJumpdai::at(actor).collapse_timer() == 0 {
        DaEnJumpdai::at(actor).set_collapse_timer(0x11);
    }
    1
}

/// Binds `g3d/jump_step.brres` and the `jump_step` model to the platform.
///
/// The model holder at `+0x530` is reset, the resource is created with
/// `0x800DF180`, the resource handle is stored at `+0x54C`, the model slot is
/// looked up with `0x80239E30` and bound with `0x80169D90`, then the holder is
/// finished with `0x80064BF0`, the owner pair `+0x528` is attached through
/// `0x8016A000` and `0x800690E0` completes the setup.
///
/// # Original
/// - Ghidra: `FUN_80a968d0` at `0x80A968D0` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a968d0_FUN_80a968d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance whose `+0x530` holder is filled.
///
/// # Side effects
/// Loads the two named assets and initialises `+0x530`, `+0x54C` and `+0x550`.
///
/// # Safety
/// The actor and the resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the two asset strings, every id and the call order are explicit.
pub unsafe fn bind_jumpdai_model_80a968d0(actor: usize) {
    call5(
        FN_800690C0,
        (actor + DaEnJumpdai::OFFSET_MODEL_HOLDER) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let resource = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_80B51268) as u32,
        crate::platform::rel(STR_80B51254) as u32,
    );
    DaEnJumpdai::at(actor).set_resource_handle(resource);

    let model = call2(FN_80239E30, (actor + DaEnJumpdai::OFFSET_RESOURCE_HANDLE) as u32, crate::platform::rel(STR_80B51268) as u32);
    let model_slot = crate::platform::GuestLocal::new( [model, 0, 0, 0]);
    call6(
        FN_80169D90,
        (actor + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32,
        model_slot.as_ptr() as u32,
        (actor + DaEnJumpdai::OFFSET_MODEL_HOLDER) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32);
    call2(FN_8016A000, (actor + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, (actor + DaEnJumpdai::OFFSET_OWNER_PAIR) as u32);
    call1(FN_800690E0, (actor + DaEnJumpdai::OFFSET_MODEL_HOLDER) as u32);
}

/// Resets one of the four player slots.
///
/// The slot stride is `2` for the per-slot flags but `4` for the speed words
/// used by the launch step: this function clears `+0x624`, `+0x61C` and
/// `+0x608` and seeds the cooldown `+0x612` with `8`.
///
/// # Original
/// - Ghidra: `FUN_80a96990` at `0x80A96990` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a96990_FUN_80a96990.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
/// * `slot` - player slot, `0..3`.
///
/// # Side effects
/// Writes four halfwords of that slot.
///
/// # Safety
/// `slot` must be inside the four-entry arrays.
///
/// # Confidence
/// high - the stride and all four stores are explicit.
pub unsafe fn reset_jumpdai_slot_80a96990(actor: usize, slot: i32) {
    let base = actor + slot as usize * 2;
    DaEnJumpdaiBase::at(base as usize).set_unk_624(0);
    DaEnJumpdaiBase::at(base as usize).set_unk_61c(0);
    DaEnJumpdaiBase::at(base as usize).set_unk_608(0);
    DaEnJumpdaiBase::at(base as usize).set_unk_612(8);
}

/// Steps the platform yaw toward zero while the drift flag is set.
///
/// `0x8015F4F0` advances the `+0x102` angle by `0` toward the `0x800` step and
/// reports whether it arrived; on arrival `+0x604` is cleared. The angle is
/// written back in both cases.
///
/// # Original
/// - Ghidra: `FUN_80a97110` at `0x80A97110` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97110_FUN_80a97110.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Writes `+0x102` and, on arrival, `+0x604`.
///
/// # Safety
/// `0x8015F4F0` must accept a halfword pointer and two integer arguments.
///
/// # Confidence
/// high - the guard, the step call and both stores are explicit.
pub unsafe fn step_jumpdai_yaw_80a97110(actor: usize) {
    if DaEnJumpdai::at(actor).drift_flag() != 0 {
        let mut angle = crate::platform::GuestLocal::at_frame(8, crate::game::layouts::DBaseActor::at(actor as usize).angle().y());
        let arrived = call3(
            FN_8015F4F0,
            ((angle.as_mut_ptr() as *mut i16)) as u32,
            0,
            0x800,
        ) != 0;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((*angle as u16) as i16);
        if arrived {
            DaEnJumpdai::at(actor).set_drift_flag((0) as i32);
        }
    }
}

/// Detaches the player riding the platform and clears the contact record.
///
/// The player is resolved through `0x8005F900` with the signed index at
/// `+0x38D`, released with `0x8012E510`, the two low bits of the `+0x12C`
/// flags are cleared, the detach object at `+0x2DC` is reset and the state
/// word `+0x274` is zeroed.
///
/// # Original
/// - Ghidra: `FUN_80a97370` at `0x80A97370` (92 bytes)
/// - Symbol: `daEnJumpdai_c::finalizeState_CarryUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97370_FUN_80a97370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Releases the player and writes `+0x12C`, `+0x2DC` and `+0x274`.
///
/// # Safety
/// The player index must resolve; `0x800D98F0` must accept the `+0x2DC`
/// object.
///
/// # Confidence
/// high - every call and store is explicit.
pub unsafe fn finalize_state_carry_up(actor: usize) {
    let player = call1(
        FN_8005F900,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
    ) as usize;
    call2(FN_8012E510, player as u32, actor as u32);
    let flags = crate::game::layouts::DActor::at(actor as usize).unk_12c() & 0xFFFF_FFFC;
    crate::game::layouts::DActor::at(actor as usize).set_unk_12c(flags);
    call2(FN_800D98F0, (actor + DActor::OFFSET_RC) as u32, 0);
    crate::game::layouts::DActor::at(actor as usize).bc().set_unk_88(0);
}

/// Ride step: copies the player's facing, watches the standing state and
/// updates the squash animation.
///
/// With neither low flag of `+0x12C` set and no player state `4`, the yaw is
/// `player[+0x102] + 0x80129910(player)`. Otherwise the spawn facing `+0x130`
/// is copied to `+0x348`, gravity becomes `-0.1875` and the state
/// [`STATE_80B74238`] is entered. A player state other than `0x46` then tests
/// the hit record with `0x8006EF40`; when that reports a contact *and* the
/// current state is not `0x80B74238`, that state is entered with speeds
/// `0.0`/`-0.5`/`0.0`.
///
/// # Original
/// - Ghidra: `FUN_80a973d0` at `0x80A973D0` (348 bytes)
/// - Symbol: `daEnJumpdai_c::executeState_CarryUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a973d0_FUN_80a973d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Writes `+0x102`, `+0x348`, `+0x114`, `+0x5EC`, `+0xE8`, `+0xEC`, `+0xF0`;
/// runs [`animate_jumpdai_squash_80a97180`] at the end.
///
/// # Safety
/// The player, the `+0x394` controller and the `+0x1EC` record must be valid.
///
/// # Confidence
/// medium - the branches and stores are explicit; the state roles and
/// `0x80129910`/`0x8006EF40` are inferred from their arguments.
pub unsafe fn execute_state_carry_up(actor: usize) {
    let player = call1(
        FN_8005F900,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
    ) as usize;

    if (crate::game::layouts::DActor::at(actor as usize).unk_12c() & 2) == 0
        && (crate::game::layouts::DActor::at(actor as usize).unk_12c() & 1) == 0
        && call2(FN_80056CF0, player as u32, 4) == 0
    {
        let facing = call1(FN_80129910, player as u32) as i32 as i16;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((DBaseActor::at(player).angle().y().wrapping_add(facing) as u16) as i16);
    } else {
        crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).unk_130());
        crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EDE8))));
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(STATE_80B74238) as u32,
        );
    }

    DaEnJumpdai::at(actor).set_blend_rate(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    if call2(FN_80056CF0, player as u32, 0x46) == 0
        && call2(FN_8006EF40, (actor + DActor::OFFSET_BC) as u32, 0) != 0
        && state_has_name(controller_state(actor + DActorMultiState::OFFSET_STATE_MGR), crate::platform::rel(STATE_80B74238)) == 0
    {
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(STATE_80B74238) as u32,
        );
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EDEC))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    }

    call1(crate::platform::rel(FN_80A97180), actor as u32);
}

/// Launch step: seeds `speed.x` from the player's motion, sets `speed.y` to a
/// constant and clears all four slots.
///
/// The side byte `+0x348` indexes the `2.5`/`-2.5` table [`DAT_80B2EDF0`], and
/// `0.75` times the player's `+0xE8` is added. The target speed `+0xEC`
/// becomes `-1.5` and `+0xF0` becomes `0.0`. The airborne flag `+0x62E` is set
/// when the player is in a hit record and its speed is below `0.5`, the drift
/// flag `+0x604` is raised, the model record is refreshed, the four slots are
/// reset through [`reset_jumpdai_slot_80a96990`], and the spawn Z at `+0x600` is restored to
/// `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80a97530` at `0x80A97530` (264 bytes)
/// - Symbol: `daEnJumpdai_c::initializeState_CarryUpThrow()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97530_FUN_80a97530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Writes the speed triplet, `+0x62E`, `+0x604`, `+0xB4` and four slots; runs
/// `0x80096F60`, `0x8006EF40` and `0x80097050`.
///
/// # Safety
/// The player and the hit record must be valid.
///
/// # Confidence
/// medium - the arithmetic and every store are explicit; the flag meanings are
/// inferred from the later steps.
pub unsafe fn initialize_state_carry_up_throw(actor: usize) {
    let player = call1(
        FN_8005F900,
        (crate::game::layouts::DActor::at(actor as usize).owner_player() as u8) as i8 as i32 as u32,
    ) as usize;
    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let base = crate::game::layouts::Dat80b2edf0Record::at(crate::platform::rel(DAT_80B2EDF0)).entry(side);
    let add = read_f32(crate::platform::rel(DAT_80B2EDF8)) * DBaseActor::at(player).speed().x();

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EDFC))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(base + add);

    let record = call1(FN_80070CB0, (player + DActor::OFFSET_BC) as u32);
    if record == 0 || read_f32(crate::platform::rel(DAT_80B2EE00)) <= DBaseActor::at(player).speed().x().abs() {
        DaEnJumpdai::at(actor).set_airborne_flag((0) as i16);
    } else {
        DaEnJumpdai::at(actor).set_airborne_flag((1) as i16);
    }

    DaEnJumpdai::at(actor).set_drift_flag((1) as i32);
    call1(FN_80096F60, actor as u32);
    call2(
        FN_8006EF40,
        (actor + DActor::OFFSET_BC) as u32,
        crate::game::layouts::DActor::at(actor as usize).bc().unk_88(),
    );
    call1(FN_80097050, actor as u32);

    let mut slot = 0;
    while slot < 4 {
        reset_jumpdai_slot_80a96990(actor, slot);
        slot += 1;
    }
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(DaEnJumpdai::at(actor).spawn_z().to_bits()));
}

/// Air step: advances the drift, then chooses the target vertical speed and
/// applies the side flip.
///
/// The hit record (`0x80070CB0`) is tested first; without one, the state word
/// at `+0x274` decides the branch: with bit `0x3C000000` set
/// the target speed becomes `-0.8125`; with the airborne flag `+0x62E` clear
/// the current speed is halved, the target becomes `2.0` and the flag is set;
/// otherwise the speed is zeroed and the platform returns to
/// [`STATE_80B741B8`]. A side-shift mask `0x15 << side` then flips `+0x348`,
/// `speed.x` and `speed_target.x`. The body ends with the
/// `0x80097170` ground probe and `0x80064F50(actor, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a97650` at `0x80A97650` (324 bytes)
/// - Symbol: `daEnJumpdai_c::executeState_CarryUpThrow()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97650_FUN_80a97650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Writes `+0xEC`, `+0xE8`, `+0x62E`, `+0x38D`, `+0x348`, `+0xF4`; may switch
/// the state.
///
/// # Safety
/// The hit record, the state vtable and the `+0x1EC` block must be valid.
///
/// # Confidence
/// high - both branches, the side-shift mask and the double-scaled probe are
/// explicit.
pub unsafe fn execute_state_carry_up_throw(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);
    crate::platform::in_frame(crate::platform::rel(0x80A9_7110u32), || step_jumpdai_yaw_80a97110(actor));
    call1(FN_80096F60, actor as u32);
    call2(
        FN_8006EF40,
        (actor + DActor::OFFSET_BC) as u32,
        crate::game::layouts::DActor::at(actor as usize).bc().unk_88(),
    );
    call1(FN_80097050, actor as u32);

    let zero = platform::read_u32(crate::platform::rel(DAT_80B2ECD4));
    let record = call1(FN_80070CB0, (actor + DActor::OFFSET_BC) as u32);
    if record == 0 {
        if (crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x3C00_0000) != 0 {
            crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2EE04))));
        }
    } else if DaEnJumpdai::at(actor).airborne_flag() == 0 {
        let speed = crate::game::layouts::DBaseActor::at(actor as usize).speed().x() * read_f32(crate::platform::rel(DAT_80B2EE00));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ED44))));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(speed);
        DaEnJumpdai::at(actor).set_airborne_flag((1) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(zero));
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(zero));
        crate::game::layouts::DActor::at(actor as usize).set_owner_player((0xFF as u8) as i8);
        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        call2(
            platform::read_u32(vtable + crate::game::vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor as u32,
            crate::platform::rel(STATE_80B741B8) as u32,
        );
    }

    // observed: the mask is `0x15 << (u8 at +0x348)`; PowerPC `slw` yields 0
    // for a shift of 32 or more, which `checked_shl` reproduces.
    let shift = crate::game::layouts::DActor::at(actor as usize).facing() as u32;
    let mask = crate::game::layouts::DActor::at(actor as usize).bc().unk_88() & 0x15u32.checked_shl(shift).unwrap_or(0);
    if mask != 0 {
        crate::game::layouts::DActor::at(actor as usize).set_facing(crate::game::layouts::DActor::at(actor as usize).facing() ^ 1);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed().x());
        crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(-crate::game::layouts::DBaseActor::at(actor as usize).speed_target().x());
    }

    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B2ED38)) as f64,
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    call2(FN_80064F50, actor as u32, 0);
}

/// Land step: latches the input bit, restores the height and runs the contact
/// helper.
///
/// Bit 0 of `0x80096E60(actor)` selects the branch. With the bit clear, a set
/// `+0x61A` is consumed: `+0xE8` becomes the stored `+0x5D8` when `+0x610` is
/// set, otherwise `0.0`, and both flags are cleared. With the bit set, `+0x61A`
/// is raised, `+0x610` is cleared, `+0xE8` becomes `0.0`, and a non-zero
/// `+0x440` is copied into `+0x5D8` with `+0x610` raised. The body then runs
/// the `0x80097170` probe, clears `+0x5EC`, runs `0x80A97180`, lazily builds
/// the `(9.0, 2.0)` vector at [`DAT_80B742B0`] and calls [`execute_state_move_80a969c0`] with id
/// `0x12`.
///
/// # Original
/// - Ghidra: `FUN_80a977c0` at `0x80A977C0` (312 bytes)
/// - Symbol: `daEnJumpdai_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a977c0_FUN_80a977c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - platform instance.
///
/// # Side effects
/// Writes `+0x61A`, `+0x610`, `+0xE8`, `+0x5D8`, `+0x5EC`; initialises the BSS
/// vector `0x80B742AC..0x80B742B4` on first use.
///
/// # Safety
/// The BSS vector and every callee must be valid.
///
/// # Confidence
/// high - both branches, the lazy initialiser and the three calls are explicit;
/// `0x80A969C0` keeps its address because its export is damaged.
pub unsafe fn execute_state_move_80a977c0(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let input = call1(FN_80096E60, actor as u32);
    if (input & 1) == 0 {
        if DaEnJumpdai::at(actor).input_latch() != 0 {
            DaEnJumpdai::at(actor).set_input_latch((0) as i16);
            if DaEnJumpdai::at(actor).move_saved() == 0 {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
            } else {
                crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(DaEnJumpdai::at(actor).saved_move_x().to_bits()));
            }
            DaEnJumpdai::at(actor).set_move_saved((0) as i16);
        }
    } else {
        DaEnJumpdai::at(actor).set_input_latch((1) as i16);
        DaEnJumpdai::at(actor).set_move_saved((0) as i16);
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(read_f32(crate::platform::rel(DAT_80B2ECD4)));
        if DEn::at(actor).move_offset().x() != read_f32(crate::platform::rel(DAT_80B2ECD4)) {
            DaEnJumpdai::at(actor).set_move_saved((1) as i16);
            DaEnJumpdai::at(actor).set_saved_move_x(DEn::at(actor).move_offset().x());
        }
    }

    call3_f64(
        FN_80097170,
        read_f32(crate::platform::rel(DAT_80B2ED38)) as f64,
        actor as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    DaEnJumpdai::at(actor).set_blend_rate(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    call1(crate::platform::rel(FN_80A97180), actor as u32);

    if platform::read_u8(crate::platform::rel(DAT_80B742AC)) == 0 {
        platform::write_u32(crate::platform::rel(DAT_80B742B0), platform::read_u32(crate::platform::rel(DAT_80B2EE08)));
        platform::write_u32(crate::platform::rel(DAT_80B742B4), platform::read_u32(crate::platform::rel(DAT_80B2ED44)));
        platform::write_u8(crate::platform::rel(DAT_80B742AC), 1);
    }
    let mut vector = crate::platform::GuestLocal::new( [
        platform::read_u32(crate::platform::rel(DAT_80B742B0)),
        platform::read_u32(crate::platform::rel(DAT_80B742B4)),
    ]);
    call3(crate::platform::rel(FN_80A969C0), actor as u32, 0x12, vector.as_mut_ptr() as u32);
}

/// Model-matrix refresh of the `+0x550` node with its kind-test sub-block.
///
/// # Original
/// - Ghidra: `FUN_80a96230` at `0x80A96230` (572 bytes)
/// - Symbol: `daEnRemoconCannon_c::calcTiltPos()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a96230_FUN_80a96230.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x5F8/+0x5FC` are the two state floats, `+0x394` the
///   kind-test owner, `+0x38D` the part id byte, `+0x7C` and `+0x550` the two
///   transform nodes, `+0x5F4` the state word tested last.
///
/// # Side effects
/// Publishes `+0x5F8` into `+0x5FC`, runs the `+0x394` `vt[0x28]`/`vt[0x14]`
/// kind test, and in the matching case builds and concatenates a translation
/// matrix from the part samples. It then rebuilds `+0x7C` from `+0xAC..+0xB4`
/// and the `+0x100..+0x104` angles, snapshots three rows into
/// `+0x5A0..+0x5A8`, writes `+0x5AC = row[1] - 2.0`, restores `+0x5FC` and, when
/// `+0x5F4 == 1`, calls the `+0x654` vtable slot `+0x10`.
///
/// # Safety
/// The actor, its `+0x394` owner object, the `+0x550` node and the model
/// returned by `0x80056E30` must all be live.
///
/// # Confidence
/// high - every call site and every store is literal in the export; the only
/// elided values are the two `f31` `psq_st qr0` spills.
pub unsafe fn da_en_remocon_cannon_c_calc_tilt_pos(this: usize) {
    // 0x80A96250..0x80A96258: record `+0x5FC` and publish `+0x5F8` instead.
    let saved = DaEnJumpdai::at(this).squash_prev();
    DaEnJumpdai::at(this).set_squash_prev(DaEnJumpdai::at(this).squash_scale());

    // 0x80A9625C: `lwzu r12,0x394(r3)`; the receiver of both calls is explicit.
    let holder = platform::read_u32(this + DActorMultiState::OFFSET_STATE_MGR) as usize;
    let owner = call1(FBase::at(holder).manager().execute_node().next() as usize, (this + DActorMultiState::OFFSET_STATE_MGR) as u32) as usize;
    let kind = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(W130_TOKEN_80B741F8),
    );

    if kind != 0 {
        // 0x80A96290: the part is only rebuilt when `0x80056CF0(part, 4)` fails.
        let part = call1(
            W130_FN_8005F900,
            (crate::game::layouts::DActor::at(this as usize).owner_player() as u8) as i8 as i32 as u32,
        );
        if call2(W130_FN_80056CF0, part, 4) == 0 {
            let mut samples = crate::platform::GuestLocal::new( [0u32; 3]);
            call2(W130_FN_8012DE80, samples.as_mut_ptr() as u32, part);
            let base = samples.as_ptr() as usize;
            let mut mtx = crate::platform::GuestLocal::new( [0u32; 12]);
            call4_f64_f64_f64(
                W130_FN_801C0BD0,
                read_f32(base) as f64,
                read_f32(base + 4) as f64,
                read_f32(base + 8) as f64,
                mtx.as_mut_ptr() as u32,
            );
            let model = call1(W130_FN_80056E30, part) as usize;
            call3(
                W130_FN_801C0540,
                mtx.as_mut_ptr() as u32,
                (model + 0x108) as u32,
                mtx.as_mut_ptr() as u32,
            );
            call2(W130_FN_8016F130, mtx.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
        }
    }

    // 0x80A962FC: rebuild `+0x7C` from the position and the three angles.
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        W130_FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        W130_FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    // observed: the middle angle goes to `0x8016EDD0`, the first to
    // `0x8016ECB0` and the third to `0x8016EEF0`.
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016EDD0, angles[1]);
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016ECB0, angles[0]);
    w130_rotate(this + DBaseActor::OFFSET_MATRIX, W130_FN_8016EEF0, angles[2]);

    call2(W130_FN_8016A170, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    let mut orientation = crate::platform::GuestLocal::new( [
        DEn::at(this).boyo_scale().x().to_bits(),
        DEn::at(this).boyo_scale().y().to_bits(),
        DEn::at(this).boyo_scale().z().to_bits(),
    ]);
    call2(
        W130_FN_8016A150,
        (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32,
        orientation.as_mut_ptr() as u32,
    );
    call2(W130_FN_8016A1A0, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, 0);
    call1(W130_FN_80168400, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32);

    // 0x80A963DC: slot 2 keeps words 3, 7 and 11 as the three `y` rows.
    let mut rows = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(W130_FN_80168180, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, 2, rows.as_mut_ptr() as u32);
    DaEnJumpdai::at(this).set_mtx_y_row_0(f32::from_bits(rows[3]));
    DaEnJumpdai::at(this).set_landing_y(f32::from_bits(rows[7]));
    DaEnJumpdai::at(this).set_mtx_y_row_2(f32::from_bits(rows[11]));

    let mut row = crate::platform::GuestLocal::new( [0u32; 4]);
    call3(W130_FN_80168230, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, 0, row.as_mut_ptr() as u32);
    DaEnJumpdai::at(this).set_base_height(read_f32(row.as_ptr() as usize + 4) - read_f32(crate::platform::rel(W130_DAT_80B2ED44)));
    DaEnJumpdai::at(this).set_squash_prev(saved);
    call2(W130_FN_8016A1A0, (this + DaEnJumpdai::OFFSET_ANIM_HOLDER) as u32, 0);

    if (DaEnJumpdai::at(this).variant()) as u32 == 1 {
        let vtable = DaEnJumpdai::at(this).anim_controller() as usize;
        let _ = call1(platform::read_u32(vtable + 0x10) as usize, (this + DaEnJumpdai::OFFSET_ANIM_CONTROLLER) as u32);
    }
}

// --- 128c.1 `0x80A96DC0` spring-platform bounce phase ------------------------

/// Re-arms one player slot of the `jump_step` spring platform and launches it.
///
/// `mode` is the per-slot hit-flag word: the value `1` selects player table A
/// (`0x8005F900`), every other value table B (`0x8005FA60`). A player inside the
/// `0x3C000000` band of `+0x274`, or carrying flag 4 or 6, is reset through
/// `0x80A96990` instead. Otherwise the slot's bounce phase (`+0x624`) picks the
/// speed: phase 1 uses the 32-entry compression table indexed by the player's
/// height difference, phase 2 always uses `6.0`. A live hit also emits SE `663`
/// or `664` and calls the player's `+0x3FC` blend slot with the speed and
/// `this->+0x5EC`.
///
/// # Original
/// - Ghidra: `FUN_80a96dc0` at `0x80A96DC0` (848 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a96dc0_FUN_80a96dc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the spring platform; `+0x5B0` per-slot speed, `+0x5C0`/`+0x5DC`
///   per-slot anchor pairs, `+0x5A4` the height floor, `+0x5AC` the base height,
///   `+0x5EC` the second blend rate, `+0x608`/`+0x61C`/`+0x624` the per-slot
///   words, `+0x632` the platform state id.
/// - `mode`: the raw per-slot hit-flag word; `1` selects table A.
/// - `slot`: player slot `0..3`.
///
/// # Side effects
/// Writes the player's `+0x10C`/`+0xAC`/`+0xB0`, the platform's per-slot words,
/// and may play one SE and call the player's `+0x3FC` vtable slot.
///
/// # Safety
/// `slot` must be `0..3`; the player object, its vtable and the platform's
/// per-slot arrays must be live.
///
/// # Confidence
/// high - every constant, branch and call argument is literal. A negative height
/// difference would index below the original's stack copy of the table; the port
/// clamps such an index to entry 0.
pub unsafe fn launch_jumpdai_slot_80a96dc0(this: usize, mode: u32, slot: i32) {
    let player = if mode == 1 {
        call1(FN_8005F900, slot as u32) as usize
    } else {
        call1(W146_FN_8005FA60, slot as u32) as usize
    };

    if DActor::at(player).bc().unk_88() & 0x3C00_0000 != 0
        || call2(FN_80056CF0, player as u32, 4) != 0
        || call2(FN_80056CF0, player as u32, 6) != 0
    {
        reset_jumpdai_slot_80a96990(this, slot);
        return;
    }

    DBaseActor::at(player).set_forward_speed(read_f32(crate::platform::rel(W146_F32_80B2ECD4)));

    let index = slot as usize;
    let mut armed = false;

    if call1(W146_FN_8005E6F0, (player + DaPlBase::OFFSET_UNK_EA4) as u32) != 0 {
        if crate::game::layouts::DaEnJumpdai::at(this).arr_624(index) != 3 {
            let speed = if DaEnJumpdai::at(this).collapse_timer() < 7 {
                let difference =
                    (DBaseActor::at(player).pos().y() - DaEnJumpdai::at(this).base_height()) as i32;
                if difference < 32 {
                    // unknown: a negative difference indexes below the table copy
                    // in the original frame; the port keeps the lowest entry.
                    read_f32(crate::platform::rel(W146_F32_80B2ED50) + difference.max(0) as usize * 4)
                } else {
                    read_f32(crate::platform::rel(W146_F32_80B2EDD0))
                }
            } else {
                read_f32(crate::platform::rel(W146_F32_80B2EDD4))
            };
            crate::game::layouts::DaEnJumpdai::at(this).set_arr_5b0(index, speed);
            crate::game::layouts::DaEnJumpdai::at(this).set_arr_624_u16(index, 1);
            armed = true;
        }
    } else if DaEnJumpdai::at(this).collapse_timer() == 6 {
        if crate::game::layouts::DaEnJumpdai::at(this).arr_624(index) == 0 {
            crate::game::layouts::DaEnJumpdai::at(this).set_arr_5b0(index, read_f32(crate::platform::rel(W146_F32_80B2EDD0)));
            crate::game::layouts::DaEnJumpdai::at(this).set_arr_624_u16(index, 2);
        }
        // observed: the export sets the breadcrumb outside the phase test.
        armed = true;
    }

    if DaEnJumpdai::at(this).collapse_timer() < 7 && armed {
        DBaseActor::at(player).set_forward_speed(read_f32(crate::platform::rel(W146_F32_80B2ECD4)));
        let phase = crate::game::layouts::DaEnJumpdai::at(this).arr_624(index);
        if phase == 2 {
            let mut point = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
            call4(
                FN_80198C30,
                platform::read_u32(DAT_80429D60),
                0x297,
                point.as_ptr() as u32,
                0,
            );
            let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
            call6_f64x2(
                platform::read_u32(vtable + 0x3FC) as usize,
                crate::game::layouts::DaEnJumpdai::at(this).arr_5b0(index) as f64,
                DaEnJumpdai::at(this).blend_rate() as f64,
                player as u32,
                1,
                2,
                0,
            );
        } else if phase == 1 {
            let mut point = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
            call4(
                FN_80198C30,
                platform::read_u32(DAT_80429D60),
                0x298,
                point.as_ptr() as u32,
                0,
            );
            let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
            call6_f64x2(
                platform::read_u32(vtable + 0x3FC) as usize,
                crate::game::layouts::DaEnJumpdai::at(this).arr_5b0(index) as f64,
                DaEnJumpdai::at(this).blend_rate() as f64,
                player as u32,
                1,
                1,
                0,
            );
            crate::game::layouts::DaEnJumpdai::at(this).set_arr_624_u16(index, 3);
        }
    }

    if crate::game::layouts::DaEnJumpdai::at(this).arr_624(index) == 0 {
        DBaseActor::at(player).pos().set_x(crate::game::layouts::DaEnJumpdai::at(this).arr_5c0(index)
                + (crate::game::layouts::DBaseActor::at(this as usize).pos().x() - crate::game::layouts::DaEnJumpdai::at(this).arr_5dc(index)));
    }
    if DBaseActor::at(player).pos().y() < DaEnJumpdai::at(this).landing_y() {
        DBaseActor::at(player).pos().set_y(DaEnJumpdai::at(this).landing_y());
    }

    call2(W146_FN_80056C70, player as u32, 0x86);

    if DaEnJumpdai::at(this).collapse_timer() == 1 {
        crate::game::layouts::DaEnJumpdai::at(this).set_arr_624_u16(index, 0);
        crate::game::layouts::DaEnJumpdai::at(this).set_arr_61c(index, 0);
        crate::game::layouts::DaEnJumpdai::at(this).set_arr_608(index, 0);
        crate::game::layouts::DaEnJumpdai::at(this).set_arr_5b0(index, read_f32(crate::platform::rel(W146_F32_80B2ECD4)));
    }
}

// --- 130c.4 `0x80A97180` twelve-frame collapse ladder -----------------------

/// Runs the actor's twelve-frame collapse animation.
///
/// `+0x632` counts down once per frame, [`start_jumpdai_bounce_timer_80a967b0`] performs the shared
/// step, and while the counter is non-zero each of the four `+0x61C` slots is
/// passed to [`launch_jumpdai_slot_80a96dc0`] with its index. At the `1` frame the `+0x62C`
/// word is cleared and `+0x631` becomes `4`. The remaining block maps the
/// counter onto `+0x630` (mode `0`..`3`) and `+0x5F8` (scale), then copies the
/// four `+0x590..0x59C` values to `+0x164..0x170` while the timer runs, with the
/// `+0x5D0` value divided by `2.0 - scale` (`+0x5D4` is copied unchanged) after
/// the first frame.
///
/// # Original
/// - Ghidra: `FUN_80a97180` at `0x80A97180` (476 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97180_FUN_80a97180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x632` timer, `+0x61C` four slot values, `+0x630`
///   mode byte, `+0x5F8` scale, `+0x5D0/+0x5D4` and `+0x590..0x59C` pairs.
///
/// # Side effects
/// Writes the timer, the mode/scale fields and the `+0x164..0x170` block.
///
/// # Safety
/// `this` and both callees must be live.
///
/// # Confidence
/// medium - the ladder boundaries, the four constants and every store are
/// literal; the field roles are `// inferred:` from the shape of the ladder.
pub unsafe fn animate_jumpdai_squash_80a97180(this: usize) {
    let mut timer = DaEnJumpdai::at(this).collapse_timer();
    if timer != 0 {
        timer -= 1;
        DaEnJumpdai::at(this).set_collapse_timer(timer);
    }
    call1(crate::platform::rel(0x80A9_67B0), this as u32);

    if DaEnJumpdai::at(this).collapse_timer() != 0 {
        for i in 0..4usize {
            // observed: `lhz r4,0x61c(r29)` — zero-extended, not `lha`.
            let slot = crate::game::layouts::DaEnJumpdai::at(this).arr_61c(i);
            if slot != 0 {
                crate::platform::in_frame(crate::platform::rel(0x80A9_6DC0u32), || launch_jumpdai_slot_80a96dc0(this, slot as i32 as u32, i as i32));
            }
        }
    }

    let timer = DaEnJumpdai::at(this).collapse_timer();
    if timer == 1 {
        DaEnJumpdai::at(this).set_hit_flag((0) as i16);
        DaEnJumpdai::at(this).set_countdown(4);
    }

    let quarter = read_f32(crate::platform::rel(0x80B2_EDDC));
    let sixteenth = read_f32(crate::platform::rel(0x80B2_EDD8));
    let base = read_f32(crate::platform::rel(0x80B2_ED38));
    let count = timer as u32;
    if count < 0xC {
        if count < 7 {
            if count < 4 {
                DaEnJumpdai::at(this).set_anim_mode(0);
                DaEnJumpdai::at(this).set_squash_scale(base);
            } else {
                DaEnJumpdai::at(this).set_anim_mode(3);
                DaEnJumpdai::at(this).set_squash_scale(quarter + quarter * (7 - count) as f32);
            }
        } else {
            DaEnJumpdai::at(this).set_squash_scale(quarter);
            DaEnJumpdai::at(this).set_anim_mode(2);
        }
    } else {
        DaEnJumpdai::at(this).set_anim_mode(1);
        DaEnJumpdai::at(this).set_squash_scale(base - sixteenth * (0x11 - count as i32) as f32);
    }

    if timer != 0 {
        if timer == 1 {
            DaEnJumpdai::at(this).set_cc_20_copy(DaEnJumpdai::at(this).squash_ref_a());
            DaEnJumpdai::at(this).set_cc_28_copy(DaEnJumpdai::at(this).squash_ref_b());
        } else {
            let ratio =
                DaEnJumpdai::at(this).squash_ref_a() / (read_f32(crate::platform::rel(0x80B2_ED44)) - DaEnJumpdai::at(this).squash_scale());
            DaEnJumpdai::at(this).set_cc_20_copy(ratio);
            DaEnJumpdai::at(this).set_cc_28_copy(ratio);
        }
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_1c(f32::from_bits(DaEnJumpdai::at(this).cc_1c_copy().to_bits()));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_20(f32::from_bits(DaEnJumpdai::at(this).cc_20_copy().to_bits()));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_24(f32::from_bits(DaEnJumpdai::at(this).cc_24_copy().to_bits()));
        crate::game::layouts::DActor::at(this as usize).cc().set_unk_28(f32::from_bits(DaEnJumpdai::at(this).cc_28_copy().to_bits()));
    }
}

// --- 134b.11 `0x80A969C0` carrier contact test -------------------------------

/// Tests the actor's expanded box against a player's swept segment and keeps
/// the per-state contact counter.
///
/// The body only runs when the game-mode byte `0x8042A1C8+0x120D` is outside
/// `0x20..0x22`. The box is `(x -/+ extent[0], y -/+ extent[1], z)`. A state
/// below `4` resolves the player through `0x8005F900(state)`; the `0x16`-byte
/// flag table can set the state to `0xFFFFFFFF`, and the swept-segment hit
/// either clears `+0x634` or increments it up to `0x3D`, after which the slot
/// is notified and released. A state of `4` or more instead adopts the state
/// byte of a nearby kind-`1` actor returned by `0x80064740`.
///
/// # Original
/// - Ghidra: `FUN_80a969c0` at `0x80A969C0` (844 bytes)
/// - Symbol: `daEnJumpdai_c::executeState_Move()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a969c0_FUN_80a969c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: the carrier; `+0x128` the state slot, `+0x634` the counter,
///   `+0xAC`/`+0xB0`/`+0xB4` its box centre.
/// - `row`: column into the `0x16`-byte flag rows (the caller passes `0x12`).
/// - `extent`: address of `{f32 x_half, f32 y_half}`.
///
/// # Returns
/// Always `0`; the result is the counter side effect.
///
/// # Side effects
/// May rewrite `+0x128`, `+0x634`, a player position and the stage enter/leave
/// notifications. `docs/SPEC_WAVE151_ENEMIES.md` shows `+/- 2.0` widen on the
/// adopt arm; the raw stream does not have it, and this port omits it.
///
/// # Safety
/// The resolved players and the two global tables must be live.
///
/// # Confidence
/// medium - both arms, the `0x16` table, the `0x23C` block and the `0x3D`
/// limit are literal; the two `+0x6C` vtable dispatches return an object whose
/// first byte is used as the state id, and that class is not named.
pub unsafe fn execute_state_move_80a969c0(actor: usize, row: i32, extent: usize) -> u32 {
    let mode = platform::read_u8(platform::read_u32(W152_PTR_8042A1C8) as usize + 0x120D);
    if mode.wrapping_sub(0x20) <= 2 {
        return 0;
    }

    let half_x = f32::from_bits(FBase::at(extent).id());
    let half_y = DaEnJumpdaiExtent::at(extent).unk_4();
    let z = DBaseActor::at(actor).pos().z();
    let mut minimum = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() - half_x,
        DBaseActor::at(actor).pos().y() - half_y,
        z,
    ]);
    let mut maximum = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x() + half_x,
        DBaseActor::at(actor).pos().y() + half_y,
        z,
    ]);

    let state = (DActor::at(actor).unk_128()) as u32;
    if state < 4 {
        let flags = platform::read_u32(W152_PTR_80429F7C) as usize;
        let cell = platform::read_u8(flags + state as usize * 0x16 + row as usize + 0xAFE);
        if cell != 0 {
            // observed 0x80A96A7C: `li r0,-1` then `stw r0,0x128(r3)` — the
            // stored word is -1, not the cell index minus one (the sibling arm
            // below already writes `0xFFFF_FFFF`).
            DActor::at(actor).set_unk_128((0xFFFF_FFFF as u32) as i32);
        }
    }

    if ((DActor::at(actor).unk_128()) as u32) < 4 {
        let state = (DActor::at(actor).unk_128()) as u32;
        let player = call1(FN_8005F900, state) as usize;
        if player == 0 {
            return 0;
        }
        let ride = call1(W152_FN_80147B60, player as u32);
        let mut vector = crate::platform::GuestLocal::new( [0f32; 4]);
        call2(W152_FN_80141F70, player as u32, vector.as_mut_ptr() as u32);
        let sy = vector[1] + DBaseActor::at(player).pos().y();
        let sx = vector[0] + DBaseActor::at(player).pos().x();
        let sz = DBaseActor::at(player).pos().z();
        let sa = call1_f64_ret_f32(FN_80101AA0, sx as f64);
        let widen = read_f32(crate::platform::rel(W152_F32_80B2ED44));
        let mut lower = crate::platform::GuestLocal::new( [sa - vector[2] - widen, sy - vector[3], sz]);
        let mut upper = crate::platform::GuestLocal::new( [sa + vector[2] + widen, sy + vector[3], sz]);

        let block = platform::read_u32(W152_PTR_8042A320) as usize;
        if platform::read_u8(block + state as usize * 0x23C + 0x381) == 0 {
            call2(W152_FN_800B3600, state, row as u32);
        }

        let hit = call5_f64(
            W152_FN_800B3100,
            read_f32(crate::platform::rel(W152_F32_80B2ECD4)) as f64,
            minimum.as_mut_ptr() as u32,
            maximum.as_mut_ptr() as u32,
            lower.as_mut_ptr() as u32,
            upper.as_mut_ptr() as u32,
        );
        if hit != 0 && ride != 0 {
            DaEnJumpdai::at(actor).set_contact_counter(0);
        } else if DaEnJumpdai::at(actor).contact_counter() < 0x3D {
            DaEnJumpdai::at(actor).set_contact_counter(DaEnJumpdai::at(actor).contact_counter() + 1);
        } else {
            call3(W152_FN_800B3750, state, row as u32, 0);
            DActor::at(actor).set_unk_128((0xFFFF_FFFF as u32) as i32);
        }
        return 0;
    }

    let mut scratch = crate::platform::GuestLocal::new( [0u8; 8]);
    let other = call2(
        W152_FN_80064740,
        actor as u32,
        scratch.as_mut_ptr() as u32,
    ) as usize;
    if other == 0 || DActor::at(other).kind() != 1 {
        return 0;
    }

    let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
    let kind_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
    let kind = platform::read_u8(kind_ptr + FBase::OFFSET_ID);
    let flags = platform::read_u32(W152_PTR_80429F7C) as usize;
    let cell = (kind as i8 as i32)
        .wrapping_mul(0x16)
        .wrapping_add(row)
        .wrapping_add(0xAFE);
    if platform::read_u8(flags.wrapping_add(cell as u32 as usize)) != 0 {
        return 0;
    }

    let ride = call1(W152_FN_80147B60, other as u32);
    let mut vector = crate::platform::GuestLocal::new( [0f32; 4]);
    call2(W152_FN_80141F70, other as u32, vector.as_mut_ptr() as u32);
    let sy = vector[1] + DBaseActor::at(other).pos().y();
    let sz = DBaseActor::at(other).pos().z();
    let sa = call1_f64_ret_f32(
        FN_80101AA0,
        (vector[0] + DBaseActor::at(other).pos().x()) as f64,
    );
    let mut lower = crate::platform::GuestLocal::new( [sa - vector[2], sy - vector[3], sz]);
    let mut upper = crate::platform::GuestLocal::new( [sa + vector[2], sy + vector[3], sz]);

    let hit = call5_f64(
        W152_FN_800B3100,
        read_f32(crate::platform::rel(W152_F32_80B2ECD4)) as f64,
        minimum.as_mut_ptr() as u32,
        maximum.as_mut_ptr() as u32,
        lower.as_mut_ptr() as u32,
        upper.as_mut_ptr() as u32,
    );
    if ride != 0 && hit != 0 {
        let vtable = platform::read_u32(other + DBase::OFFSET_VPTR) as usize;
        let kind_ptr = call1(platform::read_u32(vtable + 0x6C) as usize, other as u32) as usize;
        DActor::at(actor).set_unk_128((platform::read_u8(kind_ptr + FBase::OFFSET_ID) as i8 as i32 as u32) as i32);
    }
    0
}

// --- 135b.1 `0x80A965D0` platform per-player ride registration --------------

/// Registers one rider in a platform's per-player slot arrays.
///
/// `rec_a` holds the platform at `+4` and `rec_b` the player at `+4`. Only
/// actor kinds `1` (player) and `2` (carried object) qualify; a kind-`2`
/// record whose `+0x2D` substate is `0x0F` is rejected. The slot index is the
/// first byte of the player's state object, read through slot `+0x6C` of the
/// `+0x60` vtable.
///
/// When the platform reports one of its two ride states and both slot words
/// (`+0x61C`, `+0x612`) are clear, the snap query [`da_en_remocon_cannon_c_undef_80a964e0`] runs. On
/// success the slot is marked (`1` for a player, `2` for a carried object),
/// the `+0x5C0`/`+0x5DC` `f32` arrays take the player's and the platform's x,
/// `+0x62C` becomes `1`, the player's `+0x10C` is cleared, and the `+0x608`
/// slot is armed when the player object is still linked.
///
/// # Original
/// - Ghidra: `FUN_80a965d0` at `0x80A965D0` (280 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a965d0_FUN_80a965d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `rec_a`: platform-side callback record; `+4` is the platform instance.
/// - `rec_b`: player-side callback record; `+4` is the player object and
///   `+0x2D` the substate byte that suppresses the kind-`2` path.
///
/// # Side effects
/// Writes the four per-slot arrays on the platform plus `+0x62C`, and clears
/// the player's `+0x10C`.
///
/// # Safety
/// Both records, the resolved platform and player, and the player's state
/// object must be live. The slot index is used as a signed character, so a
/// negative value reaches before the arrays exactly as in the original.
///
/// # Confidence
/// medium - every guard, array index and store is literal in the raw stream;
/// the two callback-record types are not established by this module (the body
/// has no `bl` caller, only the data word at `0x80B2ED30`).
pub unsafe fn register_jumpdai_rider_80a965d0(rec_a: usize, rec_b: usize) {
    let this = DaEnJumpdaiRecA::at(rec_a).unk_4() as usize;
    let player = DaEnJumpdaiRecB::at(rec_b).unk_4() as usize;
    let kind = DActor::at(player).kind();

    if kind != 1 && kind != 2 {
        return;
    }
    if kind == 2 && DaEnJumpdaiRecB::at(rec_b).unk_2d() == 0x0F {
        return;
    }
    // observed: `li r27,1` with the `li r27,2` arm taken only for kind 2.
    let mark: u16 = if kind == 2 { 2 } else { 1 };

    // observed: the state object is the first byte of the `+0x6C` vtable call
    // on the player; it is a signed character index.
    let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
    let state_getter = platform::read_u32(vtable + 0x6C) as usize;
    let state = call1(state_getter, player as u32) as usize;
    let slot = ActUnk80a965d0State::at(state).unk_0() as i8 as i32;

    // observed: `iVar4 = cVar1 * 2` / `iVar6 = iVar8 + cVar1 * 4`, both added
    // to the platform pointer with 32-bit wrap.
    let pair_offset = (slot * 2) as u32 as usize;
    let word_offset = (slot * 4) as u32 as usize;

    if crate::platform::in_frame(crate::platform::rel(0x80A9_66F0u32), || check_jumpdai_ride_state_80a966f0(this)) == 0 {
        return;
    }
    let flags = this.wrapping_add(pair_offset);
    if DaEnJumpdaiFlags::at(flags as usize).unk_61c() != 0 || DaEnJumpdaiFlags::at(flags as usize).unk_612() != 0 {
        return;
    }
    if crate::platform::in_frame(crate::platform::rel(0x80A9_6500u32), || da_en_remocon_cannon_c_undef_80a964e0(this, rec_a, player)) == 0 {
        return;
    }

    DaEnJumpdaiFlags::at(flags as usize).set_unk_61c(mark);
    let arrays = this.wrapping_add(word_offset);
    DaEnJumpdaiArrays::at(arrays as usize).set_unk_5c0(DBaseActor::at(player).pos().x().to_bits());
    DaEnJumpdaiArrays::at(arrays as usize).set_unk_5dc(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    DaEnJumpdai::at(this).set_hit_flag((1) as i16);
    DBaseActor::at(player).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B2ECD4))));
    if call1(W153_FN_8005E740, (player + 0xEA4) as u32) != 0 {
        DaEnJumpdaiFlags::at(flags as usize).set_unk_608(1);
    }
}


/// Allocates `0x670` bytes and runs the platform constructor on them.
///
/// The export declares the function `void` and prints the constructor without
/// an argument. The allocation result is therefore forwarded to
/// [`da_en_jumpdai_c`] explicitly (`// inferred:`); the constructor leaves it in
/// `r3`, but this thunk discards it.
///
/// # Original
/// - Ghidra: `FUN_80a95d60` at `0x80A95D60` (48 bytes)
/// - Symbol: `daEnJumpdai_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a95d60_FUN_80a95d60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the size and constructor are constants.
///
/// # Side effects
/// Allocates `0x670` bytes and initialises them when the allocation succeeds.
///
/// # Safety
/// The allocator and the constructor must be callable on the target.
///
/// # Confidence
/// medium - the allocation and the guarded call are explicit; the constructor
/// argument is recovered from the constructor body.
pub unsafe fn class_init_80a95d60() -> usize {
    let object = call1(FN_801628C0, 0x670) as usize;
    if object != 0 {
        // inferred: `FUN_80a95d90` reads `param_1`, which Ghidra dropped.
        crate::platform::in_frame(crate::platform::rel(0x80A9_5D90u32), || da_en_jumpdai_c(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Clears a node's first flag and arms it for a positive count.
///
/// Sixth copy of the callback family; it opens the second node block at
/// `0x80A97EA0`.
///
/// # Original
/// - Ghidra: `FUN_80a97ea0` at `0x80A97EA0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97ea0_FUN_80a97ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jugem_body_destruct`].
pub unsafe fn destroy_state_id_80a97ea0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Clears a node's first flag and arms it for a positive count.
///
/// Seventh copy of the same callback, the second slot of the `0x80A97EA0`
/// block.
///
/// # Original
/// - Ghidra: `FUN_80a97f00` at `0x80A97F00` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97f00_FUN_80a97f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object to arm; `0` is returned unchanged.
/// * `count` - only a positive value runs `0x802B9280`.
///
/// # Returns
/// `node`, or `0`.
///
/// # Side effects
/// `0x8015F800(node, 0)` and, when `count > 0`, `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live object when non-zero.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_jugem_body_destruct`].
pub unsafe fn destroy_state_id_80a97f00(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// Returns the `main.dol` pointer `0x80358104` unchanged.
///
/// The same 12-byte getter exists at `0x80A8A680`; the object behind the
/// pointer is outside this REL.
///
/// # Original
/// - Ghidra: `FUN_80a97f60` at `0x80A97F60` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a97f60_FUN_80a97f60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant address `0x80358104` ([`DAT_80358104`]).
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the function only materialises an address.
///
/// # Confidence
/// high - a single `lis`/`ori` immediate in the export.
pub unsafe fn get_dat_80a97f60() -> usize {
    DAT_80358104
}

/// Walks up to five `+0x30` owner links and returns the first node whose
/// parent answers the virtual `+0x0C` query with a non-zero word.
///
/// Same body as [`lakitu_body_find_node_before_matching_link_80a95b60`]; the recursion makes this a separate export.
///
/// # Original
/// - Ghidra: `FUN_80a98050` at `0x80A98050` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98050_FUN_80a98050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - chain node with an owner pointer at `+0x30`.
///
/// # Returns
/// The matching node, or the tail reached by the recursion.
///
/// # Side effects
/// None known; every call is a query.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// high - the five-step nesting and the recursive tail are explicit.
pub unsafe fn find_parent_chain_stop_80a98050(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let owner = DaEnJumpdaiCurrent::at(current as usize).unk_30() as usize;
        let vtable = platform::read_u32(owner) as usize;
        if call1(platform::read_u32(vtable + 0xC) as usize, owner as u32) != 0 {
            return current;
        }
        current = owner;
    }
    crate::platform::in_frame(crate::platform::rel(0x80A9_8050u32), || find_parent_chain_stop_80a98050(current))
}

/// Compares the part of an object name after the last `:` with a supplied
/// name.
///
/// Same body as [`s_f_state_id_da_en_jugem_body_is_same_name`], using the `0x802E1C40`/`0x802E1AB4` pair.
///
/// # Original
/// - Ghidra: `FUN_80a98130` at `0x80A98130` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98130_FUN_80a98130.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - object whose vtable `+0x20` returns a `char*` name.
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
/// compare result.
pub unsafe fn compare_jumpdai_name_80a98130(object: usize, name: usize) -> bool {
    let mut suffix = name;
    let colon = call2(FN_802E1C40, suffix as u32, 0x3A) as usize;
    if colon != 0 {
        suffix = colon + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let own_name = call1(platform::read_u32(vtable + 0x20) as usize, object as u32) as usize;
    let own_colon = call2(FN_802E1C40, own_name as u32, 0x3A) as usize;
    call2(FN_802E1AB4, (own_colon + 1) as u32, suffix as u32) == 0
}

/// Ninth `0x802DCBFC` state trampoline, `+0x18` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a981f0` at `0x80A981F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a981f0_FUN_80a981f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object passed in `r3`.
/// - `param_2`: object passed in `r4`.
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
pub unsafe fn call_interface_slot_18_80a981f0(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Tenth `0x802DCBFC` state trampoline, `+0x24` adjustor.
///
/// # Original
/// - Ghidra: `FUN_80a98220` at `0x80A98220` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a98220_FUN_80a98220.c`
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
pub unsafe fn call_interface_slot_24_80a98220(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
