//! `daObjCenter2_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Steps the pendulum angle towards its destination and snaps at the end.
///
/// In the "held" state (`+0x3E0` set) the `+0x3DA` angle is nudged by the
/// signed per-player table byte at `0x8042_C1A0 + +0x3E1`, scaled by the nibble
/// at bits `24..27` of `+0x4`, whenever the destination `+0x3DC` equals the
/// current angle `+0x104` and either input mask is set. Then, whenever the two
/// angles differ, `+0x104` is advanced by the signed step `+0x3D0`; if the
/// remaining distance is smaller than the step the angle is snapped to `+0x3DC`,
/// the position is inserted into the spatial list
/// (`0x8008_DDB0(..., this+0xAC, +0x3E2, +0x3DC)`) and, for bit `8` of `+0x4`,
/// cue `3` is pushed through `0x800D_8C60`.
///
/// # Original
/// - Ghidra: `FUN_80707620` at `0x80707620` (404 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707620_FUN_80707620.c`
///
/// # Arguments
/// * `this` - pendulum actor; mode byte `+0x3E0`, table index `+0x3E1`, key
///   `+0x3E2`, pivot `+0x3DA`, destination `+0x3DC`, current `+0x104`, step
///   `+0x3D0`, masks `+0x358`/`+0x35C`, flags `+0x4`, pane interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3DA`, `+0x104` and possibly the spatial-list entry; posts one
/// pane message through `+0x394` slot `+0x18`; may call `0x800D_8C60`.
///
/// # Safety
/// `this` must be live; the input-mask pointer at `0x8042_A078`, the table at
/// `0x8042_C1A0` and the spatial list at `0x8042_9E70` must be initialised.
///
/// # Confidence
/// medium - every branch, store, message address and the `0x802D_E514`/
/// `0x802D_E524` magnitude pair are literal (the raw words load the pointer at
/// `0x8042_A078` and mask its first two words); the `(w >> 12) & 0xF000`
/// multiplier is the `rlwinm 20,16,19` nibble scale, and the
/// `spatial_entry_store` role of `0x8008_DDB0` is taken from its translated
/// body in `stage.rs`.
pub unsafe fn fn_80707620(this: usize) {
    let inputs = platform::read_u32(0x8042_A078) as usize;
    let mask_b = platform::read_u32(inputs) & platform::read_u32(this + 0x358);
    let mask_a = platform::read_u32(inputs + 4) & platform::read_u32(this + 0x35C);
    let any = mask_b != 0 || mask_a != 0;

    if platform::read_u8(this + 0x3E0) == 0 {
        if !any {
            vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_F3E0));
            return;
        }
    } else if platform::read_u16(this + 0x3DC) == platform::read_u16(this + 0x104) && any {
        let index = platform::read_u8(this + 0x3E1) as usize;
        let table = platform::read_u8(0x8042_C1A0 + index) as i8 as i32;
        let scale = ((platform::read_u32(this + 4) >> 12) & 0xF000) as i32;
        let current = platform::read_u16(this + 0x3DA) as i16 as i32;
        platform::write_u16(
            this + 0x3DA,
            current.wrapping_add(table.wrapping_mul(scale)) as u16,
        );
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_F420));
        return;
    }

    if platform::read_u16(this + 0x3DC) == platform::read_u16(this + 0x104) {
        return;
    }

    let destination = platform::read_u16(this + 0x3DC) as i16 as i32;
    let step = platform::read_i32(this + 0x3D0);
    let next = (platform::read_u16(this + 0x104) as i16 as i32)
        .wrapping_add(step as i16 as i32);
    platform::write_u16(this + 0x104, next as u16);
    let current = platform::read_u16(this + 0x104) as i16 as i32;

    let bound = abi_call1!(0x802D_E524, step as u32) as i32;
    let remaining = abi_call1!(0x802D_E514, current.wrapping_sub(destination) as u32) as i32;
    if remaining < bound {
        platform::write_u16(this + 0x104, destination as u16);
        abi_call4!(
            0x8008_DDB0,
            platform::read_u32(0x8042_9E70),
            this + 0xAC,
            platform::read_u8(this + 0x3E2) as u32,
            destination as u32
        );
        if (platform::read_u32(this + 4) >> 8) & 1 != 0 {
            abi_call5!(0x800D_8C60, platform::read_u32(0x8042_A008), 0, 3, 0, 0);
        }
    }
}

