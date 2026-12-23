//! Module: daEnBlackPakkun_c, the black Piranha-style plant enemy (pakkun_black model).
//! Main class: daEnBlackPakkun_c, built on dEn_c (own fields start at 0x524).
//! Constructor: da_en_black_pakkun_c_class_init allocates the 0x600-byte actor and builds its holders.
//! States: IceWait (da_en_black_pakkun_execute_state_ice_wait) and Move, registered by register_black_pakkun_states.
//! Model setup: muncher_create_model_and_anims_80a1b980 loads pakkun_black and binds its attack animation; muncher_set_anim_frame_from_counter_80a1b910 refreshes the frame.
//! Start reading at da_en_black_pakkun_execute_state_ice_wait, then muncher_create_model_and_anims_80a1b980.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl80B2B5A0};
use crate::game::enemies::*;
use crate::game::layouts::{DActor, DaEnBlackPakkun};
use crate::game::layouts::{ConnectChild};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_1: usize = W100_DAT_80B2B590;
const F_0: usize = W100_DAT_80B2B58C;
const STATE_MOVE: usize = W100_DAT_80B6F658;
const STATE_ICE_WAIT: u32 = 0x80B6_F618;
const STR_DA_EN_BLACK_PAKKUN_C_STATE_ID_ICE_WAIT: u32 = 0x80B3_82A8;
const STATE_MOVE_2: u32 = 0x80B6_F658;
const STR_DA_EN_BLACK_PAKKUN_C_STATE_ID_MOVE: u32 = 0x80B3_82D0;
const STR_PAKKUN_BLACK: usize = W100_STR_PAKKUN_BLACK;
const STR_G3D_PAKKUN_BLACK_BRRES: usize = W100_STR_G3D_PAKKUN_BLACK;
const STR_ATTACK: usize = W100_STR_ATTACK;
const F_8: usize = W100_DAT_80B2B5AC;
const F_16: usize = W100_DAT_80B2B5A8;

/// `dBg_c::CoinGetBitSet( unsigned short, unsigned short, int )`.
const D_BG_COIN_GET_BIT_SET: usize = 0x8007_77B0;
/// `__cvt_fp2unsigned`.
const CVT_FP2UNSIGNED: usize = 0x802D_CC4C;


/// Each frame it looks at the connected child list and takes the flag of the last child. A non-zero
/// flag resets the three scale components to 1.0 and, for variant 1, sets the tex_pat frame to
/// zero. With no children at all, it submits the probe at probe_x and probe_y, refreshes the anim
/// frame, and switches the actor to the Move state.
///
/// # Original
/// - Ghidra: `FUN_80a1bbd0` at `0x80A1BBD0` (272 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bbd0_FUN_80a1bbd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x600`-byte actor; `+0x5F4` selects the variant, `+0x5E8`/
///   `+0x5EC` hold the probe point, `+0x38F` the side byte.
///
/// # Side effects
/// Three word writes, a player-list walk, and up to four calls.
///
/// # Safety
/// The player list must be well formed and the class vtable readable.
///
/// # Confidence
/// medium - every operand is literal; the export assigns the classification on
/// every node (so only the last node's word survives), and that shape is kept
/// rather than "fixed".
pub unsafe fn da_en_black_pakkun_execute_state_ice_wait(actor: usize) {
    let pakkun = DaEnBlackPakkun::at(actor);
    let mut classification = 0u32;
    // observed: `r3` (this) passes straight through to 0x801625B0.
    let mut node = call1(F_BASE_GET_CONNECT_CHILD, actor as u32) as usize;
    while node != 0 {
        let flag = ConnectChild::at(node).flag();
        let sign = ((flag.wrapping_neg() | flag) as i32) >> 31;
        classification = (1 - sign) as u32;
        node = call1(W71_FN_801625D0, node as u32) as usize;
    }

    if classification == 2 {
        let one = ro_f32(F_1).to_bits();
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(one));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(one));
        if pakkun.variant() == 1 {
            call3_f64(
                ANM_TEX_PAT_SET_FRAME,
                ro_f32(F_0) as f64,
                pakkun.tex_pat_addr(),
                0,
            );
        }
    }

    if classification == 0 {
        call4(
            D_BG_COIN_GET_BIT_SET,
            platform::read_u32(DAT_80429DD0),
            (pakkun.probe_x() as i32 as u32) & 0xFFFF,
            ((-pakkun.probe_y()) as i32 as u32) & 0xFFFF,
            crate::game::layouts::DActor::at(actor as usize).layer() as u32,
        );
        platform::in_frame(rel(0x80A1_BB30u32), || muncher_change_bg_unit_to_94_at_probe_point_80a1bb30(actor));
        platform::in_frame(rel(0x80A1_B910u32), || muncher_set_anim_frame_from_counter_80a1b910(actor));

        let vtable = platform::read_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let switch = platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize;
        // inferred: the class vtable slot +0xD4 selects the state descriptor.
        call2(switch, actor as u32, rel(STATE_MOVE) as u32);
    }
}


