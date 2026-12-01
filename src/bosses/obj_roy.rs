//! `daObjRoy_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Resets the actor position from the `+0x694` spawn table and re-seeds the
/// transform.
///
/// # Original
/// - Ghidra: `FUN_80719460` at `0x80719460` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719460_FUN_80719460.c`
///
/// # Arguments
/// * `this` - actor with the `+0x694` lane index and the `+0xAC..+0xB4`
///   position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the position, the `-1`/`0`/`0` scale words and `+0xA08 = 1`, runs
/// `0x800D8960`, and plays `0x533` when the lane index is `0`.
///
/// # Safety
/// The `0x808083D4` spawn table and the `0x8042A008` context must be live.
///
/// # Confidence
/// high - the `-256`/`16`/`-1` constants, the `0x808083E8` scale and the
/// `0x533` sound id are literal.
pub unsafe fn fn_80719460(this: usize) {
    let index = platform::read_u32(this + 0x694) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_CDFC));
    let x = platform::read_f32(crate::platform::rel(0x8082_FF10)) + scale * platform::read_f32(crate::platform::rel(0x8080_83D4) + index * 4);
    let y = platform::read_f32(crate::platform::rel(0x8082_FF14)) + scale * platform::read_f32(crate::platform::rel(0x8080_83E8));
    let z = platform::read_f32(crate::platform::rel(0x8082_FF18)) + platform::read_f32(crate::platform::rel(0x807C_CDF8));
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(x);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(y);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(z);
    let zero = platform::read_u32(crate::platform::rel(0x807C_CE00));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x8080_8404))));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));
    platform::write_u32(this + 0xA08, platform::read_u32(crate::platform::rel(0x807C_CE14)));
    abi_call4!(0x800D_8960, platform::read_u32(0x8042_A008), 0, 1, 0);

    if index == 0 {
        let first = call_f32_0(0x800B_30E0);
        let second = call_f32_0(0x800B_30C0);
        let source = crate::platform::GuestLocal::new( [second.to_bits(), first.to_bits()]);
        let mut pair = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(
            0x8006_A3F0,
            pair.as_mut_ptr() as u32,
            source.as_ptr() as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x533,
            pair.as_ptr() as u32,
            0
        );
    }
    platform::write_u32(this + 0x698, 0);
    platform::write_u32(this + 0x69C, 0);
}