/// Advances a signed halfword angle towards its destination until the
/// remaining distance drops below the step magnitude.
///
/// # Original
/// - Ghidra: `FUN_807074b0` at `0x8070_74B0` (236 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807074b0_FUN_807074b0.c`
///
/// # Arguments
/// * `this` - actor: input masks `+0x358`/`+0x35C`, current angle `+0x104`,
///   destination `+0x3DC`, step `+0x3D0`, pane interface `+0x394`, flags `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x104`, posts pane message `0x8082_F420` when either input mask is
/// set, and may cue sound `3` through `0x800D_8C60`.
///
/// # Safety
/// `this` must be live; the input-mask pointer at `0x8042_A078` and the sound
/// manager at `0x8042_A008` must be initialised.
///
/// # Confidence
/// high - the mask test, the sign-extended halfword add, the `0x802D_E524`/
/// `0x802D_E514` magnitude pair and the `+4` bit-`8` gate are literal; the
/// `lwzu` pane call is `[this+0x394]` slot `0x18` with `r3 = this+0x394`.
pub unsafe fn fn_807074b0(this: usize) {
    let inputs = platform::read_u32(0x8042_A078) as usize;
    let any = (platform::read_u32(inputs) & platform::read_u32(this + 0x358)) != 0
        || (platform::read_u32(inputs + 4) & platform::read_u32(this + 0x35C)) != 0;

    if any {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_F420));
        return;
    }

    if platform::read_u16(this + 0x3DC) != platform::read_u16(this + 0x104) {
        let step = platform::read_i32(this + 0x3D0);
        let current = platform::read_u16(this + 0x104) as i16 as i32;
        platform::write_u16(
            this + 0x104,
            current.wrapping_add(step as i16 as i32) as u16,
        );

        let bound = abi_call1!(0x802D_E524, step as u32) as i32;
        let destination = platform::read_u16(this + 0x3DC) as i16 as i32;
        let next = platform::read_u16(this + 0x104) as i16 as i32;
        let remaining = abi_call1!(0x802D_E514, next.wrapping_sub(destination) as u32) as i32;
        if remaining < bound {
            platform::write_u16(this + 0x104, destination as u16);
            if (platform::read_u32(this + 4) >> 8) & 1 != 0 {
                abi_call5!(0x800D_8C60, platform::read_u32(0x8042_A008), 0, 3, 0, 0);
            }
        }
    }
}

/// Recomputes the signed angle step `+0x3D0` and advances `+0x104` by it.
///
/// # Original
/// - Ghidra: `FUN_80707800` at `0x8070_7800` (224 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707800_FUN_80707800.c`
///
/// # Arguments
/// * `this` - actor: input masks `+0x358`/`+0x35C`, direction `+0x3E1`,
///   amplitude `+0x3D8`, step `+0x3D0`, current angle `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x3D0` and `+0x104`.
///
/// # Safety
/// `this` must be live; the input-mask pointer at `0x8042_A078` must be
/// initialised.
///
/// # Confidence
/// high - the two `<<12` amplitude arms (the masked arm negates first), the
/// `+0x3E1` sign flip, the `0x802D_E524` magnitude and both clamps are
/// literal; the second arm's `rlwinm 12,0,19` leaves only the high halfword.
pub unsafe fn fn_80707800(this: usize) {
    let inputs = platform::read_u32(0x8042_A078) as usize;
    let any = (platform::read_u32(inputs) & platform::read_u32(this + 0x358)) != 0
        || (platform::read_u32(inputs + 4) & platform::read_u32(this + 0x35C)) != 0;

    let amplitude = platform::read_u16(this + 0x3D8) as i16 as i32;
    let mut target = if any {
        (-amplitude) << 12
    } else {
        amplitude << 12
    };
    if platform::read_u8(this + 0x3E1) != 0 {
        target = -target;
    }

    let bound = abi_call1!(0x802D_E524, (target >> 7) as u32) as i32;
    let step = platform::read_i32(this + 0x3D0);
    if step != target {
        if target < 0 {
            let next = step - bound;
            platform::write_i32(this + 0x3D0, if next < target { target } else { next });
        } else {
            let next = step + bound;
            platform::write_i32(this + 0x3D0, if target < next { target } else { next });
        }
    }

    let current = platform::read_u16(this + 0x104) as i16 as i32;
    let advanced = platform::read_i32(this + 0x3D0) >> 12;
    platform::write_u16(
        this + 0x104,
        current.wrapping_add(advanced as i16 as i32) as u16,
    );
}


/// Frees one object through `0x800671B0` and optionally releases its memory.
///
/// # Original
/// - Ghidra: `FUN_807078e0` at `0x807078E0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807078e0_FUN_807078e0.c`
///
/// # Arguments
/// * `owner` - object to tear down, or `0`.
/// * `free` - positive when the memory itself must be released.
///
/// # Returns
/// `owner`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x800671B0(owner, 0)` and, when `free > 0`, `0x80162920(owner)`.
///
/// # Safety
/// `owner` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, both calls and the signed compare are literal.
pub unsafe fn fn_807078e0(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8006_71B0, owner, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, owner);
        }
    }
    owner
}

/// Frees one object through `0x8015F800` and optionally releases its memory.
///
/// # Original
/// - Ghidra: `FUN_80707bc0` at `0x80707BC0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707bc0_FUN_80707bc0.c`
///
/// # Arguments
/// * `owner` - object to tear down, or `0`.
/// * `free` - positive when the memory itself must be released.
///
/// # Returns
/// `owner`, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(owner, 0)` and, when `free > 0`, `0x802B9280(owner)`.
///
/// # Safety
/// `owner` must be null or a live object of this class.
///
/// # Confidence
/// high - the null guard, both calls and the signed compare are literal.
pub unsafe fn fn_80707bc0(owner: usize, free: i32) -> usize {
    if owner != 0 {
        abi_call2!(0x8015_F800, owner, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, owner);
        }
    }
    owner
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80707ce0` at `0x80707CE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707ce0_FUN_80707ce0.c`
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
/// - Ghidra: `FUN_80707ce0` at `0x80707CE0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707ce0_FUN_80707ce0.c`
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
pub unsafe fn fn_80707ce0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80707d10` at `0x80707D10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707d10_FUN_80707d10.c`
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
/// - Ghidra: `FUN_80707d10` at `0x80707D10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80707d10_FUN_80707d10.c`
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
pub unsafe fn fn_80707d10(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
