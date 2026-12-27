//! `dModelPlayArrow_c`: 21 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::UiStateMgr;
use crate::game::bases::*;
use crate::game::layouts::{DModelPlayArrow};
use crate::game::layouts::{ModelPlayArrowGroups};
use crate::game::layouts::{UirModelPlayArrowNode};
use crate::game::layouts::{UirModelPlayArrowNode2};


/// Constructs a `dModeSelect_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DA630` at `+0x60`, and wraps the interface group at
/// `+0x70..+0x7C`. The final interface vtable is `0x807DA680`; the NW4R layout
/// at `+0xAC` is constructed last and `+0x254` is cleared.
///
/// # Original
/// `FUN_806240a0`, `0x806240A0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806240a0_FUN_806240a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x8015FC90` and `0x800C8950`; writes `+0x60`,
/// `+0x70..+0x88`, `+0xAC` and `+0x254`.
///
/// # Safety
/// `actor` must point to at least `0x255` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dModeSelect_c` table and vtable family.
pub unsafe fn model_play_arrow_construct(actor: usize) -> usize {
    let model_play_arrow = DModelPlayArrow::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModelPlayArrow::OFFSET_VPTR, crate::platform::rel(0x807D_A630));
    platform::write_u32(model_play_arrow.state_mgr_addr() as usize, crate::platform::rel(0x807D_A6B0));
    UiStateMgr::at(actor + DModelPlayArrow::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DModelPlayArrow::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_A6E0));
    UiStateMgr::at(actor + DModelPlayArrow::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_A6F8));
    UiStateMgr::at(actor + DModelPlayArrow::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DModelPlayArrow::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DModelPlayArrow::OFFSET_STATE_MGR + 0x18,
        actor + DModelPlayArrow::OFFSET_STATE_MGR + 0x4,
        actor + DModelPlayArrow::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5708u32)
    );
    platform::write_u32(model_play_arrow.state_mgr_addr() as usize, crate::platform::rel(0x807D_A680));
    abi_call1!(0x800C_8950, actor + DModelPlayArrow::OFFSET_LAYOUT);
    model_play_arrow.set_unk_254(0);
    actor
}

