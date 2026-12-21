//! `daLiftFall_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Counts the riders attached to the `lift_huriko` axle actor and compares the
/// count with the player capacity encoded in the actor flags.
///
/// # Original
/// `FUN_806CA130`, `0x806CA130`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ca130_FUN_806ca130.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; rider list `+0x518`, flags `+0x04`.
///
/// # Returns
/// `1` when the rider count reaches `max(1, players - (3 - flag_bits))`,
/// otherwise `0`.
///
/// # Side effects
/// None; the function only walks the rider list and calls two main.dol
/// queries (`0x8005FFB0` for the player count and `0x8012DBE0` for a rider's
/// companion actor).
///
/// # Safety
/// Every list node and actor reachable from `+0x518` must be live.
///
/// # Confidence
/// high - the walk and the comparison are explicit; the instruction stream
/// confirms that `0x8012DBE0` receives the actor in `r3` (`0x806CA16C`) and
/// that `0x8005FFB0` is a no-argument query (`0x806CA1D0`). `// observed:` the
/// final expression is Ghidra's signed `count >= limit` idiom; it is reproduced
/// verbatim.
pub unsafe fn fn_806ca130(actor: usize) -> u32 {
    let mut count = 0i32;
    let mut node = platform::read_u32(actor + 0x518) as usize;
    while node != 0 {
        let object = platform::read_u32(node + 4) as usize;
        let kind = platform::read_u8(object + 0x38C);
        if kind == 1 {
            let rider = abi_call1!(0x8012_DBE0, object);
            count += if rider != 0 { 2 } else { 1 };
        } else if kind == 2 {
            if platform::read_u32(object + 0x1524) != 0 {
                count += 1;
            }
        } else if platform::read_u16(object + 8) == 0x19B {
            let rider = abi_call2!(0x8011_EE80, object, 0);
            if rider != 0 {
                count += 1;
            }
        }
        node = platform::read_u32(node + 0xC) as usize;
    }

    let flags = platform::read_u32(actor + 4);
    let players = call0_ret(0x8005_FFB0) as i32;
    let capacity = players - (3 - ((flags >> 12) & 0xF) as i32);
    let threshold = if capacity > 0 { capacity } else { 1 };
    (threshold <= count) as u32
}

/// Switches the lift state to `full` or `waiting` depending on the rider count.
///
/// # Original
/// `FUN_806CA240`, `0x806CA240`, 124 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ca240_FUN_806ca240.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; flags `+0x04` bits 4..7, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When [`fn_806ca130`] reports enough riders, calls interface virtual `+0x18`
/// with the state object `0x8082D208` (variant `0`) or `0x8082D248` (any other
/// variant).
///
/// # Safety
/// `actor` must be live and its interface valid.
///
/// # Confidence
/// high - the branch and both state objects are explicit; the instruction
/// stream keeps the incoming actor in `r3` at the `0x806CA130` call
/// (`0x806CA250`), so the dropped receiver is recovered.
pub unsafe fn fn_806ca240(actor: usize) {
    if crate::platform::in_frame(crate::platform::rel(0x806C_A130u32), || fn_806ca130(actor)) != 0 {
        if (platform::read_u32(actor + 4) >> 4) & 0xF == 0 {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D208));
        } else {
            vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D248));
        }
    }
}

/// Advances the lift's hover offset and settles it when the timer expires.
///
/// # Original
/// `FUN_806CA300`, `0x806CA300`, 236 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ca300_FUN_806ca300.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; timer `+0x580`, hover origin `+0x584..+0x58C`,
///   current position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Every third tick, adds `0x807F996C/0x807F9970 * rand()` to x/y; once the
/// timer reaches `0x807F9974` (32), copies the origin back into the position
/// and switches to `0x8082D208`. Always increments the timer.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` valid.
///
/// # Confidence
/// medium - the timer, the three constants and the settle branch are explicit;
/// `0x800B2F50` is called with no arguments in the C and is modelled by
/// [`call0_f32`] as a float-valued query. Its role is `// unknown:`.
pub unsafe fn fn_806ca300(actor: usize) {
    let counter = platform::read_i32(actor + 0x580);
    if counter % 3 == 0 {
        let x_amp = platform::read_f32(crate::platform::rel(0x807F_996C)) as f64;
        let jitter = call0_f32(0x800B_2F50) as f64;
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(platform::read_f32(actor + 0x584) + (x_amp * jitter) as f32);

        let y_amp = platform::read_f32(crate::platform::rel(0x807F_9970)) as f64;
        let jitter = call0_f32(0x800B_2F50) as f64;
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(platform::read_f32(actor + 0x588) + (y_amp * jitter) as f32);
    }

    if platform::read_i32(crate::platform::rel(0x807F_9974)) <= counter {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(platform::read_u32(actor + 0x584)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(f32::from_bits(platform::read_u32(actor + 0x588)));
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(platform::read_u32(actor + 0x58C)));
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_D208));
    }
    platform::write_i32(actor + 0x580, counter + 1);
}

/// Runs the shared reset followed by the actor's own reset.
///
/// Both callees receive `this` in `r3`; the export drops the first argument
/// because neither prototype is in the REL.
///
/// # Original
/// - Ghidra: `FUN_806ca470` at `0x806CA470` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ca470_FUN_806ca470.c`
///
/// # Arguments
/// * `this` - actor passed to both resets.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls, `0x8006CDE0` then `0x8006CD40`.
///
/// # Safety
/// `this` must be live and accepted by both resets.
///
/// # Confidence
/// medium - both call targets and the `r3` receiver are literal; the callees'
/// contracts are `// unknown:`.
pub unsafe fn fn_806ca470(this: usize) {
    // unknown: both callees take `this` in r3; the export prints no arguments.
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);
}


/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Byte-identical sibling of [`fn_806c6e40`].
///
/// # Original
/// - Ghidra: `FUN_806CA820` at `0x806CA820` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806ca820_FUN_806ca820.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - byte-for-byte the same instruction sequence as [`fn_806bf4b0`].
pub unsafe fn fn_806ca820(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ca940` at `0x806CA940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ca940_FUN_806ca940.c`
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
/// - Ghidra: `FUN_806ca940` at `0x806CA940` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ca940_FUN_806ca940.c`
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
pub unsafe fn fn_806ca940(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ca970` at `0x806CA970` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ca970_FUN_806ca970.c`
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
/// - Ghidra: `FUN_806ca970` at `0x806CA970` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ca970_FUN_806ca970.c`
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
pub unsafe fn fn_806ca970(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