/// Registers the IceWait and Move states, each with its name, the shared state vtable and the
/// shared callback.
///
/// # Original
/// - Ghidra: `FUN_80a1bda0` at `0x80A1BDA0` (448 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bda0_FUN_80a1bda0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates two `fState` records and link nodes.
///
/// # Safety
/// Writable BSS/data; both parameter blocks must be readable.
///
/// # Confidence
/// high - two explicit registrations; one name is truncated.
pub unsafe fn register_black_pakkun_states() {
    register_state(
        rel(0x80B6_F608),
        rel(STATE_ICE_WAIT as usize),
        rel(STR_DA_EN_BLACK_PAKKUN_C_STATE_ID_ICE_WAIT as usize),
        rel(0x80B3_82F0),
        rel(0x80B3_8260),
        rel(CB_BLACK_PAKKUN),
        None,
    );
    register_state(
        rel(0x80B6_F648),
        rel(STATE_MOVE_2 as usize),
        rel(STR_DA_EN_BLACK_PAKKUN_C_STATE_ID_MOVE as usize),
        rel(0x80B3_82F0),
        rel(0x80B3_8284),
        rel(CB_BLACK_PAKKUN),
        None,
    );
}

/// Allocates the actor block, runs the base enemy constructor, installs the class vtable, builds
/// the heap, model, anim and tex_pat holders and the allocator, and clears res and the trailing
/// word. Returns the new actor, or 0 if allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80a1b560` at `0x80A1B560` (184 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b560_FUN_80a1b560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new object, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x600` bytes and builds five holder sub-objects.
///
/// # Safety
/// The heap and the base constructor `0x80094E80` must be usable.
///
/// # Confidence
/// high - the size, vtable and every holder offset are literal; the holder
/// roles are inherited from [`da_en_birikyu_c_class_init`] and [`muncher_create_model_and_anims_80a1b980`].
pub unsafe fn da_en_black_pakkun_c_class_init() -> usize {
    let base = call1(F_BASE_NW, 0x600) as usize;
    let pakkun = DaEnBlackPakkun::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(W100_VT_80B37FC8));
        call1(D_HEAP_ALLOCATOR_CT, pakkun.heap_addr());
        pakkun.set_res(0);
        call1(MDL_CT, pakkun.model_addr());
        call1(FANM_CT, pakkun.anim_addr());
        platform::write_u32(pakkun.anim_addr() as usize, rel(W100_VT_80B330E0));
        platform::write_u32(pakkun.tex_pat_addr() as usize, ANM_BASE_VTABLE as u32);
        pakkun.set_unk_5c0(0);
        pakkun.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, pakkun.alloc_addr());
        platform::write_u32(pakkun.tex_pat_addr() as usize, W100_WORD_80329548);
        pakkun.set_unk_5e4(0);
    }
    base
}

/// Sets the anim frame from the global frame counter, wrapped by frame_period.
///
/// # Original
/// - Ghidra: `FUN_80a1b910` at `0x80A1B910` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b910_FUN_80a1b910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor whose animation holder is at `+0x584` and whose period is
///   the `f32` at `+0x5AC`.
///
/// # Side effects
/// One animation-frame write on the holder at `+0x584`.
///
/// # Safety
/// The holder must be valid; the period should be non-zero.
///
/// # Confidence
/// medium - the arithmetic and the call are explicit; the two integer helpers
/// are named only by address, exactly as in [`seed_fruit_frame_80a5c210`].
pub unsafe fn muncher_set_anim_frame_from_counter_80a1b910(actor: usize) {
    let pakkun = DaEnBlackPakkun::at(actor);
    let period = call1_f64_ret_u32(CVT_FP2UNSIGNED, read_f32(actor + 0x5AC) as f64);
    // observed: `divwu`/`mullw`/`subf` with no zero guard; `divwu` by zero
    // gives 0 (no trap), so a zero period leaves the counter itself.
    let counter = platform::read_u32(FRAME_COUNTER);
    let frame = counter.checked_rem(period).unwrap_or(counter);
    let biased = f64::from_bits((0x4330_0000u64 << 32) | frame as u64);
    let value = (biased - read_f64(rel(W100_DAT_80B2B598))) as f32;
    call2_f64(FANM_SET_FRAME, value as f64, pakkun.anim_addr());
}

