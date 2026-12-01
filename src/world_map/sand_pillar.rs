//! `daWmSandPillar_c`: 19 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the actor whose class vtable is `0x80817888`.
///
/// # Original
/// `FUN_807777B0`, `0x807777B0`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/807777b0_FUN_807777b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0`, `0x80168D10`,
/// `0x8016A5E0`, `0x802D7AA0` twice and `0x8015FC90`; writes `+0x60`,
/// `+0x184..+0x1EC`, `+0x224..+0x250`, `+0x260..+0x4C8`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn fn_807777b0(actor: usize) {
    // observed: 0x802DCD74 supplies `this`; omitted.
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x184, 0xFFFF_FFFF);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_7888));
    abi_call1!(0x8006_9020, actor + 0x18C);
    platform::write_u32(actor + 0x1A8, 0);
    abi_call1!(0x8016_9CD0, actor + 0x1AC);
    abi_call1!(0x8016_8D10, actor + 0x1EC);
    platform::write_u32(actor + 0x1EC, crate::platform::rel(0x807E_3E98));
    platform::write_u32(actor + 0x224, 0);
    platform::write_u32(actor + 0x228, 0x8032_95D8);
    platform::write_u32(actor + 0x22C, 0);
    platform::write_u32(actor + 0x230, 0);
    abi_call1!(0x8016_A5E0, actor + 0x234);
    platform::write_u32(actor + 0x228, 0x8032_9578);
    platform::write_u32(actor + 0x250, 0);
    abi_call1!(0x802D_7AA0, actor + 0x260);
    platform::write_u32(actor + 0x374, 0);
    platform::write_u32(actor + 0x378, 0);
    platform::write_u8(actor + 0x37C, 0);
    platform::write_u8(actor + 0x37D, 0);
    platform::write_u32(actor + 0x380, 0);
    platform::write_u32(actor + 0x384, 0);
    platform::write_u32(actor + 0x260, 0x8031_0ED8);
    abi_call1!(0x802D_7AA0, actor + 0x388);
    platform::write_u32(actor + 0x49C, 0);
    platform::write_u32(actor + 0x4A0, 0);
    platform::write_u8(actor + 0x4A4, 0);
    platform::write_u8(actor + 0x4A5, 0);
    platform::write_u32(actor + 0x4A8, 0);
    platform::write_u32(actor + 0x4AC, 0);
    platform::write_u32(actor + 0x388, 0x8031_0ED8);
    platform::write_u32(actor + 0x4B0, crate::platform::rel(0x8081_7930));
    platform::write_u32(actor + 0x4B4, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x4B8, crate::platform::rel(0x8081_7960));
    platform::write_u32(actor + 0x4BC, crate::platform::rel(0x8081_7978));
    platform::write_u32(actor + 0x4C0, actor as u32);
    platform::write_u32(actor + 0x4C4, 0);
    abi_call4!(
        0x8015_FC90,
        actor + 0x4C8,
        actor + 0x4B4,
        actor + 0x4B8,
        crate::platform::rel(0x8083_2960u32)
    );
    platform::write_u32(actor + 0x4B0, crate::platform::rel(0x8081_7900));
    // observed: 0x802DCDC0 is a compiler save/restore thunk; omitted.
}

/// Reports the binding state of the `+0x504` slot.
///
/// # Original
/// - Ghidra: `FUN_80777FE0` at `0x80777FE0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777fe0_FUN_80777fe0.c`
///
/// # Arguments
/// * `this` - owner: slot flag at `+0x504`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts one of the `0x808329A0`/`0x80832AE0`/`0x80832B60` cells through the
/// `+0x4B0` object's `+0x18` slot, selected by two `0x800FAE40`/`0x800FB040`
/// queries over the `0x807714F0` handle.
///
/// # Safety
/// `this` must be a live owner; the handle returned by `0x807714F0` must be
/// valid for the two queries.
///
/// # Confidence
/// medium - the message cells and the virtual slot are literal, but the
/// `0x807714F0` export prints no arguments and no receiver, so it is called as
/// the parameterless accessor its prototype shows.
pub unsafe fn fn_80777fe0(this: usize) {
    let message = this + 0x4B0;
    if platform::read_u32(this + 0x504) == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32));
        return;
    }
    let handle = call0_ret(crate::platform::rel(0x8077_14F0)) as u8;
    let context = abi_call1!(0x800F_9530, crate::platform::rel(0x8081_7840u32));
    if abi_call2!(0x800F_AE40, handle as u32, context) == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_2AE0u32));
    } else if abi_call2!(0x800F_B040, handle as u32, context) == 0 {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_2B60u32));
    } else {
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32));
    }
}

