//! `daWarpCannon_c`: 18 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
/// [`fn_8074f580`] reaches it, copies the saved state word, stores the effect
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
pub unsafe fn fn_8074fa80(actor: usize) {
    let required = platform::read_i32(0x8042_9CA0);
    if required > 0 && crate::platform::in_frame(crate::platform::rel(0x8074_F580u32), || fn_8074f580(actor)) >= required as u32 {
        let manager = platform::read_u32(0x8042_9E00) as usize;
        platform::write_u32(manager + 0x58, platform::read_u32(manager + 0x38));

        let state = platform::read_u32(0x8042_9DD0) as usize;
        platform::write_u8(state + 0x90114, 0x0E);
        platform::write_u32(state + 0x90110, platform::read_u32(crate::platform::rel(0x807C_E6C8)));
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
pub unsafe fn fn_8074fb70(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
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
pub unsafe fn fn_8074fc20(actor: usize) {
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
    platform::write_u8(actor + 0x6A5, 0x20);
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
pub unsafe fn fn_8074fc90(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as u16;
    platform::write_u16(actor + 0x6A2, angle);
    let countdown = platform::read_u8(actor + 0x6A5).wrapping_sub(1);
    platform::write_u8(actor + 0x6A5, countdown);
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
/// high - identical shape to [`fn_8074fb70`] with a different sound id.
pub unsafe fn fn_8074fd00(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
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
pub unsafe fn fn_8074fd60(actor: usize) {
    abi_call3!(0x8015_F4F0, actor + 0x6A2, 0x4000, 0x93);

    let base = platform::read_u16(actor + 0x6A0) as i16 as i32 as u32;
    let mut value = (base.wrapping_add(0x4000) & 0xFFFF).wrapping_add(0x200);
    let clamped = value > 0xDFFF;
    if clamped {
        value = 0xE000;
    }
    platform::write_u16(actor + 0x6A0, (value as u16).wrapping_sub(0x4000));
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
pub unsafe fn fn_8074fdf0(actor: usize) {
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
    platform::write_u8(actor + 0x6A5, 0x20);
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
pub unsafe fn fn_8074fe60(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as u16;
    platform::write_u16(actor + 0x6A0, angle.wrapping_sub(0x6000));
    let countdown = platform::read_u8(actor + 0x6A5).wrapping_sub(1);
    platform::write_u8(actor + 0x6A5, countdown);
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
/// high - identical shape to [`fn_8074fb70`] with a different sound id.
pub unsafe fn fn_8074fed0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, actor + 0xAC);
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
pub unsafe fn fn_8074ff30(actor: usize) {
    if abi_call3!(0x8015_F4F0, actor + 0x6A2, 0x2000, 0x100) != 0 {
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
pub unsafe fn fn_8074ff90(actor: usize) {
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
    platform::write_u8(actor + 0x6A5, 0x20);
}

/// Advances the warp-cannon's render angle by a quarter turn and counts down
/// its re-fire delay.
///
/// `// observed:` the neighbouring [`fn_8074fc90`] stores the angle from
/// `0x800DF890` unchanged; this handler adds `0x2000` (a quarter turn in the
/// 16-bit angle unit) before the store.
///
/// # Original
/// - Ghidra: `FUN_80750000` at `0x80750000` (104 bytes)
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
pub unsafe fn fn_80750000(actor: usize) {
    let angle = abi_call1!(0x800D_F890, actor + 0x664) as i16;
    platform::write_u16(actor + 0x6A2, angle.wrapping_add(0x2000) as u16);
    let countdown = platform::read_u8(actor + 0x6A5).wrapping_sub(1);
    platform::write_u8(actor + 0x6A5, countdown);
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
pub unsafe fn fn_80750090(actor: usize) {
    let scene = platform::read_u32(0x8042_9E00) as usize;
    let mut scene_value = crate::platform::GuestLocal::new( platform::read_u32(scene + 0x58));
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(crate::platform::rel(0x807C_E758)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        platform::read_f32(crate::platform::rel(0x807C_E760)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        ((scene_value.as_mut_ptr() as *mut u32)) as u32,
    );
    platform::write_u32(scene + 0x58, *scene_value);

    let world = platform::read_u32(0x8042_9DD0) as usize;
    let mut world_value = crate::platform::GuestLocal::new( platform::read_u32(world + 0x90110));
    call_f32x4_u32(
        0x8015_F140,
        platform::read_f32(crate::platform::rel(0x807C_E700)),
        platform::read_f32(crate::platform::rel(0x807C_E75C)),
        platform::read_f32(crate::platform::rel(0x807C_E764)),
        platform::read_f32(crate::platform::rel(0x807C_E768)),
        ((world_value.as_mut_ptr() as *mut u32)) as u32,
    );
    platform::write_u32(world + 0x90110, *world_value);

    let countdown = platform::read_u8(actor + 0x6A5).wrapping_sub(1);
    platform::write_u8(actor + 0x6A5, countdown);
    if countdown == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1CF8));
    }
}

/// Attaches the warp-cannon's model animation and runs the model tail.
///
/// # Original
/// - Ghidra: `FUN_80750180` at `0x80750180` (124 bytes)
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
pub unsafe fn fn_80750180(actor: usize) {
    let mut resource = crate::platform::GuestLocal::new( [0u32; 1]);
    resource[0] = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x8081_2370u32));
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
pub unsafe fn fn_80750220(actor: usize, free_count: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8007_F810, actor + 0x580, 0xFFFF_FFFF);
        abi_call2!(0x8007_F810, actor + 0x49C, 0xFFFF_FFFF);
        abi_call2!(0x8016_6A70, actor + 0x468, 0xFFFF_FFFF);
        if actor + 0x430 != 0 {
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
/// [`fn_80751740`] and [`fn_80751f80`].
pub unsafe fn fn_80750a70(object: usize, free_count: i32) -> usize {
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
pub unsafe fn fn_80750b90(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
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
pub unsafe fn fn_80750bc0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