/// Deleting destructor of one `0x80624` screen object.
///
/// # Original
/// - Ghidra: `FUN_80624150` at `0x80624150` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624150_FUN_80624150.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged, so the caller can chain the destructor.
///
/// # Side effects
/// Calls `0x802B9280(this)` when `this != 0 && free > 0`.
///
/// # Safety
/// `this` must be null or a live heap object.
///
/// # Confidence
/// high - both guards, the single call and the return copy are the whole body.
/// The class is `// unknown:`; no table in the export names this slot.
pub unsafe fn free_object_when_flagged_80624150(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Deleting destructor that also clears the `+0x18` sub-object.
///
/// # Original
/// - Ghidra: `FUN_806241d0` at `0x806241D0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806241d0_FUN_806241d0.c`
///
/// # Arguments
/// * `this` - object to destroy, or `0`.
/// * `free` - release flag; the heap release runs only when it is positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this+0x18, 0)` and, for a positive `free`, `0x802B9280`
/// on the object.
///
/// # Safety
/// `this` must be null or a live heap object with a `0x18`-byte sub-object.
///
/// # Confidence
/// high - the `addic.` sub-object guard, both calls and the return copy are
/// literal; the class is `// unknown:`.
pub unsafe fn destroy_member_then_free_when_flagged_806241d0(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: `addic. r3,r3,24` is the `this+0x18 != 0` test; it can only
        // fail if `this == -0x18`, which the first guard already excludes.
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Closes the `+0x70` interface when neither of the two `0x800C9610` probes
/// reports a live handle.
///
/// # Original
/// - Ghidra: `FUN_80624810` at `0x80624810` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624810_FUN_80624810.c`
///
/// # Arguments
/// * `this` - screen object with the animation handle at `+0xAC` and the
///   interface object at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes `0x800C9610(this+0xAC, 0)` and `(this+0xAC, 1)`; when both return `0`
/// it calls the `+0x18` virtual of `this+0x70` with `0x80825748`.
///
/// # Safety
/// `this+0xAC` must be an animation handle and `+0x70` a live interface.
///
/// # Confidence
/// medium - both probes, the short-circuit order and the descriptor are
/// literal; the virtual target and the meaning of the descriptor are inferred
/// from the call shape.
pub unsafe fn model_play_arrow_execute_state_on_stage_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 0) == 0
        && abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 1) == 0
    {
        vmethod1(this + DModelPlayArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5748));
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80624190` at `0x80624190` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624190_FUN_80624190.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count carried in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_when_flagged_80624190(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Byte-identical twin of [`destroy_member_then_free_when_flagged_8061d870`] at a fifth registration site.
///
/// # Original
/// - Ghidra: `FUN_80624230` at `0x80624230` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624230_FUN_80624230.c`
///
/// # Arguments
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Safety
/// Same as [`destroy_member_then_free_when_flagged_8061d870`].
///
/// # Confidence
/// high - the export body matches `0x8061D870` statement for statement.
pub unsafe fn destroy_member_then_free_when_flagged_80624230(this: usize, free: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, this + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Applies both pending layout animation ids and marks the pane set dirty.
///
/// Each shadow byte is compared against its pending value; when they differ the
/// corresponding animation (`0`, then `1`) is started on the `+0xAC` layout and
/// the shadow byte is latched. Finally `+0x256` is set to `1` so the owner
/// reconfigures on the next update.
///
/// # Original
/// - Ghidra: `FUN_80624790` at `0x80624790` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624790_FUN_80624790.c`
///
/// # Arguments
/// * `this` - pane owner; layout handle at `+0xAC`, shadow bytes `+0x257` /
///   `+0x259`, pending bytes `+0x258` / `+0x25A`, dirty flag `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two `0x800C92F0(layout, index, 0)` animation starts and byte stores.
///
/// # Safety
/// `this` must be a live object with a constructed `+0xAC` layout object.
///
/// # Confidence
/// high - both byte pairs, both animation indices (`0` and `1`) and the dirty
/// flag are literal in the raw words (`lbz`/`stb` at `0x257`..`0x25A`).
pub unsafe fn model_play_arrow_initialize_state_on_stage_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    if model_play_arrow.unk_257() != model_play_arrow.unk_258() {
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 0, 0);
        model_play_arrow.set_unk_257(model_play_arrow.unk_258());
    }
    if model_play_arrow.unk_259() != model_play_arrow.unk_25a() {
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 1, 0);
        model_play_arrow.set_unk_259(model_play_arrow.unk_25a());
    }
    model_play_arrow.set_unk_256(1);
}

/// Selects one of two layout animations from the mode word at `+0x25C`.
///
/// When `+0x25C == 2` the layout takes flag `2` (`0x800C9490`) and starts
/// animation `4`; otherwise it takes flag `3` and starts animation `5`. In both
/// cases `+0x256` is set to `1`.
///
/// # Original
/// - Ghidra: `FUN_80624930` at `0x80624930` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624930_FUN_80624930.c`
///
/// # Arguments
/// * `this` - pane owner; mode word at `+0x25C`, layout handle at `+0xAC`,
///   dirty flag `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800C9490` flag call, one `0x800C92F0` animation start and one byte
/// store.
///
/// # Safety
/// `this` must be a live object with a constructed `+0xAC` layout object.
///
/// # Confidence
/// high - the mode comparison against `2`, the four flag/animation indices and
/// the final store are literal in the raw words.
pub unsafe fn model_play_arrow_initialize_state_hit_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    if (model_play_arrow.unk_25c() as i32) == 2 {
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 2);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 4, 0);
    } else {
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 3);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 5, 0);
    }
    model_play_arrow.set_unk_256(1);
}

