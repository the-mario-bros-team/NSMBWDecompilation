//! `dModelPlayBase_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{UiStateMgr};
use crate::game::bases::*;
use crate::game::layouts::{DModelPlayBase};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{ModelPlayWidget};
use crate::game::layouts::{ModelPlayBaseRow4};


/// Constructs a `dModelPlayArrow_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DAC50` at `+0x60`, and wraps the interface group at
/// `+0x70..+0x7C`. The final interface vtable is `0x807DACA0`; the NW4R layout
/// at `+0xAC` is constructed last and `+0x27C` is cleared.
///
/// # Original
/// `FUN_806254b0`, `0x806254B0`, 176 bytes,
/// `work/ghidra/rel-d_basesNP/export/806254b0_FUN_806254b0.c`.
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
/// `+0x70..+0x88`, `+0xAC` and `+0x27C`.
///
/// # Safety
/// `actor` must point to at least `0x27D` writable bytes and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dModelPlayArrow_c` table and vtable family.
pub unsafe fn model_play_base_construct(actor: usize) -> usize {
    let model_play_base = DModelPlayBase::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + DModelPlayBase::OFFSET_VPTR, crate::platform::rel(0x807D_AC50));
    platform::write_u32(model_play_base.state_mgr_addr() as usize, crate::platform::rel(0x807D_ACD0));
    UiStateMgr::at(actor + DModelPlayBase::OFFSET_STATE_MGR).set_unk_4( crate::platform::rel(0x807D_1018));
    UiStateMgr::at(actor + DModelPlayBase::OFFSET_STATE_MGR).set_unk_8( crate::platform::rel(0x807D_AD00));
    UiStateMgr::at(actor + DModelPlayBase::OFFSET_STATE_MGR).set_unk_c( crate::platform::rel(0x807D_AD18));
    UiStateMgr::at(actor + DModelPlayBase::OFFSET_STATE_MGR).set_unk_10( actor as u32);
    UiStateMgr::at(actor + DModelPlayBase::OFFSET_STATE_MGR).set_unk_14( 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + DModelPlayBase::OFFSET_STATE_MGR + 0x18,
        actor + DModelPlayBase::OFFSET_STATE_MGR + 0x4,
        actor + DModelPlayBase::OFFSET_STATE_MGR + 0x8,
        crate::platform::rel(0x8082_5888u32)
    );
    platform::write_u32(model_play_base.state_mgr_addr() as usize, crate::platform::rel(0x807D_ACA0));
    abi_call1!(0x800C_8950, actor + DModelPlayBase::OFFSET_LAYOUT);
    model_play_base.set_unk_27c(0);
    actor
}

// ---------------------------------------------------------------------------
// Model-play screen member bodies, `0x80625560..0x80625FF0`.
//
// These operate on the screen whose layout block is at `+0xAC` (vtable word at
// `+0xB4`), whose state object sits at `+0x70` (virtual slot `+0x18` takes a
// state descriptor), and whose `modelPlayBase/modelPlayBase.arc` handles are at
// `+0x244` (animation id), `+0x248` (widget handle bound by `0x800C8EB0`) and
// `+0x24C` (`N_model1_Pos_00` handle). The descriptors handed to the state
// object are `0x80825888` / `0x80825908`, i.e. the `StartWait` and `Action`
// entries that [`register_model_play_base_states_80626240`] registers as `dModelPlayBase_c::StateID_*`.
// `+0x27F` is the busy byte, `+0x284` a two-valued mode word and `+0x288` the
// coin counter that [`model_play_base_initialize_state_collection_coin_count`] decrements.
// ---------------------------------------------------------------------------

