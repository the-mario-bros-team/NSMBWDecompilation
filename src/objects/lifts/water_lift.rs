//! `daWaterLift_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;


/// Clamps the actor's height to the water reference and switches state when it
/// touches the surface.
///
/// # Original
/// - Ghidra: `FUN_80751BD0` at `0x80751BD0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751bd0_FUN_80751bd0.c`
///
/// # Arguments
/// * `actor` - live water actor; height `+0xB0`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the two base updates `0x8006CDE0`/`0x8006CD40`, writes the clamped
/// height and triggers interface event `0x80831E90`.
///
/// # Safety
/// `actor` must be live and the world pointer `0x80429DD0` valid.
///
/// # Confidence
/// high - the compare, the store and the event are literal; `// observed:` the
/// export drops the `this` argument of `0x8006CDE0`.
pub unsafe fn fn_80751bd0(actor: usize) {
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    let surface = platform::read_f32(platform::read_u32(0x8042_9DD0) as usize + 0x8FEC4);
    if crate::game::layouts::DBaseActor::at(actor as usize).pos().y() <= surface {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(surface);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8083_1E90));
    }
}

/// Advances the `+0x568` angle and writes its sine-scaled value into `+0xB0`.
///
/// Runs `0x8006CD40`, adds `0x300` to the halfword at `+0x568`, converts the
/// result as an unsigned 16-bit sample, scales by `0.00390625`, applies the sine
/// helper, and stores `camera[+0x8FEC4] + 2.0 * sin` into `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_80751c90` at `0x8075_1C90` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751c90_FUN_80751c90.c`
///
/// # Arguments
/// * `this` - object with the angle word at `+0x568` and the target float at
///   `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD40` and the sine helper `0x80237BD0`, advances `+0x568` by
/// `0x300`, and writes `+0xB0`.
///
/// # Safety
/// `this` must be live and `0x8042_9DD0` must point at the camera object.
///
/// # Confidence
/// high - `lha`/`addi`/`sth`/`psq_l` fold to a wrapping `u16` add and `u16 as f32`;
/// the two constants are `0.00390625` at `0x807C_E7C0` and `2.0` at
/// `0x807C_E7A4`, and `addis r3,r4,9` + `-0x13C` is `camera+0x8FEC4`.
pub unsafe fn fn_80751c90(this: usize) {
    platform::call1(0x8006_CD40, this as u32);

    let angle = crate::game::layouts::DaWaterLift::at(this as usize).unk_568().wrapping_add(0x300);
    crate::game::layouts::DaWaterLift::at(this as usize).set_unk_568(angle);

    let radians = platform::read_f32(crate::platform::rel(0x807C_E7C0)) * angle as f32;
    let sine = f32_of_f32(0x8023_7BD0, radians);

    let camera = platform::read_u32(0x8042_9DD0) as usize;
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(camera + 0x8FEC4) + platform::read_f32(crate::platform::rel(0x807C_E7A4)) * sine);
}


/// Allocates and constructs the `0x570`-byte water-rail actor.
///
/// Installs vtable `0x80812B8C`, a `0x3D0` flag byte, the interface holder at
/// `+0x3D4`, a null model word at `+0x3F0`, three `0x40`-byte array slots at
/// `+0x3F4` and the list at `+0x508`.
///
/// # Original
/// - Ghidra: `FUN_807518C0` at `0x807518C0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807518c0_FUN_807518c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x570` bytes, runs the shared base constructor and five
/// sub-object initialisers.
///
/// # Safety
/// The heap and the shared constructors must be initialised.
///
/// # Confidence
/// medium - every offset, the vtable and the array stride are literal; the
/// class identity is not named by the export.
pub unsafe fn fn_807518c0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x570) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u8(actor + 0x3D0, 0);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_2B8C));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        platform::write_u32(actor + 0x3F0, 0);
        abi_call5!(0x802D_C9A0, actor + 0x3F4, 0x8016_9CD0, 0x8016_9D20, 0x40, 3);
        abi_call1!(0x800D_B130, actor + 0x508);
    }
    actor
}

/// Runs the actor's interface virtual and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80751B20` at `0x80751B20` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751b20_FUN_80751b20.c`
///
/// # Arguments
/// * `actor` - live actor with the interface holder at `+0x3D4`.
///
/// # Returns
/// `1` (the frame-handler convention).
///
/// # Side effects
/// Calls `0x800C07B0(actor + 0x3D4)`.
///
/// # Safety
/// `+0x3D4` must be a constructed holder.
///
/// # Confidence
/// high - the single call and constant result are literal.
pub unsafe fn fn_80751b20(actor: usize) -> u32 {
    abi_call1!(0x800C_07B0, actor + 0x3D4);
    1
}

/// Releases one object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80751F80` at `0x80751F80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80751f80_FUN_80751f80.c`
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
/// high - byte-identical to [`fn_80750a70`] and [`fn_80751740`].
pub unsafe fn fn_80751f80(object: usize, free_count: i32) -> usize {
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
/// - Ghidra: `FUN_807520a0` at `0x807520A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807520a0_FUN_807520a0.c`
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
/// - Ghidra: `FUN_807520a0` at `0x807520A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807520a0_FUN_807520a0.c`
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
pub unsafe fn fn_807520a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807520d0` at `0x807520D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807520d0_FUN_807520d0.c`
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
/// - Ghidra: `FUN_807520d0` at `0x807520D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807520d0_FUN_807520d0.c`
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
pub unsafe fn fn_807520d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