/// Loads `g3d/model.brres` and builds the `cobSandpillar` panes.
///
/// # Original
/// - Ghidra: `FUN_80777E10` at `0x80777E10` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777e10_FUN_80777e10.c`
///
/// # Arguments
/// * `this` - sand-pillar actor: accessor `+0x18C`, resource `+0x1A8`, model
///   `+0x1AC`, animation `+0x1EC`, second model at `+0x224`/`+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor at priority `0x20`, loads `cobSandpillar` from
/// `g3d/model.brres`, binds two panes through `0x80239E30`/`0x80169D90` and
/// `0x8023A0B0`/`0x801650D0`, copies the second model pointer, binds its
/// animation, sets the `1.0` rate and closes the accessor.
///
/// # Safety
/// `this` must be a live actor and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both model blocks and every binding call match the translated loader
/// family (`fn_80731550`, `fn_8073f8e0`).
pub unsafe fn fn_80777e10(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_7830u32), // observed: "cobSandpillar"
        crate::platform::rel(0x8081_7820u32)  // observed: "g3d/model.brres"
    );
    platform::write_u32(this + 0x1A8, resource);

    let binding = abi_call2!(0x8023_9E30, this + 0x1A8, crate::platform::rel(0x8081_7830u32));
    let mut single = crate::platform::GuestLocal::new( [binding]);
    abi_call6!(
        0x8016_9D90,
        this + 0x1AC,
        single.as_mut_ptr() as u32,
        this + 0x18C,
        0x27,
        1,
        0
    );

    let animation = abi_call2!(0x8023_A0B0, this + 0x1A8, crate::platform::rel(0x8081_7830u32));
    let mut pair = crate::platform::GuestLocal::new( [binding, animation]);
    abi_call5!(
        0x8016_50D0,
        this + 0x1EC,
        pair.as_mut_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        this + 0x18C,
        0
    );

    let second = abi_call2!(0x8023_A270, this + 0x1A8, crate::platform::rel(0x8081_7830u32));
    platform::write_u32(this + 0x224, second);
    let mut pair = crate::platform::GuestLocal::new( [binding, second]);
    abi_call6!(
        0x8016_7420,
        this + 0x228,
        pair.as_mut_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        this + 0x18C,
        0,
        1
    );

    let mut slot = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x224)]);
    abi_call5!(
        0x8016_7800,
        this + 0x228,
        this + 0x1AC,
        slot.as_mut_ptr() as u32,
        0,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1AC) as u32,
        (this + 0x228) as u32,
    );
    abi_call1!(0x8006_90E0, this + 0x18C);
}

/// Advances the height gauge of the `+0x4B0` message owner.
///
/// # Original
/// - Ghidra: `FUN_80778500` at `0x80778500` (304 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778500_FUN_80778500.c`
///
/// # Arguments
/// * `this` - gauge owner: step source at `+0x4F4`, accumulator at `+0xE0`,
///   mode word at `+0x504`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `+0x4F4` to `+0xE0`, clamps it against the per-character bounds
/// `0x807CF534[byte]`/`0x807CF54C[byte]` and posts `0x80832A60` or
/// `0x80832B20`.
///
/// # Safety
/// `this` must be a live owner; the byte at `+0x04` must index the two tables.
///
/// # Confidence
/// high - the two table bases, the three comparisons and the two message cells
/// are literal; the `unaff_GQR0` head/tail is the documented spill noise.
pub unsafe fn fn_80778500(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    let lower = platform::read_f32(crate::platform::rel(0x807C_F534) + index);
    let upper = platform::read_f32(crate::platform::rel(0x807C_F54C) + index);
    platform::call1(crate::platform::rel(0x8077_7F60), this as u32);

    let height = platform::read_f32(this + 0xE0) + platform::read_f32(this + 0x4F4);
    platform::write_f32(this + 0xE0, height);

    let message = this + 0x4B0;
    let post = ptr_at(ptr_at(message) + 0x18);
    if platform::read_u32(this + 0x504) == 0 {
        if lower < upper {
            if height <= lower {
                platform::write_f32(this + 0xE0, lower);
                abi_call2!(post, message, crate::platform::rel(0x8083_2A60u32));
            }
        } else if lower <= height {
            platform::write_f32(this + 0xE0, lower);
            abi_call2!(post, message, crate::platform::rel(0x8083_2A60u32));
        }
    } else if platform::read_f32(this + 0x4F4) <= platform::read_f32(crate::platform::rel(0x807C_F584))
        && height <= lower
    {
        platform::write_f32(this + 0xE0, lower);
        abi_call2!(post, message, crate::platform::rel(0x8083_2B20u32));
    }
}