/// Closes the `dModelPlayArrow_c` action animation when neither `0x800C9610`
/// probe reports a live handle.
///
/// The two probes are animation ids `4` and `5`. When both return `0`, the
/// `+0x18` virtual of the interface at `+0x70` is dispatched with descriptor
/// `0x8082_5748`, which [`register_model_play_arrow_states_80624ee0`] registers as
/// `dModelPlayArrow_c::StateID_ActionWait`.
///
/// # Original
/// - Ghidra: `FUN_806249b0` at `0x806249B0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806249b0_FUN_806249b0.c`
///
/// # Arguments
/// * `this` - `dModelPlayArrow_c` screen with the NW4R layout at `+0xAC` and
///   the interface object at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes `0x800C9610(this + 0xAC, 4)` and `(this + 0xAC, 5)`; when both are
/// idle it calls the `+0x18` virtual of `this + 0x70`.
///
/// # Safety
/// `this + 0xAC` must be a live layout handle and `+0x70` a live interface
/// whose vtable has a valid `+0x18` slot.
///
/// # Confidence
/// high - the two probe ids, the short-circuit order, the `+0x18` slot and the
/// descriptor literal `0x8082_5748` are read directly from the raw words; the
/// descriptor name comes from [`register_model_play_arrow_states_80624ee0`]. Byte-identical in shape to
/// [`model_play_arrow_execute_state_on_stage_anime_end_wait`].
pub unsafe fn model_play_arrow_execute_state_hit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 4) == 0
        && abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 5) == 0
    {
        vmethod1(this + DModelPlayArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5748));
    }
}

/// Closes the `dModelPlayArrow_c` on-stage animation when neither
/// `0x800C9610` probe reports a live handle.
///
/// The probes are animation ids `6` and `7`; the descriptor dispatched on the
/// `+0x70` interface is `0x8082_5788`, registered by [`register_model_play_arrow_states_80624ee0`] as
/// `dModelPlayArrow_c::StateID_OnStageAnimeEndWait`.
///
/// # Original
/// - Ghidra: `FUN_80624b60` at `0x80624B60` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624b60_FUN_80624b60.c`
///
/// # Arguments
/// * `this` - `dModelPlayArrow_c` screen; layout at `+0xAC`, interface at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes `0x800C9610(this + 0xAC, 6)` and `(this + 0xAC, 7)`; when both are
/// idle it dispatches the `+0x18` virtual of `this + 0x70`.
///
/// # Safety
/// Same as [`model_play_arrow_execute_state_hit_anime_end_wait`].
///
/// # Confidence
/// high - both ids, the guard order, the slot and the descriptor are literal;
/// the descriptor name comes from [`register_model_play_arrow_states_80624ee0`].
pub unsafe fn model_play_arrow_execute_state_left_or_right_exit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 6) == 0
        && abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 7) == 0
    {
        vmethod1(this + DModelPlayArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5788));
    }
}

/// Returns `dModelPlayArrow_c` to `StartWait` when neither `0x800C9610` probe
/// reports a live handle.
///
/// Same two probes as [`model_play_arrow_execute_state_left_or_right_exit_anime_end_wait`] (ids `6` and `7`) but the descriptor is
/// `0x8082_5708`, registered by [`register_model_play_arrow_states_80624ee0`] as
/// `dModelPlayArrow_c::StateID_StartWait`.
///
/// # Original
/// - Ghidra: `FUN_80624c80` at `0x80624C80` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624c80_FUN_80624c80.c`
///
/// # Arguments
/// * `this` - `dModelPlayArrow_c` screen; layout at `+0xAC`, interface at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Probes `0x800C9610(this + 0xAC, 6)` and `(this + 0xAC, 7)`; when both are
/// idle it dispatches the `+0x18` virtual of `this + 0x70`.
///
/// # Safety
/// Same as [`model_play_arrow_execute_state_hit_anime_end_wait`].
///
/// # Confidence
/// high - the body is identical to [`model_play_arrow_execute_state_left_or_right_exit_anime_end_wait`] except for the descriptor
/// word (`0x80825708` instead of `0x80825788`); both ids and the slot are
/// literal.
pub unsafe fn model_play_arrow_execute_state_exit_anime_end_wait(this: usize) {
    if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 6) == 0
        && abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 7) == 0
    {
        vmethod1(this + DModelPlayArrow::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5708));
    }
}

