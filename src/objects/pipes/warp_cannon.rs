//! `daWarpCannon_c`: 27 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8074eff0Character, ActUnk8074eff0CharacterAddress};
use crate::game::bases::*;
use crate::game::layouts::{Unk80429E00};
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaWarpCannon};
use crate::game::layouts::{DBg, DBgParameter, DaPlBase, DaWarpCannonPart};
use crate::game::layouts::{FBase};


/// Triggers the warp-cannon all-players event.
///
/// # Original
/// `FUN_8074FA80`, `0x8074FA80`, 160 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fa80_FUN_8074fa80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; interface `+0x394`, player mask `+0x6A4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the required player count at `0x80429CA0` is positive and
/// [`count_warp_cannon_players_8074f580`] reaches it, copies the saved state word, stores the effect
/// id/time to the global state at `0x80429DD0`, and triggers virtual event
/// `0x80831AF8`.
///
/// # Safety
/// `actor` must be live and the global manager pointers initialised.
///
/// # Confidence
/// high - the threshold, three global writes and event address are explicit;
/// the pointer/value split of the two `0x80429xxx` globals is `// inferred:`
/// from the C's pointer arithmetic.
pub unsafe fn execute_state_wait_8074fa80(actor: usize) {
    let required = platform::read_i32(0x8042_9CA0);
    if required > 0 && crate::platform::in_frame(crate::platform::rel(0x8074_F580u32), || count_warp_cannon_players_8074f580(actor)) >= required as u32 {
        let manager = platform::read_u32(0x8042_9E00) as usize;
        Unk80429E00::at(manager).set_unk_58(DBgParameter::at(manager).x().to_bits());

        let state = platform::read_u32(0x8042_9DD0) as usize;
        DBg::at(state).set_unk_90114(0x0E);
        DBg::at(state).set_unk_90110(platform::read_u32(crate::platform::rel(0x807C_E6C8)));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1AF8));
    }
}

/// Plays warp-cannon sound effect `0x29D` at the actor position.
///
/// # Original
/// `FUN_8074FB70`, `0x8074FB70`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fb70_FUN_8074fb70.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position to a stack vector and calls `0x80198C30` with sound id
/// `0x29D` through the audio manager at `0x80429D60`.
///
/// # Safety
/// `actor` must be live and the audio manager initialised.
///
/// # Confidence
/// high - the position copy and all four sound arguments are explicit.
pub unsafe fn initialize_state_cannon_up(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x29D,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Starts the first warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FC20`, `0x8074FC20`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fc20_FUN_8074fc20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the render state with nine constants and sets the countdown to
/// `0x20`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the nine-argument call and the countdown store are explicit.
pub unsafe fn initialize_state_body_roll_wait(actor: usize) {
    call_u32x9(
        0x800D_F860,
        (actor + 0x664) as u32,
        0x100,
        4,
        0x10,
        0x200,
        0,
        0x100,
        0x10,
        0x10,
    );
    DaWarpCannon::at(actor).set_unk_6a5(0x20);
}

/// Advances the first warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FC90`, `0x8074FC90`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fc90_FUN_8074fc90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, angle `+0x6A2`,
///   countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the current angle, decrements the countdown and, when it reaches zero,
/// triggers virtual event `0x80831BB8`.
///
/// # Safety
/// `actor` must be live and its interface table valid.
///
/// # Confidence
/// high - the angle read, countdown and event address are explicit.
pub unsafe fn execute_state_body_roll_wait(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as u16;
    DaWarpCannon::at(actor).set_unk_6a2(angle);
    let countdown = DaWarpCannon::at(actor).unk_6a5().wrapping_sub(1);
    DaWarpCannon::at(actor).set_unk_6a5(countdown);
    if countdown == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1BB8));
    }
}

