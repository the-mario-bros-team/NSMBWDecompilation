//! `daEnMortonBigPile_c`: 25 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80a19650Current};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DaEnMortonBigPile};
use crate::game::enemies::*;


/// Removes both collision areas and clears the `+0x10C` scalar.
///
/// # Original
/// - Ghidra: `FUN_80a18e30` at `0x80A18E30` (68 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18e30_FUN_80a18e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x148` and `+0x5F0` are the two registered collision
///   areas, `+0x10C` the scalar that is reset.
///
/// # Side effects
/// Unregisters both areas and writes `0x80B2B498` (`u32 0`) to `+0x10C`.
///
/// # Safety
/// Both collision areas must currently be registered.
///
/// # Confidence
/// high - both calls and the single word store are literal.
pub unsafe fn da_en_morton_big_pile_initialize_state_fade_out(this: usize) {
    call1(W132_FN_8008C380, (this + DActor::OFFSET_CC) as u32);
    call1(W132_FN_8008C380, (this + DaEnMortonBigPile::OFFSET_UNK_5F0) as u32);
    DBaseActor::at(this as usize).set_forward_speed(f32::from_bits(platform::read_u32(crate::platform::rel(W133_DAT_80B2B498))));
}


/// First state normaliser of the `0x730`-byte skeleton.
///
/// Runs the engine name callback `0x8015F800` on the descriptor and, for a
/// positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80a194b0` at `0x80A194B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a194b0_FUN_80a194b0.c`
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
pub unsafe fn destroy_state_object_80a194b0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`destroy_state_object_80a194b0`].
///
/// # Original
/// - Ghidra: `FUN_80a19510` at `0x80A19510` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19510_FUN_80a19510.c`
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
/// Same two calls as [`destroy_state_object_80a194b0`].
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`destroy_state_object_80a194b0`].
pub unsafe fn destroy_state_object_80a19510(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The five unrolled checks plus the self-recursion in the export are the
/// compiler's form of the loop below, exactly as in [`s_f_state_virtual_id_da_en_big_togetekkyu_super_id`].
///
/// # Original
/// - Ghidra: `FUN_80a19650` at `0x80A19650` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19650_FUN_80a19650.c`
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
pub unsafe fn find_chain_node_80a19650(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = Rec80a19650Current::at(current).unk_30() as usize;
        let probe = object_method(child, 0xC);
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = Rec80a19650Current::at(current).unk_30() as usize;
    }
}