/// Frees a model-play screen object that has no embedded sub-object.
///
/// # Original
/// - Ghidra: `FUN_80625560` at `0x80625560` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625560_FUN_80625560.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls the operator-delete helper `0x802B9280` when `this != 0` and
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a heap block from the matching allocator.
///
/// # Confidence
/// medium - the guard and the return are literal; the callee is identified
/// only by its call shape, as in [`free_object_when_flagged_80622eb0`].
pub unsafe fn free_object_when_flagged_80625560(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Second copy of [`free_object_when_flagged_80625560`] for a sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_806255a0` at `0x806255a0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806255a0_FUN_806255a0.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x802B9280` when `this != 0` and `free > 0`.
///
/// # Safety
/// `this` must be null or a heap block from the matching allocator.
///
/// # Confidence
/// medium - byte-identical body to [`free_object_when_flagged_80625560`].
pub unsafe fn free_object_when_flagged_806255a0(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the embedded object at `+0x18`, then frees the screen.
///
/// # Original
/// - Ghidra: `FUN_806255e0` at `0x806255e0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806255e0_FUN_806255e0.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// medium - both calls are literal; their identities are `// inferred:` from
/// the sibling destructors.
pub unsafe fn destroy_member_then_free_when_flagged_806255e0(this: usize, free: i32) -> usize {
    if this != 0 {
        // unknown: 0x8015F9F0 destroys the embedded state object at `+0x18`.
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Second copy of [`destroy_member_then_free_when_flagged_806255e0`] for a sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_80625640` at `0x80625640` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625640_FUN_80625640.c`
///
/// # Arguments
/// * `this` - object about to be released, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and, when `free > 0`, `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object with a constructed member at `+0x18`.
///
/// # Confidence
/// medium - same body as [`destroy_member_then_free_when_flagged_806255e0`].
pub unsafe fn destroy_member_then_free_when_flagged_80625640(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F9F0, this + 0x18, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Loads `modelPlayBase/modelPlayBase.arc`, its `_07.brlyt` layout and panes.
///
/// # Original
/// - Ghidra: `FUN_806257e0` at `0x806257e0` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806257e0_FUN_806257e0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout block at `+0xAC`.
///
/// # Returns
/// `true` when the archive mount `0x800C8CB0` succeeded, `false` otherwise.
///
/// # Side effects
/// On success calls the layout vtable slot `+0x14` with
/// `modelPlayBase_07.brlyt`, then `0x800C8FB0` (animation ids, 5),
/// `0x800C90F0` (`A00_window`, 5), `0x800C8F20` (`T_subjectS_00`, 0x12E, 3),
/// `0x800C8EB0` (`T_totalCoin_00` -> `+0x248`) and `0x800C8D60`
/// (`N_model1_Pos_00` -> `+0x24C`, size 0xC). The id read back by
/// `0x80007220` is stored at `+0x244`.
///
/// # Safety
/// `screen` must be a live screen whose layout block at `+0xAC` is zeroed and
/// the main.dol resource manager must be initialised.
///
/// # Confidence
/// high - every string pointer, count and destination field is literal.
pub unsafe fn load_model_play_base_layout_806257e0(screen: usize) -> bool {
    let model_play_base = DModelPlayBase::at(screen);
    let loaded = abi_call3!(0x800C_8CB0, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_ABF8u32), 0);
    if loaded != 0 {
        // observed: the layout vtable word is read from `+0xB4`.
        let layout_vtable = model_play_base.layout().sub_vtable() as usize;
        abi_call3!(
            platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize,
            screen + DModelPlayBase::OFFSET_LAYOUT,
            crate::platform::rel(0x807D_AC18u32),
            0
        );
        abi_call3!(0x800C_8FB0, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_AA60u32), 5);
        abi_call4!(0x800C_90F0, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_AA98u32), crate::platform::rel(0x807C_6F60u32), 5);
        // unknown: 0x80007220 reads back the id of the animation just started.
        model_play_base.set_unk_244(abi_call1!(0x8000_7220, screen + DModelPlayBase::OFFSET_LAYOUT));
        abi_call5!(0x800C_8F20, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_AAE0u32), crate::platform::rel(0x807C_6F74u32), 0x12E, 3);
        abi_call4!(0x800C_8EB0, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_AAFCu32), screen + 0x248, 1);
        abi_call4!(0x800C_8D60, screen + DModelPlayBase::OFFSET_LAYOUT, crate::platform::rel(0x807D_ABC8u32), screen + 0x24C, 0xC);
    }
    loaded != 0
}