/// Plays warp-cannon sound effect `0x29E` at the actor position.
///
/// # Original
/// `FUN_8074FD00`, `0x8074FD00`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fd00_FUN_8074fd00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position and calls `0x80198C30` with sound id `0x29E`.
///
/// # Safety
/// `actor` must be live and the audio manager initialised.
///
/// # Confidence
/// high - identical shape to [`initialize_state_cannon_up`] with a different sound id.
pub unsafe fn initialize_state_body_roll(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x29E,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Advances the second warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FD60`, `0x8074FD60`, 140 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fd60_FUN_8074fd60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; angle `+0x6A0`, render state `+0x6A2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the angle by `+0x4000` through `0x8015F4F0`, clamps the resulting
/// halfword to `0xE000`, stores it and triggers virtual event `0x80831BF8`
/// when the clamp fires.
///
/// # Safety
/// `actor` must be live and its interface table valid.
///
/// # Confidence
/// high - the unsigned mask, `0x200` step and clamp constant are explicit.
pub unsafe fn execute_state_body_roll(actor: usize) {
    abi_call3!(0x8015_F4F0, actor + DaWarpCannon::OFFSET_UNK_6A2, 0x4000, 0x93);

    let base = DaWarpCannon::at(actor).unk_6a0() as i32 as u32;
    let mut value = (base.wrapping_add(0x4000) & 0xFFFF).wrapping_add(0x200);
    let clamped = value > 0xDFFF;
    if clamped {
        value = 0xE000;
    }
    DaWarpCannon::at(actor).set_unk_6a0(((value as u16).wrapping_sub(0x4000)) as i16);
    if clamped {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1BF8));
    }
}

/// Starts the third warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FDF0`, `0x8074FDF0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fdf0_FUN_8074fdf0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the render state with the second constant set and sets the
/// countdown to `0x20`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the nine-argument call and countdown store are explicit.
pub unsafe fn initialize_state_gun_up_wait(actor: usize) {
    call_u32x9(
        0x800D_F860,
        (actor + 0x664) as u32,
        0x200,
        4,
        0x20,
        0x200,
        0,
        0x200,
        0x10,
        0x10,
    );
    DaWarpCannon::at(actor).set_unk_6a5(0x20);
}

/// Advances the third warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FE60`, `0x8074FE60`, 104 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fe60_FUN_8074fe60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, angle `+0x6A0`,
///   countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the render angle, subtracts `0x6000`, decrements the countdown and
/// triggers virtual event `0x80831C38` when it reaches zero.
///
/// # Safety
/// `actor` must be live and its interface table valid.
///
/// # Confidence
/// high - the halfword wrap and event address are explicit.
pub unsafe fn execute_state_gun_up_wait(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as u16;
    DaWarpCannon::at(actor).set_unk_6a0((angle.wrapping_sub(0x6000)) as i16);
    let countdown = DaWarpCannon::at(actor).unk_6a5().wrapping_sub(1);
    DaWarpCannon::at(actor).set_unk_6a5(countdown);
    if countdown == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1C38));
    }
}

/// Plays warp-cannon sound effect `0x29F` at the actor position.
///
/// # Original
/// `FUN_8074FED0`, `0x8074FED0`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074fed0_FUN_8074fed0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the position and calls `0x80198C30` with sound id `0x29F`.
///
/// # Safety
/// `actor` must be live and the audio manager initialised.
///
/// # Confidence
/// high - identical shape to [`initialize_state_cannon_up`] with a different sound id.
pub unsafe fn initialize_state_gun_up(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x29F,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Advances the fourth warp-cannon effect phase angle.
///
/// # Original
/// `FUN_8074FF30`, `0x8074FF30`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ff30_FUN_8074ff30.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; angle `+0x6A2`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the angle by `0x2000` with a `0x100` limit through `0x8015F4F0`;
/// a non-zero result triggers virtual event `0x80831C78`.
///
/// # Safety
/// `actor` must be live and its interface table valid.
///
/// # Confidence
/// high - the step, limit and event address are explicit.
pub unsafe fn execute_state_gun_up(actor: usize) {
    if abi_call3!(0x8015_F4F0, actor + DaWarpCannon::OFFSET_UNK_6A2, 0x2000, 0x100) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1C78));
    }
}

/// Starts the fifth warp-cannon effect phase.
///
/// # Original
/// `FUN_8074FF90`, `0x8074FF90`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074ff90_FUN_8074ff90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the render state with the third constant set and sets the
/// countdown to `0x20`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the nine-argument call and countdown store are explicit.
pub unsafe fn initialize_state_shoot_wait(actor: usize) {
    call_u32x9(
        0x800D_F860,
        (actor + 0x664) as u32,
        0x100,
        4,
        0x20,
        0x100,
        0,
        0x100,
        0x10,
        0x10,
    );
    DaWarpCannon::at(actor).set_unk_6a5(0x20);
}

