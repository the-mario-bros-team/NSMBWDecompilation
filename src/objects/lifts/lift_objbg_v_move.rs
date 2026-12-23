//! `daLiftObjbgVMove_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaLiftObjbgVMove};


/// Resets the `remo_lift_up` activation flag and colour words.
///
/// # Original
/// `FUN_806CE430`, `0x806CE430`, 84 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce430_FUN_806ce430.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; callback block `+0x9A10`, colour
///   `+0xE8..+0xF0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x9B14`, resets the callback block with `0x8007F900`, and writes the
/// constant at `0x807CB3A0` to `+0xE8`, `+0xEC` and `+0xF0`.
///
/// # Safety
/// `actor` must be live and the callback block constructed.
///
/// # Confidence
/// high - every store and call is explicit.
pub unsafe fn initialize_state_move_806ce430(actor: usize) {
    DaLiftObjbgVMove::at(actor).set_unk_9b14(0);
    abi_call1!(0x8007_F900, actor + 0x9A10);
    let colour = platform::read_u32(crate::platform::rel(0x807C_B3A0));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(colour));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(colour));
}

/// Selects the next pose for the sibling `remo_lift_up` animation pair.
///
/// # Original
/// `FUN_806CE4B0`, `0x806CE4B0`, 240 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce4b0_FUN_806ce4b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; selection byte `+0x9B15`, table
///   `+0x9AF4`, selector object `+0x9A0C`, pose `+0xB0`, gate `+0x9B08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds `{index, +0x9B00, table[index], table[next]}`, calls `0x800C0260`,
/// advances `+0x9B15`, copies `+0x9A0C` into `+0xEC`, and switches to
/// `0x8082D450` when the gate is set and the input masks are clear.
///
/// # Safety
/// `actor` must be live and the selector/interface objects valid.
///
/// # Confidence
/// high - the table arithmetic, the copy and the input test are explicit.
pub unsafe fn execute_state_move_806ce4b0(actor: usize) {
    let index = DaLiftObjbgVMove::at(actor).unk_9b15() & 1;
    let next = index as u32 + 1;
    let mut selection = crate::platform::GuestLocal::new( [
        index as u32,
        DaLiftObjbgVMove::at(actor).unk_9b00(),
        crate::game::layouts::DaLiftObjbgVMove::at(actor).arr_9af4(index as usize),
        platform::read_u32(actor + DaLiftObjbgVMove::OFFSET_UNK_9AF4 + ((next as usize * 4) & 4)),
    ]);
    if abi_call3!(
        0x800C_0260,
        actor + DaLiftObjbgVMove::OFFSET_UNK_9A0C,
        selection.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_POS + 4
    ) != 0
    {
        DaLiftObjbgVMove::at(actor).set_unk_9b15((next & 1) as u8);
    }
    DBaseActor::at(actor).speed().set_y(f32::from_bits(DaLiftObjbgVMove::at(actor).unk_9a0c()));
    if DaLiftObjbgVMove::at(actor).unk_9b08() != 0 {
        let masks = platform::read_u32(0x8042_A078) as usize;
        let input_a = platform::read_u32(masks + 4);
        let input_b = platform::read_u32(masks);
        if (input_a & DaLiftObjbgVMove::at(actor).unk_35c()) == 0
            && (input_b & platform::read_u32(actor + DActor::OFFSET_UNK_358)) == 0
        {
            vmethod1(actor + DaLiftObjbgVMove::OFFSET_UNK_394, 0x18, crate::platform::rel(0x8082_D450));
        }
    }
}


/// Registers the two `daLiftObjbgVMove_c` states.
///
/// The names start `StateID_NoDi...` and `StateID_Move...`; both descriptors use
/// vtable `0x807FA598`, the destructor `0x806CE820`, and parameter blocks at
/// `0x807FA508` and `0x807FA52C`.
///
/// # Original
/// `FUN_806CE660`, `0x806CE660`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce660_FUN_806ce660.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two state descriptors at `0x8082D450`/`0x8082D490` and pushes their
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - both names, parameter blocks and the shared vtable are explicit.
pub unsafe fn register_objbg_v_move_states_806ce660() {
    register_state_desc(
        crate::platform::rel(0x8082_D450),
        crate::platform::rel(0x807F_A550),
        crate::platform::rel(0x807F_A598),
        crate::platform::rel(0x807F_A508),
        crate::platform::rel(0x806C_E820),
        crate::platform::rel(0x8082_D440),
    );
    register_state_desc(
        crate::platform::rel(0x8082_D490),
        crate::platform::rel(0x807F_A574),
        crate::platform::rel(0x807F_A598),
        crate::platform::rel(0x807F_A52C),
        crate::platform::rel(0x806C_E820),
        crate::platform::rel(0x8082_D480),
    );
}

