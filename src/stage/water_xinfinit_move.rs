//! `daWaterXinfinitMove_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the `+0x1A498` timer down and re-evaluates `+0xB0` when it reaches
/// zero.
///
/// # Original
/// - Ghidra: `FUN_80753b20` at `0x80753B20` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753b20_FUN_80753b20.c`
///
/// # Arguments
/// * `this` - the actor; timer `+0x1A498`, Y at `+0xB0`, state byte `+0x348`
///   (read by the callee).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x1A498` (floored at zero) and, only when it is zero, overwrites
/// `+0xB0` with `0x807537D0(value, this)`.
///
/// # Safety
/// `this` must be live; `0x807537D0` takes `f1` and `r3 = this` and returns
/// `f1`.
///
/// # Confidence
/// high - the counter, the guard and the call are literal.
pub unsafe fn fn_80753b20(this: usize) {
    let timer = platform::read_i32(this + 0x1A498);
    if timer != 0 {
        platform::write_i32(this + 0x1A498, timer - 1);
    }
    if platform::read_i32(this + 0x1A498) == 0 {
        let value = platform::read_f32(this + 0xB0);
        platform::write_f32(this + 0xB0, call_f32_ret_u32(crate::platform::rel(0x8075_37D0), value, this as u32));
    }
}

/// Drives the `+0x1A4A8` window: bails out to virtual `+0x394` slot `+0x18`
/// while either mask word is set, otherwise steps the axis unless it is already
/// settled at its edge.
///
/// # Original
/// - Ghidra: `FUN_807538e0` at `0x807538E0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807538e0_FUN_807538e0.c`
///
/// # Arguments
/// * `this` - owner; mask words `+0x358`/`+0x35C`, direction `+0x348`,
///   window side `+0x1A4A4`, coordinate `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x394` virtual slot with `0x80831FD0`, or calls
/// [`fn_807537d0`] and stores the result back at `+0xB0`.
///
/// # Safety
/// `this` must be live and the `+0x394` vtable valid.
///
/// # Confidence
/// medium - the raw words at `0x8075390C..0x80753918` are
/// `and r5,r0,r0` / `and r6,r4,r4` / `or. r0,r4,r0` / `beq`, so the two
/// `0x8042A078` mask loads are dead and the real guard is
/// `(+0x358 | +0x35C) == 0`; the Ghidra export's two masked tests are not what
/// the object code does. Everything else - the `+0x1A4A4`/`+0x348` settled
/// pairs and the `0x80831FD0` slot argument - is literal.
pub unsafe fn fn_807538e0(this: usize) {
    let masks = platform::read_u32(this + 0x358) | platform::read_u32(this + 0x35C);
    if masks != 0 {
        let interface = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(interface + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8083_1FD0u32)
        );
        return;
    }

    let side = platform::read_u32(this + 0x1A4A4);
    let direction = platform::read_u8(this + 0x348);
    let settled = (side == 0 && direction == 0) || (side == 1 && direction == 1);
    if !settled {
        let moved = fn_807537d0(platform::read_f32(this + 0xB0), this);
        platform::write_f32(this + 0xB0, moved);
    }
}

/// Advances the `+0x1A498` timer, re-samples `+0xB0` when it expires, and
/// drives the tilt sub-object from the button masks.
///
/// # Original
/// - Ghidra: `FUN_807539E0` at `0x807539E0` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807539e0_FUN_807539e0.c`
///
/// # Arguments
/// * `this` - actor; timer `+0x1A498`, Y `+0xB0`, mode `+0x1A4A4`, state
///   `+0x348`, masks `+0x358`/`+0x35C`, sub-object `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this + 0xB0`, `+0x348`, `+0x1A498`; calls `0x807537D0` and the
/// `+0x394` vtable slot `+0x18`.
///
/// # Safety
/// `this` must be live and the pad globals at `0x8042A078` initialised.
///
/// # Confidence
/// high - the countdown, the `f32` resample and both mask tests are explicit;
/// the `+0x394` vtable is called through the slot address as the brief
/// requires.
pub unsafe fn fn_807539e0(this: usize) {
    let mut timer = platform::read_u32(this + 0x1A498);
    if timer != 0 {
        timer -= 1;
        platform::write_u32(this + 0x1A498, timer);
    }
    if platform::read_u32(this + 0x1A498) == 0 {
        let y = call_f32_ret_u32(crate::platform::rel(0x8075_37D0), platform::read_f32(this + 0xB0), this as u32);
        platform::write_f32(this + 0xB0, y);
    }

    let pad = platform::read_u32(0x8042_A078) as usize;
    let pressed = platform::read_u32(pad + 4) & platform::read_u32(this + 0x35C);
    let held = platform::read_u32(pad) & platform::read_u32(this + 0x358);
    if (pressed | held) == 0 {
        let mode = platform::read_u32(this + 0x1A4A4);
        if mode == 0 {
            platform::write_u8(this + 0x348, 1);
        } else if mode == 1 {
            platform::write_u8(this + 0x348, 0);
        }
        let vtable = platform::read_u32(this + 0x394) as usize;
        let function = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(function, this + 0x394, crate::platform::rel(0x8083_1F90u32));
    } else if platform::read_u32(this + 0x1A4A4) == 0 && platform::read_u8(this + 0x348) == 1 {
        platform::write_u32(this + 0x1A498, 3);
    } else if platform::read_u32(this + 0x1A4A4) == 1 && platform::read_u8(this + 0x348) == 0 {
        platform::write_u32(this + 0x1A498, 3);
    }
}