/// Loads the pakkun_black model resource into res, binds the model with the holder id chosen by
/// variant, binds the attack animation, and for variant 1 also builds the tex_pat animation.
/// Finally it adjusts the frame heap.
///
/// # Original
/// - Ghidra: `FUN_80a1b980` at `0x80A1B980` (432 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1b980_FUN_80a1b980.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x600`-byte actor with the holder layers built.
///
/// # Side effects
/// Allocates one model and two animation nodes; possibly calls the `+0x544`
/// vtable slot `+0x18`.
///
/// # Safety
/// The loader and holders must be constructed; the archive name must resolve.
///
/// # Confidence
/// high - both asset strings, the holder table, the variant guard and every
/// argument are explicit.
pub unsafe fn muncher_create_model_and_anims_80a1b980(actor: usize) {
    let pakkun = DaEnBlackPakkun::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        pakkun.heap_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let resource = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        rel(STR_PAKKUN_BLACK) as u32,
        rel(STR_G3D_PAKKUN_BLACK_BRRES) as u32,
    );
    pakkun.set_res(resource);

    let animation = call2(
        RES_FILE_GET_RES_MDL,
        (actor + 0x540) as u32,
        rel(STR_PAKKUN_BLACK) as u32,
    );
    let variant = (pakkun.variant() as u32) as usize;
    let holder_id = Tbl80B2B5A0::at(rel(W100_TABLE_80B2B5A0)).arr_0(variant);
    let holder = GuestLocal::new([animation]);
    call6(
        MDL_CREATE,
        pakkun.model_addr(),
        holder.as_ptr() as u32,
        pakkun.heap_addr(),
        holder_id,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, pakkun.model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR,
        (actor + 0x540) as u32,
        rel(STR_ATTACK) as u32,
    );
    // observed: Ghidra lays the clip word below the animation word
    // (`local_2c`/`local_30`), but 0x801650D0 receives the animation first.
    let pair = GuestLocal::new([animation, clip]);
    call5(
        ANM_CHR_CREATE,
        pakkun.anim_addr(),
        pair.as_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        pakkun.heap_addr(),
        0,
    );

    let clip_slot = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        pakkun.anim_addr(),
        pakkun.model_addr(),
        clip_slot.as_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        pakkun.model_addr(),
        pakkun.anim_addr(),
    );

    if pakkun.variant() == 1 {
        let second = call2(
            RES_FILE_GET_RES_ANM_TEX_PAT,
            (actor + 0x540) as u32,
            rel(STR_PAKKUN_BLACK) as u32,
        );
        let first_pair = GuestLocal::new([animation]);
        let second_pair = GuestLocal::new([second]);
        call6(
            ANM_TEX_PAT_CREATE,
            pakkun.tex_pat_addr(),
            first_pair.as_ptr() as u32,
            second_pair.as_ptr() as u32,
            pakkun.heap_addr(),
            0,
            1,
        );

        let second_slot = GuestLocal::new([second]);
        call5(
            ANM_TEX_PAT_SET_ANM,
            pakkun.tex_pat_addr(),
            pakkun.model_addr(),
            second_slot.as_ptr() as u32,
            0,
            1,
        );

        let vtable = platform::read_u32(pakkun.model_addr() as usize) as usize;
        let update = platform::read_u32(vtable + 0x18) as usize;
        call2(update, pakkun.model_addr(), pakkun.tex_pat_addr());

        call3_f64(
            ANM_TEX_PAT_SET_FRAME,
            ro_f32(F_1) as f64,
            pakkun.tex_pat_addr(),
            0,
        );
        call3_f64(
            ANM_TEX_PAT_SET_RATE,
            ro_f32(F_0) as f64,
            pakkun.tex_pat_addr(),
            0,
        );
    }

    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, pakkun.heap_addr());
}