/// Tests whether this object's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// # Original
/// - Ghidra: `FUN_80a19730` at `0x80A19730` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19730_FUN_80a19730.c`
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
/// `strrchr`/`strcmp` pair, exactly as recorded for [`s_f_state_id_da_en_big_togetekkyu_is_same_name`].
pub unsafe fn compare_object_name_80a19730(name_object: usize, other: u32) -> bool {
    let mut tail = other;
    let colon = call2(FN_802E1C40, other, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let get_name = object_method(name_object, 0x20);
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

// --- 133b.4 `0x80A197F0` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a197f0` at `0x80A197F0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a197f0_FUN_80a197f0.c`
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
pub unsafe fn call_interface_slot_18_80a197f0(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 133b.5 `0x80A19820` deleting-destructor forwarder -----------------------

/// Forwards to the deleting destructor `0x802DCBFC(mem, mem, size)`.
///
/// # Original
/// - Ghidra: `FUN_80a19820` at `0x80A19820` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a19820_FUN_80a19820.c`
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
pub unsafe fn call_interface_slot_24_80a19820(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}


/// First constant producer of the skeleton: returns `0x80377A04`.
///
/// The same word is returned by the five producers that follow it, so this
/// skeleton has one shared record and six identical producers.
///
/// # Original
/// - Ghidra: `FUN_80a18170` at `0x80A18170` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18170_FUN_80a18170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn return_data_80377a04_80a18170() -> u32 {
    0x8037_7A04
}

/// Second copy of the skeleton's constant producer.
///
/// # Original
/// - Ghidra: `FUN_80a18180` at `0x80A18180` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18180_FUN_80a18180.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call.
///
/// # Confidence
/// high - identical to [`return_data_80377a04_80a18170`].
pub unsafe fn return_data_80377a04_80a18180() -> u32 {
    0x8037_7A04
}

/// Third copy of the skeleton's constant producer.
///
/// # Original
/// - Ghidra: `FUN_80a18190` at `0x80A18190` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18190_FUN_80a18190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call.
///
/// # Confidence
/// high - identical to [`return_data_80377a04_80a18170`].
pub unsafe fn return_data_80377a04_80a18190() -> u32 {
    0x8037_7A04
}

/// Fourth copy of the skeleton's constant producer.
///
/// # Original
/// - Ghidra: `FUN_80a181a0` at `0x80A181A0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a181a0_FUN_80a181a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call.
///
/// # Confidence
/// high - identical to [`return_data_80377a04_80a18170`].
pub unsafe fn return_data_80377a04_80a181a0() -> u32 {
    0x8037_7A04
}

/// Fifth copy of the skeleton's constant producer.
///
/// # Original
/// - Ghidra: `FUN_80a181b0` at `0x80A181B0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a181b0_FUN_80a181b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call.
///
/// # Confidence
/// high - identical to [`return_data_80377a04_80a18170`].
pub unsafe fn return_data_80377a04_80a181b0() -> u32 {
    0x8037_7A04
}

/// Sixth copy of the skeleton's constant producer.
///
/// # Original
/// - Ghidra: `FUN_80a181c0` at `0x80A181C0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a181c0_FUN_80a181c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call.
///
/// # Confidence
/// high - identical to [`return_data_80377a04_80a18170`].
pub unsafe fn return_data_80377a04_80a181c0() -> u32 {
    0x8037_7A04
}

/// Binds the `g3d/daikonbou.brres` model, its animation holder and its two
/// clip holders on the actor.
///
/// The parameter object at `+0x524` is constructed by `0x800690C0`, the model
/// manager is opened by `0x800DF180` and the model/clip lookups are
/// `0x80239E30`/`0x8023A200`/`0x8023A270`. The spawn flag word at `+0x04`
/// (bit 25) selects one of the two blend rates (`0x80B2B494`/`0x80B2B498`)
/// for the `+0x5B8` holder.
///
/// # Original
/// - Ghidra: `FUN_80a18280` at `0x80A18280` (456 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18280_FUN_80a18280.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose model and animation holders are bound.
///
/// # Side effects
/// Writes `+0x540`, `+0x5B4`, `+0x584`, builds the `+0x544`, `+0x5B8` and
/// `+0x588` holders and commits the parameter object at `+0x524`.
///
/// # Safety
/// `this` must be a freshly constructed actor and the resource manager behind
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// medium - every call, holder and offset is literal; the model string is
/// named by the export, but the exact meaning of the `+0x04` flag bit and of
/// the two blend rates is inferred.
pub unsafe fn load_daikonbou_model_80a18280(this: usize) {
    call5(
        FN_800690C0,
        (this + DaEnMortonBigPile::OFFSET_UNK_524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(EN85_DAT_80377C48),
        0,
        0x20,
    );

    let parameter = call3(
        FN_800DF180,
        platform::read_u32(EN85_DAT_8042A038) + 4,
        crate::platform::rel(EN85_STR_80B373C8) as u32,
        crate::platform::rel(EN85_STR_80B373B4) as u32,
    );
    DaEnMortonBigPile::at(this).set_unk_540(parameter);

    let node = call2(
        FN_80239E30,
        (this + DaEnMortonBigPile::OFFSET_UNK_540) as u32,
        crate::platform::rel(EN85_STR_80B373C8) as u32,
    );
    let mut node_arg = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80169D90,
        (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32,
        node_arg.as_mut_ptr() as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_524) as u32,
        0x224,
        1,
        0,
    );
    call1(FN_80064BF0, (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32);

    let model = call2(
        FN_8023A200,
        (this + DaEnMortonBigPile::OFFSET_UNK_540) as u32,
        crate::platform::rel(EN85_STR_80B373C8) as u32,
    );
    DaEnMortonBigPile::at(this).set_unk_5b4(model);

    let mut model_arg = crate::platform::GuestLocal::new( [model]);
    let mut node_arg = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80166830,
        (this + DaEnMortonBigPile::OFFSET_UNK_5B8) as u32,
        node_arg.as_mut_ptr() as u32,
        model_arg.as_mut_ptr() as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_524) as u32,
        0,
        1,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN85_FLOAT_80B2B494)) as f64,
        (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_5B8) as u32,
    );

    let mut texture = crate::platform::GuestLocal::new( [DaEnMortonBigPile::at(this).unk_5b4()]);
    call5(
        FN_80166BD0,
        (this + DaEnMortonBigPile::OFFSET_UNK_5B8) as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32,
        texture.as_mut_ptr() as u32,
        0,
        1,
    );

    // observed 0x80A18380: `rlwinm r0,r0,7,31,31` keeps spawn flag bit 25, which
    // selects the alternate blend rate.
    let alternate = (platform::read_u32(this + 4) >> 25) & 1 == 1;
    let rate = if alternate {
        crate::platform::rel(EN85_FLOAT_80B2B494)
    } else {
        crate::platform::rel(EN85_FLOAT_80B2B498)
    };
    call3_f64(
        FN_80166EF0,
        read_f32(rate) as f64,
        (this + DaEnMortonBigPile::OFFSET_UNK_5B8) as u32,
        0,
    );

    let second_model = call2(
        FN_8023A270,
        (this + DaEnMortonBigPile::OFFSET_UNK_540) as u32,
        crate::platform::rel(EN85_STR_80B373C8) as u32,
    );
    DaEnMortonBigPile::at(this).set_unk_584(second_model);

    let mut second_model_arg = crate::platform::GuestLocal::new( [second_model]);
    let mut node_arg = crate::platform::GuestLocal::new( [node]);
    call6(
        FN_80167420,
        (this + DaEnMortonBigPile::OFFSET_UNK_588) as u32,
        node_arg.as_mut_ptr() as u32,
        second_model_arg.as_mut_ptr() as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_524) as u32,
        0,
        1,
    );
    call3(FN_80167B60, (this + DaEnMortonBigPile::OFFSET_UNK_588) as u32, 0, 0);
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(EN85_FLOAT_80B2B494)) as f64,
        (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32,
        (this + DaEnMortonBigPile::OFFSET_UNK_588) as u32,
    );
    call3_f64(
        FN_80167B20,
        read_f32(crate::platform::rel(EN85_FLOAT_80B2B498)) as f64,
        (this + DaEnMortonBigPile::OFFSET_UNK_588) as u32,
        0,
    );
    call1(FN_800690E0, (this + DaEnMortonBigPile::OFFSET_UNK_524) as u32);
}

