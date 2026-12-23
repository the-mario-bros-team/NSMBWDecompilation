//! `daEnLineBirikyu_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AmpLineController, AmpLineHolder, AmpLineLinked, DActor, DBaseActor, DaEnBirikyu, DaEnLineBirikyu, FBase};

/// The clip name body_wait, bound to the model by da_en_line_birikyu_initialize_state_appear.
const CLIP_BODY_WAIT: usize = 0x80B5_776C;
/// The float 1.0: the first body_wait rate and the rate of the grow step outside sub-state 1.
const RATE_ONE: usize = 0x80B3_0060;
/// The float 1.25: the growth rate of the grow step while in sub-state 1.
const GROWTH_RATE: usize = 0x80B3_0064;
/// The float 0.125: the first step limit of the grow step while in sub-state 1.
const STEP_LIMIT_A: usize = 0x80B3_0068;
/// The float 0.0625: the second step limit of the grow step outside sub-state 1.
const STEP_LIMIT_B: usize = 0x80B3_006C;
/// The float 0.0: the animation restart rate of da_en_line_birikyu_execute; its word also seeds the +0x724 field.
const ZERO: usize = 0x80B3_0010;
/// The twelve-byte zero block installed at +0x148 by da_en_line_birikyu_finalize_state_appear.
const ZERO_POSE_RECORD: usize = 0x80B2_B4C4;
/// State descriptor (states.txt: Wait) entered through vtable slot +0xD4 when the grow completes.
const STATE_WAIT: usize = 0x80B6_F558;
/// Vtable stored first by the constructor, for the inlined base constructor.
const VTABLE_INLINED_BASE: usize = 0x80B3_7918;
/// Vtable stored last by the constructor, which becomes the class vtable at +0x060.
const VTABLE_FINAL: usize = 0x80B5_7778;
/// Vtable written into the animator object at +0x584 by the constructor.
const ANM_CHR_VTABLE: usize = 0x80B3_30E0;
/// Module data at `0x8035_8004`.
const STR_80358004: usize = 0x8035_8004;


/// Starts the `body_wait` clip on the `+0x584` holder and arms the sub-state.
///
/// Binds the `body_wait` animation of the `+0x540` model to the `+0x544`
/// clip holder and the `+0x584` animator, starts both at rate `1.0`, and sets
/// the `+0x360` sub-state word to `1`.
///
/// # Original
/// - Ghidra: `FUN_80abca30` at `0x80ABCA30` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abca30_FUN_80abca30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes the two holders and `+0x360`.
///
/// # Safety
/// The model and clip holders must be constructed.
///
/// # Confidence
/// high - the clip name, the rates and the sub-state store are literal.
pub unsafe fn da_en_line_birikyu_initialize_state_appear(actor: usize) {
    let sup = DaEnBirikyu::at(actor);
    let mut clip = crate::platform::GuestLocal::new( [call2(
        RES_FILE_GET_RES_ANM_CHR,
        sup.res_file_addr(),
        crate::platform::rel(CLIP_BODY_WAIT) as u32,
    )]);
    call4(
        ANM_CHR_SET_ANM,
        sup.anm_chr_addr(),
        sup.model_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(RATE_ONE)) as f64,
        sup.model_addr(),
        sup.anm_chr_addr(),
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(RATE_ONE)) as f64,
        sup.anm_chr_addr(),
    );
    crate::game::layouts::DActor::at(actor as usize).set_action_state(1);
}

