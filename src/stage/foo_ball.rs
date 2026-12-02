//! `daFooBall_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Detaches from the handle and resets the `+0x394` interface.
///
/// # Original
/// - Ghidra: `FUN_80688990` at `0x80688990` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688990_FUN_80688990.c`
///
/// # Arguments
/// * `actor` - live actor; handle `+0x570`, class vtable `+0x60`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `+0x570` is non-zero: dispatches virtual `+0xD4` of the class
/// vtable with the descriptor `0x8082A9B0`, then virtual `+0x1C` of the
/// interface block.
///
/// # Safety
/// `actor` must be live and both vtables valid.
///
/// # Confidence
/// medium - the slots, the guard and the descriptor are literal; the descriptor
/// is a state name whose text was not recovered.
pub unsafe fn fn_80688990(actor: usize) {
    if platform::read_u32(actor + 0x570) != 0 {
        vmethod1(actor, 0xD4, crate::platform::rel(0x8082_A9B0));
        vmethod0(actor + 0x394, 0x1C);
    }
}

/// Per-frame rise/settle step with a three-band height decision.
///
/// # Original
/// - Ghidra: `FUN_80688a40` at `0x80688A40` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688a40_FUN_80688a40.c`
///
/// # Arguments
/// * `actor` - live actor; speed `+0x560`, base height `+0x578`, value `+0xB0`,
///   band target `+0xF8`, angles `+0x102`/`+0x104`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `0.005` to `+0x560`, clamps it at `0.1`, runs [`fn_806888c0`], the
/// generic mover `0x800955F0` and [`fn_80688920`], advances both angles by
/// `0x400`, and then selects a band speed at `+0xF8`: `1.5` between `+48` and
/// `+80` above `+0x578`, `0.5` at or above `+64`, and no write below `+48`;
/// at or above `+80` it instead dispatches virtual `+0xD4` with `0x8082A9F0`.
///
/// # Safety
/// `actor` must be live and the class vtable valid.
///
/// # Confidence
/// high - every constant was read from the image (`0x807C99CC` = `0.005`,
/// `0x807C99D0` = `0.1`, `0x807C99D4` = `80`, `0x807C99D8` = `48`,
/// `0x807C99DC` = `1.5`, `0x807C99E0` = `64`, `0x807C99E4` = `0.5`).
pub unsafe fn fn_80688a40(actor: usize) {
    let limit = platform::read_f32(crate::platform::rel(0x807C_99D0));
    let speed = platform::read_f32(actor + 0x560) + platform::read_f32(crate::platform::rel(0x807C_99CC));
    platform::write_f32(actor + 0x560, speed);
    if limit <= speed {
        platform::write_f32(actor + 0x560, limit);
    }

    fn_806888c0(actor);
    abi_call1!(0x8009_55F0, actor);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || fn_80688920(actor));

    let base = platform::read_f32(actor + 0x578);
    let level = platform::read_f32(actor + 0xB0);
    platform::write_u16(actor + 0x102, platform::read_u16(actor + 0x102).wrapping_add(0x400));
    platform::write_u16(actor + 0x104, platform::read_u16(actor + 0x104).wrapping_add(0x400));

    if level < platform::read_f32(crate::platform::rel(0x807C_99D4)) + base {
        if level < platform::read_f32(crate::platform::rel(0x807C_99D8)) + base {
            if platform::read_f32(crate::platform::rel(0x807C_99E0)) + base <= level {
                platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(0x807C_99E4)));
            }
        } else {
            platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(0x807C_99DC)));
        }
    } else {
        vmethod1(actor, 0xD4, crate::platform::rel(0x8082_A9F0));
    }
}

/// Settles the actor and leaves the state when it has dropped to the base.
///
/// # Original
/// - Ghidra: `FUN_80688d50` at `0x80688D50` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688d50_FUN_80688d50.c`
///
/// # Arguments
/// * `actor` - live actor; value `+0xB0`, base `+0x578`, angles
///   `+0x102`/`+0x104`, class vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_806888c0`], `0x800955F0` and [`fn_80688920`], advances both angles
/// by `0x400`, and dispatches virtual `+0xD4` with `0x8082AA70` when
/// `+0xB0 <= +0x578`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the export prints [`fn_806888c0`] without its argument; the
/// receiver is the same `param_1` the two neighbouring calls use.
pub unsafe fn fn_80688d50(actor: usize) {
    fn_806888c0(actor);
    abi_call1!(0x8009_55F0, actor);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || fn_80688920(actor));

    platform::write_u16(actor + 0x102, platform::read_u16(actor + 0x102).wrapping_add(0x400));
    platform::write_u16(actor + 0x104, platform::read_u16(actor + 0x104).wrapping_add(0x400));

    if platform::read_f32(actor + 0xB0) <= platform::read_f32(actor + 0x578) {
        vmethod1(actor, 0xD4, crate::platform::rel(0x8082_AA70));
    }
}