/// Calls the `+0x14` virtual method of the `+0x544` holder and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a184a0` at `0x80A184A0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a184a0_FUN_80a184a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose animation holder is ticked.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// One virtual call on `+0x544`.
///
/// # Safety
/// `+0x544` must hold an object with a readable vtable.
///
/// # Confidence
/// medium - the slot and the constant return are literal; the callee's role
/// is inferred from the other `+0x14` call sites in this module.
pub unsafe fn call_holder_method_80a184a0(this: usize) -> u32 {
    let holder = this + DaEnMortonBigPile::OFFSET_UNK_544;
    call1(object_method(holder, 0x14), holder as u32);
    1
}

/// Rebuilds the model matrix from the actor position (raised by `0x80B2B49C`)
/// and the three angle halfwords, then pushes it into the animation holder.
///
/// The three setters `0x8016EEF0`/`0x8016EDD0`/`0x8016ECB0` write the roll,
/// pitch and yaw slots of `+0x7C`; `0x8016A170`/`0x8016A150`/`0x8016A1A0`
/// commit it to `+0x544` and its `+0xDC` companion.
///
/// # Original
/// - Ghidra: `FUN_80a18560` at `0x80A18560` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18560_FUN_80a18560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose matrix is refreshed.
///
/// # Side effects
/// Writes the `+0x7C` matrix and the `+0x544` holder.
///
/// # Safety
/// `+0x544` must be a live animation holder; `0x80064AF0` writes through both
/// scratch pointers.
///
/// # Confidence
/// medium - every call, offset and the height bias are literal; the exact
/// matrix convention is inferred from the three-angle call sequence, exactly
/// as recorded for [`da_en_big_met_draw`].
pub unsafe fn rebuild_model_matrix_80a18560(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y() + read_f32(crate::platform::rel(EN85_FLOAT_80B2B49C)),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (DBaseActor::at(this).angle().x() as u16),
        (DBaseActor::at(this).angle().y() as u16),
        (DBaseActor::at(this).angle().z() as u16),
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut roll = crate::platform::GuestLocal::new( [angles[2]]);
    call2(FN_8016EEF0, (this + DBaseActor::OFFSET_MATRIX) as u32, roll.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [angles[1]]);
    call2(FN_8016EDD0, (this + DBaseActor::OFFSET_MATRIX) as u32, pitch.as_mut_ptr() as u32);
    let mut yaw = crate::platform::GuestLocal::new( [angles[0]]);
    call2(FN_8016ECB0, (this + DBaseActor::OFFSET_MATRIX) as u32, yaw.as_mut_ptr() as u32);

    call2(FN_8016A170, (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32, (this + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32, (this + DBaseActor::OFFSET_SCALE) as u32);
    call2(FN_8016A1A0, (this + DaEnMortonBigPile::OFFSET_UNK_544) as u32, 0);
}

/// Advances the pitch angle from the actor's height above the ground line.
///
/// The difference `(+0xB0 - +0xBC)` is scaled by `0x80B2B4A0`, sign-extended to
/// `i16` only for the clamp test, clamped to `0xA00` and added to `+0x102`.
///
/// # Original
/// - Ghidra: `FUN_80a18650` at `0x80A18650` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18650_FUN_80a18650.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose pitch is integrated.
///
/// # Side effects
/// Adds one clamped step to the halfword at `+0x102`.
///
/// # Safety
/// None beyond a mapped actor.
///
/// # Confidence
/// medium - the arithmetic, the factor and the clamp are literal; the factor
/// is only known to be a pitch-per-height scale from its use.
pub unsafe fn turn_y_angle_by_y_movement_80a18650(this: usize) {
    let scaled = (DBaseActor::at(this).pos().y() - DBaseActor::at(this).prev_pos().y()) * read_f32(crate::platform::rel(EN85_FLOAT_80B2B4A0));
    // observed: the export sign-extends the word only for the clamp test
    // (`extsh`); the `add` into `+0x102` uses the full `fctiwz` result.
    let mut step = scaled as i32;
    if 0x0A00i16 < step as i16 {
        step = 0x0A00;
    }
    let pitch = DBaseActor::at(this).angle().y() as u16;
    DBaseActor::at(this).angle().set_y(pitch.wrapping_add(step as u16) as i16);
}

/// Registers the two parking arms on the actor and seeds their height block.
///
/// # Original
/// - Ghidra: `FUN_80a186a0` at `0x80A186A0` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a186a0_FUN_80a186a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose arms are registered.
///
/// # Side effects
/// Calls the arm binder `0x8008C3E0` twice (`+0x148`, `+0x5F0`), writes the
/// mode byte `+0x68E = 3`, copies the four-word height block into
/// `+0x630..+0x63C` and commits both arms with `0x8008C330`.
///
/// # Safety
/// Both arm blocks must be unused when this runs.
///
/// # Confidence
/// medium - every store and call is literal; the four-word block's unit is
/// inferred from its neighbours in the actor.
pub unsafe fn register_two_colliders_80a186a0(this: usize) {
    call3(FN_8008C3E0, (this + DActor::OFFSET_CC) as u32, this as u32, crate::platform::rel(EN85_DAT_80B2B44C) as u32);
    call3(FN_8008C3E0, (this + DaEnMortonBigPile::OFFSET_UNK_5F0) as u32, this as u32, crate::platform::rel(EN85_DAT_80B2B470) as u32);

    DaEnMortonBigPile::at(this).set_unk_68e(3);
    DaEnMortonBigPile::at(this).set_unk_630(platform::read_u32(crate::platform::rel(EN85_WORD_80B2B4A4)));
    DaEnMortonBigPile::at(this).set_unk_634(platform::read_u32(crate::platform::rel(EN85_WORD_80B2B4A8)));
    DaEnMortonBigPile::at(this).set_unk_638(platform::read_u32(crate::platform::rel(EN85_WORD_80B2B4AC)));
    DaEnMortonBigPile::at(this).set_unk_63c(platform::read_u32(crate::platform::rel(EN85_WORD_80B2B494)));

    call1(FN_8008C330, (this + DActor::OFFSET_CC) as u32);
    call1(FN_8008C330, (this + DaEnMortonBigPile::OFFSET_UNK_5F0) as u32);
}

/// Spawns effect `0x2DE` at the actor's own position.
///
/// The X and Y coordinates come from the two probes `0x800B30C0`/`0x800B30E0`
/// rather than from `+0xAC`/`+0xB0`; Z is copied from `+0xB4`.
///
/// # Original
/// - Ghidra: `FUN_80a18790` at `0x80A18790` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18790_FUN_80a18790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor that owns the effect.
///
/// # Side effects
/// Requests effect `0x2DE` from the scene effect list at `0x80429D60`.
///
/// # Safety
/// The two probes must be valid for the current scene.
///
/// # Confidence
/// medium - the probes, the vector packing and the effect id are literal; why
/// the effect uses probed coordinates is inferred.
pub unsafe fn play_sound_2de_80a18790(this: usize) {
    let position = crate::platform::GuestLocal::new( [
        call0_ret_f32(FN_800B30C0),
        call0_ret_f32(FN_800B30E0),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut packed = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(FN_8006A4B0, packed.as_mut_ptr() as u32, position.as_ptr() as u32);
    call4(
        FN_80198C30,
        platform::read_u32(EN85_DAT_80429D60),
        0x2DE,
        packed.as_mut_ptr() as u32,
        0,
    );
}

/// Spawns the `Wm_ob_cmnspark` effect at the actor position.
///
/// # Original
/// - Ghidra: `FUN_80a18800` at `0x80A18800` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18800_FUN_80a18800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor whose position is used.
///
/// # Side effects
/// Calls the named-effect spawn `0x8016C890` with the three-word position.
///
/// # Safety
/// The effect name must be registered in the scene.
///
/// # Confidence
/// high - the vector build and the five arguments are literal.
pub unsafe fn spawn_spark_effect_80a18800(this: usize) {
    let position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x().to_bits(),
        DBaseActor::at(this).pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(EN85_WORD_80B2B4B0)),
    ]);
    call5(
        FN_8016C890,
        crate::platform::rel(EN85_STR_80B373D4) as u32,
        0,
        position.as_ptr() as u32,
        0,
        0,
    );
}

/// Reports whether the scene state word at `+0x160` of the object behind
/// `0x80429F10` equals `1`.
///
/// The export's `countLeadingZeros(value - 1) >> 5` is the branch-free
/// `value == 1`.
///
/// # Original
/// - Ghidra: `FUN_80a18860` at `0x80A18860` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18860_FUN_80a18860.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` when the state word is `1`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The pointer at `0x80429F10` must be mapped.
///
/// # Confidence
/// high - the single compare and the `leading_zeros` idiom are exact.
pub unsafe fn check_state_equals_1_80a18860() -> u32 {
    let owner = platform::read_u32(EN85_DAT_80429F10) as usize;
    let value = (DActor::at(owner).unk_160_u32() as i32);
    value.wrapping_sub(1).leading_zeros() >> 5
}

/// Reports whether the scene state word at `+0x160` of the object behind
/// `0x80429F10` equals `2`.
///
/// The export's `countLeadingZeros(value - 2) >> 5` is the branch-free
/// `value == 2`.
///
/// # Original
/// - Ghidra: `FUN_80a18880` at `0x80A18880` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18880_FUN_80a18880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `1` when the state word is `2`, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The pointer at `0x80429F10` must be mapped.
///
/// # Confidence
/// high - identical to [`check_state_equals_1_80a18860`] with the constant `2`.
pub unsafe fn check_state_equals_2_80a18880() -> u32 {
    let owner = platform::read_u32(EN85_DAT_80429F10) as usize;
    let value = (DActor::at(owner).unk_160_u32() as i32);
    value.wrapping_sub(2).leading_zeros() >> 5
}

/// Requests the row-2 / band-1 rumble on the camera manager.
///
/// The body never reads its incoming `r3`: `lis`/`lwz` overwrite it with the
/// BSS handle at `0x8042A008` before the tail call, so the signature has no
/// parameters.
///
/// # Original
/// - Ghidra: `FUN_80a18770` at `0x80A18770` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18770_FUN_80a18770.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Tail-branches to `0x800D8C60(*(u32*)0x8042A008, 2, 1, 0, 0)`. With
/// `bands = 1` the callee takes its `bands & 1` arm, the all-slots (`0xFF`)
/// form of row 2; `extra` is not consumed by that arm.
///
/// # Safety
/// The camera/rumble manager must be initialised; the handle is BSS.
///
/// # Confidence
/// high - every operand of the call is a literal and the tail target is the
/// module-0 import addend `0x800D8C60`; the handle's role is the module-wide
/// one, since [`execute_state_wait_80a5c4b0`] reads the same word and calls the same helper.
pub unsafe fn request_camera_rumble_80a18770() {
    let object = platform::read_u32(W140_PTR_8042A008);
    let _ = call5(W140_FN_800D8C60, object, 2, 1, 0, 0);
}

/// Steps the `+0x10C` scalar toward `2.0` at `0.1` per frame.
///
/// # Original
/// - Ghidra: `FUN_80a18730` at `0x80A18730` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18730_FUN_80a18730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x10C` is the `f32` being stepped.
///
/// # Returns
/// The callee's arrival flag: `1` when the value reached `2.0`, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F470(2.0, 0.1, this + 0x10C)`.
///
/// # Safety
/// The actor must be live and `+0x10C` writable.
///
/// # Confidence
/// high - both constants (`0x80B2B438` = `0x3DCCCCCD`, `0x80B2B43C` =
/// `0x40000000`) and the tail target are literal; an `lfs` widens to the
/// callee's `f64` argument unchanged.
pub unsafe fn step_scalar_toward_2_80a18730(this: usize) -> u32 {
    let target = read_f32(crate::platform::rel(W140_TABLE_80B2B438) + 4) as f64; // 2.0f
    let step = read_f32(crate::platform::rel(W140_TABLE_80B2B438)) as f64; // 0.1f
    call3_f64_f64(W140_FN_8015F470, target, step, (this + DBaseActor::OFFSET_FORWARD_SPEED) as u32)
}

/// Snaps the `+0x10C` scalar to `1.25`.
///
/// Both the target and the step are `1.25`, so the helper settles the field on
/// `1.25` while the current value is in `[0, 2.5]`; a larger or negative value
/// is first stepped and settles on a later frame.
///
/// # Original
/// - Ghidra: `FUN_80a18750` at `0x80A18750` (24 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a18750_FUN_80a18750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x10C` is the `f32` being snapped.
///
/// # Returns
/// The callee's arrival flag: `1` when the value is at `1.25`, else `0`.
///
/// # Side effects
/// Tail-branches to `0x8015F470(1.25, 1.25, this + 0x10C)`.
///
/// # Safety
/// The actor must be live and `+0x10C` writable.
///
/// # Confidence
/// high - the two `lfs` loads (`0x80B2B444` in `f1`, `0x80B2B440` in `f2`) and
/// the tail target are literal.
pub unsafe fn snap_scalar_to_1_25_80a18750(this: usize) -> u32 {
    let target = read_f32(crate::platform::rel(W140_TABLE_80B2B438) + 0xC) as f64; // 1.25f
    let step = read_f32(crate::platform::rel(W140_TABLE_80B2B438) + 8) as f64; // 1.25f
    call3_f64_f64(W140_FN_8015F470, target, step, (this + DBaseActor::OFFSET_FORWARD_SPEED) as u32)
}