/// Recounts the collected coins available to this screen's record block.
///
/// # Original
/// - Ghidra: `FUN_806258d0` at `0x806258d0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806258d0_FUN_806258d0.c`
///
/// # Arguments
/// * `screen` - owner of the counter at `+0x288`. The export declares no
///   parameters, but it writes through the `0x802DCD70` save helper, which
///   only returns the incoming `this` (same pattern as [`construct_wire_mesh_mgr_obj_806fcae0`]).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800E0380(0x8042A040, -1)` to obtain a record set, walks all
/// `10 * 0x2A * 3` entries with `0x800CE210`, and stores the number of
/// non-zero answers at `+0x288`.
///
/// # Safety
/// `screen` must be live; the world object at `0x8042A040` and the collection
/// table must be initialised.
///
/// # Confidence
/// medium - the loop bounds, the call arguments and the store are literal; the
/// meaning of the three indices is `// unknown:`, as is the layout of the
/// record set.
pub unsafe fn count_model_play_collected_coins_806258d0(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    // observed: the opening 0x802DCD70 and closing 0x802DCDBC calls are the
    // compiler's save/restore fragments and have no Rust-visible effect.
    let records = abi_call2!(0x800E_0380, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);

    let mut count = 0u32;
    for row in 0..10u32 {
        for column in 0..0x2Au32 {
            for depth in 0..3u32 {
                // observed: `rlwinm rc ...,0,24,31` keeps only the low byte.
                if abi_call4!(0x800C_E210, records, row, column, depth) & 0xFF != 0 {
                    count += 1;
                }
            }
        }
    }
    model_play_base.set_unk_288(count);
}

/// Spawns the `Wm_2d_moviecoinvanish` effect from the bound widget record.
///
/// # Original
/// - Ghidra: `FUN_80625ac0` at `0x80625ac0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625ac0_FUN_80625ac0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; the source record pointer is the widget
///   handle at `+0x248`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies twelve words of the widget record into a 15-word stack block,
/// `0x800B37E0` initialises it, and `0x8016C890` spawns
/// `Wm_2d_moviecoinvanish` at the block's origin.
///
/// # Safety
/// `screen` must be live and its `+0x248` handle must point to at least `0xB4`
/// readable bytes.
///
/// # Confidence
/// medium - the twelve loads, the constant word and the effect name are
/// literal; the roles of the copied fields and of `0x800B37E0` are
/// `// unknown:`.
pub unsafe fn spawn_model_play_coin_vanish_effect_80625ac0(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    let widget = model_play_base.unk_248() as usize;
    let widget_view = ModelPlayWidget::at(widget);

    // observed: the 16-word block at `r1+8`; words 0..2 are single-precision
    // copies of `+0x90`/`+0xA0`/`0x807C6F80`, word 3 (`r1+0x14`) is left
    // uninitialised, and words 4..15 copy the twelve words at `widget+0x84`.
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 16]);
    record[0] = widget_view.unk_90();
    record[1] = widget_view.unk_a0();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_6F80));
    for word in 0..12usize {
        record[4 + word] = ModelPlayBaseRow4::at(widget + word * 4).unk_84();
    }

    // unknown: 0x800B37E0 prepares a 0x3C-byte effect parameter block.
    abi_call2!(0x800B_37E0, record.as_mut_ptr() as u32, 0);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807D_AC34u32),
        0,
        record.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Shows the coin widget and plays the enter animation of the coin screen.