/// Installs the twelve-byte zero pose record at `+0x148` and refreshes the
/// pose variant byte.
///
/// The block is installed with the `0x8008C3E0`/`0x8008C330` pair; `+0x1E7`
/// then receives `0x8042BB18[byte(+0x391)]`, the same variant table the other
/// actors of this file use.
///
/// # Original
/// - Ghidra: `FUN_80abcab0` at `0x80ABCAB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcab0_FUN_80abcab0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes the `+0x148` record and the `+0x1E7` byte.
///
/// # Safety
/// The `+0x148` block must be writable and the table readable.
///
/// # Confidence
/// medium - the installer pair and the table read are literal; the table's
/// element meaning is not established.
pub unsafe fn da_en_line_birikyu_finalize_state_appear(actor: usize) {
    let act = DActor::at(actor);
    call3(
        D_CC_SET,
        act.cc().addr,
        actor as u32,
        crate::platform::rel(ZERO_POSE_RECORD) as u32,
    );
    call1(D_CC_ENTRY, act.cc().addr);
    let variant = platform::read_u8(actor + DActor::OFFSET_UNK_391) as usize;
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_9f(platform::read_u8(variant + 0x8042_BB18));
}

/// Two-phase vertical grow step that ends in a state switch.
///
/// While `+0x360` is `1` the helper `0x8015F470` runs with the `1.25`/`0.125`
/// pair and merely advances the sub-state when it reports completion. In every
/// other state the `1.0`/`0.0625` pair is used and, on completion, the new
/// value is written to the three `+0xDC` speed words and the state descriptor
/// at `0x80B6F558` is entered through the class vtable slot `+0xD4`. The
/// common tail stores the value and runs the `0x80A19EE0` sibling step.
///
/// # Original
/// - Ghidra: `FUN_80abcb10` at `0x80ABCB10` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcb10_FUN_80abcb10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Side effects
/// Writes `+0xDC..+0xE4`, `+0x360` and the `+0x544` holder; may switch state.
///
/// # Safety
/// The `+0x544` holder, the class vtable and the state descriptor must be
/// valid.
///
/// # Confidence
/// medium - the two rate pairs, the guard and the state switch are literal;
/// the `0x8015F470` interpolation contract is inferred from its two-rate
/// argument pair.
pub unsafe fn da_en_line_birikyu_execute_state_appear(actor: usize) {
    let sup = DaEnBirikyu::at(actor);
    let holder = platform::read_u32(sup.model_addr() as usize) as usize;
    let holder_obj = AmpLineHolder::at(holder as usize);
    call1(
        holder_obj.unk_1c() as usize,
        sup.model_addr(),
    );

    let mut value = crate::platform::GuestLocal::new( [crate::game::layouts::DBaseActor::at(actor as usize).scale().x().to_bits()]);
    if crate::game::layouts::DActor::at(actor as usize).action_state() == 1 {
        if call3_f64_f64(
            S_LIB_CHASE,
            read_f32(crate::platform::rel(GROWTH_RATE)) as f64,
            read_f32(crate::platform::rel(STEP_LIMIT_A)) as f64,
            value.as_mut_ptr() as u32,
        ) != 0
        {
            crate::game::layouts::DActor::at(actor as usize).set_action_state(crate::game::layouts::DActor::at(actor as usize).action_state() + 1);
        }
    } else if call3_f64_f64(
        S_LIB_CHASE,
        read_f32(crate::platform::rel(RATE_ONE)) as f64,
        read_f32(crate::platform::rel(STEP_LIMIT_B)) as f64,
        value.as_mut_ptr() as u32,
    ) != 0
    {
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(value[0]));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(value[0]));
        crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(value[0]));
        call2(
            vmethod(actor, VPTR, 0xD4),
            actor as u32,
            crate::platform::rel(STATE_WAIT) as u32,
        );
        return;
    }

    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_x(f32::from_bits(value[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_y(f32::from_bits(value[0]));
    crate::game::layouts::DBaseActor::at(actor as usize).scale().set_z(f32::from_bits(value[0]));
    call1(crate::platform::rel(W101_FN_80A19EE0), actor as u32);
}


/// Allocates and constructs one `daEnLiftRotHalf_c` actor (size `0x828`).
///
/// Observed layout: class vtable `0x80B37918` at `+0x060`, a model block at
/// `+0x524`, a model holder at `+0x544`, an animation holder at `+0x584`
/// (`0x80B330E0`), a `0x803295D8`/`0x80329518` pair at `+0x5BC`, an
/// animation node at `+0x5F4` (`0x80329958`), a second animation holder at
/// `+0x724` seeded from `0x80B30010`, and the final vtable `0x80B57778`.
///
/// # Original
/// - Ghidra: `FUN_80abc4f0` at `0x80ABC4F0` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc4f0_FUN_80abc4f0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Allocates heap memory and runs the base constructor and holder
/// initialisers.
///
/// # Safety
/// The allocator and constructors must be callable.
///
/// # Confidence
/// high - every store and call is explicit; the class label comes from the
/// adjacent `daEnLiftRotHalf_c` state table.
pub unsafe fn alloc_lift_rot_half_actor() -> usize {
    let actor = call1(F_BASE_NW, 0x828) as usize;
    let line = DaEnLineBirikyu::at(actor as usize);
    let sup = DaEnBirikyu::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_INLINED_BASE as u32));
        call1(D_HEAP_ALLOCATOR_CT, sup.heap_allocator_addr());
        platform::write_u32(sup.res_file_addr() as usize, 0);
        call1(MDL_CT, sup.model_addr());
        call1(FANM_CT, sup.anm_chr_addr());
        platform::write_u32(sup.anm_chr_addr() as usize, crate::platform::rel(ANM_CHR_VTABLE as u32));
        platform::write_u32(sup.anm_clr_addr() as usize, 0x8032_95D8);
        sup.set_unk_5c0(0);
        sup.set_unk_5c4(0);
        call1(M_ALLOCATOR_CT, sup.anm_allocator().addr);
        platform::write_u32(sup.anm_clr_addr() as usize, 0x8032_9518);
        sup.set_unk_5e4(0);
        call1(EFFECT_CT, sup.effect_addr());
        platform::write_u32(sup.effect_addr() as usize, 0x8032_9958);
        sup.set_unk_708(0);
        sup.set_unk_70c(0);
        sup.set_unk_710(0);
        sup.set_unk_711(0);
        sup.set_unk_714(0);
        sup.set_unk_718(0);
        sup.set_bob_frame(0);
        sup.set_bob_offset(f32::from_bits(platform::read_u32(crate::platform::rel(DAT_80B30010))));
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_FINAL as u32));
        line.set_player_link(0);
        line.set_unk_730(0);
        call1(D_LINE_MNG_CT, line.model_transform_addr());
    }
    actor
}

