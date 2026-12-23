//! `daWireMove_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DActorState, DBaseActor, DaWireMove, MVec2};
use crate::game::bases::*;


/// Advances the y axis of the `0x568`-byte wire-fence actor.
///
/// # Original
/// `FUN_807560D0`, `0x807560D0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/807560d0_FUN_807560d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; y `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While the countdown [`wire_move_countdown_reached`] is non-zero, runs the sweep
/// [`wire_move_advance_sweep_axis`] on `+0xB0`, then adds the sequence step
/// [`wire_move_next_float_step`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the countdown gate and the two-axis updates are explicit; the C
/// drops the argument of `0x80755ED0` and the reconstruction passes `actor`.
pub unsafe fn da_wire_move_execute_state_udmove(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    if wire_move_countdown_reached(actor) != 0 {
        let value = wire_move_advance_sweep_axis(base_actor.pos().y() as f64, actor);
        base_actor.pos().set_y(value as f32);
    }
    let step = wire_move_next_float_step(actor);
    base_actor.pos().set_y((base_actor.pos().y() as f64 + step) as f32);
}

/// Advances the x axis of the `0x568`-byte wire-fence actor.
///
/// # Original
/// `FUN_80756160`, `0x80756160`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756160_FUN_80756160.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; x `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`da_wire_move_execute_state_udmove`] but updates `+0xAC`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the body mirrors `FUN_807560D0` exactly.
pub unsafe fn da_wire_move_execute_state_lrmove(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    if wire_move_countdown_reached(actor) != 0 {
        let value = wire_move_advance_sweep_axis(base_actor.pos().x() as f64, actor);
        base_actor.pos().set_x(value as f32);
    }
    let step = wire_move_next_float_step(actor);
    base_actor.pos().set_x((base_actor.pos().x() as f64 + step) as f32);
}


/// Registers the three `daWireMove_c` states.
///
/// After linking the `StateID_Wait`, `StateID_Udmove` and `StateID_Lrmove`
/// descriptors it copies sixteen words from the data block at `0x807CE960`
/// into the BSS area `0x80832200..0x80832260` (four rows with gaps).
///
/// # Original
/// `FUN_80756240`, `0x80756240`, 828 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756240_FUN_80756240.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds three state-name objects, then copies the sixteen configuration
/// words. The `0x802DCD70`/`0x802DCDBC` save/restore thunk is omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - the state table and every copied word are explicit.
pub unsafe fn da_wire_move_register_states() {
    register_state_desc(
        crate::platform::rel(0x8083_2150),
        crate::platform::rel(0x8081_3924),
        crate::platform::rel(0x8081_3980),
        crate::platform::rel(0x8081_38B8),
        crate::platform::rel(0x8075_6580),
        crate::platform::rel(0x8083_2140),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2190),
        crate::platform::rel(0x8081_3940),
        crate::platform::rel(0x8081_3980),
        crate::platform::rel(0x8081_38DC),
        crate::platform::rel(0x8075_6580),
        crate::platform::rel(0x8083_2180),
    );
    register_state_desc(
        crate::platform::rel(0x8083_21D0),
        crate::platform::rel(0x8081_3960),
        crate::platform::rel(0x8081_3980),
        crate::platform::rel(0x8081_3900),
        crate::platform::rel(0x8075_6580),
        crate::platform::rel(0x8083_21C0),
    );
    // observed: sixteen word copies; the unwritten words in between are left
    // untouched by the original.
    platform::write_u32(crate::platform::rel(0x8083_2200), platform::read_u32(crate::platform::rel(0x807C_E960)));
    platform::write_u32(crate::platform::rel(0x8083_2204), platform::read_u32(crate::platform::rel(0x807C_E964)));
    platform::write_u32(crate::platform::rel(0x8083_2208), platform::read_u32(crate::platform::rel(0x807C_E968)));
    platform::write_u32(crate::platform::rel(0x8083_220C), platform::read_u32(crate::platform::rel(0x807C_E96C)));
    platform::write_u32(crate::platform::rel(0x8083_221C), platform::read_u32(crate::platform::rel(0x807C_E960)));
    platform::write_u32(crate::platform::rel(0x8083_2220), platform::read_u32(crate::platform::rel(0x807C_E970)));
    platform::write_u32(crate::platform::rel(0x8083_2224), platform::read_u32(crate::platform::rel(0x807C_E968)));
    platform::write_u32(crate::platform::rel(0x8083_2228), platform::read_u32(crate::platform::rel(0x807C_E974)));
    platform::write_u32(crate::platform::rel(0x8083_2238), platform::read_u32(crate::platform::rel(0x807C_E960)));
    platform::write_u32(crate::platform::rel(0x8083_223C), platform::read_u32(crate::platform::rel(0x807C_E978)));
    platform::write_u32(crate::platform::rel(0x8083_2240), platform::read_u32(crate::platform::rel(0x807C_E968)));
    platform::write_u32(crate::platform::rel(0x8083_2244), platform::read_u32(crate::platform::rel(0x807C_E97C)));
    platform::write_u32(crate::platform::rel(0x8083_2254), platform::read_u32(crate::platform::rel(0x807C_E980)));
    platform::write_u32(crate::platform::rel(0x8083_2258), platform::read_u32(crate::platform::rel(0x807C_E964)));
    platform::write_u32(crate::platform::rel(0x8083_225C), platform::read_u32(crate::platform::rel(0x807C_E984)));
    platform::write_u32(crate::platform::rel(0x8083_2260), platform::read_u32(crate::platform::rel(0x807C_E96C)));
}