/// Returns the frame time of the active layout animation, falling back to
/// `0.0`.
///
/// If layout animation `2` is active it samples `+8` of the object at
/// `*(model+0x50)`; otherwise, when animation `3` is active, it samples `+8`
/// of `*(model+0x78)`. When neither is active the value read from the
/// default constant `0x807C_6F58` (`0.0`) is returned unchanged.
///
/// # Original
/// - Ghidra: `FUN_806245f0` at `0x8062_45F0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806245f0_FUN_806245f0.c`
///
/// # Arguments
/// * `this` - screen object; layout `+0xAC` and model holder `+0x230`.
///
/// # Returns
/// The sampled `f32` frame time, or the `0.0` default.
///
/// # Side effects
/// None; two layout queries and at most two nested pointer loads.
///
/// # Safety
/// `this+0xAC` must be a live layout handle and, on the sampled paths,
/// `+0x230` must point at a model record whose `+0x50`/`+0x78` child and its
/// `+8` float are readable.
///
/// # Confidence
/// high - the guard order, both animation indices, the two child offsets and
/// the `+8` float loads are literal in the raw words. The C export prints
/// `double` only because it mistypes the `lfs` result; the body returns `f32`.
pub unsafe fn read_model_play_arrow_frame_time_806245f0(this: usize) -> f32 {
    let model_play_arrow = DModelPlayArrow::at(this);
    let mut frame = platform::read_f32(crate::platform::rel(0x807C_6F58)); // 0.0
    if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 2) == 0 {
        if abi_call2!(0x800C_9610, this + DModelPlayArrow::OFFSET_LAYOUT, 3) != 0 {
            let model = model_play_arrow.layout().groups() as usize;
            let groups_view = ModelPlayArrowGroups::at(model);
            let node = groups_view.unk_78() as usize;
            let node_fields = UirModelPlayArrowNode::at(node);
            frame = node_fields.unk_8();
        }
    } else {
        let model = model_play_arrow.layout().groups() as usize;
        let groups_view_2 = ModelPlayArrowGroups::at(model);
        let node = groups_view_2.unk_50() as usize;
        let node_fields_2 = UirModelPlayArrowNode2::at(node);
        frame = node_fields_2.unk_8();
    }
    frame
}

