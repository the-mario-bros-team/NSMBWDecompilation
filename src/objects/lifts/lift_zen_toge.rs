//! `daEnLiftZenToge_c`: 15 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{LiftZenTogeEntry};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActorMultiState, DBaseActor};
use crate::game::layouts::{DaEnLiftZenToge};
use crate::game::layouts::{DActor, FBase};


/// Per-frame animator step: advances the `+0x550` sub-object and re-applies the
/// travelling coordinate.
///
/// # Original
/// - Ghidra: `FUN_80abbcc0` at `0x80ABBCC0` (56 bytes)
/// - Symbol: `daEnLiftZenToge_c::executeState_MoveNormal()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbcc0_FUN_80abbcc0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with the animator at `+0x550`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the animator step and writes the axis coordinate.
///
/// # Safety
/// The `+0x550` animator must be initialised.
///
/// # Confidence
/// medium - both calls are literal; `0x800D7820` has a `main.dol` export but no
/// established name.
pub unsafe fn execute_state_move_normal_80abbcc0(actor: usize) {
    call1(W72_FN_800D7820, (actor + 0x550) as u32);
    advance_lift_zen_toge_axis_80abb8b0(actor);
}


/// Registers the two `daEnLiftZenToge_c` states and one null-state callback.
///
/// The function first fills ten six-word motion templates at
/// `0x80B57084..0x80B572D8` from the read-only block
/// `0x80B2FFB0..0x80B3000C`. It then pushes a null state with callback
/// `0x80ABC310` (not a function entry in the export) and registers `Still`
/// and `MoveN` with shared vtable `0x80B5772C` and callback `0x80ABC370`.
///
/// # Original
/// - Ghidra: `FUN_80abbf00` at `0x80ABBF00` (1,028 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbf00_FUN_80abbf00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Writes 60 default words, pushes one null state, creates two `fState`
/// records.
///
/// # Safety
/// Writable BSS/data and readable parameter blocks/name strings.
///
/// # Confidence
/// high for the two named states; the null-state callback address and the
/// template block's role are preserved but unresolved.
pub unsafe fn register_lift_zen_toge_states() {
    // Ten motion templates, each six words, copied verbatim from the
    // read-only block at 0x80B2FFB0. The destinations are not contiguous
    // because each template starts 0x40 bytes after the previous one.
    platform::write_u32(crate::platform::rel(0x80B5_7084), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7088), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_708C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7090), platform::read_u32(crate::platform::rel(0x80B2_FFDC)));
    platform::write_u32(crate::platform::rel(0x80B5_7094), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7098), platform::read_u32(crate::platform::rel(0x80B2_FFE4)));

    platform::write_u32(crate::platform::rel(0x80B5_70C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_70C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_70CC), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_70D0), platform::read_u32(crate::platform::rel(0x80B2_FFDC)));
    platform::write_u32(crate::platform::rel(0x80B5_70D4), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_70D8), platform::read_u32(crate::platform::rel(0x80B2_FFE4)));

    platform::write_u32(crate::platform::rel(0x80B5_7104), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7108), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_710C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7110), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));
    platform::write_u32(crate::platform::rel(0x80B5_7114), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7118), platform::read_u32(crate::platform::rel(0x80B2_FFF0)));

    platform::write_u32(crate::platform::rel(0x80B5_7144), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_7148), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_714C), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_7150), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));
    platform::write_u32(crate::platform::rel(0x80B5_7154), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7158), platform::read_u32(crate::platform::rel(0x80B2_FFF0)));

    platform::write_u32(crate::platform::rel(0x80B5_7184), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7188), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_718C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7190), platform::read_u32(crate::platform::rel(0x80B2_FFF4)));
    platform::write_u32(crate::platform::rel(0x80B5_7194), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7198), platform::read_u32(crate::platform::rel(0x80B2_FFF8)));

    platform::write_u32(crate::platform::rel(0x80B5_71C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_71C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_71CC), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_71D0), platform::read_u32(crate::platform::rel(0x80B2_FFF4)));
    platform::write_u32(crate::platform::rel(0x80B5_71D4), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_71D8), platform::read_u32(crate::platform::rel(0x80B2_FFF8)));

    platform::write_u32(crate::platform::rel(0x80B5_7204), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7208), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_720C), platform::read_u32(crate::platform::rel(0x80B2_FFD8)));
    platform::write_u32(crate::platform::rel(0x80B5_7210), platform::read_u32(crate::platform::rel(0x80B2_FFFC)));
    platform::write_u32(crate::platform::rel(0x80B5_7214), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7218), platform::read_u32(crate::platform::rel(0x80B3_0000)));

    platform::write_u32(crate::platform::rel(0x80B5_7244), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_7248), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_724C), platform::read_u32(crate::platform::rel(0x80B2_FFE8)));
    platform::write_u32(crate::platform::rel(0x80B5_7250), platform::read_u32(crate::platform::rel(0x80B2_FFFC)));
    platform::write_u32(crate::platform::rel(0x80B5_7254), platform::read_u32(crate::platform::rel(0x80B2_FFE0)));
    platform::write_u32(crate::platform::rel(0x80B5_7258), platform::read_u32(crate::platform::rel(0x80B3_0000)));

    platform::write_u32(crate::platform::rel(0x80B5_7284), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_7288), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_728C), platform::read_u32(crate::platform::rel(0x80B3_0004)));
    platform::write_u32(crate::platform::rel(0x80B5_7290), platform::read_u32(crate::platform::rel(0x80B3_0008)));
    platform::write_u32(crate::platform::rel(0x80B5_7294), platform::read_u32(crate::platform::rel(0x80B2_FFB4)));
    platform::write_u32(crate::platform::rel(0x80B5_7298), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));

    platform::write_u32(crate::platform::rel(0x80B5_72C4), platform::read_u32(crate::platform::rel(0x80B2_FFC4)));
    platform::write_u32(crate::platform::rel(0x80B5_72C8), platform::read_u32(crate::platform::rel(0x80B2_FFB0)));
    platform::write_u32(crate::platform::rel(0x80B5_72CC), platform::read_u32(crate::platform::rel(0x80B3_000C)));
    platform::write_u32(crate::platform::rel(0x80B5_72D0), platform::read_u32(crate::platform::rel(0x80B3_0008)));
    platform::write_u32(crate::platform::rel(0x80B5_72D4), platform::read_u32(crate::platform::rel(0x80B2_FFB4)));
    platform::write_u32(crate::platform::rel(0x80B5_72D8), platform::read_u32(crate::platform::rel(0x80B2_FFEC)));

    // unknown: 0x80ABC310 is not a function entry in functions.tsv, so the
    // null-state callback's role cannot be recovered from the export.
    call3(crate::platform::rel(STATE_PUSH), 0, crate::platform::rel(0x80AB_C310), crate::platform::rel(0x80B7_5600));

    register_state(
        crate::platform::rel(0x80B7_560C),
        crate::platform::rel(0x80B7_5618),
        crate::platform::rel(0x80B5_76E0), // StateID_Still
        crate::platform::rel(0x80B5_772C),
        crate::platform::rel(0x80B5_7698),
        crate::platform::rel(0x80AB_C370),
        None,
    );
    register_state(
        crate::platform::rel(0x80B7_5648),
        crate::platform::rel(0x80B7_5658),
        crate::platform::rel(0x80B5_7704), // StateID_MoveN
        crate::platform::rel(0x80B5_772C),
        crate::platform::rel(0x80B5_76BC),
        crate::platform::rel(0x80AB_C370),
        None,
    );
}