/// Raises the `Wm_ro_pipeappear` pipe from `+0x698` frames while holding `+0xB0`.
///
/// Three states at `+0x69C`. State `0` pumps the part-`0x14` virtual, waits
/// until the per-`+0x694` frame budget at `0x80808408 + index*4` is reached, and
/// then spawns `Wm_ro_pipeappear` at `(position.x, 0x800B30E0() + 96.0, 5500.0)`.
/// State `1` pumps the part virtual, runs `0x800955F0`, and clamps the height
/// `+0xB0` up to `0x8082FF14 + 16.0 * f32[0x808083EC + index*4]` before raising
/// `+0x698`/state. State `2` runs the `0x806601B0` progress ramp from `90` down
/// to `0` into `+0xA08` and, once the ramp reports completion, releases
/// `0x8042A008`, zeroes `+0xA08` and posts `0x8082FFA8` through the
/// `+0x60`-vtable slot `0xD4`.
///
/// # Original
/// - Ghidra: `FUN_807195a0` at `0x807195A0` (512 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807195a0_FUN_807195a0.c`
///
/// # Arguments
/// * `this` - pipe object; state `+0x69C`, ramp source `+0x698`, index
///   `+0x694`, published height `+0xB0`, part virtual object `+0x584`,
///   effect object `+0x6A0`, interface vtable `+0x60`, ramp output `+0xA08`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns the effect, moves `+0xB0`, writes `+0x698`/`+0x69C`/`+0xA08`, and
/// posts the `0x8082FFA8` message.
///
/// # Safety
/// `this` must be live with valid vtable objects at `+0x584` and `+0x6A0`;
/// the `.bss` floats `0x8082FF14`/`0x8082FFA8` must be initialised by the
/// engine, and `0x8042A008` must hold a live object pointer.
///
/// # Confidence
/// high - the three states, the two tables and every call argument are literal
/// and re-read from the raw words. `0x80808408`=45/`+4`=16 (ints),
/// `0x808083EC`=-6.0/`+4`=-4.0 (floats), `0x8080842C`=96.0,
/// `0x8080843C`=90, `0x807CCDFC`=16.0, `0x807CCE00`=0.0, `0x807CCE20`=5500.0
/// and the name at `0x808083C0` is `"Wm_ro_pipeappear"`. `0x806601B0` returns
/// single precision (`lfs r1`/`fdivs`), so Ghidra's `double` is a prototype
/// artifact. The `unaff_GQR0`/`ldexpf` blocks are compiler noise (GQR0 = 0).
pub unsafe fn fn_807195a0(this: usize) {
    let state = platform::read_i32(this + 0x69C);
    let index = platform::read_u32(this + 0x694) as usize;
    if state == 0 {
        vmethod0(this + 0x584, 0x14);
        if platform::read_i32(crate::platform::rel(0x8080_8408) + index * 4) <= platform::read_i32(this + 0x698) {
            let height = call0_f32(0x800B_30E0) + platform::read_f32(crate::platform::rel(0x8080_842C));
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, this as u32);
            // observed: only word 0 of the `0x8006CED0` result is used; the
            // record is (x, height, 5500.0).
            let mut cue = crate::platform::GuestLocal::new( [
                position[0],
                height,
                platform::read_f32(crate::platform::rel(0x807C_CE20)), // observed: 5500.0
            ]);
            vmethod5(
                this + 0x6A0,
                0xA0,
                crate::platform::rel(0x8080_83C0), // "Wm_ro_pipeappear"
                0,
                cue.as_mut_ptr() as u32,
                0,
                0,
            );
            platform::write_u32(this + 0x69C, 1);
        }
    } else if state == 1 {
        vmethod0(this + 0x584, 0x14);
        abi_call1!(0x8009_55F0, this);
        let limit = platform::read_f32(crate::platform::rel(0x8082_FF14))
            + platform::read_f32(crate::platform::rel(0x807C_CDFC))
                * platform::read_f32(crate::platform::rel(0x8080_83EC) + index * 4);
        if crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= limit {
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(limit);
            vmethod0(this + 0x6A0, 0x10);
            platform::write_u32(this + 0x698, 0);
            platform::write_u32(this + 0x69C, 2);
        }
    } else if state == 2 {
        vmethod0(this + 0x584, 0x14);
        // observed: the start/end words are the stack copy of 90 and the zero
        // word at 0x808083BC, so the ramp runs 90 -> 0.
        let mut start = crate::platform::GuestLocal::new( platform::read_i32(crate::platform::rel(0x8080_843C)));
        let ratio = call_u32x3_f32(
            crate::platform::rel(0x8066_01B0),
            (this + 0x698) as u32,
            (start.as_mut_ptr() as *mut i32) as u32,
            crate::platform::rel(0x8080_83BC),
        );
        platform::write_f32(this + 0xA08, ratio);
        if *start <= platform::read_i32(this + 0x698) {
            abi_call1!(0x800D_8A80, platform::read_u32(0x8042_A008));
            platform::write_f32(this + 0xA08, platform::read_f32(crate::platform::rel(0x807C_CE00)));
            abi_call2!(
                platform::read_u32(platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize + 0xD4) as usize,
                this,
                crate::platform::rel(0x8082_FFA8u32)
            );
        }
    }
}


/// Destroys a registered object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80719b80` at `0x8071_9B80` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719b80_FUN_80719b80.c`
///
/// # Arguments
/// * `object` - registered object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015_F800(object, 0)` and, when `free > 0`, `0x802B_9280(object)`.
///
/// # Safety
/// `object` must be null or a live object owned by the allocator.
///
/// # Confidence
/// high - the raw words at `0x80719B80` are identical to `0x80717960` apart
/// from the relocated `bl` displacements, so the same template applies.
pub unsafe fn fn_80719b80(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80719ca0` at `0x80719CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719ca0_FUN_80719ca0.c`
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
/// - Ghidra: `FUN_80719ca0` at `0x80719CA0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719ca0_FUN_80719ca0.c`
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
pub unsafe fn fn_80719ca0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80719cd0` at `0x80719CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719cd0_FUN_80719cd0.c`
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
/// - Ghidra: `FUN_80719cd0` at `0x80719CD0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80719cd0_FUN_80719cd0.c`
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
pub unsafe fn fn_80719cd0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
