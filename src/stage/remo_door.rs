//! `daRemoDoor_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActorState, DBaseActor, DaRemoDoor};
use crate::game::bases::*;


// ---------------------------------------------------------------------------
// Wave 72 - `0x8072` bucket
//
// Four neighbouring actors that earlier waves left between their translated
// constructors:
//
// 1. `0x430`-byte actor (built by [`da_remo_door_c_class_init`], model loaded by
//    [`remo_door_load_model`]) - two "camera player holds up" guards and the two sound
//    cues that follow them (`0x28D` / `0x28E`).
// 2. `0x5F8`-byte `remo_lift_soroban` actor (built by [`class_init_80728bf0`]) - the
//    model/animation pass at `+0x430`/`+0x468`, the `change_mark_A` bind, the
//    per-player camera checks and the height accumulator `+0x5E4..+0x5F2`.
// 3. `0x438`-byte `obj_door` actor (built by [`da_remo_slide_door_c_class_init`]) - its release
//    wrapper and four state handlers.
// 4. `0x5A8`-byte actor (built by [`class_init_8072a8e0`]) - its release wrapper and
//    the rider-slot flag flip over the +0x584 records.
//
// `0x802DCBFC`, the unresolved indirect-jump stub that sits between the release
// wrapper and the constructor of each family, is left untranslated for the same
// reason as in waves 3 and 71: only the hidden `r12` this-adjust is observable.
// ---------------------------------------------------------------------------

/// Enters descriptor `0x808306D8` when the camera player holds "up".
///
/// # Original
/// - Ghidra: `FUN_80728550` at `0x80728550` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728550_FUN_80728550.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; interface object at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the camera's followed-player index `0x80429CA4` and that player's pad
/// record `0x80429F50[index + 1]`. When the index is below 4 and
/// `0x800B5C50(record)` leaves a signed halfword above `0x1FFF`, dispatches
/// virtual slot `+0x18` on `+0x394` with descriptor `0x808306D8`.
///
/// # Safety
/// The pad table `0x80429F50` and the interface object `+0x394` must be live.
///
/// # Confidence
/// medium - the guard, the table read and the dispatch are literal; the identity
/// of `0x800B5C50` and the meaning of the `0x1FFF` threshold are inferred.
pub unsafe fn da_remo_door_execute_state_open_ready(actor: usize) {
    // inferred: 0x80429CA4 is the index of the player the camera follows
    // (see the note in `game::stage`); the four-pointer pad array is
    // 0x80429F50.
    let index = platform::read_u32(0x8042_9CA4) as usize;
    if index < 4 {
        let pad = crate::game::layouts::RecDaRemoDoorExecuteStateOpenReadyBlock::at(platform::read_u32(0x8042_9F50) as usize).unk_4(index);
        // unknown: 0x800B5C50 returns a halfword that the guard compares; the
        // export loses the result register (`extraout_var`).
        let value = (abi_call1!(0x800B_5C50, pad) >> 16) as u16 as i16;
        if value > 0x1FFF {
            vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_06D8));
        }
    }
}

/// Queues sound cue `0x28D` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_807285d0` at `0x807285D0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807285d0_FUN_807285d0.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; position triple at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Packs the position with `0x8006A4B0` into a 16-byte stack record and calls
/// `0x80198C30(sound_manager, 0x28D, record, 0)`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - the cue id, the packer and the manager global are literal.
pub unsafe fn da_remo_door_initialize_state_open(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x28D,
        position.as_ptr() as u32,
        0
    );
}

/// Steps the halfword angle `+0x102` and enters descriptor `0x80830718` at the
/// clamp limit.
///
/// # Original
/// - Ghidra: `FUN_80728630` at `0x80728630` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728630_FUN_80728630.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; halfword angle at `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0x400` to `+0x102`, clamps any negative result to `-0x8000`, and when
/// the clamped value is exactly `-0x8000`, the camera player index is below 4
/// and `0x800B5C50(record)` leaves a halfword below `0x1001`, dispatches
/// descriptor `0x80830718` on `+0x394`.
///
/// # Safety
/// The pad table `0x80429F50` and the interface object `+0x394` must be live.
///
/// # Confidence
/// medium - the arithmetic, the clamp and both guards are literal; the role of
/// `0x800B5C50` is inferred.
pub unsafe fn da_remo_door_execute_state_open(actor: usize) {
    let mut angle = ((DBaseActor::at(actor).angle().y() as u16) as i16).wrapping_add(0x400);
    if angle < 0 {
        angle = -0x8000;
    }
    crate::game::layouts::RecDaRemoDoorExecuteStateOpenActor::at(actor as usize).set_angle( angle as u16);

    if angle == -0x8000 {
        let index = platform::read_u32(0x8042_9CA4) as usize;
        if index < 4 {
            let pad = crate::game::layouts::RecDaRemoDoorExecuteStateOpenBlock::at(platform::read_u32(0x8042_9F50) as usize).unk_4(index);
            // unknown: same halfword result as in da_remo_door_execute_state_open_ready.
            let value = (abi_call1!(0x800B_5C50, pad) >> 16) as u16 as i16;
            if value < 0x1001 {
                vmethod1(actor + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8083_0718));
            }
        }
    }
}