/// Submits the probe point to the scene with a fixed effect selector.
///
/// # Original
/// - Ghidra: `FUN_80a1bb30` at `0x80A1BB30` (116 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bb30_FUN_80a1bb30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `0x600`-byte actor; probe point at `+0x5E8`/`+0x5EC`.
///
/// # Side effects
/// One five-argument scene call.
///
/// # Safety
/// The scene word at `0x80429DD0` must point at a live scene.
///
/// # Confidence
/// medium - the two constants, the mask and the call are literal; the effect
/// meaning of selector `0x94` is not established.
pub unsafe fn muncher_change_bg_unit_to_94_at_probe_point_80a1bb30(actor: usize) {
    let pakkun = DaEnBlackPakkun::at(actor);
    let x = pakkun.probe_x() - ro_f32(F_8);
    let z = ro_f32(F_16) + pakkun.probe_y();
    call5(
        D_BG_BG_UNIT_CHANGE,
        platform::read_u32(DAT_80429DD0),
        ((x as i32) as u32) & 0xFFFF,
        ((-z) as i32 as u32) & 0xFFFF,
        0,
        0x94,
    );
}

/// Destroys the tex_pat, anim, model and heap holders and the base object. Frees the actor when the
/// free flag is positive. Returns the actor.
///
/// # Original
/// - Ghidra: `FUN_80a1bd10` at `0x80A1BD10` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bd10_FUN_80a1bd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor to destroy; zero is accepted and returned unchanged.
/// - `free`: when greater than zero, the allocation is released.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Destroys four sub-objects and possibly frees memory.
///
/// # Safety
/// `actor` must be a constructed actor or zero.
///
/// # Confidence
/// high - the teardown chain is explicit, matching [`da_en_gake_noko_destruct`].
pub unsafe fn da_en_black_pakkun_destruct(actor: usize, free: i32) -> usize {
    let pakkun = DaEnBlackPakkun::at(actor);
    if actor != 0 {
        call2(ANM_TEX_PAT_DT, pakkun.tex_pat_addr(), 0xFFFF_FFFF);
        // observed: the original re-tests `actor + 0x584`; it cannot be null
        // here, so the guard is dropped.
        call2(FANM_DT, pakkun.anim_addr(), 0);
        call2(MDL_DT, pakkun.model_addr(), 0xFFFF_FFFF);
        call2(D_HEAP_ALLOCATOR_DT, pakkun.heap_addr(), 0xFFFF_FFFF);
        call2(D_EN_DT, actor as u32, 0);

        if free > 0 {
            call1(F_BASE_DL, actor as u32);
        }
    }
    actor
}

/// Releases the given state descriptor when it is non-zero, and frees it too when the mode is
/// positive. Returns the descriptor.
///
/// # Original
/// - Ghidra: `FUN_80a1bf60` at `0x80A1BF60` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1bf60_FUN_80a1bf60.c`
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
/// Writes the name vtable/string/id and may release the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard and both calls are literal and byte-identical to
/// [`release_descriptor_block_80a1a9f0`].
pub unsafe fn s_f_state_virtual_id_da_en_black_pakkun_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Forwards the execute entry of the given state, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a1c080` at `0x80A1C080` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c080_FUN_80a1c080.c`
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
/// The hidden `r12` this-adjust operand must be valid; this translation cannot
/// model it.
///
/// # Confidence
/// low - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_black_pakkun_execute_state(state: u32, object: u32) {
    // observed: same modelled r12 this-adjust convention as s_f_state_id_da_en_birikyu_execute_state.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x18);
}

/// Forwards the finalize entry of the given state, with the object as receiver.
///
/// # Original
/// - Ghidra: `FUN_80a1c0b0` at `0x80A1C0B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a1c0b0_FUN_80a1c0b0.c`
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
/// Same modelled `r12` convention as [`s_f_state_id_da_en_black_pakkun_execute_state`].
///
/// # Confidence
/// low - body matches [`s_f_state_id_da_en_black_pakkun_execute_state`] byte for byte.
pub unsafe fn s_f_state_id_da_en_black_pakkun_finalize_state(state: u32, object: u32) {
    // observed: same modelled r12 this-adjust convention as s_f_state_id_da_en_black_pakkun_execute_state.
    crate::game::bases::interface_call_thunk::<u32>(state as usize, object, 0x24);
}
