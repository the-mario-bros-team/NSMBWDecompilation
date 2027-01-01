//! `daEnChorobon_c`: 18 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, AgOwnerChainNode, ChorobonHolder, DBaseActor, DaEnChorobon, FBase};

/// Module data at `0x80B3_D994`.
const STR_RUN: u32 = 0x80B3_D994;
/// Module data at `0x80B2_C090`.
const DATA_80B2C090: usize = 0x80B2_C090;
/// Module data at `0x80B3_D998`.
const VTABLE_80B3D998: u32 = 0x80B3_D998;
/// Module data at `0x80B3_30E0`.
const DATA_80B330E0: u32 = 0x80B3_30E0;
/// Module data at `0x80B3_D988`.
const STR_80B3D988: usize = 0x80B3_D988;
/// Module data at `0x80B3_D974`.
const STR_80B3D974: usize = 0x80B3_D974;
/// Module data at `0x80B3_D994`.
const STR_80B3D994: usize = 0x80B3_D994;
/// Module data at `0x80B2_C0A8`.
const TABLE_80B2C0A8: usize = 0x80B2_C0A8;
/// Module data at `0x80B2_C0E8`.
const F32_80B2C0E8: usize = 0x80B2_C0E8;
/// Module data at `0x8035_8E50`.
const TOKEN_EXT_80358E50: u32 = 0x8035_8E50;
/// Module data at `0x8042_9D5C`.
const PTR_80429D5C: usize = 0x8042_9D5C;
/// Module data at `0x80B2_C094`.
const DATA_80B2C094: usize = 0x80B2_C094;
/// Module data at `0x80B2_C0A4`.
const DATA_80B2C0A4: usize = 0x80B2_C0A4;
/// Module data at `0x80B2_C0A0`.
const DATA_80B2C0A0: usize = 0x80B2_C0A0;
/// Module data at `0x80B2_C08C`.
const DATA_80B2C08C: usize = 0x80B2_C08C;
/// Module data at `0x80B2_C094`.
const DATA_80B2C094_C094: usize = 0x80B2_C094;
/// Module data at `0x80A0_B5A0`.
const DATA_80A0B5A0: u32 = 0x80A0_B5A0;


/// Steps the `chorobon` holder and then the model-follow helper.
///
/// # Original
/// - Ghidra: `FUN_80a35470` at `0x80A35470` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35470_FUN_80a35470.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `chorobon` actor.
///
/// # Side effects
/// Slot `+0x1C` of `+0x544`, then `0x80A35170`.
///
/// # Safety
/// The holder must exist; `0x80A35170` is a real REL function but was not
/// translated in this lane.
///
/// # Confidence
/// medium - the two calls are literal; the second callee is named only by
/// address.
pub unsafe fn da_en_chorobon_execute_state_move(this: usize) {
    let chorobon = DaEnChorobon::at(this);
    invoke_slot(chorobon.unk_544_addr() as usize, 0x1C);
    call1(crate::platform::rel(W99_FN_80A35170), this as u32);
}

/// Binds the `run` clip and starts it at a random frame offset.
///
/// # Original
/// - Ghidra: `FUN_80a35370` at `0x80A35370` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35370_FUN_80a35370.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x540`/`+0x544`/`+0x584` are the model, model record
///   and animation holder, `+0x5AC` is the total frame count.
///
/// # Side effects
/// Attaches `run`, sets the rate and blend to `1.0` and seeks to
/// `(s32)(+0x5AC) / 10 * rand(10)` (the quotient, not the raw frame, is the
/// multiplier).
///
/// # Safety
/// The three holders must be live.
///
/// # Confidence
/// high - the clip bind, both `1.0` arguments and the signed divide-by-ten
/// magic sequence are literal; the `0x800B2ED0(10)` value is used as a `0..9`
/// count because only its range is provable.
pub unsafe fn da_en_chorobon_initialize_state_move(this: usize) {
    let chorobon = DaEnChorobon::at(this);
    let mut clip = crate::platform::GuestLocal::at_frame(8, [0u32; 1]);
    clip[0] = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnChorobon::OFFSET_UNK_540) as u32, crate::platform::rel(STR_RUN));

    call4(
        ANM_CHR_SET_ANM,
        (this + DaEnChorobon::OFFSET_UNK_584) as u32,
        chorobon.unk_544_addr(),
        clip.as_mut_ptr() as u32,
        0,
    );
    call2_f64(
        BANM_SET_RATE,
        read_f32(crate::platform::rel(DATA_80B2C090)) as f64,
        (this + DaEnChorobon::OFFSET_UNK_584) as u32,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(DATA_80B2C090)) as f64,
        chorobon.unk_544_addr(),
        (this + DaEnChorobon::OFFSET_UNK_584) as u32,
    );

    let jitter = call1(D_GAME_COM_GET_RANDOM, 10);
    // observed: `fctiwz` of `+0x5AC`, then the signed divide-by-ten magic
    // (`mulhw 0x66666667` / `srawi 2` / sign fix) which truncates toward zero.
    let frames = crate::rel_fill::fctiwz(chorobon.unk_5ac()) as i32;
    let quotient = frames / 10;
    let offset = (quotient as f32) * (jitter as i32 as f32);
    call2_f64(FANM_SET_FRAME, offset as f64, (this + DaEnChorobon::OFFSET_UNK_584) as u32);
}