/// Resets the speed, band targets and height after a state entry.
///
/// # Original
/// - Ghidra: `FUN_80688f80` at `0x80688F80` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688f80_FUN_80688f80.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, fields `+0xF4`, `+0xF8`,
///   `+0xFC`, `+0x560` and `+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x98` of the class vtable, then copies five rodata words:
/// zero into `+0xF4` and `+0xFC`, `0x807C99FC` into `+0xF8`, `0.1875` into
/// `+0x560` and `1948.0` into `+0xB4`.
///
/// # Safety
/// `actor` must be live and the class vtable valid.
///
/// # Confidence
/// medium - the stores and constants are literal; the export prints the `+0x98`
/// dispatch without its receiver, which is `param_1` in `r3`.
pub unsafe fn fn_80688f80(actor: usize) {
    vmethod0(actor, 0x98);

    platform::write_u32(actor + 0xF4, platform::read_u32(crate::platform::rel(0x807C_9998)));
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(0x807C_99FC)));
    platform::write_u32(actor + 0xFC, platform::read_u32(crate::platform::rel(0x807C_9998)));
    platform::write_u32(actor + 0x560, platform::read_u32(crate::platform::rel(0x807C_9A00)));
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(0x807C_9A04)));
}

/// Per-frame ground probe: turns toward the player and latches the drop.
///
/// # Original
/// - Ghidra: `FUN_80689000` at `0x80689000` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689000_FUN_80689000.c`
///
/// # Arguments
/// * `actor` - live actor; latch `+0x56C`, target `+0xF8`, position `+0xAC`,
///   value `+0xB0`, surface byte `+0x38F`, angles `+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_806888c0`] and `0x800955F0`, advances both angles by `0x400` when
/// `+0x56C` is clear and by `0x280` when it is set, aims at the player through
/// `0x80097170` with speed `1.0`, and then compares `+0xB0` against the ground
/// surface at `0x80429E00` (`+0x3C - +0x44 - 32`). Above that line it runs the
/// generic teardown `0x80162510`; below it, when the latch is still clear and
/// `0x80075270(x, +0x38F, 0)` reports a player, it sets the latch and halves
/// `+0xF8`.
///
/// # Safety
/// `actor` must be live; `0x80429E00` must hold the scene ground table.
///
/// # Confidence
/// high - the two angle steps, the probe, the ground expression and the latch
/// write are literal; only the callee identities are unresolved.
pub unsafe fn fn_80689000(actor: usize) {
    fn_806888c0(actor);
    abi_call1!(0x8009_55F0, actor);

    let step = if platform::read_u32(actor + 0x56C) == 0 { 0x400 } else { 0x280 };
    platform::write_u16(actor + 0x102, platform::read_u16(actor + 0x102).wrapping_add(step));
    platform::write_u16(actor + 0x104, platform::read_u16(actor + 0x104).wrapping_add(step));

    call_f32_u32x2(
        0x8009_7170,
        platform::read_f32(crate::platform::rel(0x807C_9A08)),
        actor as u32,
        (actor + 0xAC) as u32,
    );

    let ground = platform::read_u32(0x8042_9E00) as usize;
    let surface = platform::read_f32(ground + 0x3C) - platform::read_f32(ground + 0x44);
    if surface - platform::read_f32(crate::platform::rel(0x807C_9A0C)) <= platform::read_f32(actor + 0xB0) {
        if platform::read_u32(actor + 0x56C) == 0 {
            // observed: f2 still holds `+0xB0` (y) from the compare, and
            // 0x80075270 reads it.
            let player = crate::platform::guest_fn!(0x8007_5270usize, fn(f32, f32, u32, u32) -> u32)(
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0),
                platform::read_u8(actor + 0x38F) as u32,
                0,
            );
            if player != 0 {
                platform::write_u32(actor + 0x56C, 1);
                platform::write_f32(
                    actor + 0xF8,
                    platform::read_f32(actor + 0xF8) * platform::read_f32(crate::platform::rel(0x807C_99E4)),
                );
            }
        }
    } else {
        abi_call1!(0x8016_2510, actor);
    }
}