/// Normaliser of the `daEnLiftRotHalf_c` actor tail.
///
/// Byte-identical to [`delete_lift_descriptor_80ab98b0`]: runs `0x8015F800` on the descriptor and,
/// for a positive mode, the heap release `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_80abc370` at `0x80ABC370` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc370_FUN_80abc370.c`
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
/// Writes the name vtable, string and id and may release the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence matches [`delete_lift_descriptor_80ab98b0`] exactly.
pub unsafe fn delete_state_80abc370(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// 48-byte argument-swapping forwarder to `0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80abc490` at `0x80ABC490` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc490_FUN_80abc490.c`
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
pub unsafe fn call_interface_slot_18_80abc490(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second, byte-identical copy of [`call_interface_slot_18_80abc490`].
///
/// # Original
/// - Ghidra: `FUN_80abc4c0` at `0x80ABC4C0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abc4c0_FUN_80abc4c0.c`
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
/// low - identical to [`call_interface_slot_18_80abc490`]; the hidden `r12` operand is not
/// modelled.
pub unsafe fn call_interface_slot_24_80abc4c0(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Release-only variant of [`destroy_lift_rot_half_state_80abb3d0`]: no base destructor, only the free.
///
/// # Original
/// - Ghidra: `FUN_80abb5e0` at `0x80ABB5E0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb5e0_FUN_80abb5e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: object to release.
/// - `free_flag`: when positive, `0x802B9280` is called.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May free the object.
///
/// # Safety
/// `this` must be null or an allocated object of the matching class.
///
/// # Confidence
/// medium - the guard and the call are literal, but the export prints
/// `0x802B9280` with no argument, so the freed pointer is `// unknown:` and the
/// call is kept as `call0`.
pub unsafe fn free_when_flagged_80abb5e0(this: usize, free_flag: i32) -> usize {
    if this != 0 && free_flag > 0 {
        // unknown: the export drops the argument; r3 is not tracked here.
        call1(FN_802B9280, this as u32);
    }
    this
}

/// Releases the sub-object at `+0x18` before the optional free.
///
/// # Original
/// - Ghidra: `FUN_80abb620` at `0x80ABB620` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb620_FUN_80abb620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: owning object.
/// - `free_flag`: when positive, the object itself is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(+0x18, 0)` and may free `this`.
///
/// # Safety
/// `this` must be null or a constructed object.
///
/// # Confidence
/// high - the offsets, the mode `0` and the guard are literal; the `+0x18`
/// sub-object's class is not named by the export.
pub unsafe fn destroy_lift_zen_toge_sub_80abb620(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            call2(W72_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Byte-identical copy of [`destroy_lift_zen_toge_sub_80abb620`] (100 bytes) used by the next state
/// record of the same block.
///
/// # Original
/// - Ghidra: `FUN_80abb680` at `0x80ABB680` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb680_FUN_80abb680.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: owning object.
/// - `free_flag`: when positive, the object itself is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(+0x18, 0)` and may free `this`.
///
/// # Safety
/// `this` must be null or a constructed object.
///
/// # Confidence
/// high - identical body to [`destroy_lift_zen_toge_sub_80abb620`].
pub unsafe fn destroy_lift_zen_toge_sub_80abb680(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        if this + 0x18 != 0 {
            call2(W72_FN_8015F9F0, (this + 0x18) as u32, 0);
        }
        if free_flag > 0 {
            call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Binds the `lift_zen_toge` model and one clip of the ten-variant table.
///
/// # Original
/// - Ghidra: `FUN_80abb7d0` at `0x80ABB7D0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb7d0_FUN_80abb7d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: actor with the model holder at `+0x524`.
/// - `clip`: name of the node to bind, taken from the record's `+0x3C`
///   pointer (the export's symbol is `PTR_s_lift_zen_toge_A_left_80b5709c`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `g3d/lift_zen_toge.brres`, stores the model at `+0x540` and binds the
/// named node to the `+0x544` holder.
///
/// # Safety
/// The resource manager at `0x8042A038` must be initialised.
///
/// # Confidence
/// high - both literals are present, and the file-name pointer is the export's
/// `s_pDg3d_lift_zen_toge_brres + 2`, i.e. the `g3d/...` text two bytes past
/// the two padding bytes at `0x80B572DE`.
pub unsafe fn bind_lift_zen_toge_model_80abb7d0(actor: usize, clip: u32) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        (platform::read_u32(DAT_8042A038) + 4) as u32,
        crate::platform::rel(0x80B5_72F8), // "lift_zen_toge"
        crate::platform::rel(0x80B5_72E0), // "g3d/lift_zen_toge.brres"
    );
    DaEnLiftZenToge::at(actor).set_brres_resource(model);

    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    record[0] = call2(FN_80239E30, (actor + DaEnLiftZenToge::OFFSET_BRRES_RESOURCE) as u32, clip);
    call6(
        FN_8016A3A0,
        (actor + DaEnLiftZenToge::OFFSET_MODEL_HOLDER) as u32,
        record.as_mut_ptr() as u32,
        (actor + 0x524) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + DaEnLiftZenToge::OFFSET_MODEL_HOLDER) as u32);
    call1(FN_800690E0, (actor + 0x524) as u32);
}

/// Latches the lift's anchor coordinate from the current position.
///
/// The byte at `+0x5C5` selects the axis: `0` copies the x word `+0xAC`, any
/// other value copies the y word `+0xB0`, into the anchor at `+0x6AC`.
///
/// # Original
/// - Ghidra: `FUN_80abb880` at `0x80ABB880` (36 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb880_FUN_80abb880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with the axis byte at `+0x5C5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one word at `+0x6AC`.
///
/// # Safety
/// `actor` must be readable at `+0xB0` and writable at `+0x6AC`.
///
/// # Confidence
/// high - the byte test and both copies are literal. `// inferred:` the role of
/// `+0x6AC` as the lift's travelling coordinate comes from its use in
/// [`advance_lift_zen_toge_axis_80abb8b0`], not from the export.
pub unsafe fn latch_lift_zen_toge_anchor_80abb880(actor: usize) {
    if DaEnLiftZenToge::at(actor).axis() == 0 {
        DaEnLiftZenToge::at(actor).set_anchor(DBaseActor::at(actor).pos().x());
    } else {
        DaEnLiftZenToge::at(actor).set_anchor(DBaseActor::at(actor).pos().y());
    }
}

/// Advances the lift's travelling coordinate by its speed.
///
/// Adds the speed at `+0x5AC` to the anchor at `+0x6AC` and stores the result
/// back into the axis selected by `+0x5C5` (`+0xAC` for x, `+0xB0` for y).
///
/// # Original
/// - Ghidra: `FUN_80abb8b0` at `0x80ABB8B0` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb8b0_FUN_80abb8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with speed at `+0x5AC` and anchor at `+0x6AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one `f32` at `+0xAC` or `+0xB0`.
///
/// # Safety
/// `actor` must be readable and writable at those offsets.
///
/// # Confidence
/// high - the add and both stores are literal. `// inferred:` the anchor/speed
/// pair at `+0x6AC`/`+0x5AC` and the axis byte at `+0x5C5` are named from this
/// body and [`latch_lift_zen_toge_anchor_80abb880`] only.
pub unsafe fn advance_lift_zen_toge_axis_80abb8b0(actor: usize) {
    let travelled = DaEnLiftZenToge::at(actor).anchor() + DaEnLiftZenToge::at(actor).travel_speed();
    if DaEnLiftZenToge::at(actor).axis() == 0 {
        DBaseActor::at(actor).pos().set_x(travelled);
    } else {
        DBaseActor::at(actor).pos().set_y(travelled);
    }
}

/// Selects the lift's state record from the spawn word's "mirrored" nibble.
///
/// When `spawn_word >> 12 & 0xF` is zero the plain record `0x80B75618` is set
/// through the class vtable slot `+0xD4`; otherwise the animator at `+0x550`
/// is rewound (`0x800D7880`) first and the mirrored record `0x80B75658` is
/// installed.
///
/// # Original
/// - Ghidra: `FUN_80abb8e0` at `0x80ABB8E0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb8e0_FUN_80abb8e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with the class vtable at `+0x60`.
/// - `spawn_word`: the owner's spawn word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the vtable slot and possibly the `+0x550` animator.
///
/// # Safety
/// The vtable at `+0x60` must have a callable slot `+0xD4`.
///
/// # Confidence
/// medium - the mask, both record addresses and the calls are literal; the two
/// record addresses are data blobs, not strings, so their contents are not
/// interpreted.
pub unsafe fn select_lift_zen_toge_state_80abb8e0(actor: usize, spawn_word: u32) {
    let vtable = platform::read_u32(actor + DBase::OFFSET_VPTR) as usize;
    let set_state = platform::read_u32(vtable + 0xD4) as usize;

    if (spawn_word >> 0xC) & 0xF == 0 {
        call2(set_state, actor as u32, crate::platform::rel(0x80B7_5618));
    } else {
        call1(W72_FN_800D7880, (actor + 0x550) as u32);
        call2(set_state, actor as u32, crate::platform::rel(0x80B7_5658));
    }
}

/// Spawn initialiser of the `lift_zen_toge` lift, driven by the owner's spawn
/// word.
///
/// The owner pointer comes from the section prologue fragment `0x802DCD74`;
/// the word at its `+0x04` is decoded into a ten-record variant index
/// (`& 0xF`, clamped to 0 beyond record 9), a variant count
/// (`>> 12 & 0xF`), a mirrored flag (`>> 24 & 1`) and three animator
/// parameters. The variant then selects the float written at `+0x320`
/// (`192 Ã‚± 8 * variant`), the float at `+0x318` (`896 + 16 * variant`), the
/// two words at `+0x31C`/`+0x324` (`752.0` and `-376.0`), and one `0x40`-byte
/// record of the table at `0x80B57060` that carries the clip name, the two
/// corner pairs, the spawn position and the animation block.
///
/// # Original
/// - Ghidra: `FUN_80abb950` at `0x80ABB950` (496 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abb950_FUN_80abb950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The owner is the incoming `r3`
///   (`lwz r30,4(r3)`), and the `li r3,1` before the epilogue is the return.
///
/// # Arguments
/// - `owner`: the lift object, passed in `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes the position (`+0xD0..+0xD8`), the three layout floats
/// (`+0x318..+0x324`), the animator parameters, the attractor wiring
/// (`+0x614`, `+0x618`, `+0x61C`, `+0x698`), binds the model and the clip of the
/// selected record, and runs the two anchor helpers.
///
/// # Safety
/// The owner must be the object the caller passes in `r3`, the table must be
/// readable and the callbacks at `0x80ABB6F0`/`0x80ABB780` must be valid code.
///
/// # Confidence
/// medium - every constant, mask, record offset and call is literal; the two
/// callback addresses are code labels without their own `functions.tsv`
/// entries, so only their use as a function pointer is established.
pub unsafe fn init_lift_zen_toge_spawn_80abb950(owner: usize) -> u32 {
    let spawn_word = FBase::at(owner).params();
    let variant = (spawn_word >> 0xC) & 0xF;
    let mirrored = (spawn_word >> 0x18) & 1;

    call6(
        W72_FN_800D77D0,
        (owner + DaEnLiftZenToge::OFFSET_UNK_550) as u32,
        variant,
        mirrored,
        (spawn_word >> 0x10) & 0xF,
        (spawn_word >> 0x14) & 0xF,
        (spawn_word >> 8) & 3,
    );
    latch_lift_zen_toge_anchor_80abb880(owner);

    let mut index = spawn_word & 0xF;
    if index > 9 {
        index = 0;
    }
    let count = variant as f32;

    // 0x80B2FFB4 = 192.0, 0x80B2FFB8 = 8.0: one 8-unit step per variant.
    let height = if mirrored == 0 {
        read_f32(crate::platform::rel(0x80B2_FFB4)) - read_f32(crate::platform::rel(0x80B2_FFB8)) * count
    } else {
        read_f32(crate::platform::rel(0x80B2_FFB4)) + read_f32(crate::platform::rel(0x80B2_FFB8)) * count
    };
    DaEnLiftZenToge::at(owner).set_unk_320(height);
    // 0x80B2FFBC = -376.0 and 0x80B2FFC8 = 752.0.
    // inferred: the two travel limits of the lift.
    DaEnLiftZenToge::at(owner).set_unk_324(platform::read_u32(crate::platform::rel(0x80B2_FFBC)));
    DaEnLiftZenToge::at(owner).set_unk_31c(platform::read_u32(crate::platform::rel(0x80B2_FFC8)));
    // 0x80B2FFC0 = 896.0, 0x80B2FFC4 = 16.0: the lateral spawn offset.
    DaEnLiftZenToge::at(owner).set_unk_318(read_f32(crate::platform::rel(0x80B2_FFC0)) + read_f32(crate::platform::rel(0x80B2_FFC4)) * count);

    let record = crate::platform::rel(0x80B5_7060) + index as usize * 0x40;
    DaEnLiftZenToge::at(owner).set_unk_d0(LiftZenTogeEntry::at(record as usize).unk_34());
    DaEnLiftZenToge::at(owner).set_unk_d4(LiftZenTogeEntry::at(record as usize).unk_38());
    DaEnLiftZenToge::at(owner).set_unk_d8(platform::read_u32(crate::platform::rel(0x80B2_FFB0))); // 0.0

    platform::in_frame(crate::platform::rel(0x80AB_B7D0u32), || bind_lift_zen_toge_model_80abb7d0(owner, LiftZenTogeEntry::at(record as usize).unk_3c()));
    call3(FN_8008C3E0, (owner + DActor::OFFSET_CC) as u32, owner as u32, record as u32);
    call1(FN_8008C330, (owner + DActor::OFFSET_CC) as u32);

    let mut corner_a = crate::platform::GuestLocal::new( [
        LiftZenTogeEntry::at(record as usize).unk_24(),
        LiftZenTogeEntry::at(record as usize).unk_28(),
    ]);
    let mut corner_b = crate::platform::GuestLocal::new( [
        LiftZenTogeEntry::at(record as usize).unk_2c(),
        LiftZenTogeEntry::at(record as usize).unk_30(),
    ]);
    call10(
        W72_FN_8007FAD0,
        (owner + DaEnLiftZenToge::OFFSET_UNK_5C8) as u32,
        owner as u32,
        corner_a.as_mut_ptr() as u32,
        corner_b.as_mut_ptr() as u32,
        0,
        0,
        crate::platform::rel(0x80AB_B6F0), // callback; code label, no functions.tsv entry
        3,
        0,
        0,
    );

    DaEnLiftZenToge::at(owner).set_unk_614(0);
    DaEnLiftZenToge::at(owner).set_unk_618(0);
    DaEnLiftZenToge::at(owner).set_attractor_callback(crate::platform::rel(0x80AB_B780)); // code label, not a symbol
    DaEnLiftZenToge::at(owner).set_unk_698(1);
    call1(FN_8007F900, (owner + DaEnLiftZenToge::OFFSET_UNK_5C8) as u32);

    platform::in_frame(crate::platform::rel(0x80AB_B8E0u32), || select_lift_zen_toge_state_80abb8e0(owner, spawn_word));
    advance_lift_zen_toge_axis_80abb8b0(owner);
    1
}

/// Contact callback: releases the owned sub-object and the attractor when the
/// actor is no longer current.
///
/// `0x80064F50(actor, 0)` reports "still the live instance"; when it returns
/// zero, the `+0x394` sub-object's vtable slot `+0x10` is invoked and the
/// `+0x5C8` attractor is dropped by `0x8007FDA0`.
///
/// # Original
/// - Ghidra: `FUN_80abbb40` at `0x80ABBB40` (96 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbb40_FUN_80abbb40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor.
///
/// # Returns
/// Always `1`, so the caller keeps the actor for this frame.
///
/// # Side effects
/// May call a vtable slot and release the attractor object.
///
/// # Safety
/// The `+0x394` sub-object must have a callable slot `+0x10`.
///
/// # Confidence
/// medium - the calls and the constant result are literal; the role of
/// `0x80064F50` is taken from its documented use elsewhere in this file.
pub unsafe fn update_lift_zen_toge_frame_80abbb40(actor: usize) -> u32 {
    if call2(FN_80064F50, actor as u32, 0) == 0 {
        let sub = actor + DActorMultiState::OFFSET_STATE_MGR;
        let vtable = platform::read_u32(sub) as usize;
        call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_PUMP_STATE_MANAGER_WHILE_IDLE) as usize, sub as u32);
        call1(FN_8007FDA0, (actor + 0x5C8) as u32);
    }
    1
}

/// Rebuilds the render matrix from the world position and commits it.
///
/// # Original
/// - Ghidra: `FUN_80abbba0` at `0x80ABBBA0` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80abbba0_FUN_80abbba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: lift actor with matrix `+0x7C`, holder `+0x544` and scale
///   vector `+0xDC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the matrix, attaches it and the scale vector to the holder, then
/// runs the holder's `+0x14` vtable slot.
///
/// # Safety
/// The holder at `+0x544` must have a callable slot `+0x14`.
///
/// # Confidence
/// high - the position query, the matrix build, both attaches and the vtable
/// call are literal.
pub unsafe fn rebuild_lift_zen_toge_matrix_80abbba0(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    call2(FN_8006CED0, position.as_mut_ptr() as u32, actor as u32);
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    call2(FN_8016A170, (actor + DaEnLiftZenToge::OFFSET_MODEL_HOLDER) as u32, (actor + DBaseActor::OFFSET_MATRIX) as u32);
    call2(FN_8016A150, (actor + DaEnLiftZenToge::OFFSET_MODEL_HOLDER) as u32, (actor + DBaseActor::OFFSET_SCALE) as u32);

    let vtable = DaEnLiftZenToge::at(actor).model_holder() as usize;
    call1(platform::read_u32(vtable + 0x14) as usize, (actor + DaEnLiftZenToge::OFFSET_MODEL_HOLDER) as u32);
    1
}