/// Places the LiftRotHalf model at a world position derived from the actor
/// flags and the `0x80B30020` height table.
///
/// The table byte offset is
/// `((flags >> 22) & 0x1C) + ((flags >> 11) & 0x20)`, where `flags` is the word
/// at `+0x04`. The two-word position buffer holds x (`+0xAC`) and z (`+0xB0`).
///
/// # Original
/// - Ghidra: `FUN_80abc770` at `0x80ABC770` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc770_FUN_80abc770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Moves the model transform at `+0x734` and commits it.
///
/// # Safety
/// The transform object at `+0x734` must be initialised.
///
/// # Confidence
/// medium - the bit masks read as byte offsets; the table base is explicit but
/// its element type is inferred from the `float` cast.
pub unsafe fn line_birikyu_init_line_follow_from_params_80abc770(actor: usize) {
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    let line = DaEnLineBirikyu::at(actor);
    let flags = fbase.params();
    let offset = ((flags >> 22) & 0x1C) as usize + ((flags >> 11) & 0x20) as usize;

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    position[0] = body.pos().x().to_bits();
    position[1] = body.pos().y().to_bits();

    call5_f64(
        D_LINE_MNG_INIT,
        read_f32(crate::platform::rel(DAT_80B30020) + offset) as f64,
        line.model_transform_addr(),
        position.as_mut_ptr() as u32,
        0,
        1,
    );
    call1(FN_800C1580, line.model_transform_addr());
}