// ---------------------------------------------------------------------------
// Wave 70: `0x80A30000` bucket continuation.
//
// Two further copies of the five-entry state-descriptor skeleton
// (`0x80A35B10..0x80A35EA0` and `0x80A38C90..0x80A39020`, two constant
// producers each), the `0x630`-byte enemy constructor at `0x80A39050` with six
// of its helpers, the vector-normalisation pair at `0x80A3A000`/`0x80A3A0A0`
// (repeated verbatim at `0x80A3CDD0`/`0x80A3CE70`) and four small state
// helpers at `0x80A3CA30`, `0x80A3DB90`, `0x80A3DE90` and `0x80A3FB30`.
// ---------------------------------------------------------------------------

/// First normaliser of the `0x80A35B10` state-descriptor skeleton.
///
/// Same body as [`s_f_state_id_da_en_mecha_koopa_destruct`]: when `descriptor` is non-null its name/vtable
/// fields are reset through `0x8015F800`, and a positive `mode` additionally
/// runs `0x802B9280` on it.
///
/// # Original
/// - Ghidra: `FUN_80a35b10` at `0x80A35B10` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35b10_FUN_80a35b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn chorobon_release_state_descriptor_80a35b10(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`chorobon_release_state_descriptor_80a35b10`].
///
/// # Original
/// - Ghidra: `FUN_80a35b70` at `0x80A35B70` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35b70_FUN_80a35b70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `descriptor`: state/name object; zero is accepted and returned unchanged.
/// - `mode`: only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Same as [`chorobon_release_state_descriptor_80a35b10`].
///
/// # Safety
/// `descriptor` must point at a writable state object when it is non-null.
///
/// # Confidence
/// high - the instruction sequence is identical to [`chorobon_release_state_descriptor_80a35b10`].
pub unsafe fn s_f_state_virtual_id_da_en_chorobon_destruct(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(S_STATE_ID_DT, descriptor as u32, 0);
        if mode > 0 {
            call1(DL, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed state-descriptor pointer `0x80358004`.
///
/// This is a skeleton-private base state: no other translated function in the
/// module returns `0x80358004`.
///
/// # Original
/// - Ghidra: `FUN_80a35bd0` at `0x80A35BD0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35bd0_FUN_80a35bd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80358004`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80358004_80a35bd0() -> u32 {
    0x8035_8004
}

/// Returns the fixed state-descriptor pointer `0x80357BF4`.
///
/// The same word is returned by [`return_data_80357bf4_80ac44d0`], [`return_data_80357bf4_80ac0370`] and
/// [`return_data_80357bf4_80a38d60`], so it is a shared base state rather than a class-private
/// one.
///
/// # Original
/// - Ghidra: `FUN_80a35be0` at `0x80A35BE0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35be0_FUN_80a35be0.c`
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
pub unsafe fn return_data_80357bf4_80a35be0() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while each child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`mechakoopa_find_node_before_matching_link_80ac45d0`].
///
/// # Original
/// - Ghidra: `FUN_80a35cd0` at `0x80A35CD0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35cd0_FUN_80a35cd0.c`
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
/// medium - the loop and both dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn s_f_state_virtual_id_da_en_chorobon_super_id(node: usize) -> usize {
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

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a35db0` at `0x80A35DB0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35db0_FUN_80a35db0.c`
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
/// Both strings must be NUL-terminated; the export does not check the
/// `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn s_f_state_id_da_en_chorobon_is_same_name(name_object: usize, other: usize) -> bool {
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

/// Deleting-destructor forwarder; the first of this skeleton's two 48-byte
/// thunks.
///
/// # Original
/// - Ghidra: `FUN_80a35e70` at `0x80A35E70` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35e70_FUN_80a35e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_chorobon_execute_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`s_f_state_id_da_en_chorobon_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80a35ea0` at `0x80A35EA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35ea0_FUN_80a35ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// medium - the visible call is exact and `interface_call` models the hidden `r12` descriptor.
pub unsafe fn s_f_state_id_da_en_chorobon_finalize_state(param_1: u32, param_2: u32) {
    // observed: func_0x802dcbfc(param_2,param_2,param_1);
    // observed: interface_call models the r12 this-adjust operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and constructs one `chorobon` actor (`0x6C0` bytes).
///
/// Class vtable `0x80B3D998` at `+0x60`, the `0x80069020` model block at
/// `+0x524`, a null `+0x540`, an `0x80169CD0` holder at `+0x544`, the
/// `0x80168D10` holder at `+0x584` re-stamped with `0x80B330E0`, and the
/// `0x800C0D70` model-transform object at `+0x5BC`.
///
/// # Original
/// - Ghidra: `FUN_80a34a40` at `0x80A34A40` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34a40_FUN_80a34a40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x6C0` bytes and initialises three holders.
///
/// # Safety
/// The allocator and the three initialisers must be callable.
///
/// # Confidence
/// high - the size, the vtable and every field are literal.
pub unsafe fn da_en_chorobon_c_class_init() -> usize {
    let actor = call1(F_BASE_NW, 0x6C0) as usize;
    let chorobon = DaEnChorobon::at(actor as usize);
    if actor != 0 {
        call1(D_EN_CT, actor as u32);
        platform::write_u32(actor + VPTR, crate::platform::rel(VTABLE_80B3D998));
        call1(D_HEAP_ALLOCATOR_CT, chorobon.unk_524_addr());
        chorobon.set_unk_540(0);
        call1(MDL_CT, chorobon.unk_544_addr());
        call1(FANM_CT, (actor + DaEnChorobon::OFFSET_UNK_584) as u32);
        chorobon.set_unk_584(crate::platform::rel(DATA_80B330E0));
        call1(D_LINE_MNG_CT, chorobon.unk_5bc_addr());
    }
    actor
}

/// Binds `g3d/chorobon.brres`, the `chorobon` node and its `run` clip.
///
/// # Original
/// - Ghidra: `FUN_80a34c40` at `0x80A34C40` (228 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34c40_FUN_80a34c40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `chorobon` actor.
///
/// # Side effects
/// Loads the bundle, fills `+0x540`, `+0x544` and `+0x584`.
///
/// # Safety
/// The model block `+0x524` must be constructible and the bundle must exist.
///
/// # Confidence
/// high - the three strings, the two lookups and every offset are literal.
pub unsafe fn chorobon_bind_model_and_run_clip_80a34c40(this: usize) {
    let chorobon = DaEnChorobon::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        chorobon.unk_524_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        (platform::read_u32(DAT_8042A038) as usize + 4) as u32,
        crate::platform::rel(STR_80B3D988) as u32,
        crate::platform::rel(STR_80B3D974) as u32,
    );
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_540(model);

    let mut node = crate::platform::GuestLocal::new( call2(RES_FILE_GET_RES_MDL, (this + DaEnChorobon::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B3D988) as u32));
    call6(
        MDL_CREATE,
        chorobon.unk_544_addr(),
        ((node.as_mut_ptr() as *mut u32)) as usize as u32,
        chorobon.unk_524_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, chorobon.unk_544_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, (this + DaEnChorobon::OFFSET_UNK_540) as u32, crate::platform::rel(STR_80B3D994) as u32);
    let mut node_arg = crate::platform::GuestLocal::new( *node);
    let mut clip_arg = crate::platform::GuestLocal::new( clip);
    call5(
        ANM_CHR_CREATE,
        (this + DaEnChorobon::OFFSET_UNK_584) as u32,
        ((node_arg.as_mut_ptr() as *mut u32)) as usize as u32,
        ((clip_arg.as_mut_ptr() as *mut u32)) as usize as u32,
        chorobon.unk_524_addr(),
        0,
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, chorobon.unk_524_addr());
}

/// Rebinds the `chorobon` animation when the `+0x538` view word changes.
///
/// # Original
/// - Ghidra: `FUN_80a34f00` at `0x80A34F00` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34f00_FUN_80a34f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `chorobon` actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// When `+0x538` differs from the word returned by `0x8016A5D0`, slot `+0x10`
/// of `+0x584` and of `+0x544` runs.
///
/// # Safety
/// Both holders and the class vtable must be valid.
///
/// # Confidence
/// medium - the comparison and the two slots are literal; `0x8016A5D0` is
/// identified only as a global accessor.
pub unsafe fn da_en_chorobon_do_delete(this: usize) -> u32 {
    let chorobon = DaEnChorobon::at(this);
    let current = call0_ret_u32(M_ALLOCATOR_DUMMY_HEAP_GET_INSTANCE);
    if crate::game::layouts::DaEnChorobon::at(this as usize).unk_538() != current {
        invoke_slot(this + DaEnChorobon::OFFSET_UNK_584, 0x10);
        invoke_slot(chorobon.unk_544_addr() as usize, 0x10);
    }
    1
}

/// Places the `chorobon` actor from its spawn word and clears its run words.
///
/// The speed is entry `((word >> 2) & 0x1C) + (word & 1) * 0x20` of the
/// `0x80B2C0A8` table (four directions, two sides). `0x800C10F0` places the
/// `+0x5BC` model at the `+0xAC`/`+0xB0` position and `0x800C1580` commits the
/// transform. The `+0x6A8` flag and the `+0x6AC`/`+0x6B0`/`+0x6B8` words are
/// then reset (`-1` for both ids).
///
/// # Original
/// - Ghidra: `FUN_80a350e0` at `0x80A350E0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a350e0_FUN_80a350e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `chorobon` actor.
///
/// # Side effects
/// Writes the placement transform and four state words.
///
/// # Safety
/// The `+0x5BC` transform object must be initialised.
///
/// # Confidence
/// medium - the table stride and every store are literal; the first argument
/// of `0x800C10F0` is read as the table entry printed at the call site.
pub unsafe fn chorobon_init_line_motion_80a350e0(this: usize) {
    let chorobon = DaEnChorobon::at(this);
    let fbase = FBase::at(this);
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits(),
    ]);
    let word = fbase.params();
    let entry = ((word >> 2) & 0x1C) as usize + (word as usize & 1) * 0x20;
    let speed = read_f32(crate::platform::rel(TABLE_80B2C0A8) + entry) as f64;
    call5_f64(
        D_LINE_MNG_INIT,
        speed,
        chorobon.unk_5bc_addr(),
        position.as_mut_ptr() as usize as u32,
        0,
        1,
    );
    call1(FN_800C1580, chorobon.unk_5bc_addr());

    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6a8(0);
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b0(0xFFFF_FFFF);
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6ac(0xFFFF_FFFF);
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b8(0);
}