///
/// # Original
/// - Ghidra: `FUN_80625bf0` at `0x80625bf0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625bf0_FUN_80625bf0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; widget at `+0x244`, layout at `+0xAC`,
///   busy byte at `+0x27F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bit 0 of the widget's `+0xBB` byte, runs `0x800C9500`,
/// `0x800C93D0(1)` and `0x800C92F0(0)` on the layout, plays sound `0xA7` and
/// sets `+0x27F`.
///
/// # Safety
/// `screen` must be live, `+0x244` must hold a valid widget pointer and the
/// layout at `+0xAC` must be mounted.
///
/// # Confidence
/// high - the mask, the animation ids, the sound id and the flag store are
/// literal.
pub unsafe fn model_play_base_initialize_state_on_stage_anime_end_wait(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    let widget = model_play_base.unk_244() as usize;
    LytPane::at(widget as usize).set_flags_bb(LytPane::at(widget as usize).flags_bb() & 0xFE | 1);
    abi_call1!(0x800C_9500, screen + DModelPlayBase::OFFSET_LAYOUT);
    abi_call3!(0x800C_93D0, screen + DModelPlayBase::OFFSET_LAYOUT, 1, 0);
    abi_call3!(0x800C_92F0, screen + DModelPlayBase::OFFSET_LAYOUT, 0, 0);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xA7, 1);
    model_play_base.set_unk_27f(1);
}

/// Enters `StartWait` once the current layout animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80625c70` at `0x80625c70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625c70_FUN_80625c70.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout at `+0xAC`, state object at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x80825908` (`Action`).
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x70`.
///
/// # Confidence
/// high - guard, descriptor and dispatch are literal.
pub unsafe fn model_play_base_execute_state_on_stage_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModelPlayBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModelPlayBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5908));
    }
}

/// Picks the coin-widget enter animation from the mode word.
///
/// # Original
/// - Ghidra: `FUN_80625d90` at `0x80625d90` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625d90_FUN_80625d90.c`
///
/// # Arguments
/// * `screen` - the model-play screen; mode word at `+0x284`, layout at
///   `+0xAC`, busy byte at `+0x27F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts layout animation `2` when the mode word is `1` and animation `1`
/// otherwise, sets `+0x27F`, and plays sound `0x7D`.
///
/// # Safety
/// `screen` must be live with a mounted layout at `+0xAC`.
///
/// # Confidence
/// high - the comparison, both animation ids and the sound id are literal.
pub unsafe fn model_play_base_initialize_state_date_scroll(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    if (model_play_base.unk_284() as i32) == 1 {
        abi_call3!(0x800C_92F0, screen + DModelPlayBase::OFFSET_LAYOUT, 2, 0);
    } else {
        abi_call3!(0x800C_92F0, screen + DModelPlayBase::OFFSET_LAYOUT, 1, 0);
    }
    model_play_base.set_unk_27f(1);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0x7D, 1);
}

/// Second copy of [`model_play_base_execute_state_on_stage_anime_end_wait`] for the sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_80625e10` at `0x80625e10` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625e10_FUN_80625e10.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout at `+0xAC`, state object at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x80825908` (`Action`).
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x70`.
///
/// # Confidence
/// high - byte-identical guard and dispatch to [`model_play_base_execute_state_on_stage_anime_end_wait`].
pub unsafe fn model_play_base_execute_state_date_scroll(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModelPlayBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModelPlayBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5908));
    }
}

/// Binds the coin-widget leave animation and clears the busy byte.
///
/// # Original
/// - Ghidra: `FUN_80625e70` at `0x80625e70` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625e70_FUN_80625e70.c`
///
/// # Arguments
/// * `screen` - the model-play screen; mode word at `+0x284`, layout at
///   `+0xAC`, busy byte at `+0x27F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds animation `2` when the mode word is `1` and animation `1` otherwise
/// through `0x800C93D0`, then clears `+0x27F`.
///
/// # Safety
/// `screen` must be live with a mounted layout at `+0xAC`.
///
/// # Confidence
/// high - the comparison, both animation ids and the store are literal.
pub unsafe fn model_play_base_finalize_state_date_scroll(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    if (model_play_base.unk_284() as i32) == 1 {
        abi_call3!(0x800C_93D0, screen + DModelPlayBase::OFFSET_LAYOUT, 2, 0);
    } else {
        abi_call3!(0x800C_93D0, screen + DModelPlayBase::OFFSET_LAYOUT, 1, 0);
    }
    model_play_base.set_unk_27f(0);
}

