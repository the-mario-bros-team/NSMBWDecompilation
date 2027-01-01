//! `daEnBirikyu_c`, the Amp: an electric ball that bobs in place and stops
//! for a moment after it hits the player.
//!
//! Start at [`birikyu_bind_model_and_animations_80a19a70`] (builds the model) and [`da_en_birikyu_execute`] (the
//! per-frame execute). The states play a clip on entry
//! ([`da_en_birikyu_initialize_state_wait`] waits, [`da_en_birikyu_initialize_state_attack`] stops) and step it each frame.
//! The class layout is `layouts/enemies-ag/daEnBirikyu_c.json`.
//!
//! The rest of the file is a second, `0x630`-byte actor's small helpers that
//! the module keeps between them.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, AgOwnerChainNode, AmpInterface, DActor, DActorMultiState, DBaseActor, DaEnBirikyu};

/// "bilikyu": the resource and model name.
const MODEL_NAME: usize = 0x80B3_78F8;
/// "g3d/bilikyu.brres".
const MODEL_PATH: usize = 0x80B3_78E4;
/// "body_wait" clip name.
const CLIP_BODY_WAIT: usize = 0x80B3_7900;
/// "body_stop" clip name.
const CLIP_BODY_STOP: usize = 0x80B3_790C;
/// The class vtable, stored at +0x60.
const VTABLE: usize = 0x80B3_7918;
/// Vtables the constructor stores into the embedded members.
const ANM_CHR_VTABLE: usize = 0x80B3_30E0;
const ANM_MAT_CLR_VTABLE: usize = 0x8032_9518;
const EFFECT_VTABLE: usize = 0x8032_9958;
/// State ID the amp waits in; the contact callback only reacts in it.
const STATE_WAIT: usize = 0x80B6_F558;
/// State ID entered after a hit; [`da_en_birikyu_initialize_state_attack`] is its entry.
const STATE_STOP: usize = 0x80B6_F598;
/// `f32` 1.0: blend weight and frame rate of the clips.
const ANIM_RATE: usize = 0x80B2_B4F8;
/// `f32` 0.0.
const ANIM_FIRST_FRAME: usize = 0x80B2_B4C0;
/// `f32` 0.125: how far the amp bobs per frame.
const BOB_STEP: usize = 0x80B2_B500;
/// "Wm_en_birikyu" effect name.
const SOUND_BIRIKYU: usize = 0x80B3_7CE8;


/// Replays the `body_wait` clip on the `+0x584` holder and snaps its first
/// frame into the matrix.
///
/// # Original
/// - Ghidra: `FUN_80a1a200` at `0x80A1A200` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a200_FUN_80a1a200.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `0` and commits one frame.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight and the two commits are literal.
pub unsafe fn da_en_birikyu_initialize_state_wait(this: usize) {
    let amp = DaEnBirikyu::at(this);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, amp.res_file_addr(), crate::platform::rel(CLIP_BODY_WAIT) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        amp.anm_chr_addr(),
        amp.model_addr(),
        clip_word.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ANIM_RATE)) as f64,
        amp.model_addr(),
        amp.anm_chr_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ANIM_RATE)) as f64,
        amp.anm_chr_addr(),
    );
}

/// Per-frame step of the `0xD` state: advances the `+0x544` clip and asks the
/// `+0x5F4` effect owner to play `Wm_en_birikyu`.
///
/// # Original
/// - Ghidra: `FUN_80a1a290` at `0x80A1A290` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a290_FUN_80a1a290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// One virtual call on `+0x544`, the [`birikyu_step_bob_offset_80a19ee0`] bob step, and the `+0xA0`
/// slot of `+0x5F4` with the effect name and the `+0x5E8` matrix.
///
/// # Safety
/// `this` must be live and both holders constructed.
///
/// # Confidence
/// high - the effect name, the slot and the matrix argument are literal.
pub unsafe fn da_en_birikyu_execute_state_wait(this: usize) {
    let amp = DaEnBirikyu::at(this);
    // vtable +0x1C of the model advances its bound animation.
    call1(vmethod(amp.model_addr() as usize, 0, 0x1C), amp.model_addr());
    birikyu_step_bob_offset_80a19ee0(this);
    call6(
        vmethod(amp.effect_addr() as usize, 0, 0xA0),
        amp.effect_addr(),
        crate::platform::rel(SOUND_BIRIKYU) as u32,
        0,
        amp.sound_pos().addr,
        0,
        0,
    );
}