/// Runs the class `+0x3FC` slot on the actor behind a contact record.
///
/// The record's `+4` word is the actor. The slot is called with `3.0` and the
/// actor's `+0xE8` value, the actor, `1` and two zeros; the body reports `1`.
/// `// inferred:` the leading two words are the contact fields of the caller.
///
/// # Original
/// - Ghidra: `FUN_80a35680` at `0x80A35680` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35680_FUN_80a35680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `raw_0`: first contact word (unused by the body).
/// - `raw_1`: second contact word (unused by the body).
/// - `param_3`: contact record whose `+4` word is the actor.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// One virtual call with two doubles and three integer arguments.
///
/// # Safety
/// The record at `param_3 + 4` must point at a live actor whose class vtable
/// is readable.
///
/// # Confidence
/// high - the dereference chain, both constants and the argument list are
/// literal; only the two unused leading words are untyped.
pub unsafe fn da_en_chorobon_hit_callback_yoshi_hip_attk(raw_0: u32, raw_1: u32, param_3: usize) -> u32 {
    let callback_record = AgContactRecord::at(param_3);
    let _ = (raw_0, raw_1);
    let actor = callback_record.owner() as usize;
    let body = DBaseActor::at(actor as usize);
    call6_f64x2(
        vmethod(actor, VPTR, 0x3FC),
        read_f32(crate::platform::rel(F32_80B2C0E8)) as f64,
        body.speed().x() as f64,
        actor as u32,
        1,
        0,
        0,
    );
    1
}