/// Advances the warp-cannon's render angle by a quarter turn and counts down
/// its re-fire delay.
///
/// `// observed:` the neighbouring [`execute_state_body_roll_wait`] stores the angle from
/// `0x800DF890` unchanged; this handler adds `0x2000` (a quarter turn in the
/// 16-bit angle unit) before the store.
///
/// # Original
/// - Ghidra: `FUN_80750000` at `0x80750000` (104 bytes)
/// - Symbol: `daWarpCannon_c::executeState_ShootWait()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750000_FUN_80750000.c`
///
/// # Arguments
/// * `actor` - warp-cannon object; render state `+0x664`, output angle `+0x6A2`,
///   countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `+0x6A2` halfword and the `+0x6A5` byte; when the countdown hits
/// zero it triggers interface event `0x80831CB8` through virtual `+0x18` of the
/// object at `+0x394`.
///
/// # Safety
/// `actor` must be a live warp cannon and `+0x394` a valid interface object.
///
/// # Confidence
/// high - the angle read, the `+0x2000` bias, the countdown and the event
/// address are all literal.
pub unsafe fn execute_state_shoot_wait(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as i16;
    DaWarpCannon::at(actor).set_unk_6a2(angle.wrapping_add(0x2000) as u16);
    let countdown = DaWarpCannon::at(actor).unk_6a5().wrapping_sub(1);
    DaWarpCannon::at(actor).set_unk_6a5(countdown);
    if countdown == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1CB8));
    }
}

/// Interpolates two view/manager floats and counts down the same re-fire delay.
///
/// `// inferred:` `0x80429E00` is the camera view (its `+0x58` is a view
/// parameter) and `0x80429DD0` is the world manager (its `+0x90110` is a scene
/// parameter); both fields are read, passed through the four-float blend helper
/// `0x8015F140` and written back.
///
/// # Original
/// - Ghidra: `FUN_80750090` at `0x80750090` (228 bytes)
/// - Symbol: `daWarpCannon_c::executeState_Scroll()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750090_FUN_80750090.c`
///
/// # Arguments
/// * `actor` - warp-cannon object; countdown `+0x6A5`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `scene + 0x58`, `world + 0x90110`, decrements `+0x6A5` and, at zero,
/// triggers interface event `0x80831CF8`.
///
/// # Safety
/// Both globals must point at live structures and `+0x394` must be a valid
/// interface object.
///
/// # Confidence
/// medium - the two blends and the countdown are literal; the two global field
/// roles are inferred from their neighbouring uses.
pub unsafe fn execute_state_scroll(actor: usize) {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let mut scene_value = crate::platform::GuestLocal::new( Unk80429E00::at(scene).unk_58());
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(crate::platform::rel(0x807C_E758)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        platform::read_f32(crate::platform::rel(0x807C_E760)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        ((scene_value.as_mut_ptr() as *mut u32)) as u32,
    );
    Unk80429E00::at(scene).set_unk_58(*scene_value);

    let world = platform::read_u32(0x8042_9DD0) as usize;
    let mut world_value = crate::platform::GuestLocal::new( DBg::at(world).unk_90110());
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(crate::platform::rel(0x807C_E700)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        platform::read_f32(crate::platform::rel(0x807C_E764)),
        platform::read_f32(crate::platform::rel(0x807C_E768)),
        ((world_value.as_mut_ptr() as *mut u32)) as u32,
    );
    DBg::at(world).set_unk_90110(*world_value);

    let countdown = DaWarpCannon::at(actor).unk_6a5().wrapping_sub(1);
    DaWarpCannon::at(actor).set_unk_6a5(countdown);
    if countdown == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1CF8));
    }
}