/// Spends one collected coin and plays the vanish effect.
///
/// # Original
/// - Ghidra: `FUN_80625ed0` at `0x80625ed0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625ed0_FUN_80625ed0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; coin counter at `+0x288`, layout at
///   `+0xAC`, busy byte at `+0x27F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x288`, calls `0x80625970`, starts layout animation `3`, calls
/// [`spawn_model_play_coin_vanish_effect_80625ac0`] to spawn `Wm_2d_moviecoinvanish`, sets `+0x27F` and plays
/// sound `0xA8`.
///
/// # Safety
/// `screen` must be live with a mounted layout at `+0xAC`.
///
/// # Confidence
/// medium - the decrement, the two calls and the sound id are literal;
/// `0x80625970` itself is `// partial:` (its export is a bad-instruction halt,
/// so only its address survives), and the counter role is `// inferred:` from
/// [`count_model_play_collected_coins_806258d0`].
pub unsafe fn model_play_base_initialize_state_collection_coin_count(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    model_play_base.set_unk_288(((model_play_base.unk_288() as i32) - 1) as u32);
    // partial: 0x80625970 is a 24-byte function whose export is
    // `halt_baddata()`, so only the call address is recoverable.
    platform::call1(crate::platform::rel(0x8062_5970), screen as u32);
    abi_call3!(0x800C_92F0, screen + DModelPlayBase::OFFSET_LAYOUT, 3, 0);
    crate::platform::in_frame(crate::platform::rel(0x8062_5AC0u32), || spawn_model_play_coin_vanish_effect_80625ac0(screen));
    model_play_base.set_unk_27f(1);
    abi_call3!(0x8019_5380, platform::read_u32(0x8042_A488), 0xA8, 1);
}

/// Third copy of [`model_play_base_execute_state_on_stage_anime_end_wait`] for the sibling state slot.
///
/// # Original
/// - Ghidra: `FUN_80625f40` at `0x80625f40` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625f40_FUN_80625f40.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout at `+0xAC`, state object at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x80825908` (`Action`).
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x70`.
///
/// # Confidence
/// high - byte-identical guard and dispatch to [`model_play_base_execute_state_on_stage_anime_end_wait`].
pub unsafe fn model_play_base_execute_state_collection_coin_count(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModelPlayBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModelPlayBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5908));
    }
}

/// Starts layout animation `4` and marks the screen busy.
///
/// # Original
/// - Ghidra: `FUN_80625fb0` at `0x80625fb0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625fb0_FUN_80625fb0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout at `+0xAC`, busy byte at
///   `+0x27F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(layout, 4, 0)` and sets `+0x27F`.
///
/// # Safety
/// `screen` must be live with a mounted layout at `+0xAC`.
///
/// # Confidence
/// high - one literal call and one literal store.
pub unsafe fn model_play_base_initialize_state_exit_anime_end_wait(screen: usize) {
    let model_play_base = DModelPlayBase::at(screen);
    abi_call3!(0x800C_92F0, screen + DModelPlayBase::OFFSET_LAYOUT, 4, 0);
    model_play_base.set_unk_27f(1);
}

/// Returns to `StartWait` once the layout animation has finished.
///
/// # Original
/// - Ghidra: `FUN_80625ff0` at `0x80625ff0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625ff0_FUN_80625ff0.c`
///
/// # Arguments
/// * `screen` - the model-play screen; layout at `+0xAC`, state object at
///   `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x800C9610(layout, -1)` reports the animation as finished,
/// dispatches descriptor `0x80825888` (`StartWait`).
///
/// # Safety
/// `screen` must be live with a valid state object at `+0x70`.
///
/// # Confidence
/// high - guard, descriptor and dispatch are literal; only the descriptor
/// differs from [`model_play_base_execute_state_on_stage_anime_end_wait`].
pub unsafe fn model_play_base_execute_state_exit_anime_end_wait(screen: usize) {
    if abi_call2!(0x800C_9610, screen + DModelPlayBase::OFFSET_LAYOUT, 0xFFFF_FFFF) == 0 {
        vmethod1(screen + DModelPlayBase::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_5888));
    }
}