/// Ice-slide state aid with an angle ramp.
///
/// # Original
/// - Ghidra: `FUN_80a35170` at `0x80A35170` (464 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80a35170_FUN_80a35170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the sliding actor; `+0x5BC` is the rail object, `+0x488` the
///   guard word, `+0x6AC`/`+0x6B0` the current/previous query results,
///   `+0x6B8` the trigger count, `+0x6A8` the "ramping" byte, `+0x6B4` the
///   ramp direction and `+0x104` the ramped angle.
///
/// # Side effects
/// Copies the rail sample into `+0xAC`/`+0xB0`, and when the guard is clear it
/// advances the trigger count and runs the `0x21D`/`0x21E` sound plus the
/// `0x800` step on `+0x104`.
///
/// # Safety
/// The `+0x5BC` rail, the `+0x628` query object and the sound manager must be
/// live.
///
/// # Confidence
/// high - every branch and store is literal. The saved query result lives at
/// `+0x6B0` (word `stw r0,0x6b0(r31)` at `0x80A351C8`), not `+0x6B4`: the
/// specification's `+0x6B4` for that slot is a typo, and `+0x6B4` is the ramp
/// direction written later at `0x80A352B0`.
pub unsafe fn chorobon_step_line_motion_and_angle_ramp_80a35170(this: usize) {
    let body = DBaseActor::at(this);
    let chorobon = DaEnChorobon::at(this);
    let fbase = FBase::at(this);
    call1(D_LINE_MNG_MOVE, chorobon.unk_5bc_addr());
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(D_LINE_MNG_GET_POS, sample.as_mut_ptr() as u32, chorobon.unk_5bc_addr());
    // 0x80A3519C: two dead stack copies of the sample (no observable effect).
    let px = f32::from_bits(sample[0]);
    let py = f32::from_bits(sample[1]);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(px);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(py);

    if (chorobon.unk_488() as i32) > 0 {
        return;
    }

    // 0x80A351C0: remember the previous query result, then refresh it.
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b0(crate::game::layouts::DaEnChorobon::at(this as usize).unk_6ac());
    let holder = crate::game::layouts::DaEnChorobon::at(this as usize).unk_628() as usize;
    let holder_obj = ChorobonHolder::at(holder as usize);
    let owner = call1(holder_obj.unk_28() as usize, (this + DaEnChorobon::OFFSET_UNK_628) as u32) as usize;
    let now = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x10) as usize,
        owner as u32,
        TOKEN_EXT_80358E50,
    );
    let previous = crate::game::layouts::DaEnChorobon::at(this as usize).unk_6b0();
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6ac(now);
    if previous == 0 && now == 1 {
        crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b8(crate::game::layouts::DaEnChorobon::at(this as usize).unk_6b8() + 1);
    }

    // 0x80A35218: the first trigger of a slide picks the ramp direction.
    if (crate::game::layouts::DaEnChorobon::at(this as usize).unk_6b8() as i32) > 0 && crate::game::layouts::DaEnChorobon::at(this as usize).unk_6a8() == 0 {
        crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6a8(1);
        let sound = platform::read_u32(PTR_80429D5C);
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        if (fbase.params() >> 8) & 1 == 0 {
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                record.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x21D, record.as_ptr() as u32, 0);
        } else {
            call2(
                D_AUDIO_CVT_SND_OBJCT_POS,
                record.as_mut_ptr() as u32,
                body.pos().addr,
            );
            call4(SND_OBJCT_CMN_EMY_START_SOUND, sound, 0x21E, record.as_ptr() as u32, 0);
        }

        let speed = crate::game::layouts::DaEnChorobon::at(this as usize).unk_5f4();
        if speed > read_f32(crate::platform::rel(DATA_80B2C094)) {
            crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b4(0);
        } else if speed < read_f32(crate::platform::rel(DATA_80B2C094)) {
            crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b4(1);
        } else {
            crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b4(call1(D_GAME_COM_GET_RANDOM, 2));
        }
    }

    if crate::game::layouts::DaEnChorobon::at(this as usize).unk_6a8() == 0 {
        return;
    }

    // 0x80A352E8: ramp `+0x104` by 0x800 until it wraps to zero.
    let step: u16 = 0x800;
    let angle = crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16;
    if crate::game::layouts::DaEnChorobon::at(this as usize).unk_6b4() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_sub(step)) as i16);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((angle.wrapping_add(step)) as i16);
    }
    if (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) != 0 {
        return;
    }
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6a8(0);
    crate::game::layouts::DaEnChorobon::at(this as usize).set_unk_6b8(crate::game::layouts::DaEnChorobon::at(this as usize).unk_6b8() - 1);
}