/// Submits the actor position to the `0x80429EE8` effect system.
///
/// # Original
/// - Ghidra: `FUN_80689110` at `0x80689110` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689110_FUN_80689110.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the three position words to the stack, calls `0x800925F0` with the
/// `0x80429EE8` system and the literal pair `2, 3`, then calls `0x80064D10`
/// with `(actor, 0)`.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// medium - all arguments are literal, but both callees are unprototyped, so
/// the meaning of `2` and `3` stays `// unknown:`.
pub unsafe fn fn_80689110(actor: usize) {
    let mut point = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    abi_call4!(
        0x8009_25F0,
        platform::read_u32(0x8042_9EE8),
        point.as_mut_ptr() as u32,
        2,
        3
    );
    abi_call2!(0x8006_4D10, actor, 0);
}

/// Advances the positive-direction bob and lateral oscillation.
///
/// Steps `+0x564` by `0x200` and `+0x566` by `0x1800`, converts both through
/// the `1/256` angle scale and the sine helper, and adds the resulting vertical
/// and lateral offsets. When `+0x554` is set it also fires the `+0xD4` virtual
/// on a cosine zero crossing.
///
/// # Original
/// - Ghidra: `FUN_80688ba0` at `0x80688BA0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688ba0_FUN_80688ba0.c`
///
/// # Arguments
/// * `this` - object with `+0xAC`/`+0xB0` offsets, `+0x55C` vertical base,
///   `+0x564`/`+0x566` angles, `+0x554` trigger flag and the `+0x102`/`+0x104`
///   angle halfwords.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`, `+0xB0`, `+0xEC`, `+0x102`, `+0x104` and both angle
/// halfwords; calls [`fn_80688920`] and the `+0xD4` virtual of `this+0x60`.
///
/// # Safety
/// `this` must be a live actor with the offsets above and a live vtable at
/// `+0x60` whose slot `+0xD4` accepts one descriptor pointer.
///
/// # Confidence
/// high - every operand and call is literal; all four `qr3` loads are u16
/// (GQR3 = 0x00050005).
pub unsafe fn fn_80688ba0(this: usize) {
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_99E8));
    let eight = platform::read_f32(crate::platform::rel(0x807C_99EC));
    let one_and_quarter = platform::read_f32(crate::platform::rel(0x807C_99F0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_9998));

    let old_angle = platform::read_u16(this + 0x564);
    let old_vertical = platform::read_f32(this + 0xB0);
    let new_angle = old_angle.wrapping_add(0x200);
    platform::write_u16(this + 0x564, new_angle);
    let vertical_sine = f32_of_f32(0x8023_7BD0, new_angle as f32 * inverse256);
    let vertical = platform::read_f32(this + 0x55C) + eight * vertical_sine;
    platform::write_f32(this + 0xB0, vertical);
    platform::write_f32(this + 0xEC, vertical - old_vertical);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || fn_80688920(this));

    let lateral_angle = platform::read_u16(this + 0x566).wrapping_add(0x1800);
    platform::write_u16(this + 0x566, lateral_angle);
    let lateral_sine = f32_of_f32(0x8023_7BD0, lateral_angle as f32 * inverse256);
    let lateral = platform::read_f32(this + 0xAC) + one_and_quarter * lateral_sine;
    platform::write_f32(this + 0xAC, lateral);
    platform::write_u16(
        this + 0x102,
        platform::read_u16(this + 0x102).wrapping_add(0x400),
    );
    platform::write_u16(
        this + 0x104,
        platform::read_u16(this + 0x104).wrapping_add(0x400),
    );

    if platform::read_u32(this + 0x554) != 0 {
        // observed: the crossing test is `cos(new) <= 0.0 && 0.0 < cos(old)`.
        let cosine_old = f32_of_f32(0x8023_7C40, old_angle as f32 * inverse256);
        let cosine_new = f32_of_f32(0x8023_7C40, new_angle as f32 * inverse256);
        if cosine_new <= zero && zero < cosine_old {
            vmethod1(this, 0xD4, crate::platform::rel(0x8082_AA30));
        }
    }
}