/// Reads the LiftRotHalf model position back into the actor fields.
///
/// Fetches x into `+0xAC` and z into `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80abc940` at `0x80ABC940` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc940_FUN_80abc940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes the actor's x/z fields.
///
/// # Safety
/// The transform object at `+0x734` must be initialised.
///
/// # Confidence
/// high - both calls and both stores are explicit.
pub unsafe fn line_birikyu_move_along_line_80abc940(actor: usize) {
    let body = DBaseActor::at(actor);
    let line = DaEnLineBirikyu::at(actor);
    call1(D_LINE_MNG_MOVE, line.model_transform_addr());

    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_LINE_MNG_GET_POS, position.as_mut_ptr() as u32, line.model_transform_addr());

    body.pos().set_y(f32::from_bits(position[1]));
    body.pos().set_x(f32::from_bits(position[0]));
}

/// Binds or unbinds the `+0x72C` player link of the `daEnLiftRotHalf_c` actor.
///
/// Resolves the requested word with `0x80162D00` and, when it differs from the
/// cached pointer, detaches the old link through `0x80161800` and attaches the
/// new one through `0x80161750`. Both list helpers take the embedded node at
/// `object + 100` and the address of the cached field; the exported `-100`
/// comparison is the compiler's null test on that node, reproduced literally.
///
/// # Original
/// - Ghidra: `FUN_80abc610` at `0x80ABC610` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc610_FUN_80abc610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
/// - `requested`: handle resolved by `0x80162D00`; zero is accepted.
///
/// # Side effects
/// Writes `+0x72C` and touches two engine lists.
///
/// # Safety
/// Both objects must be live; the hook lists must be writable.
///
/// # Confidence
/// medium - the calls and the cached offset are literal; the `+100` bias and
/// the `-100` null test are identified by their call shape.
pub unsafe fn line_birikyu_set_player_link_80abc610(actor: usize, requested: u32) {
    let line = DaEnLineBirikyu::at(actor);
    let player = call1(F_MANAGER_SEARCH_BASE_BY_ID, requested) as usize;
    let current = line.player_link() as usize;
    if player != current {
        if current != 0 {
            let node = current.wrapping_add(100);
            let owner = if current == usize::MAX - 99 {
                0
            } else {
                current as u32
            };
            call3(
                C_UNARY_TREE_MG_REMOVE,
                node as u32,
                (actor + DaEnLineBirikyu::OFFSET_PLAYER_LINK) as u32,
                owner,
            );
        }
        if player != 0 {
            let node = player.wrapping_add(100);
            let owner = if player == usize::MAX - 99 {
                0
            } else {
                player as u32
            };
            call3(
                C_UNARY_TREE_MG_ADD,
                node as u32,
                (actor + DaEnLineBirikyu::OFFSET_PLAYER_LINK) as u32,
                owner,
            );
        }
    }
}