/// Retires both pending model animations and clears the mode word.
///
/// For each of the two latches (`+0x257` and `+0x259`) the body stops the
/// corresponding layout animation (`2` and `3`), pushes the freshly sampled
/// frame time into the model animation bound at `*model+0x50` / `*model+0x78`
/// and releases that binding. Finally `+0x25C` and `+0x256` are cleared.
///
/// # Original
/// - Ghidra: `FUN_80624880` at `0x8062_4880` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624880_FUN_80624880.c`
///
/// # Arguments
/// * `this` - pane owner; layout `+0xAC`, model holder `+0x230`, latches
///   `+0x257`/`+0x259`, mode word `+0x25C` and dirty byte `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two `0x800C9380` animation stops, two `0x801637D0` frame writes, two
/// `0x801644D0` binding releases and four stores.
///
/// # Safety
/// `this+0xAC` must be a live layout handle; `+0x230` must point at a model
/// record whose `+0x50`/`+0x78` children are the live animation bindings.
///
/// # Confidence
/// high - the two latches, the animation indices `2`/`3`, the binding offsets
/// and the trailing stores are all literal. The roles of `0x800C9380`,
/// `0x801637D0` and `0x801644D0` stay `// unknown:`; only the argument shape is
/// asserted (float in `f1`, binding pointer in `r3`, slot address for the
/// release).
pub unsafe fn model_play_arrow_finalize_state_on_stage_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    let frame = crate::platform::in_frame(crate::platform::rel(0x8062_45F0u32), || read_model_play_arrow_frame_time_806245f0(this));
    if model_play_arrow.unk_257() != 0 {
        // unknown: 0x800C9380 stops an NW4R layout animation by index.
        abi_call2!(0x800C_9380, this + DModelPlayArrow::OFFSET_LAYOUT, 2);
        let model = model_play_arrow.layout().groups() as usize;
        let groups_view = ModelPlayArrowGroups::at(model);
        let binding = groups_view.unk_50();
        // unknown: 0x801637D0 writes the frame time into a model animation.
        call_f32_u32(0x8016_37D0, frame, binding);
        // unknown: 0x801644D0 releases/touches the binding slot itself.
        abi_call1!(0x8016_44D0, model + 0x50);
    }
    if model_play_arrow.unk_259() != 0 {
        abi_call2!(0x800C_9380, this + DModelPlayArrow::OFFSET_LAYOUT, 3);
        let model = model_play_arrow.layout().groups() as usize;
        let groups_view_2 = ModelPlayArrowGroups::at(model);
        let binding = groups_view_2.unk_78();
        call_f32_u32(0x8016_37D0, frame, binding);
        abi_call1!(0x8016_44D0, model + 0x78);
    }
    model_play_arrow.set_unk_25c(0);
    model_play_arrow.set_unk_256(0);
}

/// Retires the single model animation selected by the mode word.
///
/// Unlike [`model_play_arrow_finalize_state_on_stage_anime_end_wait`], which handles both latches, this body picks one
/// side from `+0x25C == 2`: the `2`/`+0x50` side or the `3`/`+0x78` side, then
/// clears `+0x25C` and `+0x256`.
///
/// # Original
/// - Ghidra: `FUN_80624a20` at `0x8062_4A20` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624a20_FUN_80624a20.c`
///
/// # Arguments
/// * `this` - pane owner; layout `+0xAC`, model holder `+0x230`, mode word
///   `+0x25C` and dirty byte `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800C9380` animation stop, one `0x801637D0` frame write, one
/// `0x801644D0` release and two stores.
///
/// # Safety
/// Same as [`model_play_arrow_finalize_state_on_stage_anime_end_wait`].
///
/// # Confidence
/// high - the mode comparison against `2`, both animation indices, both binding
/// offsets and the trailing stores are literal; the callee roles are the same
/// `// unknown:` set used by [`model_play_arrow_finalize_state_on_stage_anime_end_wait`].
pub unsafe fn model_play_arrow_finalize_state_hit_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    let frame = crate::platform::in_frame(crate::platform::rel(0x8062_45F0u32), || read_model_play_arrow_frame_time_806245f0(this));
    if (model_play_arrow.unk_25c() as i32) == 2 {
        abi_call2!(0x800C_9380, this + DModelPlayArrow::OFFSET_LAYOUT, 2);
        let model = model_play_arrow.layout().groups() as usize;
        let groups_view = ModelPlayArrowGroups::at(model);
        let binding = groups_view.unk_50();
        call_f32_u32(0x8016_37D0, frame, binding);
        abi_call1!(0x8016_44D0, model + 0x50);
    } else {
        abi_call2!(0x800C_9380, this + DModelPlayArrow::OFFSET_LAYOUT, 3);
        let model = model_play_arrow.layout().groups() as usize;
        let groups_view_2 = ModelPlayArrowGroups::at(model);
        let binding = groups_view_2.unk_78();
        call_f32_u32(0x8016_37D0, frame, binding);
        abi_call1!(0x8016_44D0, model + 0x78);
    }
    model_play_arrow.set_unk_25c(0);
    model_play_arrow.set_unk_256(0);
}