/// Advances the height gauge with the full step/clamp state machine.
///
/// # Original
/// - Ghidra: `FUN_80778320` at `0x80778320` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778320_FUN_80778320.c`
///
/// # Arguments
/// * `this` - gauge owner: character byte at `+0x04`, accumulator at `+0xE0`,
///   step at `+0x4F4`, direction at `+0x4F8`, hold counter at `+0x4FC`, mode at
///   `+0x4EC`, message object at `+0x4B0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Accumulates the step, flips `+0x4F8` from the per-character `0x807CF510`
/// table, clamps against `0x807CF540`/`0x807CF54C`, decrements `+0x4FC` and
/// posts `0x80832A20` when it reaches zero.
///
/// # Safety
/// `this` must be a live owner with the `+0x04` byte indexing the tables.
///
/// # Confidence
/// high - the four table bases and the two clamp branches are literal.
pub unsafe fn fn_80778320(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    let upper = platform::read_f32(crate::platform::rel(0x807C_F540) + index);
    let limit = platform::read_f32(crate::platform::rel(0x807C_F54C) + index);

    if platform::read_i32(this + 0x4EC) == 1 {
        let previous = platform::read_f32(this + 0xE0);
        let step = platform::read_f32(this + 0x4F4);
        platform::call1(crate::platform::rel(0x8077_7F60), this as u32);
        let zero = platform::read_f32(crate::platform::rel(0x807C_F584));
        platform::write_f32(this + 0xE0, previous + step);
        if zero == step {
            if previous <= zero {
                if previous < zero {
                    platform::write_u32(this + 0x4F8, platform::read_u32(crate::platform::rel(0x807C_F510) + index));
                }
            } else {
                platform::write_f32(this + 0x4F8, -platform::read_f32(crate::platform::rel(0x807C_F510) + index));
            }
        }
        if limit <= previous || platform::read_f32(this + 0xE0) < limit {
            if upper < previous && platform::read_f32(this + 0xE0) <= upper {
                platform::write_f32(this + 0x4F8, zero);
            }
        } else {
            platform::write_f32(this + 0x4F8, zero);
            platform::write_i32(this + 0x4FC, platform::read_i32(this + 0x4FC) - 1);
        }
        if platform::read_i32(this + 0x4FC) < 1 {
            let message = this + 0x4B0;
            let post = ptr_at(ptr_at(message) + 0x18);
            abi_call2!(post, message, crate::platform::rel(0x8083_2A20u32));
        }
    }
}

/// Steps a clamped value toward its target by at most one increment.
///
/// `+0x4F4` moves toward `+0x4F8` by `+0x500` and never overshoots: when
/// approaching from below it is clamped up to the target, when approaching
/// from above it is clamped down.
///
/// # Original
/// - Ghidra: `FUN_80777f60` at `0x80777F60` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777f60_FUN_80777f60.c`
///
/// # Arguments
/// - `this`: object; value `+0x4F4`, target `+0x4F8`, step `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x4F4` at most twice.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - both branches, both clamps and the two `fcmpu` guards are literal.
pub unsafe fn fn_80777f60(this: usize) {
    let mut value = platform::read_f32(this + 0x4F4);
    let target = platform::read_f32(this + 0x4F8);
    if value < target {
        value += platform::read_f32(this + 0x500);
        platform::write_f32(this + 0x4F4, value);
        if value <= target {
            return;
        }
        platform::write_f32(this + 0x4F4, target);
        return;
    }
    if value <= target {
        return;
    }
    value -= platform::read_f32(this + 0x500);
    platform::write_f32(this + 0x4F4, value);
    if target <= value {
        return;
    }
    platform::write_f32(this + 0x4F4, target);
}

