//! `daHouseLight_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor};


/// Releases the `+0x3D0` accessor, `+0x3F0` model and `+0x430` clip holder.
///
/// # Original
/// - Ghidra: `FUN_8072D8F0` at `0x8072D8F0` (128 bytes)
/// - Extent: `0x8072D8F0..0x8072D970` (128 bytes), closing `blr` at `0x8072D96C`.
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d8f0_FUN_8072d8f0.c`
///
/// # Arguments
/// * `object` - actor whose three holders are released.
/// * `free` - when positive, returns the block to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the clip holder, the model and the accessor, runs the base
/// destructor, and optionally frees the block.
///
/// # Safety
/// `object` must be live and its holders valid.
///
/// # Confidence
/// high - the three releases, the guard and the free are literal.
pub unsafe fn fn_8072d8f0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8016_76A0, object + 0x430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, object + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, object + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}


/// Registers the single `daHouseLight_c` state.
///
/// The state is `StateID_Wait...`; the descriptor is `0x80830998`, the nine
/// parameter words start at `0x8080CAF8`, and the state vtable is
/// `0x8080CB3C`.
///
/// # Original
/// `FUN_8072D970`, `0x8072D970`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d970_FUN_8072d970.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds one state descriptor and links its node at `0x80830988`.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the name, descriptor, parameter block and vtable are explicit.
pub unsafe fn fn_8072d970() {
    register_state_desc(
        crate::platform::rel(0x8083_0998),
        crate::platform::rel(0x8080_CB1C),
        crate::platform::rel(0x8080_CB3C),
        crate::platform::rel(0x8080_CAF8),
        crate::platform::rel(0x8072_DA80),
        crate::platform::rel(0x8083_0988),
    );
}

/// Destroys one registered `daHouseLight_c` state object.
///
/// # Original
/// `FUN_8072DA80`, `0x8072DA80`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072da80_FUN_8072da80.c`.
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
pub unsafe fn fn_8072da80(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_8072dba0` at `0x8072DBA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dba0_FUN_8072dba0.c`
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
/// - Ghidra: `FUN_8072dba0` at `0x8072DBA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dba0_FUN_8072dba0.c`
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
pub unsafe fn fn_8072dba0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072dbd0` at `0x8072DBD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dbd0_FUN_8072dbd0.c`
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

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8072dbd0` at `0x8072DBD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072dbd0_FUN_8072dbd0.c`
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
pub unsafe fn fn_8072dbd0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Writes the actor's position/angles into `+0x7C` and copies them to the model.
///
/// # Original
/// - Ghidra: `FUN_8072D6C0` at `0x8072D6C0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8072d6c0_FUN_8072d6c0.c`
///
/// # Arguments
/// * `actor` - live object; position `+0xAC`, angles `+0x100`, model `+0x3F0`,
///   scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform through `0x80064AF0`/`0x801C0BD0`, applies the three
/// Euler angles and copies position/scale into the model holder.
///
/// # Safety
/// `actor` must be live and its model initialised.
///
/// # Confidence
/// high - this is the standard transform writer shape used throughout the file;
/// the class identity is `// unknown:`, but every call is literal.
pub unsafe fn fn_8072d6c0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).angle().x() as u16,
        DBaseActor::at(actor).angle().y() as u16,
        DBaseActor::at(actor).angle().z() as u16,
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle = crate::platform::GuestLocal::new( angles[0]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[1];
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);
    *angle = angles[2];
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, (angle.as_mut_ptr() as *mut u16) as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Loads `g3d/hikari.brres`, binds `hikari` and attaches its light clip.
///
/// # Original
/// `FUN_8072D7A0`, `0x8072D7A0`, 284 bytes,
/// `work/ghidra/rel-d_basesNP/export/8072d7a0_FUN_8072d7a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - light object; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clip `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `hikari` at priority `0x224`, creates the `hikari` clip, starts it
/// from the clip word at `+0x430`, applies the time at `0x807CD56C`, then
/// closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the BRRES/pane names and both animation calls are explicit.
pub unsafe fn fn_8072d7a0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_CA10u32),
        crate::platform::rel(0x8080_C9FCu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x8080_CA10u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A270, actor + 0x3EC, crate::platform::rel(0x8080_CA10u32));
    platform::write_u32(actor + 0x430, clip);
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_7420,
        actor + 0x430,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_7800,
        actor + 0x430,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_D56C)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}