/// Shows the number at `+0x288` in the text box at `+0x248`, three digits
/// wide (the int at `0x807DAC30`).
///
/// # Original
/// - Ghidra: `FUN_80625970` at `0x80625970` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80625970_FUN_80625970.c`
///
/// # Arguments
/// * `this` - screen object with the pane at `+0x288` and the table index at
///   `+0x248`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Tail-calls `dGameCom::LayoutDispNumber(this + 0x288, 0x807DAC30,
/// *(this + 0x248), 1)` (`lis r4,0x807E; addi r4,r4,-0x53D0`).
///
/// # Safety
/// The pane and the animation table must be live.
///
/// # Confidence
/// high - every load and the tail branch are literal.
pub unsafe fn show_model_play_count_80625970(this: usize) -> u32 {
    let model_play_base = DModelPlayBase::at(this);
    abi_call4!(
        0x800B_3B60,
        this + 0x288,
        crate::platform::rel(0x807D_AC30u32),
        model_play_base.unk_248(),
        1
    )
}


/// Registers the six `dModelPlayBase_c` state descriptors.
///
/// The states are `StartWait`, `OnStageAnimeEndWait`, `ActionWait`,
/// `DateScroll`, `CollectionCoinCount` and `ExitAnimeEndWait`. All use the
/// shared state vtable `0x807DAF88` and the destructor [`destroy_model_play_base_state_806266f0`].
///
/// # Original
/// `FUN_80626240`, `0x80626240`, 1,200 bytes,
/// `work/ghidra/rel-d_basesNP/export/80626240_FUN_80626240.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds six 0x30-byte descriptors from `0x80825888` through `0x808259C8`
/// (stride 0x40) and pushes each registry node at `descriptor - 0x10`.
///
/// # Safety
/// The REL data and BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable are
/// explicit.
pub unsafe fn register_model_play_base_states_80626240() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore thunks; they
    // have no Rust-visible effect and are omitted.
    register_state_desc(
        crate::platform::rel(0x8082_5888),
        crate::platform::rel(0x807D_AE88), // dModelPlayBase_c::StateID_StartWait
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_ADB0),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_5878),
    );
    register_state_desc(
        crate::platform::rel(0x8082_58C8),
        crate::platform::rel(0x807D_AEAC), // dModelPlayBase_c::StateID_OnStageAnimeEndWait
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_ADD4),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_58B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5908),
        crate::platform::rel(0x807D_AEDC), // dModelPlayBase_c::StateID_ActionWait
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_ADF8),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_58F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5948),
        crate::platform::rel(0x807D_AF04), // dModelPlayBase_c::StateID_DateScroll
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_AE1C),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_5938),
    );
    register_state_desc(
        crate::platform::rel(0x8082_5988),
        crate::platform::rel(0x807D_AF2C), // dModelPlayBase_c::StateID_CollectionCoinCount
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_AE40),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_5978),
    );
    register_state_desc(
        crate::platform::rel(0x8082_59C8),
        crate::platform::rel(0x807D_AF5C), // dModelPlayBase_c::StateID_ExitAnimeEndWait
        crate::platform::rel(0x807D_AF88),
        crate::platform::rel(0x807D_AE64),
        crate::platform::rel(0x8062_66F0),
        crate::platform::rel(0x8082_59B8),
    );
}

/// Destroys one registered `dModelPlayBase_c` state object.
///
/// # Original
/// `FUN_806266f0`, `0x806266F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806266f0_FUN_806266f0.c`.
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
pub unsafe fn destroy_model_play_base_state_806266f0(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806261e0` at `0x806261E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806261e0_FUN_806261e0.c`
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
/// - Ghidra: `FUN_806261e0` at `0x806261E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806261e0_FUN_806261e0.c`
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
pub unsafe fn call_interface_slot_18_806261e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80626210` at `0x80626210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626210_FUN_80626210.c`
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
/// - Ghidra: `FUN_80626210` at `0x80626210` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80626210_FUN_80626210.c`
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
pub unsafe fn call_interface_slot_c_80626210(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