/// Destroys one registered `daWireMove_c` state object.
///
/// # Original
/// `FUN_80756580`, `0x80756580`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80756580_FUN_80756580.c`.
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
pub unsafe fn da_wire_move_state_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates and constructs the `0x568`-byte `kanaami2` actor.
///
/// # Original
/// `FUN_80755950`, `0x80755950`, 108 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755950_FUN_80755950.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation fails.
///
/// # Side effects
/// Runs the shared base constructor, installs vtable `0x808137D8`, initialises
/// interface `+0x3D0`, clears `+0x3EC`, initialises model `+0x3F0` and clip
/// `+0x430`.
///
/// # Safety
/// The heap and shared actor constructor must be ready.
///
/// # Confidence
/// high - the allocation, vtable and four initialisers are explicit; the
/// `kanaami2` role is `// inferred:` from [`wire_move_load_model`].
pub unsafe fn da_wire_move_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x568) as usize;
    if object != 0 {
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DActorState::OFFSET_VPTR, crate::platform::rel(0x8081_37D8));
        abi_call1!(0x8006_9020, object + DaWireMove::OFFSET_UNK_3D0);
        DaWireMove::at(object as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, object + DaWireMove::OFFSET_UNK_3F0);
        abi_call1!(0x8007_F7A0, object + DaWireMove::OFFSET_UNK_430);
    }
    object
}

/// Resets the `0x568`-byte `kanaami2` model and returns `1`.
///
/// # Original
/// `FUN_80755D00`, `0x80755D00`, 40 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755d00_FUN_80755d00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; model `+0x430`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x8007F950` on `+0x430`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - single call and constant return.
pub unsafe fn wire_move_reset_model(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaWireMove::OFFSET_UNK_430);
    1
}

/// Loads `g3d/kanaami2.brres` and binds its variant pane.
///
/// # Original
/// `FUN_80755D30`, `0x80755D30`, 184 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755d30_FUN_80755d30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte [`da_wire_move_c_class_init`] object; variant `+0x560`,
///   interface `+0x3D0`, resource `+0x3EC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens accessor `+0x3D0` at priority `0x20`, loads the BRRES, reads the
/// pane-name pointer from the table at `0x808137A8` with the `+0x560` variant,
/// binds it at priority `0x20`, finalises the model and closes the accessor.
///
/// # Safety
/// `actor` must be live; `+0x560` must index the four-entry pane table.
///
/// # Confidence
/// high - the table lookup and every call are explicit.
pub unsafe fn wire_move_load_model(actor: usize) {
    let wire_move = DaWireMove::at(actor);
    abi_call5!(
        0x8006_90C0,
        actor + DaWireMove::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_37CCu32),
        crate::platform::rel(0x8081_37B8u32)
    );
    wire_move.set_unk_3ec(resource);

    let variant = wire_move.unk_560() as usize;
    let pane = crate::game::layouts::RecWireMoveLoadModelBlock::at(crate::platform::rel(0x8081_37A8)).unk_0(variant);
    let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + DaWireMove::OFFSET_UNK_3EC, pane)]);
    abi_call6!(
        0x8016_9D90,
        actor + DaWireMove::OFFSET_UNK_3F0,
        binding.as_mut_ptr() as u32,
        actor + DaWireMove::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaWireMove::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaWireMove::OFFSET_UNK_3D0);
}

/// Copies the `0x568`-byte `kanaami2` transform into its model.
///
/// # Original
/// `FUN_80755DF0`, `0x80755DF0`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755df0_FUN_80755df0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; position `+0xAC..+0xB4`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, scale `+0xDC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the position/angle pair with `0x80064AF0`, builds the matrix,
/// applies the three angles, copies the matrix and scale into the model and
/// enables it.
///
/// # Safety
/// `actor` must be live and the model initialised.
///
/// # Confidence
/// high - the matrix, angle and scale calls are all explicit.
pub unsafe fn wire_move_copy_transform_to_model(actor: usize) {
    let base_actor = DBaseActor::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        (base_actor.angle().x() as u16),
        (base_actor.angle().y() as u16),
        (base_actor.angle().z() as u16),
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

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaWireMove::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaWireMove::OFFSET_UNK_3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DaWireMove::OFFSET_UNK_3F0, 0);
}