/// Deleting destructor: releases the object through `0x802B9280` when asked.
///
/// # Original
/// - Ghidra: `FUN_80777910` at `0x80777910` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777910_FUN_80777910.c`
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `free`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees `this` through `0x802B9280` when both arguments allow it.
///
/// # Safety
/// `this` must be null or a live object allocated by the matching allocator.
///
/// # Confidence
/// high - the two guards and the call are literal; the class is `// unknown:`.
pub unsafe fn fn_80777910(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Deleting destructor twin of [`fn_80777910`], at a second address.
///
/// # Original
/// - Ghidra: `FUN_80777950` at `0x80777950` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777950_FUN_80777950.c`
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `free`: release only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Frees `this` through `0x802B9280` when both arguments allow it.
///
/// # Safety
/// `this` must be null or a live object allocated by the matching allocator.
///
/// # Confidence
/// high - the body is instruction-for-instruction identical to
/// [`fn_80777910`]; the class is `// unknown:`.
pub unsafe fn fn_80777950(this: usize, free: i32) -> usize {
    if this != 0 && free > 0 {
        abi_call1!(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_80777990` at `0x80777990` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777990_FUN_80777990.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - two visible null/positive guards and two calls, identical to
/// [`fn_806357e0`].
pub unsafe fn fn_80777990(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Byte-twin of [`fn_80777990`] with one extra redundant branch.
///
/// # Original
/// - Ghidra: `FUN_807779f0` at `0x807779F0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807779f0_FUN_807779f0.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - the raw words differ from `0x80777990` only by a second
/// `beq 0x80777A28` after the outer guard, which changes no behaviour.
pub unsafe fn fn_807779f0(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Resets a per-type float object to rate `1.0` and installs the table word.
///
/// # Original
/// - Ghidra: `FUN_80778640` at `0x80778640` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778640_FUN_80778640.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate/transform object at
///   `+0x1EC` and the table slot at `+0x4F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(1.0, this + 0x1EC)` (constant at `0x807CF580`) and stores
/// the word at `0x807CF570 + (type & 0xFF) * 4` into `+0x4F0`.
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - the `rlwinm 2,22,29` index, both base addresses and the `lwz`/`stw`
/// pair are literal; `0x801680E0` uses the established `(f32, u32)` ABI.
pub unsafe fn fn_80778640(this: usize) {
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1EC) as u32,
    );
    let index = (platform::read_u32(this + 4) & 0xFF) as usize;
    platform::write_u32(
        this + 0x4F0,
        platform::read_u32(crate::platform::rel(0x807C_F570) + index * 4),
    );
}

/// Resets a per-type float object to rate `1.0`, clears its start value and
/// installs the table word.
///
/// # Original
/// - Ghidra: `FUN_807786e0` at `0x807786E0` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807786e0_FUN_807786e0.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate object at `+0x1EC`,
///   the table slot at `+0x4F0` and the start value at `+0x4F4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(1.0, this + 0x1EC)`, writes the `0.0` at `0x807CF584`
/// into `+0x4F4` and stores `0x807CF570[(type & 0xFF)]` into `+0x4F0`.
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - all three constants, both index computations and the `stfs`/`lwz`
/// stores are literal.
pub unsafe fn fn_807786e0(this: usize) {
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1EC) as u32,
    );
    platform::write_f32(this + 0x4F4, platform::read_f32(crate::platform::rel(0x807C_F584)));
    let index = (platform::read_u32(this + 4) & 0xFF) as usize;
    platform::write_u32(
        this + 0x4F0,
        platform::read_u32(crate::platform::rel(0x807C_F570) + index * 4),
    );
}

/// Resets a per-type float object to rate `0.0` and stores the negated table
/// value.
///
/// # Original
/// - Ghidra: `FUN_80778770` at `0x80778770` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778770_FUN_80778770.c`
///
/// # Arguments
/// * `this` - actor with the type byte at `+4`, the rate object at `+0x1EC`,
///   the current value at `+0x4F4` and the limit at `+0x4F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801680E0(0.0, this + 0x1EC)` (constant `0x807CF584`), writes that
/// same `0.0` into `+0x4F4`, and stores `-0x807CF510[(type & 0xFF)]` into
/// `+0x4F8` (the `lfs 0x18(r3)` / `fneg` pair, table base `0x807CF4F8`).
///
/// # Safety
/// `this` must be live and `(this[4] & 0xFF)` a valid table index.
///
/// # Confidence
/// high - the `0x807CF4F8 + 0x18` table base, the `fneg` and the two stores
/// are literal. `lfs` targets `f0`, not GPR `r0`, so the `rlwinm` index is not
/// clobbered by the constant load.
pub unsafe fn fn_80778770(this: usize) {
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F584)),
        (this + 0x1EC) as u32,
    );
    platform::write_f32(this + 0x4F4, platform::read_f32(crate::platform::rel(0x807C_F584)));
    let index = (platform::read_u32(this + 4) & 0xFF) as usize;
    platform::write_f32(
        this + 0x4F8,
        -platform::read_f32(crate::platform::rel(0x807C_F510) + index * 4),
    );
}