/// Replays the `body_stop` clip, seeds the `+0x71C` countdown with `0x78` and
/// clears bit `3` of the `+0x38E` flags.
///
/// # Original
/// - Ghidra: `FUN_80a1a300` at `0x80A1A300` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a300_FUN_80a1a300.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Rebinds `+0x584` with blend weight `1`, writes `+0x71C` and `+0x38E`.
///
/// # Safety
/// `this` must be live, and `+0x540`/`+0x544` must be constructed.
///
/// # Confidence
/// high - the clip name, the weight, the countdown and the mask are literal.
pub unsafe fn da_en_birikyu_initialize_state_attack(this: usize) {
    let amp = DaEnBirikyu::at(this);
    let act = DActor::at(this);
    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, amp.res_file_addr(), crate::platform::rel(CLIP_BODY_STOP) as u32);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        amp.anm_chr_addr(),
        amp.model_addr(),
        clip_word.as_mut_ptr() as u32,
        1,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(ANIM_RATE)) as f64,
        amp.model_addr(),
        amp.anm_chr_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(ANIM_RATE)) as f64,
        amp.anm_chr_addr(),
    );
    amp.set_stop_timer(0x78);
    act.set_exec_stop_mask(act.exec_stop_mask() & 0xF7);
}

/// Per-frame step of the `0x1E` state: counts down `+0x71C` and leaves the
/// state through the `+0x2C` selector of the `+0x394` node.
///
/// # Original
/// - Ghidra: `FUN_80a1a3a0` at `0x80A1A3A0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a3a0_FUN_80a1a3a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Advances `+0x544`, writes `+0x71C` and, on expiry, calls the `+0xD4` state
/// slot with the selector result.
///
/// # Safety
/// `this` must be live and both node interfaces must be valid.
///
/// # Confidence
/// medium - the export prints the [`birikyu_step_bob_offset_80a19ee0`] call without its receiver;
/// the register still holds `this`, so it is passed explicitly.
pub unsafe fn da_en_birikyu_execute_state_attack(this: usize) {
    let amp = DaEnBirikyu::at(this);
    let multi = DActorMultiState::at(this);
    // inferred: the export drops the argument of FUN_80a19ee0; r3 holds `this`.
    birikyu_step_bob_offset_80a19ee0(this);
    // vtable +0x1C of the model advances its bound animation.
    call1(vmethod(amp.model_addr() as usize, 0, 0x1C), amp.model_addr());
    if call1(FANM_IS_STOP, amp.anm_chr_addr()) != 0 {
        let remaining = (amp.stop_timer() as i32) - 1;
        amp.set_stop_timer(remaining as u32);
        if remaining == 0 {
            switch_state(this, previous_state_id(this) as usize);
        }
    }
}


/// `classInit`: allocates a `daEnBirikyu_c` and constructs its members (heap
/// allocator, model, animations, effect), then clears its counters.
///
/// # Original
/// - Ghidra: `FUN_80a19850` at `0x80A19850` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19850_FUN_80a19850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x730` bytes, builds five holder sub-objects and writes the
/// class vtable `0x80B37918` at `+0x60`.
///
/// # Safety
/// The heap and the base constructor `0x80094E80` must be usable.
///
/// # Confidence
/// medium - the size, the vtables, the holder offsets and every zero store are
/// literal; the holder roles are inherited from the binder that consumes them.
pub unsafe fn da_en_birikyu_c_class_init() -> usize {
    let base = call1(F_BASE_NW, DaEnBirikyu::SIZE as u32) as usize;
    let amp = DaEnBirikyu::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(VTABLE) as u32);
        call1(D_HEAP_ALLOCATOR_CT, amp.heap_allocator_addr());
        platform::write_u32(amp.res_file_addr() as usize, 0);
        call1(MDL_CT, amp.model_addr());
        call1(FANM_CT, amp.anm_chr_addr());
        platform::write_u32(amp.anm_chr_addr() as usize, crate::platform::rel(ANM_CHR_VTABLE) as u32);
        platform::write_u32(amp.anm_clr_addr() as usize, ANM_BASE_VTABLE as u32);
        amp.set_unk_5c0(0);
        amp.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, amp.anm_allocator().addr);
        platform::write_u32(amp.anm_clr_addr() as usize, ANM_MAT_CLR_VTABLE as u32);
        amp.set_unk_5e4(0);
        call1(EFFECT_CT, amp.effect_addr());
        platform::write_u32(amp.effect_addr() as usize, EFFECT_VTABLE as u32);
        amp.set_unk_708(0);
        amp.set_unk_70c(0);
        amp.set_unk_710(0);
        amp.set_unk_711(0);
        amp.set_unk_714(0);
        amp.set_unk_718(0);
        amp.set_bob_frame(0);
        amp.set_bob_offset(f32::from_bits(platform::read_u32(crate::platform::rel(ANIM_FIRST_FRAME))));
    }
    base
}