/// Decrements the `+0x548` countdown and reports whether it reached zero.
///
/// # Original
/// `FUN_80755ED0`, `0x80755ED0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755ed0_FUN_80755ed0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; countdown `+0x548`.
///
/// # Returns
/// `1` when the stored value is zero, otherwise `0`.
///
/// # Side effects
/// Decrements `+0x548` once when it is non-zero.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the guarded decrement and the two returns are explicit.
pub unsafe fn wire_move_countdown_reached(actor: usize) -> u32 {
    let wire_move = DaWireMove::at(actor);
    let mut value = wire_move.unk_548();
    if value != 0 {
        value -= 1;
        wire_move.set_unk_548(value);
    }
    if value == 0 {
        1
    } else {
        0
    }
}

/// Returns the next value from the five-step float sequence at `+0x554`.
///
/// # Original
/// `FUN_80755F00`, `0x80755F00`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755f00_FUN_80755f00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - the `0x568`-byte actor; phase index `+0x554`, selector
///   `+0x54C`.
///
/// # Returns
/// The selected float constant, promoted to `f64` as in the C.
///
/// # Side effects
/// Advances `+0x554`; after the fifth entry it wraps back to `0`. An index of
/// `0` returns `0x807CE920` without touching the state.
///
/// # Safety
/// `actor` must be live and `+0x554` in `0..=5`.
///
/// # Confidence
/// high - both tables and the wrap-around are explicit.
pub unsafe fn wire_move_next_float_step(actor: usize) -> f64 {
    let wire_move = DaWireMove::at(actor);
    let index = wire_move.unk_554();
    if index == 0 {
        return platform::read_f32(crate::platform::rel(0x807C_E920)) as f64;
    }

    let table = if wire_move.unk_54c() == 0 {
        crate::platform::rel(0x807C_E938)
    } else {
        crate::platform::rel(0x807C_E948)
    };
    let value = platform::read_f32(table + ((index - 1) * 4) as usize);

    let next = index + 1;
    wire_move.set_unk_554(next);
    if next < 5 {
        value as f64
    } else {
        wire_move.set_unk_554(0);
        value as f64
    }
}

/// Advances one axis through the clamped wire-fence sweep.
///
/// # Original
/// `FUN_80755F70`, `0x80755F70`, 216 bytes,
/// `work/ghidra/rel-d_basesNP/export/80755f70_FUN_80755f70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `input` - current axis coordinate.
/// * `actor` - the `0x568`-byte actor; direction `+0x348`, speed `+0x544`,
///   countdown `+0x548`, selector `+0x54C`, index `+0x554`, limits
///   `+0x538`/`+0x53C`.
///
/// # Returns
/// The next coordinate, or the hit limit when the sweep reverses.
///
/// # Side effects
/// Advances and clamps `+0x544`; on reaching a limit it flips `+0x348`, stores
/// the limit in `+0x54C`, reloads the step timer (`+0x548 = 0x1E`) and resets
/// the sequence index `+0x554` to `1`.
///
/// # Safety
/// `actor` must be live and `+0x348` in `0..=1`.
///
/// # Confidence
/// high - the clamp, the two limit branches and the four resets are explicit.
pub unsafe fn wire_move_advance_sweep_axis(input: f64, actor: usize) -> f64 {
    let wire_move = DaWireMove::at(actor);
    let actor_view = DActor::at(actor);
    let limit = platform::read_f32(crate::platform::rel(0x807C_E95C));
    let mut phase = wire_move.unk_544() + platform::read_f32(crate::platform::rel(0x807C_E958));
    wire_move.set_unk_544(phase);
    if limit <= phase {
        phase = limit;
        wire_move.set_unk_544(phase);
    }

    let direction = actor_view.facing() as u32;
    let mut value = wire_move.unk_544() as f64;
    if direction == 1 {
        value = -value;
    }
    let candidate = (input + value) as f32 as f64;

    let mut boundary = actor + DaWireMove::OFFSET_UNK_538;
    let mut hit = false;
    if direction == 0 {
        if (MVec2::at(boundary).x() as f64) <= candidate {
            wire_move.set_unk_54c(0);
            hit = true;
            actor_view.set_facing(1);
        }
    } else {
        if direction == 1 {
            boundary += 4;
        }
        if candidate <= MVec2::at(boundary).x() as f64 {
            wire_move.set_unk_54c(direction as i32);
            hit = true;
            actor_view.set_facing(0);
        }
    }

    if hit {
        wire_move.set_unk_554(1);
        wire_move.set_unk_544(platform::read_f32(crate::platform::rel(0x807C_E920)));
        wire_move.set_unk_548(0x1E);
        return MVec2::at(boundary).x() as f64;
    }
    candidate
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807566a0` at `0x807566A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807566a0_FUN_807566a0.c`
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
/// - Ghidra: `FUN_807566a0` at `0x807566A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807566a0_FUN_807566a0.c`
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
pub unsafe fn call_interface_slot_18_807566a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807566d0` at `0x807566D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807566d0_FUN_807566d0.c`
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
/// - Ghidra: `FUN_807566d0` at `0x807566D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807566d0_FUN_807566d0.c`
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
pub unsafe fn call_interface_slot_24_807566d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