/// Advances the negative-direction bob and lateral oscillation.
///
/// The mirror of [`fn_80688ba0`]: `+0x564` steps down by `0x200`, the trigger
/// flag is `+0x550` and the crossing descriptor is `0x8082A9B0`. Everything
/// else, including the four `qr3` angle conversions, is identical.
///
/// # Original
/// - Ghidra: `FUN_80688e10` at `0x80688E10` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80688e10_FUN_80688e10.c`
///
/// # Arguments
/// * `this` - same layout as [`fn_80688ba0`], with `+0x550` as the trigger flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_80688ba0`], with the `+0xD4` virtual notified against
/// `0x8082A9B0`.
///
/// # Safety
/// Same as [`fn_80688ba0`].
///
/// # Confidence
/// high - the only differences from [`fn_80688ba0`] are the step direction, the
/// flag offset and the descriptor; all four `qr3` loads are u16.
pub unsafe fn fn_80688e10(this: usize) {
    let inverse256 = platform::read_f32(crate::platform::rel(0x807C_99E8));
    let eight = platform::read_f32(crate::platform::rel(0x807C_99EC));
    let one_and_quarter = platform::read_f32(crate::platform::rel(0x807C_99F0));
    let zero = platform::read_f32(crate::platform::rel(0x807C_9998));

    let old_angle = platform::read_u16(this + 0x564);
    let old_vertical = platform::read_f32(this + 0xB0);
    let new_angle = old_angle.wrapping_sub(0x200);
    platform::write_u16(this + 0x564, new_angle);
    let vertical_sine = f32_of_f32(0x8023_7BD0, new_angle as f32 * inverse256);
    let vertical = platform::read_f32(this + 0x55C) + eight * vertical_sine;
    platform::write_f32(this + 0xB0, vertical);
    platform::write_f32(this + 0xEC, vertical - old_vertical);
    crate::platform::in_frame(crate::platform::rel(0x8068_8920u32), || fn_80688920(this));

    let lateral_angle = platform::read_u16(this + 0x566).wrapping_add(0x1800);
    platform::write_u16(this + 0x566, lateral_angle);
    let lateral_sine = f32_of_f32(0x8023_7BD0, lateral_angle as f32 * inverse256);
    let lateral = platform::read_f32(this + 0xAC) + one_and_quarter * lateral_sine;
    platform::write_f32(this + 0xAC, lateral);
    platform::write_u16(
        this + 0x102,
        platform::read_u16(this + 0x102).wrapping_add(0x400),
    );
    platform::write_u16(
        this + 0x104,
        platform::read_u16(this + 0x104).wrapping_add(0x400),
    );

    if platform::read_u32(this + 0x550) != 0 {
        let cosine_old = f32_of_f32(0x8023_7C40, old_angle as f32 * inverse256);
        let cosine_new = f32_of_f32(0x8023_7C40, new_angle as f32 * inverse256);
        if cosine_new <= zero && zero < cosine_old {
            vmethod1(this, 0xD4, crate::platform::rel(0x8082_A9B0));
        }
    }
}


/// Release helper that runs the interface teardown, then optionally frees.
///
/// # Original
/// - Ghidra: `FUN_806898c0` at `0x806898C0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806898c0_FUN_806898c0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, the storage returns to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// `0x8015F800(object, 0)` always runs when `object` is non-null; only a
/// positive `free` adds the `0x802B9280` deallocation.
///
/// # Safety
/// `object` must be a live block of this family.
///
/// # Confidence
/// high - the comma expression, both calls and the returned pointer are literal;
/// the same shape as the wave-122 [`fn_806d1670`] family with the interface
/// teardown included.
pub unsafe fn fn_806898c0(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806899e0` at `0x806899E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806899e0_FUN_806899e0.c`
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
/// - Ghidra: `FUN_806899e0` at `0x806899E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806899e0_FUN_806899e0.c`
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
pub unsafe fn fn_806899e0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80689a10` at `0x80689A10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689a10_FUN_80689a10.c`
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
/// - Ghidra: `FUN_80689a10` at `0x80689A10` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80689a10_FUN_80689a10.c`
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
pub unsafe fn fn_80689a10(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