/// First state normaliser of the `0x630`-byte actor block.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a1a9f0` at `0x80A1A9F0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a9f0_FUN_80a1a9f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn release_descriptor_block_80a1a9f0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`release_descriptor_block_80a1a9f0`].
///
/// # Original
/// - Ghidra: `FUN_80a1aa50` at `0x80A1AA50` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aa50_FUN_80a1aa50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is returned unchanged.
/// - `mode`: only a positive value triggers the release.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same two calls as [`release_descriptor_block_80a1a9f0`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`release_descriptor_block_80a1a9f0`].
pub unsafe fn s_f_state_virtual_id_da_en_birikyu_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80357BF4` in the `main.dol` data
/// section. The constant producer of the `0x630`-byte actor block.
///
/// # Original
/// - Ghidra: `FUN_80a1aab0` at `0x80A1AAB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aab0_FUN_80a1aab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80357bf4_80a1aab0() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The export shows five unrolled checks followed by a self-recursion; that is
/// the compiler's form of the plain loop below, exactly as in
/// [`s_f_state_virtual_id_da_en_big_hanachan_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a1aba0` at `0x80A1ABA0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1aba0_FUN_80a1aba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the two dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_birikyu_super_id(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = AgOwnerChainNode::at(current as usize).owner() as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = AgOwnerChainNode::at(current as usize).owner() as usize;
    }
}