/// Runs the spawn initialisation of the sand pillar.
///
/// # Original
/// - Ghidra: `FUN_80777BA0` at `0x80777BA0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777ba0_FUN_80777ba0.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC..+0xB4`, character
///   byte `+0x04`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Loads the model through [`fn_80777e10`], snapshots the spawn point into
/// `+0x128..+0x134` (with `350.0` as the fourth word), rebuilds the matrix
/// through [`fn_80777d20`], mirrors the position into `+0x254..+0x25C`, and
/// replaces the y coordinate with the per-character table value
/// `0x807CF51C[byte]`.
///
/// # Safety
/// `this` must be a live actor; `+0x04` must index the character tables.
///
/// # Confidence
/// high - every store is a literal `lfs`/`stfs` pair and both table bases are
/// read out of the ELF.
pub unsafe fn fn_80777ba0(this: usize) -> u32 {
    fn_80777e10(this);

    platform::write_f32(this + 0x128, platform::read_f32(this + 0xAC));
    platform::write_f32(this + 0x12C, platform::read_f32(this + 0xB0));
    platform::write_f32(this + 0x130, platform::read_f32(this + 0xB4));
    platform::write_f32(this + 0x134, platform::read_f32(crate::platform::rel(0x807C_F57C))); // 350.0

    fn_80777d20(this);

    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    let height = platform::read_f32(crate::platform::rel(0x807C_F51C) + index); // -320.0
    platform::write_f32(this + 0x254, platform::read_f32(this + 0xAC));
    platform::write_f32(this + 0xB0, height);
    platform::write_f32(this + 0x258, height);
    platform::write_f32(this + 0x25C, platform::read_f32(this + 0xB4));
    1
}

/// Rebuilds the actor matrix and binds it to the `+0x1AC` holder.
///
/// # Original
/// - Ghidra: `FUN_80777D20` at `0x80777D20` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80777d20_FUN_80777d20.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; position `+0xAC`, angles
///   `+0x100..+0x104`, matrix `+0x7C`, model holder `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the transform at `+0x7C`, applies the three rotations, then copies
/// the transform and the `+0xDC` node and enables the draw adapter.
///
/// # Safety
/// `this` must be live and the holder at `+0x1AC` initialised.
///
/// # Confidence
/// high - the three floats and three halfwords are the lost arguments of
/// `0x801C0BD0`/`0x8016EF50`; the stack slots at `0x80777D50..0x80777D94`
/// prove the argument order.
pub unsafe fn fn_80777d20(this: usize) {
    let x = platform::read_f32(this + 0xAC);
    let y = platform::read_f32(this + 0xB0);
    let z = platform::read_f32(this + 0xB4);
    let mut angle_x = crate::platform::GuestLocal::new( platform::read_u16(this + 0x100));
    let mut angle_y = crate::platform::GuestLocal::new( platform::read_u16(this + 0x102));
    let mut angle_z = crate::platform::GuestLocal::new( platform::read_u16(this + 0x104));

    call_f32x3_u32(0x801C_0BD0, x, y, z, (this + 0x7C) as u32);

    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + 0x1AC, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1AC, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1AC, 0);
}

/// Enters the rising state: start height, frame budget and clip.
///
/// # Original
/// - Ghidra: `FUN_80778100` at `0x80778100` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778100_FUN_80778100.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the countdown `+0x4F0 = 0x807CF564[byte]` (`100`), the height
/// `+0xE0 = 0x807CF528[byte]` (`0.5`), binds the `cobSandPillar` clip at the
/// `1.0` rate, and clears the `+0x4EC` flag.
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - the two table words, the string argument and the `1.0` constant are
/// all literal.
pub unsafe fn fn_80778100(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    platform::write_u32(this + 0x4F0, platform::read_u32(crate::platform::rel(0x807C_F564) + index));
    platform::write_f32(this + 0xE0, platform::read_f32(crate::platform::rel(0x807C_F528) + index));

    let clip = abi_call2!(0x8023_A0B0, this + 0x1A8, crate::platform::rel(0x8081_7830u32)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + 0x1EC,
        this + 0x1AC,
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        (this + 0x1EC) as u32,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1AC) as u32,
        (this + 0x1EC) as u32,
    );
    platform::write_u32(this + 0x4EC, 0);
}