/// Destroys one registered `daLiftObjbgVMove_c` state object.
///
/// # Original
/// `FUN_806CE820`, `0x806CE820`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce820_FUN_806ce820.c`.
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
pub unsafe fn destroy_objbg_v_move_state_806ce820(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates and constructs the `0x9B18`-byte `remo_lift_up` actor.
///
/// # Original
/// `FUN_806CDE60`, `0x806CDE60`, 196 bytes,
/// `work/ghidra/rel-d_basesNP/export/806cde60_FUN_806cde60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None; the export prints `int FUN_806CDE60(void)`.
///
/// # Returns
/// The new object, or `0` when the `0x9B18`-byte allocation fails.
///
/// # Side effects
/// Runs the base constructor, clears `+0x3D0`, installs vtable `0x807FA3C4`,
/// builds the model accessor `+0x3D4`, the `0x60 x 0x100` array at `+0x3F0`,
/// the `0x0C x 0x400` array at `+0x63F4` and the callback block at `+0x9A10`.
///
/// # Safety
/// The heap allocator and the main.dol constructors must be available.
///
/// # Confidence
/// high - size, vtable, array strides, counts and every call are explicit.
pub unsafe fn class_init_806cde60() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x9B18) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        DaLiftObjbgVMove::at(object).set_unk_3d0(0);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_A3C4));
        abi_call1!(0x8006_9020, object + 0x3D4);
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F0,
            crate::platform::rel(0x806C_D120u32),
            crate::platform::rel(0x806C_D190u32),
            0x60,
            0x100
        );
        DaLiftObjbgVMove::at(object).set_unk_63f0(0);
        abi_call5!(
            0x802D_C9A0,
            object + 0x63F4,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x400
        );
        abi_call1!(0x8007_F7A0, object + 0x9A10);
    }
    object
}

/// Keeps the `remo_lift_up` model idle until the actor becomes active.
///
/// # Original
/// `FUN_806CE290`, `0x806CE290`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce290_FUN_806ce290.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; active byte `+0x9B14`, model `+0x3D4`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// `// inferred:` runs `0x800BE550` on the model while `+0x9B14` is zero.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the one branch and the constant return are explicit.
pub unsafe fn call_member_3d4_helper_if_inactive_806ce290(actor: usize) -> u32 {
    if DaLiftObjbgVMove::at(actor).unk_9b14() == 0 {
        abi_call1!(0x800B_E550, actor + 0x3D4);
    }
    1
}

/// Advances the `remo_lift_up` model and callback block, then reports success.
///
/// # Original
/// `FUN_806CE2D0`, `0x806CE2D0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce2d0_FUN_806ce2d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - `remo_lift_up` actor; model `+0x3D4`, callback block `+0x9A10`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x800BE5F0` on the model and `0x8007F950` on the callback block.
///
/// # Safety
/// `actor` must be live and both sub-objects constructed.
///
/// # Confidence
/// high - both calls and the return are explicit.
pub unsafe fn call_grid_cells_vslot10_and_release_bg_ctr_806ce2d0(actor: usize) -> u32 {
    abi_call1!(0x800B_E5F0, actor + 0x3D4);
    abi_call1!(0x8007_F950, actor + 0x9A10);
    1
}

/// Destroys the `remo_lift_up` actor and frees it in delete mode.
///
/// # Original
/// `FUN_806CE5A0`, `0x806CE5A0`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ce5a0_FUN_806ce5a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - actor to destroy, or `0`.
/// * `mode` - delete flag; a positive value also frees the storage.
///
/// # Returns
/// `object`, matching the C.
///
/// # Side effects
/// Releases the callback block `+0x9A10`, tears down the `0x0C x 0x400` and
/// `0x60 x 0x100` arrays, releases the model accessor `+0x3D4`, runs the base
/// destructor `0x800671B0` and frees the object when `mode > 0`.
///
/// # Safety
/// `object` must be `0` or a live actor from [`class_init_806cde60`].
///
/// # Confidence
/// high - both array descriptors, every call and the delete branch are explicit.
pub unsafe fn destroy_objbg_v_move_806ce5a0(object: usize, mode: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8007_F810, object + 0x9A10, 0xFFFF_FFFF);
        // observed: the C keeps the `object + 0x3D4 != 0` test even though the
        // model accessor is always inside the object; it gates nothing extra.
        if object + 0x3D4 != 0 {
            abi_call4!(0x802D_CA98, object + 0x63F4, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x400);
            abi_call4!(0x802D_CA98, object + 0x3F0, crate::platform::rel(0x806C_D190u32), 0x60, 0x100);
            abi_call2!(0x8006_9060, object + 0x3D4, 0xFFFF_FFFF);
        }
        abi_call2!(0x8006_71B0, object, 0);
        if mode > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ce940` at `0x806CE940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ce940_FUN_806ce940.c`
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
pub unsafe fn call_interface_slot_18_806ce940(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ce970` at `0x806CE970` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ce970_FUN_806ce970.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_806ce970(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