/// Swaps the layout to the arrow's out animation and clears its latch pair.
///
/// `+0x25C == 4` takes flag `2` and animation `6` and clears `+0x257`/`+0x258`;
/// every other value takes flag `3` and animation `7` and clears
/// `+0x259`/`+0x25A`. Both paths set the dirty byte `+0x256`.
///
/// # Original
/// - Ghidra: `FUN_80624ad0` at `0x8062_4AD0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624ad0_FUN_80624ad0.c`
///
/// # Arguments
/// * `this` - pane owner; mode word `+0x25C`, layout `+0xAC`, latch pairs
///   `+0x257`/`+0x258` and `+0x259`/`+0x25A`, dirty byte `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x800C9490` flag call, one `0x800C92F0` animation start and three
/// byte stores.
///
/// # Safety
/// `this+0xAC` must be a live layout handle.
///
/// # Confidence
/// high - the mode comparison against `4`, both flag/animation indices and all
/// five byte offsets are literal in the raw words (`stb` at `0x257`..`0x25A`,
/// `0x256`).
pub unsafe fn model_play_arrow_initialize_state_left_or_right_exit_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    if (model_play_arrow.unk_25c() as i32) == 4 {
        // unknown: 0x800C9490 applies an NW4R layout animation flag.
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 2);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 6, 0);
        model_play_arrow.set_unk_257(0);
        model_play_arrow.set_unk_258(0);
    } else {
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 3);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 7, 0);
        model_play_arrow.set_unk_259(0);
        model_play_arrow.set_unk_25a(0);
    }
    model_play_arrow.set_unk_256(1);
}

/// Swaps whichever arrow is currently latched to its out animation.
///
/// The two blocks are independent (`+0x257` and `+0x259`): each stops its
/// layout animation and starts animation `6` or `7`, then clears its latch
/// pair. `+0x256` is always set at the end.
///
/// # Original
/// - Ghidra: `FUN_80624be0` at `0x8062_4BE0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesPN/export/80624be0_FUN_80624be0.c`
///
/// # Arguments
/// * `this` - pane owner; layout `+0xAC`, latch pairs `+0x257`/`+0x258` and
///   `+0x259`/`+0x25A`, dirty byte `+0x256`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two `0x800C9490` flag calls, two `0x800C92F0` animation starts and
/// five byte stores.
///
/// # Safety
/// `this+0xAC` must be a live layout handle.
///
/// # Confidence
/// high - both guards, both animation indices and every byte offset are literal
/// in the raw words.
pub unsafe fn model_play_arrow_initialize_state_exit_anime_end_wait(this: usize) {
    let model_play_arrow = DModelPlayArrow::at(this);
    if model_play_arrow.unk_257() != 0 {
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 2);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 6, 0);
        model_play_arrow.set_unk_257(0);
        model_play_arrow.set_unk_258(0);
    }
    if model_play_arrow.unk_259() != 0 {
        abi_call2!(0x800C_9490, this + DModelPlayArrow::OFFSET_LAYOUT, 3);
        abi_call3!(0x800C_92F0, this + DModelPlayArrow::OFFSET_LAYOUT, 7, 0);
        model_play_arrow.set_unk_259(0);
        model_play_arrow.set_unk_25a(0);
    }
    model_play_arrow.set_unk_256(1);
}