/// Attaches the warp-cannon's model animation and runs the model tail.
///
/// # Original
/// - Ghidra: `FUN_80750180` at `0x80750180` (124 bytes)
/// - Symbol: `daWarpCannon_c::initializeState_Shoot()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750180_FUN_80750180.c`
///
/// # Arguments
/// * `actor` - warp-cannon object; resource holder `+0x3EC`, model `+0x3F0`,
///   clip block `+0x430`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the name at `0x80812370`, binds it as a one-element clip, applies
/// the rate from `0x807CE6C8`, starts the clip with `0x807CE700`, then calls
/// `0x8074F600(actor)`.
///
/// # Safety
/// `actor` must be live and the animation system initialised.
///
/// # Confidence
/// medium - the call sequence and all offsets are literal; the name at
/// `0x80812370` and the role of `0x8074F600` are not named by the export.
pub unsafe fn initialize_state_shoot(actor: usize) {
    let mut resource = crate::platform::GuestLocal::new( [0u32; 1]);
    resource[0] = abi_call2!(0x8023_A0B0, actor + DaWarpCannon::OFFSET_UNK_3EC, crate::platform::rel(0x8081_2370u32));
    abi_call4!(
        0x8016_51F0,
        actor + 0x430,
        actor + 0x3F0,
        resource.as_ptr() as u32,
        1
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_E6C8)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_E700)),
        (actor + 0x430) as u32,
    );
    // unknown: 0x8074F600 is the model tail shared with the warp-cannon family.
    abi_call1!(crate::platform::rel(0x8074_F600), actor);
}


/// Destroys the warp-cannon object: releases every sub-object and frees it.
///
/// # Original
/// - Ghidra: `FUN_80750220` at `0x80750220` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750220_FUN_80750220.c`
///
/// # Arguments
/// * `actor` - live warp-cannon object.
/// * `free_count` - when greater than zero the object memory is freed with
///   `0x80162920`.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Releases `+0x580`, `+0x49C`, `+0x468`, `+0x430` (when non-null), `+0x3F0`,
/// `+0x3D0`, runs `0x800671B0(actor, 0)` and optionally frees the object.
///
/// # Safety
/// `actor` must be null or a fully constructed warp cannon.
///
/// # Confidence
/// high - the null guard, the seven releases and the free are literal.
pub unsafe fn destroy_warp_cannon_80750220(actor: usize, free_count: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8007_F810, actor + 0x580, 0xFFFF_FFFF);
        abi_call2!(0x8007_F810, actor + 0x49C, 0xFFFF_FFFF);
        abi_call2!(0x8016_6A70, actor + 0x468, 0xFFFF_FFFF);
        if (actor as u32).wrapping_add(0x430) != 0 {
            abi_call2!(0x8016_8D80, actor + 0x430, 0);
        }
        abi_call2!(0x8016_9D20, actor + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free_count > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Releases one object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80750A70` at `0x80750A70` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750a70_FUN_80750a70.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free_count` - when greater than zero the memory is freed.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and, when asked, `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live object with a `0x8015F800`-compatible
/// destructor.
///
/// # Confidence
/// high - the guard and both calls are literal; the body is byte-identical to
/// [`water_bubble_parent_release_object`] and [`destroy_state_id_80751f80`].
pub unsafe fn destroy_state_id_80750a70(object: usize, free_count: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free_count > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80750b90` at `0x80750B90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750b90_FUN_80750b90.c`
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
pub unsafe fn call_interface_slot_18_80750b90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80750bc0` at `0x80750BC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80750bc0_FUN_80750bc0.c`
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
pub unsafe fn call_interface_slot_24_80750bc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Captures a player standing on the warp cannon.
///
/// # Original
/// `FUN_8074F0D0`, `0x8074F0D0`, 208 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f0d0_FUN_8074f0d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; position `+0xAC..+0xB4`, offset
///   `+0x678..+0x680`.
/// * `target` - player object; state byte `+0x38C`, player data `+0xEA4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the player is in state `1`, has live player data and passes
/// [`test_warp_cannon_capture_8074f410`], probes `0x8013F9E0` at the cannon position plus its offset.
/// On a hit it reads the player's character id through virtual slot `+0x6C`
/// and sets the corresponding mask bit with [`set_player_bit_in_mask_6a4_8074f550`].
///
/// # Safety
/// Both objects must be live and their vtables valid.
///
/// # Confidence
/// high - the condition chain, probe point and mask update are explicit; the
/// role of the vtable call is `// inferred:` from its use as a character id.
pub unsafe fn capture_warp_cannon_player_8074f0d0(actor: usize, target: usize) {
    if DActor::at(target).kind() == 1
        && abi_call1!(0x8005_E500, target + 0xEA4) != 0
        && crate::platform::in_frame(crate::platform::rel(0x8074_F410u32), || test_warp_cannon_capture_8074f410(actor, target)) != 0
    {
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).pos().x() + DaWarpCannon::at(actor).unk_678(),
            DBaseActor::at(actor).pos().y() + DaWarpCannon::at(actor).unk_67c(),
            DBaseActor::at(actor).pos().z() + DaWarpCannon::at(actor).unk_680(),
        ]);
        if abi_call3!(0x8013_F9E0, target, position.as_mut_ptr() as u32, 2) != 0 {
            // observed: the returned pointer is dereferenced as a character id.
            let character = actor_method0(target, 0x6C) as usize;
            set_player_bit_in_mask_6a4_8074f550(actor, ActUnk8074eff0Character::at(character).unk_0() as u32);
        }
    }
}