/// Tests whether this object's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a1ac80` at `0x80A1AC80` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ac80_FUN_80a1ac80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `name_object`: object whose vtable slot `+0x20` returns its `char*` name.
/// - `other`: candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export adds one
/// to the `strrchr` result without checking it.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established
/// `strrchr`/`strcmp` pair, exactly as recorded for [`s_f_state_id_da_en_big_hanachan_is_same_name`].
pub unsafe fn s_f_state_id_da_en_birikyu_is_same_name(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(STRRCHR, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(STRRCHR, own_name, 0x3A);
    call2(STRCMP, own_colon + 1, tail) == 0
}

/// First deleting-destructor forwarder of the `0x630`-byte actor block.
///
/// # Original
/// - Ghidra: `FUN_80a1ad40` at `0x80A1AD40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ad40_FUN_80a1ad40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state object passed as the third word.
/// - `object`: object passed twice.
///
/// # Side effects
/// Tail-jumps through the hidden-`r12` dispatcher `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// low - the visible call is exact, but the hidden `r12` operand is not
/// modelled, the same limitation recorded for the wave-99 forwarders.
pub unsafe fn s_f_state_id_da_en_birikyu_execute_state(state: u32, object: u32) {
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Second, byte-identical copy of [`s_f_state_id_da_en_birikyu_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a1ad70` at `0x80A1AD70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1ad70_FUN_80a1ad70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state object passed as the third word.
/// - `object`: object passed twice.
///
/// # Side effects
/// Tail-jumps through `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_birikyu_execute_state`].
///
/// # Confidence
/// low - body matches [`s_f_state_id_da_en_birikyu_execute_state`] byte for byte; the hidden operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_birikyu_finalize_state(state: u32, object: u32) {
    // observed: same modelled r12 this-adjust convention as s_f_state_id_da_en_birikyu_execute_state.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}

/// Binds the `bilikyu` model, its node and its two animation holders, starts
/// the `body_wait` clip and commits the first frame of the actor.
///
/// # Original
/// - Ghidra: `FUN_80a19a70` at `0x80A19A70` (352 bytes)
/// - Extent: `0x80A19A70..0x80A19BD0` (352 bytes), closing `blr` at `0x80A19BCC`.
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19a70_FUN_80a19a70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor, already constructed.
///
/// # Side effects
/// Writes `+0x540` (model), `+0x544` (matrix holder), `+0x584` (clip holder)
/// and `+0x5BC` (second animation holder); all four holders then advance one
/// frame through `0x80166310`.
///
/// # Safety
/// `this` must be the freshly constructed object and the archive manager block
/// at `0x8042A038` must already be initialised.
///
/// # Confidence
/// high - the loader, both node names, the clip names and every holder call are
/// literal in the export.
pub unsafe fn birikyu_bind_model_and_animations_80a19a70(this: usize) {
    let amp = DaEnBirikyu::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        amp.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        crate::platform::rel(MODEL_NAME) as u32,
        crate::platform::rel(MODEL_PATH) as u32,
    );
    platform::write_u32(amp.res_file_addr() as usize, model);
    let node = call2(RES_FILE_GET_RES_MDL, amp.res_file_addr(), crate::platform::rel(MODEL_NAME) as u32);
    let mut node_word = crate::platform::GuestLocal::new( [node]);
    call6(
        MDL_CREATE,
        amp.model_addr(),
        node_word.as_mut_ptr() as u32,
        amp.heap_allocator_addr(),
        0x128,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, amp.model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, amp.res_file_addr(), crate::platform::rel(CLIP_BODY_WAIT) as u32);
    let mut pair = crate::platform::GuestLocal::new( [node, clip]);
    let mut clip_word = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        amp.anm_chr_addr(),
        pair.as_mut_ptr() as u32,
        clip_word.as_mut_ptr() as u32,
        amp.heap_allocator_addr(),
        0,
    );
    let anim = call2(RES_FILE_GET_RES_ANM_CLR, amp.res_file_addr(), crate::platform::rel(MODEL_NAME) as u32);
    let mut anim_pair = crate::platform::GuestLocal::new( [node, anim]);
    let mut anim_word = crate::platform::GuestLocal::new( [anim]);
    call6(
        ANM_MAT_CLR_CREATE,
        amp.anm_clr_addr(),
        anim_pair.as_mut_ptr() as u32,
        anim_word.as_mut_ptr() as u32,
        amp.heap_allocator_addr(),
        0,
        1,
    );
    // vtable +0x18 of the model binds the colour animation to it.
    call2(
        vmethod(amp.model_addr() as usize, 0, 0x18),
        amp.model_addr(),
        amp.anm_clr_addr(),
    );
    let mut single = crate::platform::GuestLocal::new( [anim]);
    call5(
        ANM_MAT_CLR_SET_ANM,
        amp.anm_clr_addr(),
        amp.model_addr(),
        single.as_mut_ptr() as u32,
        0,
        0,
    );
    call3_f64(
        ANM_MAT_CLR_SET_RATE,
        read_f32(crate::platform::rel(ANIM_RATE)) as f64,
        amp.anm_clr_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, amp.heap_allocator_addr());
}

/// Retires the actor: refreshes the matrix, releases the clip holder and either
/// plays the `0x1CE` impact or resets the `+0x5BC` animation holder.
///
/// The `+0x390` byte selects the path: when it is zero and the node does *not*
/// currently sit in the `0x80358004` (`InIceLump`) state, the effect is emitted
/// at the actor position and `+0x5BC` is reset through its own `+0x14` slot.
/// Every other case falls through to `0x801662F0(1.0, +0x5BC, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80a19bd0` at `0x80A19BD0` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19bd0_FUN_80a19bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being retired.
///
/// # Returns
/// The constant `1` the engine expects from a retired actor.
///
/// # Side effects
/// Two virtual calls on `+0x394`, one on `+0x5BC`, the `0x1CE` effect and the
/// base teardown `0x80064F50`.
///
/// # Safety
/// `this` must be live and its `+0x394` node must have a valid vtable.
///
/// # Confidence
/// high - the `(int)(-x | x)` test is Ghidra's `x == 0` idiom, and every other
/// call and store is literal.
pub unsafe fn da_en_birikyu_execute(this: usize) -> u32 {
    let amp = DaEnBirikyu::at(this);
    let act = DActor::at(this);
    let body = DBaseActor::at(this);
    let state_mgr = this + STATE_MGR;
    let vtable = platform::read_u32(state_mgr) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, state_mgr as u32);
    platform::in_frame(crate::platform::rel(0x80A1_9DF0u32), || birikyu_rebuild_model_matrix_80a19df0(this));
    let mut released = false;
    if !act.unk_390() {
        let vtable = platform::read_u32(state_mgr) as usize; // 80A19C14, loaded again
        let state = call1(platform::read_u32(vtable + 0x28) as usize, state_mgr as u32);
        if !is_same_state(state, STATE_80358004 as u32) {
            let id = platform::read_u32(this);
            let sound = platform::read_u32(ENEMY_SOUND); // 80A19C70, before the conversion
            let mut point = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 4]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call5(
                SND_OBJCT_CMN_EMY_HOLD_SOUND,
                sound,
                0x1CE,
                id,
                point.as_ptr() as u32,
                0,
            );
            call1(
                vmethod(amp.anm_clr_addr() as usize, 0, 0x14),
                amp.anm_clr_addr(),
            );
            released = true;
        }
    }
    if !released {
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            read_f32(crate::platform::rel(ANIM_FIRST_FRAME)) as f64,
            amp.anm_clr_addr(),
            0,
        );
    }
    call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, this as u32, 0);
    1
}

/// Rebuilds the actor matrix from its position, the `+0x724` bob offset and the
/// three angles, commits it to the `+0x544` holder and advances the animation.
///
/// # Original
/// - Ghidra: `FUN_80a19df0` at `0x80A19DF0` (236 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19df0_FUN_80a19df0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, submits it to `+0x544` together with the
/// reference vector at `+0xDC`, then runs [`birikyu_store_node0_world_origin_80a19f30`].
///
/// # Safety
/// `this` must be live and its `+0x544` holder constructed.
///
/// # Confidence
/// high - the four position words, the three angle words and the five holder
/// calls are literal; `0x80064AF0` is the same rotation helper used by
/// [`clampy_commit_body_matrix_and_snapshot_nodes_80a00940`].
pub unsafe fn birikyu_rebuild_model_matrix_80a19df0(this: usize) {
    let amp = DaEnBirikyu::at(this);
    let body = DBaseActor::at(this);
    let y = body.pos().y() + amp.bob_offset();
    let mut position = crate::platform::GuestLocal::at_frame(0x1C, [
        body.pos().x().to_bits(),
        y.to_bits(),
        body.pos().z().to_bits(),
    ]);
    let angles = [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ];
    let mut rotated = crate::platform::GuestLocal::at_frame(0x14, angles);
    call3(
        D_ACTOR_CHANGE_POS_ANGLE,
        position.as_mut_ptr() as u32,
        rotated.as_mut_ptr() as u32,
        1,
    );

    let x = f32::from_bits(position[0]);
    let y = f32::from_bits(position[1]);
    let z = f32::from_bits(position[2]);
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        body.matrix_addr(),
    );

    // observed: 0x8016EDD0 receives the middle angle, 0x8016ECB0 the first and
    // 0x8016EEF0 the third, exactly as in clampy_commit_body_matrix_and_snapshot_nodes_80a00940.
    let mut middle_angle = crate::platform::GuestLocal::at_frame(0x10, [rotated[1]]);
    call2(
        M_MTX_YROT_M,
        body.matrix_addr(),
        middle_angle.as_mut_ptr() as u32,
    );
    let mut first_angle = crate::platform::GuestLocal::at_frame(0xC, [rotated[0]]);
    call2(
        M_MTX_XROT_M,
        body.matrix_addr(),
        first_angle.as_mut_ptr() as u32,
    );
    let mut third_angle = crate::platform::GuestLocal::at_frame(8, [rotated[2]]);
    call2(
        M_MTX_ZROT_M,
        body.matrix_addr(),
        third_angle.as_mut_ptr() as u32,
    );

    call2(SCN_LEAF_SET_LOCAL_MTX, amp.model_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, amp.model_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, amp.model_addr(), 0);
    platform::in_frame(crate::platform::rel(0x80A1_9F30u32), || birikyu_store_node0_world_origin_80a19f30(this));
}

/// Steps the `+0x724` bob offset up or down from the `+0x720` frame counter.
///
/// Bits `0x20` of the counter choose the direction; the magnitude is the
/// constant at `0x80B2B500` on every frame.
///
/// # Original
/// - Ghidra: `FUN_80a19ee0` at `0x80A19EE0` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19ee0_FUN_80a19ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose `+0x720` counter and `+0x724` offset are stepped.
///
/// # Side effects
/// Increments `+0x720` and writes `+0x724`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the counter, the `0x20` mask and both branches are literal.
pub unsafe fn birikyu_step_bob_offset_80a19ee0(this: usize) {
    let amp = DaEnBirikyu::at(this);
    let count = amp.bob_frame().wrapping_add(1);
    amp.set_bob_frame(count);
    let step = read_f32(crate::platform::rel(BOB_STEP));
    let offset = amp.bob_offset();
    if count & 0x20 != 0 {
        amp.set_bob_offset(offset - step);
    } else {
        amp.set_bob_offset(offset + step);
    }
}

/// Reads animation matrix `0` of the `+0x544` holder and copies it to `+0x5E8`.
///
/// # Original
/// - Ghidra: `FUN_80a19f30` at `0x80A19F30` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19f30_FUN_80a19f30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor.
///
/// # Side effects
/// Fills the 52-byte scratch matrix and writes the same 52 bytes at `+0x5E8`.
///
/// # Safety
/// `this` must be live and its `+0x544` holder constructed.
///
/// # Confidence
/// high - the slot index, the holder and the destination are literal.
pub unsafe fn birikyu_store_node0_world_origin_80a19f30(this: usize) {
    let amp = DaEnBirikyu::at(this);
    call1(BMDL_GET_RES_MDL, amp.model_addr());
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 13]);
    call3(
        BMDL_GET_NODE_WORLD_MTX,
        amp.model_addr(),
        0,
        matrix.as_mut_ptr() as u32,
    );
    call2(
        M_MTX_MULT_VEC_ZERO,
        matrix.as_mut_ptr() as u32,
        amp.sound_pos().addr,
    );
}

/// Contact callback: switches the actor to the "hit by player" state when the
/// `+0x394` node carries the `0x80B6F558` name and the attacker reports a `9`
/// contact.
///
/// # Original
/// - Ghidra: `FUN_80a1a150` at `0x80A1A150` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1a150_FUN_80a1a150.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the hit actor.
/// - `value`: second contact argument; unused by the body.
/// - `record`: two-word contact record; word `+0x4` is the attacking actor.
///
/// # Side effects
/// Calls the `+0x3F4` contact slot of the attacker's `+0x60` interface and then
/// the `+0xD4` state slot of this actor.
///
/// # Safety
/// `this`, `record` and the attacker interface must be valid.
///
/// # Confidence
/// high - the name test, the `9` contact id and the state store are literal.
pub unsafe fn da_en_birikyu_normal_vs_yoshi_hit_check(this: usize, _value: u32, record: usize) {
    let contact_record = AgContactRecord::at(record);
    let multi = DActorMultiState::at(this);
    let state = state_id(this);
    if is_same_state(state, crate::platform::rel(STATE_WAIT) as u32) {
        let attacker = contact_record.owner() as usize;
        let interface = platform::read_u32(attacker + VPTR) as usize;
        let interface_obj = AmpInterface::at(interface as usize);
        let hit = call3(
            interface_obj.unk_3f4() as usize,
            attacker as u32,
            this as u32,
            9,
        );
        if hit != 0 {
            switch_state(this, crate::platform::rel(STATE_STOP));
        }
    }
}