/// Loads the `modelPlayArrow/modelPlayArrow.arc` layout of the arrow screen.
///
/// # Original
/// - Ghidra: `FUN_80624400` at `0x80624400` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80624400_FUN_80624400.c`
///
/// # Arguments
/// * `this` - `dModelPlayArrow_c`; layout at `+0xAC` with its vtable pointer at
///   `+0xB4`, animation handle at `+0x244`, pane handles at `+0x248`/`+0x250`.
///
/// # Returns
/// `true` when the archive load succeeded, else `false`.
///
/// # Side effects
/// Loads the archive (`0x800C8CB0`), the `modelPlayArrow_00.brlyt` layout
/// through vtable `+0x14`, the `modelPlayArrow_00_inArrow.brlan` animation
/// (4), the `A00_arrow` animation (8, constant `0x807C6F38`), stores the
/// `0x80007220` handle at `+0x244`, then binds `P_arrowL_00` (2) and
/// `N_arrow_00` (1) at `+0x248`/`+0x250`.
///
/// # Safety
/// `this` and the layout object at `+0xAC` must be live.
///
/// # Confidence
/// high - every archive/layout/animation/pane address, both counts and the
/// `+0xB4` vtable receiver pair are literal.
pub unsafe fn load_model_play_arrow_layout_80624400(this: usize) -> bool {
    let model_play_arrow = DModelPlayArrow::at(this);
    let loaded = abi_call3!(0x800C_8CB0, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A5F0u32), 0);
    if loaded == 0 {
        return false;
    }
    // observed: vtable word at +0xB4, receiver at +0xAC.
    let vtable = model_play_arrow.layout().sub_vtable() as usize;
    let load_layout = platform::read_u32(vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
    abi_call3!(load_layout, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A618u32), 0);
    abi_call3!(0x800C_8FB0, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A578u32), 4);
    abi_call4!(0x800C_90F0, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A5A0u32), crate::platform::rel(0x807C_6F38u32), 8);

    let animation = abi_call1!(0x8000_7220, this + DModelPlayArrow::OFFSET_LAYOUT);
    model_play_arrow.set_unk_244(animation);
    abi_call4!(0x800C_8E40, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A5D8u32), this + 0x248, 2);
    abi_call4!(0x800C_8D60, this + DModelPlayArrow::OFFSET_LAYOUT, crate::platform::rel(0x807D_A5ECu32), this + 0x250, 1);
    true
}


/// Registers the six `dModelPlayArrow_c` state descriptors.
///
/// The states are `StartWait`, `ActionWait`, `OnStageAnimeEndWait`,
/// `HitAnimeEndWait`, `LeftOrRightExitAnimeEndWait` and `ExitAnimeEndWait`.
/// All use the shared state vtable `0x807DA978` and the destructor
/// [`destroy_model_play_arrow_state_80625390`].
///
/// # Original
/// `FUN_80624ee0`, `0x80624EE0`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/80624ee0_FUN_80624ee0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six 0x30-byte descriptors from `0x80825708` through `0x80825848`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_model_play_arrow_states_80624ee0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_5708),
        crate::platform::rel(0x807D_A868), // dModelPlayArrow_c::StateID_StartWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A790),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_56F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5748),
        crate::platform::rel(0x807D_A890), // dModelPlayArrow_c::StateID_ActionWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A7B4),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_5738),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5788),
        crate::platform::rel(0x807D_A8B8), // dModelPlayArrow_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A7D8),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_5778),
    );
    register_state_desc(
        crate::platform::rel(0x8082_57C8),
        crate::platform::rel(0x807D_A8E8), // dModelPlayArrow_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A7FC),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_57B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5808),
        crate::platform::rel(0x807D_A914), // dModelPlayArrow_c::StateID_LeftOrRightExitAnimeEndWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A820),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_57F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5848),
        crate::platform::rel(0x807D_A94C), // dModelPlayArrow_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_A978),
        crate::platform::rel(0x807D_A844),
        crate::platform::rel(0x8062_5390),
        crate::platform::rel(0x8082_5838),
    );
}

/// Destroys one registered `dModelPlayArrow_c` state object.
///
/// # Original
/// `FUN_80625390`, `0x80625390`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80625390_FUN_80625390.c`.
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
pub unsafe fn destroy_model_play_arrow_state_80625390(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80624e80` at `0x80624E80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624e80_FUN_80624e80.c`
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
/// - Ghidra: `FUN_80624e80` at `0x80624E80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624e80_FUN_80624e80.c`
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
pub unsafe fn call_interface_slot_18_80624e80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80624eb0` at `0x80624EB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624eb0_FUN_80624eb0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80624eb0` at `0x80624EB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80624eb0_FUN_80624eb0.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_80624eb0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