/// Loads `g3d/warp_cannon.brres` with its clip and two panes.
///
/// # Original
/// `FUN_8074F1A0`, `0x8074F1A0`, 436 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f1a0_FUN_8074f1a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `start_time` - clip start time, passed in `f1`.
/// * `end_time` - clip end time, passed in `f2`.
/// * `actor` - warp-cannon object; accessor `+0x3D0`, resource `+0x3EC`,
///   model `+0x3F0`, clip `+0x430`, pane group `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads the BRRES, binds `warp_cannon` at priority `0x23`, attaches the
/// unnamed clip at `0x80812370`, builds the `language`/`number` panes, applies
/// both times to the animation and closes the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - every string, pane, priority and call is explicit; Ghidra prints the
/// first two arguments as `undefined8` because they are unprototyped floats, so
/// they are modelled as `f32` and documented as `// inferred:`.
pub unsafe fn load_warp_cannon_resources_8074f1a0(start_time: f32, end_time: f32, actor: usize) {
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
        crate::platform::rel(0x8081_2364u32),
        crate::platform::rel(0x8081_234Cu32)
    );
    DaWarpCannon::at(actor).set_unk_3ec(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaWarpCannon::OFFSET_UNK_3EC, crate::platform::rel(0x8081_2364u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A0B0, actor + DaWarpCannon::OFFSET_UNK_3EC, crate::platform::rel(0x8081_2370u32));
    let mut clip_model = crate::platform::GuestLocal::new( [model]);
    let mut clip_value = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + 0x430,
        clip_model.as_mut_ptr() as u32,
        clip_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0
    );

    let language = abi_call2!(0x8023_A200, actor + DaWarpCannon::OFFSET_UNK_3EC, crate::platform::rel(0x8081_2378u32));
    let mut language_model = crate::platform::GuestLocal::new( [model]);
    let mut language_value = crate::platform::GuestLocal::new( [language]);
    abi_call6!(
        0x8016_6830,
        actor + 0x468,
        language_model.as_mut_ptr() as u32,
        language_value.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        2
    );
    let mut language_slot = crate::platform::GuestLocal::new( [language]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x468,
        actor + 0x3F0,
        language_slot.as_mut_ptr() as u32,
        0,
        1
    );

    let number = abi_call2!(0x8023_A200, actor + DaWarpCannon::OFFSET_UNK_3EC, crate::platform::rel(0x8081_2384u32));
    let mut number_slot = crate::platform::GuestLocal::new( [number]);
    abi_call5!(
        0x8016_6BD0,
        actor + 0x468,
        actor + 0x3F0,
        number_slot.as_mut_ptr() as u32,
        1,
        1
    );
    vmethod1(actor + 0x3F0, 0x18, (actor + 0x468) as u32);

    call_f32_u32x2(0x8016_6EF0, start_time, (actor + 0x468) as u32, 0);
    call_f32_u32x2(0x8016_6EF0, end_time, (actor + 0x468) as u32, 1);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Copies the warp-cannon actor transform into its model.
///
/// # Original
/// `FUN_8074F360`, `0x8074F360`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f360_FUN_8074f360.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   scale `+0xDC`, model `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the matrix from the position and copies it, the scale and the
/// enable flag into the model.
///
/// # Safety
/// `actor` must be live and the NW4R model initialised.
///
/// # Confidence
/// high - all four calls and every field are explicit.
pub unsafe fn update_warp_cannon_transform_8074f360(actor: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
}