/// Re-binds the rising clip without touching the frame budget.
///
/// # Original
/// - Ghidra: `FUN_80778200` at `0x80778200` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778200_FUN_80778200.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the height `+0xE0 = 0x807CF528[byte]` (`0.5`), binds the
/// `cobSandPillar` clip at the `1.0` rate, and clears `+0x4EC`.
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - identical to [`fn_80778100`] minus the `+0x4F0` table store.
pub unsafe fn fn_80778200(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    platform::write_f32(this + 0xE0, platform::read_f32(crate::platform::rel(0x807C_F528) + index));

    let clip = abi_call2!(0x8023_A0B0, this + 0x1A8, crate::platform::rel(0x8081_7830u32)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + 0x1EC,
        this + 0x1AC,
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        (this + 0x1EC) as u32,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1AC) as u32,
        (this + 0x1EC) as u32,
    );
    platform::write_u32(this + 0x4EC, 0);
}

/// Integrates the pillar height and latches the bottom wait state.
///
/// # Original
/// - Ghidra: `FUN_807787E0` at `0x807787E0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807787e0_FUN_807787e0.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; height `+0xE0`, step `+0x4F4`,
///   state machine `+0x4B0`, character byte `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the step, clamps the height to `0x807CF528[byte]` (`0.5`) and, when
/// the height reaches it, posts the `StateID_BottomWait` descriptor
/// `0x808329A0` through the `+0x4B0` object's `+0x18` slot.
///
/// # Safety
/// `this` must be live; the byte at `+0x04` must index the character table.
///
/// # Confidence
/// high - the `fcmpo`/`cror`/`bc 4,2` window at `0x80778828..0x80778830` folds
/// to `height <= limit`, the `unaff_GQR0` head/tail is the documented GQR0
/// spill noise, and the state descriptor is the one registered under
/// `daWmSandPillar_c::StateID_BottomWait`.
pub unsafe fn fn_807787e0(this: usize) {
    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    let limit = platform::read_f32(crate::platform::rel(0x807C_F528) + index); // 0.5

    fn_80777f60(this);

    let height = platform::read_f32(this + 0xE0) + platform::read_f32(this + 0x4F4);
    platform::write_f32(this + 0xE0, height);

    if height <= limit {
        platform::write_f32(this + 0xE0, limit);
        let message = this + 0x4B0;
        let post = ptr_at(ptr_at(message) + 0x18);
        abi_call2!(post, message, crate::platform::rel(0x8083_29A0u32)); // StateID_BottomWait
    }
}

/// Switches the pillar to its top height and re-binds the clip.
///
/// # Original
/// - Ghidra: `FUN_80778880` at `0x80778880` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80778880_FUN_80778880.c`
///
/// # Arguments
/// * `this` - `daWmSandPillar_c` actor; resource `+0x1A8`, model `+0x1AC`,
///   clip block `+0x1EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds the `cobSandPillar` clip at the `1.0` rate and finally writes
/// `+0xE0 = 0x807CF534[byte]` (`2.0`).
///
/// # Safety
/// `this` must be live and the resource at `+0x1A8` loaded.
///
/// # Confidence
/// high - table offset `+0x3C` resolves to `0x807CF534` and the store really is
/// the last instruction of the body.
pub unsafe fn fn_80778880(this: usize) {
    let clip = abi_call2!(0x8023_A0B0, this + 0x1A8, crate::platform::rel(0x8081_7830u32)); // "cobSandPillar"
    let mut local = crate::platform::GuestLocal::new( [clip]);
    abi_call4!(
        0x8016_51F0,
        this + 0x1EC,
        this + 0x1AC,
        local.as_mut_ptr() as u32,
        0
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_F580)), // 1.0
        (this + 0x1EC) as u32,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_F580)),
        (this + 0x1AC) as u32,
        (this + 0x1EC) as u32,
    );

    let index = (platform::read_u32(this + 4) & 0xFF) as usize * 4;
    platform::write_f32(this + 0xE0, platform::read_f32(crate::platform::rel(0x807C_F534) + index)); // 2.0
}
