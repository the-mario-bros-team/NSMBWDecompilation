//! `daEnBlockCloud_c`: 8 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a1f760};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnBlockCloud, DaEnBlockMain, FBase};


/// Runs the impact step and the `+0x6B8` holder slot.
///
/// # Original
/// - Ghidra: `FUN_80a1fce0` at `0x80A1FCE0` (64 bytes)
/// - Symbol: `daEnBlockCloud_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1fce0_FUN_80a1fce0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x6B8` is the animation holder.
///
/// # Side effects
/// Everything [`trigger_cloud_impact_80a1fa70`] does, then the `+0x1C` slot of the `+0x6B8`
/// holder.
///
/// # Safety
/// The `+0x6B8` holder must be live.
///
/// # Confidence
/// medium - the two calls are literal; the first callee's receiver is the
/// still-live `r3`, which Ghidra prints as a zero-argument call.
pub unsafe fn execute_state_wait_80a1fce0(this: usize) {
    crate::platform::in_frame(crate::platform::rel(0x80A1_FA70u32), || trigger_cloud_impact_80a1fa70(this));
    w131_vt(this + 0x6B8, 0x1C);
}


/// Argument-swapping forwarder (identical twins at `0x80A200D0` and
/// `0x80A20100`).
///
/// The export shows one call to `0x802DCBFC` with the second incoming word
/// repeated and the first word moved to the third slot. That target reads
/// `r12`-relative state, so its exact role is unknown; the body reproduces the
/// argument order literally.
///
/// # Original
/// - Ghidra: `FUN_80a200d0` at `0x80A200D0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a200d0_FUN_80a200d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - the argument reshuffle is literal, but neither the target's role nor
/// the meaning of the two words is established.
pub unsafe fn call_interface_slot_18_80a200d0(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the argument-swapping forwarder at `0x80A200D0`.
///
/// # Original
/// - Ghidra: `FUN_80a20100` at `0x80A20100` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a20100_FUN_80a20100.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the payload word, passed first and second.
///
/// # Side effects
/// Everything the target does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// low - same literal reshuffle as [`call_interface_slot_18_80a200d0`]; the two functions differ
/// only in address.
pub unsafe fn call_interface_slot_24_80a20100(first: u32, second: u32) {
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Allocates and constructs the `0x7B0`-byte `block_cloud` actor.
///
/// # Original
/// - Ghidra: `FUN_80a1f510` at `0x80A1F510` (152 bytes)
/// - Symbol: `daEnBlockCloud_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f510_FUN_80a1f510.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocation failed.
///
/// # Side effects
/// Runs the base constructor, writes the class word `0x80301EA8` and then the
/// in-REL class block `0x80B38C44` to `+0x60`, constructs the `+0x534`
/// collision block, the `+0x698` model holder, clears `+0x6B4`, constructs the
/// `+0x6B8` animation holder and the `+0x6F8` sub-object, then installs the
/// `0x80B330E0` class word.
///
/// # Safety
/// The allocator and the two holder constructors must be usable in the current
/// context.
///
/// # Confidence
/// high - the allocation size, the two `+0x60` stores (the first is
/// overwritten, as in the original), and all five constructor calls are
/// literal.
pub unsafe fn class_init_80a1f510() -> u32 {
    let object = call1(W133_FN_801628C0, 0x7B0);
    if object == 0 {
        return 0;
    }
    let this = object as usize;

    call1(W133_FN_80094E80, this as u32);
    platform::write_u32(this + DBase::OFFSET_VPTR, W133_WORD_80301EA8 as u32);
    call1(W133_FN_8007F7A0, (this + 0x534) as u32);
    // observed: the class block replaces the base word written above.
    platform::write_u32(this + DBase::OFFSET_VPTR, crate::platform::rel(W133_VT_80B38C44) as u32);
    call1(W133_FN_80069020, (this + 0x698) as u32);
    DaEnBlockCloud::at(this).set_resource(0);
    call1(W133_FN_80169CD0, (this + 0x6B8) as u32);
    call1(W133_FN_80168D10, (this + DaEnBlockCloud::OFFSET_UNK_6F8) as u32);
    DaEnBlockCloud::at(this).set_unk_6f8(crate::platform::rel(W133_VT_80B330E0) as u32);
    object
}

/// Main frame step of the `block_cloud` actor.
///
/// # Original
/// - Ghidra: `FUN_80a1f760` at `0x80A1F760` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f760_FUN_80a1f760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the state holder, `+0x534` the collision
///   block, `+0x78C`/`+0x61C` the two y offsets.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// Updates the holder, recomputes `+0xB0` from the two offsets, refreshes the
/// collision block and the base actor, and retires the actor through
/// `0x80064F50(this, 0)` when the state query with `0x80B6F7D8` succeeds.
///
/// # Safety
/// The `+0x394` holder must be live.
///
/// # Confidence
/// high - the position arithmetic, both holder calls and the retire gate are
/// literal.
pub unsafe fn update_cloud_frame_80a1f760(this: usize) -> u32 {
    w131_vt(this + DActorMultiState::OFFSET_STATE_MGR, 0x10);
    ActUnk80a1f760::at(this).set_unk_b0(DaEnBlockCloud::at(this).base_y() + DaEnBlockCloud::at(this).y_offset());
    call1(W133_FN_8007FDA0, (this + 0x534) as u32);
    call1(W133_FN_800217B0, this as u32);

    let object = w133_vt0_ret(this + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    if w133_vt1_ret(object, 0x14, crate::platform::rel(W133_TOKEN_80B6F7D8)) != 0 {
        call2(W133_FN_80064F50, this as u32, 0);
    }
    1
}

/// Binds the `g3d/block_cloud.brres` model and its `wait` clip.
///
/// # Original
/// - Ghidra: `FUN_80a1f950` at `0x80A1F950` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1f950_FUN_80a1f950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x698` the model holder, `+0x6B4` the loaded model,
///   `+0x6B8` the model record, `+0x6F8` the animation holder.
///
/// # Side effects
/// Resets and fills the model holder, loads the model, binds `block_cloud`,
/// finishes the record, resolves the `wait` clip through `0x801650D0` and
/// `0x801651F0`, applies the `1.0` blend and closes the holder.
///
/// # Safety
/// The archive manager at `0x8042A038` must be live.
///
/// # Confidence
/// high - the reset arguments, the loader order, the `(node, clip)` record and
/// all seven calls are literal.
pub unsafe fn bind_cloud_model_80a1f950(this: usize) {
    call5(
        W133_FN_800690C0,
        (this + 0x698) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W133_WORD_80377C48 as usize),
        0,
        0x20,
    );

    let model = call3(
        W132_FN_800DF180,
        platform::read_u32(W132_PTR_8042A038) + 4,
        crate::platform::rel(W133_STR_BLOCK_CLOUD),
        crate::platform::rel(W133_STR_G3D_BLOCK_CLOUD),
    );
    DaEnBlockCloud::at(this).set_resource(model);

    let node = call2(W132_FN_80239E30, (this + DaEnBlockCloud::OFFSET_RESOURCE) as u32, crate::platform::rel(W133_STR_BLOCK_CLOUD));
    let mut node_slot = crate::platform::GuestLocal::new( [node]);
    call6(
        W132_FN_80169D90,
        (this + 0x6B8) as u32,
        node_slot.as_mut_ptr() as u32,
        (this + 0x698) as u32,
        0x20,
        1,
        0,
    );
    call1(W132_FN_80064BF0, (this + 0x6B8) as u32);

    let clip = call2(W132_FN_8023A0B0, (this + DaEnBlockCloud::OFFSET_RESOURCE) as u32, crate::platform::rel(W133_STR_WAIT));
    let mut node_and_clip = crate::platform::GuestLocal::new( [node, clip]);
    let pair_ptr = node_and_clip.as_mut_ptr();
    call5(
        W133_FN_801650D0,
        (this + 0x6F8) as u32,
        pair_ptr as u32,
        (pair_ptr as usize + 4) as u32,
        (this + 0x698) as u32,
        0,
    );

    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call4(
        W132_FN_801651F0,
        (this + 0x6F8) as u32,
        (this + 0x6B8) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        W132_FN_80169F80,
        read_f32(crate::platform::rel(W133_DAT_80B2B708)) as f64,
        (this + 0x6B8) as u32,
        (this + 0x6F8) as u32,
    );
    call1(W133_FN_800690E0, (this + 0x698) as u32);
}

/// Impact/death step of the `block_cloud` actor: state tokens, splash effect,
/// sound and the effect-row reset.
///
/// # Original
/// - Ghidra: `FUN_80a1fa70` at `0x80A1FA70` (412 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1fa70_FUN_80a1fa70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x394` the state holder, `+0x68A`/`+0x689` the mode
///   bytes, `+0x788`/`+0x7A8` the effect-row arguments, `+0x794` the effect
///   position block, `+0xAC..+0xB4` the actor position.
///
/// # Side effects
/// Returns unless the `0x80B6F7D8` state query succeeds and the controller mode
/// is non-zero. Then dispatches the `+0xD4` class slot for mode 1/other, emits
/// `Wm_en_blockcloud` at `+0x794`, plays cue `0x27A`, resets the effect row,
/// writes `+0x7AC = 4` and emits the splash through `0x80A933E0` with the
/// variant nibbles of `+4`.
///
/// # Safety
/// The `+0x394` holder, the effect system at `0x80429FC8` and the sound system
/// at `0x80429D60` must be live.
///
/// # Confidence
/// medium - every branch, string, cue and store is literal; the roles of the
/// two mode bytes and of the splash nibbles are inferred from the sibling
/// handlers.
pub unsafe fn trigger_cloud_impact_80a1fa70(this: usize) {
    let object = w133_vt0_ret(this + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    if w133_vt1_ret(object, 0x14, crate::platform::rel(W133_TOKEN_80B6F7D8)) == 0 {
        return;
    }
    let mode = call1(W133_FN_800212C0, this as u32) as u8;
    if mode == 0 {
        return;
    }

    if mode == 1 {
        w130_state_call(this, W133_WORD_80352AF4 as u32);
        DaEnBlockMain::at(this).set_foot_flags(2);
        DaEnBlockMain::at(this).set_unk_689(0);
    } else {
        w130_state_call(this, W133_WORD_80352B34 as u32);
        DaEnBlockMain::at(this).set_foot_flags(1);
        DaEnBlockMain::at(this).set_unk_689(1);
    }

    call5(
        W132_FN_8016C890,
        crate::platform::rel(W133_STR_WM_EN_BLOCKCLOUD),
        0,
        (this + 0x794) as u32,
        0,
        0,
    );

    let mut sound = crate::platform::GuestLocal::new( [0u32; 3]);
    call2(W132_FN_8006A4B0, sound.as_mut_ptr() as u32, (this + DBaseActor::OFFSET_POS) as u32);
    call4(
        W133_FN_80198C30,
        platform::read_u32(W133_PTR_80429D60),
        0x27A,
        sound.as_mut_ptr() as u32,
        0,
    );

    let player_byte =
        platform::read_u8(platform::read_u32(W133_PTR_8042A1C8) as usize + 0x120E) as u32;
    call5(
        W133_FN_800D0470,
        platform::read_u32(W133_PTR_80429FC8),
        (this + 0x788) as u32,
        player_byte,
        0,
        DaEnBlockCloud::at(this).unk_7a8(),
    );
    DaEnBlockCloud::at(this).set_unk_7ac(4);

    // observed: `r1 + 0x10`, which 0x80A933E0 hands to 0x80064610; it keeps
    // the address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x10, [0f32; 3]);
    position[0] = DBaseActor::at(this).pos().x();
    position[1] = DBaseActor::at(this).pos().y();
    position[2] = DBaseActor::at(this).pos().z();
    // observed: the z slot is replaced by the single-precision height probe,
    // then y is raised by 8.0.
    position[2] = call1_ret_f32(W133_FN_80068BC0, platform::read_u32(W133_PTR_80429D48));
    position[1] += read_f32(crate::platform::rel(W133_DAT_80B2B704));

    let flags = FBase::at(this).params();
    call3(
        crate::platform::rel(W133_FN_80A933E0),
        position.as_mut_ptr() as u32,
        flags & 0xF,
        (flags >> 4) & 0xF,
    );
}

/// Second release helper, byte-identical to [`destruct_and_free_when_flagged_80a1f390`].
///
/// # Original
/// - Ghidra: `FUN_80a1ffb0` at `0x80A1FFB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ffb0_FUN_80a1ffb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the object pointer; `count` frees the buffer when positive.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x8015F800(this, 0)`, then `0x802B9280(this)` when `count > 0`.
///
/// # Safety
/// A non-null `this` must be an allocated object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`destruct_and_free_when_flagged_80a1f390`].
pub unsafe fn destroy_state_id_80a1ffb0(this: u32, count: i32) -> u32 {
    if this != 0 {
        call2(W133_FN_8015F800, this, 0);
        if count > 0 {
            call1(W133_FN_802B9280, this);
        }
    }
    this
}