/// Tests whether a player can be captured by the warp cannon.
///
/// # Original
/// `FUN_8074F410`, `0x8074F410`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f410_FUN_8074f410.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; interface `+0x394`, player mask `+0x6A4`,
///   position `+0xAC`.
/// * `target` - player object; state byte `+0x38C`, character data `+0x1090`,
///   position `+0xAC`.
///
/// # Returns
/// `1` when the player is inside the horizontal capture window and its mask
/// bit is clear; `0` otherwise.
///
/// # Side effects
/// Calls interface virtuals `+0x28` and `+0x14`; no writes.
///
/// # Safety
/// Both objects must be live and the vtables valid.
///
/// # Confidence
/// high - the nonzero test, mask test and both position comparisons are kept
/// exactly as written; the interface role is `// inferred:` from its vtable.
pub unsafe fn test_warp_cannon_capture_8074f410(actor: usize, target: usize) -> u32 {
    let interface = vmethod0(actor + 0x394, 0x28) as usize;
    let result = vmethod1(interface, 0x14, crate::platform::rel(0x8083_1AB8));
    // observed: `(int)(-v | v) < 0` is the compiler's `v != 0` test.
    if result != 0 {
        if DActor::at(target).kind() == 1 {
            // observed: the virtual call returns a pointer to the character id.
            let character_address = actor_method0(target, 0x6C) as usize;
            let character = ActUnk8074eff0CharacterAddress::at(character_address).unk_0() as i8 as i32;
            if (character as u32) < 4 {
                if (DaWarpCannon::at(actor).unk_6a4() & (1u8 << (character as u32))) == 0 {
                    let mut range = platform::read_f32(crate::platform::rel(0x807C_E708));
                    if DaPlBase::at(target).powerup() as i32 == 3 {
                        range = platform::read_f32(crate::platform::rel(0x807C_E704));
                    }
                    let actor_x = DBaseActor::at(actor).pos().x();
                    let target_x = DBaseActor::at(target).pos().x();
                    let reach = platform::read_f32(crate::platform::rel(0x807C_E70C));
                    // observed: both `cror` tests must hold, so a NaN leaves with `0`.
                    if !(range + target_x <= reach + actor_x)
                        || !(target_x - range >= actor_x - reach)
                    {
                        return 0;
                    }
                    return 1;
                }
            }
        }
    }
    0
}

/// Sets one bit in the warp-cannon player mask.
///
/// # Original
/// `FUN_8074F550`, `0x8074F550`, 36 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f550_FUN_8074f550.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; mask byte `+0x6A4`.
/// * `index` - player slot `0..3`; larger values are ignored.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// ORs `1 << index` into `+0x6A4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the bounds test and bit update are explicit.
pub unsafe fn set_player_bit_in_mask_6a4_8074f550(actor: usize, index: u32) {
    if index > 3 {
        return;
    }
    DaWarpCannon::at(actor).set_unk_6a4(DaWarpCannon::at(actor).unk_6a4() | (1u8 << index));
}

/// Counts how many masked players are currently active.
///
/// # Original
/// `FUN_8074F580`, `0x8074F580`, 124 bytes,
/// `work/ghidra/rel-d_basesNP/export/8074f580_FUN_8074f580.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - warp-cannon object; mask byte `+0x6A4`.
///
/// # Returns
/// Number of slots `0..3` whose mask bit is set and whose player object is
/// alive and reports active through `0x8013FAC0`.
///
/// # Side effects
/// Four reads of the player table through `0x8005F900`; no writes.
///
/// # Safety
/// `actor` must be live and the player manager initialised.
///
/// # Confidence
/// high - the loop and both predicates are explicit; `0x8013FAC0` is printed
/// without arguments by Ghidra and is passed the player it tests
/// (`// inferred:` from the analogous explicit call in `0x8074F600`).
pub unsafe fn count_warp_cannon_players_8074f580(actor: usize) -> u32 {
    let mut count = 0u32;
    let mut mask = DaWarpCannon::at(actor).unk_6a4();
    let mut slot = 0u32;
    while slot < 4 {
        if (mask & 1) != 0 {
            let player = abi_call1!(0x8005_F900, slot);
            if player != 0 && abi_call1!(0x8013_FAC0, player) != 0 {
                count += 1;
            }
        }
        slot += 1;
        mask >>= 1;
    }
    count
}