/// Emits the 60-byte bubble billboard record with the small or large scale arm.
///
/// # Original
/// - Ghidra: `FUN_80a34f80` at `0x80A34F80` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a34f80_FUN_80a34f80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the emitter; `+0xAC..+0xB4` is the position, bit 8 of the word at
///   `+4` selects the arm and `+0x484` is the owning effect slot.
///
/// # Returns
/// The word returned by `0x800B8700` for the committed record.
///
/// # Side effects
/// Writes the 15-word record (type `0x1003`, position, the scale triplet and
/// eight zero words), commits it and registers the in-REL callback block.
///
/// # Safety
/// The effect slot at `+0x484` must be live.
///
/// # Confidence
/// high - both arms, every constant and both calls are literal; the small arm
/// is `(0.5, -14.0)` and the large arm `(0.9, -25.2)`.
pub unsafe fn da_en_chorobon_create_ice_actor(this: usize) -> u32 {
    let chorobon = DaEnChorobon::at(this);
    let fbase = FBase::at(this);
    let mut record = crate::platform::GuestLocal::new( [0u32; 15]);
    record[0] = 0x1003;
    record[1] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    record[3] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();

    let base_scale = read_f32(crate::platform::rel(DATA_80B2C0A4));
    let base_drop = read_f32(crate::platform::rel(DATA_80B2C0A0));
    let (scale, drop) = if (fbase.params() >> 8) & 1 == 0 {
        (base_scale, base_drop)
    } else {
        let grow = read_f32(crate::platform::rel(DATA_80B2C08C));
        (base_scale * grow, base_drop * grow)
    };
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - drop;
    record[2] = y.to_bits();
    record[4] = scale.to_bits();
    record[5] = scale.to_bits();
    record[6] = scale.to_bits();
    let fill = platform::read_u32(crate::platform::rel(DATA_80B2C094_C094));
    for slot in record.iter_mut().skip(7) {
        *slot = fill;
    }

    let result = call3(
        D_ICE_MNG_CREATE_ICE,
        chorobon.unk_484_addr(),
        record.as_ptr() as u32,
        1,
    );
    call4(
        DESTROY_ARR,
        record.as_ptr() as u32,
        crate::platform::rel(DATA_80A0B5A0),
        0x3C,
        1,
    );
    result
}

// --- 128d.7 `0x80A35570` contact relay ---------------------------------------

/// Forwarded contact callback: asks the owner's `+0x3F4` slot with argument `0`.
///
/// The record at `record + 4` holds the owner actor; the body loads the class
/// vtable at `+0x60` and tail-calls slot `+0x3F4(owner, a, 0)`. The second
/// argument is unused, exactly as in the export.
///
/// # Original
/// - Ghidra: `FUN_80a35570` at `0x80A35570` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a35570_FUN_80a35570.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `a`: the value passed in the first callback argument (the player actor).
/// - `_b`: unused.
/// - `record`: effect record; `+4` is the owner pointer.
///
/// # Side effects
/// One virtual call on the owner.
///
/// # Safety
/// `record + 4` must hold a live owner with a callable vtable.
///
/// # Confidence
/// high - the single vtable call and both of its arguments are literal.
pub unsafe fn da_en_chorobon_normal_vs_pl_hit_check(a: u32, _b: u32, record: usize) {
    let contact_record = AgContactRecord::at(record);
    let owner = contact_record.owner() as usize;
    call3(
        vmethod(owner, VPTR, 0x3F4),
        owner as u32,
        a,
        0,
    );
}