/// Main per-frame step of the `daEnLiftRotHalf_c` actor.
///
/// Returns early after the base step `0x80162510` when no player link is
/// cached yet. Otherwise it advances the `+0x394` controller, refreshes the
/// model transform with [`line_birikyu_move_along_line_80abc940`] when the actor is not dormant and the
/// global pause bit is clear, runs the `0x80A19DF0` sibling step, and either
/// releases the `+0x5BC` holder or restarts it at rate `0.0` depending on
/// whether the current record reports the `0x80358004` name. Finally it
/// updates bit `+0x820` of the linked player's `+0x614` active mask from
/// `0x80064F50(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80abc7e0` at `0x80ABC7E0` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc7e0_FUN_80abc7e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Returns
/// The literal `1`.
///
/// # Side effects
/// Many: controller step, model transform, holder release/restart and the
/// linked player's active mask.
///
/// # Safety
/// The `+0x394` and `+0x5BC` holders and the linked player must be valid.
///
/// # Confidence
/// medium - every call and store is literal; the meaning of the `+0x390`
/// dormancy byte and of the virtual `+0x14` result is inferred.
pub unsafe fn da_en_line_birikyu_execute(actor: usize) -> u32 {
    let act = DActor::at(actor);
    let line = DaEnLineBirikyu::at(actor);
    let sup = DaEnBirikyu::at(actor);
    let linked = get_player_link_80abc9a0(actor) as usize;
    let linked_obj = AmpLineLinked::at(linked as usize);
    if linked == 0 {
        call1(F_BASE_DELETE_REQUEST, actor as u32);
        return 1;
    }

    let controller = platform::read_u32(actor + STATE_MGR) as usize;
    call1(
        AmpLineController::at(controller as usize).unk_10() as usize,
        (actor + STATE_MGR) as u32,
    );

    if !act.unk_390() && (platform::read_u8(DAT_80429CFA) & 8) == 0 {
        platform::in_frame(crate::platform::rel(0x80AB_C940u32), || line_birikyu_move_along_line_80abc940(actor));
    }
    call1(crate::platform::rel(W101_FN_80A19DF0), actor as u32);

    let mut restart = true;
    if !act.unk_390() {
        let controller = platform::read_u32(actor + STATE_MGR) as usize;
        let record = call1(
            AmpLineController::at(controller as usize).unk_28() as usize,
            (actor + STATE_MGR) as u32,
        ) as usize;
        let vtable = platform::read_u32(record) as usize;
        let hits = call2(
            platform::read_u32(vtable + 0x14) as usize,
            record as u32,
            STR_80358004 as u32,
        );
        if hits == 0 {
            let holder = platform::read_u32(sup.anm_clr_addr() as usize) as usize;
            let holder_obj = AmpLineHolder::at(holder as usize);
            call1(
                holder_obj.unk_14() as usize,
                sup.anm_clr_addr(),
            );
            restart = false;
        }
    }
    if restart {
        call3_f64(
            ANM_MAT_CLR_SET_FRAME,
            read_f32(crate::platform::rel(ZERO)) as f64,
            sup.anm_clr_addr(),
            0,
        );
    }

    let shift = line.player_bit() & 0x1F;
    let bit = 1u16 << shift;
    let mask = linked_obj.unk_614();
    linked_obj.set_unk_614(mask & !bit);
    if call2(D_ACTOR_ACTOR_SCR_OUT_CHECK, actor as u32, 1) != 0 {
        linked_obj.set_unk_614(linked_obj.unk_614() | bit);
    }
    1
}

/// Returns the cached player link at `+0x72C`.
///
/// # Original
/// - Ghidra: `FUN_80abc9a0` at `0x80ABC9A0` (8 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc9a0_FUN_80abc9a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: `daEnLiftRotHalf_c` actor.
///
/// # Returns
/// The word at `+0x72C`, zero when no link is bound.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be readable for four bytes at `+0x72C`.
///
/// # Confidence
/// high - the single load is literal.
pub unsafe fn get_player_link_80abc9a0(actor: usize) -> u32 {
    let line = DaEnLineBirikyu::at(actor);
    line.player_link()
}

/// Release forwarder of the `daEnLiftRotHalf_c` descriptor block.
///
/// Runs `0x8015F800` on the descriptor and, for a positive mode, the heap
/// release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80abce80` at `0x80ABCE80` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abce80_FUN_80abce80.c`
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
/// Writes the name record and may release the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard and both calls are literal.
pub unsafe fn release_descriptor_block_80abce80(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80abcfa0` at `0x80ABCFA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcfa0_FUN_80abcfa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn s_f_state_id_da_en_line_birikyu_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second, byte-identical copy of [`s_f_state_id_da_en_line_birikyu_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80abcfd0` at `0x80ABCFD0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abcfd0_FUN_80abcfd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: object whose embedded descriptor supplies the `r12` interface.
/// - `second`: the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`s_f_state_id_da_en_line_birikyu_execute_state`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn s_f_state_id_da_en_line_birikyu_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