/// Maps the byte result of `0x800B45F0` to one of ten table floats.
///
/// # Original
/// - Ghidra: `FUN_8074f3c0` at `0x8074F3C0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074f3c0_FUN_8074f3c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `table[index]` for `index < 10`, otherwise the default `1.0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None beyond the read of the static table at `0x807CE6D8`.
///
/// # Confidence
/// medium - the `clrlwi` mask, the `< 10` bound, the `slwi` index and both
/// loads are literal; the meaning of the selector `0x800B45F0` is
/// `// unknown:`. Table values are `{0, 1, 4, 2, 3, 5, 1, 7, 1, 6}` and the
/// default at `0x807CE700` is `1.0`.
pub unsafe fn lookup_warp_cannon_value_8074f3c0() -> f32 {
    let index = call0_ret(0x800B_45F0) & 0xFF;
    if index < 10 {
        crate::game::layouts::Rel807CE6D8Record::at(crate::platform::rel(0x807C_E6D8)).entry(index as usize)
    } else {
        platform::read_f32(crate::platform::rel(0x807C_E700))
    }
}

/// Spawns the four `Wm_mr_landsmoke`/`Wm_ob_cmnshot*` effects for the three
/// shots and re-seats every live player on this object.
///
/// # Original
/// - Ghidra: `FUN_8074f600` at `0x8074F600` (396 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8074f600_FUN_8074f600.c`
///
/// The export calls `0x802DCD74` first and treats its result as the object base.
/// `0x802DCD74` is `_savegpr_27`, so the incoming `r3` survives; the raw words
/// show `mr r31,r3` straight after the call, and this translation restores the
/// `this` argument (the same correction as wave 174's `build_ship_prop_actor_8076ecf0`).
///
/// # Arguments
/// * `this` - live world-map object; effect anchor `+0x690`, player array
///   `+0x684`, active-player mask byte `+0x6A4`, source position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Lazily initialises the two effect parameter blocks at `0x80831D2C`/
/// `0x80831D34`, spawns four named effects through `0x8016C890`, queues sound
/// `0x2A0` through `0x80198C30`, and for each set mask bit calls
/// `0x8013FAA0` plus the player's `+0x134` slot.
///
/// # Safety
/// `this` must be live; the player table behind `0x8005F900` must be initialised.
///
/// # Confidence
/// high - the four effect name strings (`0x80812390`, `0x808123A0`,
/// `0x808123B4`, `0x808123C8`) were read out of the image, the two lazy-init
/// guards use the literal `0x2000`/`0xE000`/`2.0` values, and the loop mask and
/// `index*5` argument are literal.
pub unsafe fn emit_warp_cannon_shot_effects_8074f600(this: usize) {
    if platform::read_u8(crate::platform::rel(0x8083_1D28)) == 0 {
        platform::write_u16(crate::platform::rel(0x8083_1D2C), 0);
        platform::write_u16(crate::platform::rel(0x8083_1D2E), 0x2000);
        platform::write_u16(crate::platform::rel(0x8083_1D30), 0xE000);
        platform::write_u8(crate::platform::rel(0x8083_1D28), 1);
    }
    if platform::read_u8(crate::platform::rel(0x8083_1D32)) == 0 {
        let scale = platform::read_f32(crate::platform::rel(0x807C_E704)); // 2.0
        platform::write_f32(crate::platform::rel(0x8083_1D34), scale);
        platform::write_f32(crate::platform::rel(0x8083_1D38), scale);
        platform::write_f32(crate::platform::rel(0x8083_1D3C), scale);
        platform::write_u8(crate::platform::rel(0x8083_1D32), 1);
    }

    // observed: (name, 0, anchor, &0x80831D2C, &0x80831D34) then three
    // (name, 0, anchor, &0x80831D2C, 0) emissions.
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8081_2390u32), // "Wm_mr_landsmoke"
        0,
        this + 0x690,
        crate::platform::rel(0x8083_1D2Cu32),
        crate::platform::rel(0x8083_1D34u32),
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8081_23A0u32), // "Wm_ob_cmnshothit"
        0,
        this + 0x690,
        crate::platform::rel(0x8083_1D2Cu32),
        0,
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8081_23B4u32), // "Wm_ob_cmnshotspark"
        0,
        this + 0x690,
        crate::platform::rel(0x8083_1D2Cu32),
        0,
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8081_23C8u32), // "Wm_ob_cmnshotstar"
        0,
        this + 0x690,
        crate::platform::rel(0x8083_1D2Cu32),
        0,
    );

    // observed: the 0x30-byte stack frame holds a three-float position sample at
    // r1+8, filled from this+0xAC and handed to the sound helper.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x2A0,
        sample.as_mut_ptr() as u32,
        0
    );

    let mut mask = DaWarpCannon::at(this).unk_6a4();
    for i in 0..4u32 {
        if mask & 1 != 0 {
            let player = abi_call1!(0x8005_F900, i) as usize;
            if player != 0 {
                abi_call2!(0x8013_FAA0, player, this + 0x684);
                let vtable = platform::read_u32(player + DBase::OFFSET_VPTR) as usize;
                let method = platform::read_u32(vtable + crate::game::vslot::DA_PL_BASE_SET_DEMO_CANNON_WARP) as usize;
                abi_call4!(method, player, i * 5, 0, 0);
            }
        }
        mask >>= 1;
    }
}