/// Queues sound cue `0x28E` at the actor position.
///
/// # Original
/// - Ghidra: `FUN_807286e0` at `0x807286E0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807286e0_FUN_807286e0.c`
///
/// # Arguments
/// * `actor` - live `0x430`-byte actor; position triple at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`da_remo_door_initialize_state_open`] with cue `0x28E`.
///
/// # Safety
/// The sound manager `0x80429D60` must be initialised.
///
/// # Confidence
/// high - body is byte-for-byte [`da_remo_door_initialize_state_open`] with a different cue id.
pub unsafe fn da_remo_door_finalize_state_close(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x28E,
        position.as_ptr() as u32,
        0
    );
}


/// Allocates and constructs a `daPropBlock_c` actor.
///
/// Requests `0x430` bytes from `0x801628C0`, runs the shared base constructor
/// `0x80066FC0` (Ghidra loses its `this`), installs vtable `0x8080B380` at
/// `+0x60`, initialises the model instance at `+0x3D0`, clears `+0x3EC`, and
/// builds the animation object at `+0x3F0`.
///
/// # Original
/// `FUN_80728260`, `0x80728260`, 100 bytes,
/// `work/ghidra/rel-d-basesNP/export/80728260_FUN_80728260.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory and calls `0x80066FC0`, `0x80069020`, `0x80169CD0`.
///
/// # Safety
/// The allocator `0x801628C0` must be initialised.
///
/// # Confidence
/// high - the size, vtable and field offsets are explicit.
pub unsafe fn da_remo_door_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x430) as usize;
    if actor != 0 {
        // observed: Ghidra prints `func_0x80066fc0()` with no argument; the
        // sibling constructors pass the new object as `this`.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DActorState::OFFSET_VPTR, crate::platform::rel(0x8080_B380));
        abi_call1!(0x8006_9020, actor + DaRemoDoor::OFFSET_UNK_3D0);
        DaRemoDoor::at(actor as usize).set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, actor + DaRemoDoor::OFFSET_UNK_3F0);
    }
    actor
}

/// Loads the `obj_door` model for a `daPropBlock_c` actor.
///
/// Creates the model instance at `+0x3D0`, loads
/// `g3d/obj_door.brres` through `0x800DF180`, binds the `obj_doorA` resource at
/// `+0x3EC`, builds the animation object at `+0x3F0`, and releases the loader.
///
/// # Original
/// `FUN_807282D0`, `0x807282D0`, 172 bytes,
/// `work/ghidra/rel-d-basesNP/export/807282d0_FUN_807282d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - live `daPropBlock_c` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x80169D90`,
/// `0x80064BF0`, `0x800690E0`; writes `+0x3EC` and the model/animation objects.
///
/// # Safety
/// `actor` and the main.dol resource manager at `0x8042A038` must be valid.
///
/// # Confidence
/// high - the string addresses (`0x8080B368`, `0x8080B354`, `0x8080B374`)
/// identify the `obj_door` model and `obj_doorA` resource.
pub unsafe fn remo_door_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaRemoDoor::OFFSET_UNK_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_B368u32),
        crate::platform::rel(0x8080_B354u32)
    );
    DaRemoDoor::at(actor).set_unk_3ec(resource);

    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = abi_call2!(0x8023_9E30, actor + DaRemoDoor::OFFSET_UNK_3EC, crate::platform::rel(0x8080_B374u32));
    abi_call6!(
        0x8016_9D90,
        actor + DaRemoDoor::OFFSET_UNK_3F0,
        binding.as_ptr() as u32,
        actor + DaRemoDoor::OFFSET_UNK_3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaRemoDoor::OFFSET_UNK_3F0);
    abi_call1!(0x8006_90E0, actor + DaRemoDoor::OFFSET_UNK_3D0);
}

/// Releases the `0x5F8`-byte `remo_lift_soroban` actor.
///
/// # Original
/// - Ghidra: `FUN_80728a70` at `0x80728A70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728a70_FUN_80728a70.c`
///
/// # Arguments
/// * `object` - actor to release, or zero.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// Runs the `0x8015F800` name destructor and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `object` must be zero or a live actor.
///
/// # Confidence
/// high - the guards and both calls are explicit; this is the registered
/// destructor shape of [`class_init_80728bf0`].
pub unsafe fn remo_lift_soroban_destruct(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80728b90` at `0x80728B90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728b90_FUN_80728b90.c`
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
/// - Ghidra: `FUN_80728b90` at `0x80728B90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728b90_FUN_80728b90.c`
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
pub unsafe fn call_interface_slot_18_80728b90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80728bc0` at `0x80728BC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728bc0_FUN_80728bc0.c`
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
/// - Ghidra: `FUN_80728bc0` at `0x80728BC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80728bc0_FUN_80728bc0.c`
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
pub unsafe fn call_interface_slot_24_80728bc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