/// Rewrites one matrix of the actor's `+0x4` part for the two requested modes.
///
/// # Original
/// - Ghidra: `FUN_8074eff0` at `0x8074EFF0` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8074eff0_FUN_8074eff0.c`
///
/// # Arguments
/// * `this` - owner; `+0x4` holds the part record with the Y offset `+0x69C`
///   and the two halfword angles `+0x6A0` (mode 1) and `+0x6A2` (mode 2).
/// * `mode` - `1` = matrix rotation + `+0x69C` translation, `2` = rotation only.
/// * `out` - pointer to the destination matrix pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mode 1 copies `*out` into a scratch matrix, sets the `0x8016EDD0` (Y)
/// rotation from the `+0x6A0` halfword, builds the `(0.0, +0x69C, 0.0)`
/// translation with `0x801C0BD0`, concatenates with `0x801C0540` and copies the
/// result back with `0x801C0500`. Mode 2 does the same with the `0x8016EEF0`
/// (Z) rotation from `+0x6A2` and no translation pass.
///
/// # Safety
/// `this`, `this + 4` and the matrix behind `out` must be valid.
///
/// # Confidence
/// medium - every offset, buffer role and call is read from the raw words,
/// `0x807CE6C8 = 0.0`, and the `0x801C0500`/`0x801C0540`/`0x801C0BD0`/
/// `0x8016EDD0`/`0x8016EEF0` matrix roles match the already-translated
/// `update_hand_light_matrix_806907d0`/`rebuild_actor_matrix_80684e40`. The two `addic.` null tests before the first copy
/// are the compiler's dead pointer checks. `0x801C0500` keeps raw register order
/// (the same choice as `update_hand_light_matrix_806907d0`): `*out` first, scratch second.
pub unsafe fn rewrite_warp_cannon_matrix_8074eff0(this: usize, mode: u32, out: usize) {
    if mode == 1 {
        let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 12]);
        let mut rotation = crate::platform::GuestLocal::at_frame_unwritten(0x70, [0u32; 12]);

        abi_call2!(0x801C_0500, platform::read_u32(out), rotation.as_mut_ptr() as u32);
        let part = FBase::at(this).params() as usize;
        let mut angle = crate::platform::GuestLocal::at_frame(0xC, [DaWarpCannonPart::at(part).unk_6a0()]);
        abi_call2!(
            0x8016_EDD0,
            rotation.as_mut_ptr() as u32,
            angle.as_mut_ptr() as u32
        );
        call_f32x3_u32(
            0x801C_0BD0,
            platform::read_f32(crate::platform::rel(0x807C_E6C8)),
            DaWarpCannonPart::at(FBase::at(this).params() as usize).unk_69c(),
            platform::read_f32(crate::platform::rel(0x807C_E6C8)),
            matrix.as_mut_ptr() as u32,
        );
        abi_call3!(
            0x801C_0540,
            rotation.as_mut_ptr() as u32,
            matrix.as_mut_ptr() as u32,
            rotation.as_mut_ptr() as u32
        );
        abi_call2!(0x801C_0500, rotation.as_mut_ptr() as u32, platform::read_u32(out));
    } else if mode == 2 {
        let mut rotation = crate::platform::GuestLocal::at_frame_unwritten(0x40, [0u32; 12]);

        abi_call2!(0x801C_0500, platform::read_u32(out), rotation.as_mut_ptr() as u32);
        let part = FBase::at(this).params() as usize;
        let mut angle = crate::platform::GuestLocal::at_frame(8, [DaWarpCannonPart::at(part).unk_6a2()]);
        abi_call2!(
            0x8016_EEF0,
            rotation.as_mut_ptr() as u32,
            angle.as_mut_ptr() as u32
        );
        abi_call2!(0x801C_0500, rotation.as_mut_ptr() as u32, platform::read_u32(out));
    }
}
