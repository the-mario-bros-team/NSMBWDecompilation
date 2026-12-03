//! `daWaterXinfinitMove_c`: 11 functions.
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
    // observed 0x807538F8..0x80753914: both words are ANDed with the pair at
    // `[0x8042A078]` before the OR - `and r0,r5,r0` / `and r4,r6,r4`.
    let table = platform::read_u32(0x8042_A078) as usize;
    let masks = (platform::read_u32(this + 0x358) & platform::read_u32(table))
        | (platform::read_u32(this + 0x35C) & platform::read_u32(table + 4));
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


/// Constructs the large `daWaterMove_c` actor (`0x1A4C8` bytes).
///
/// The object embeds two `0x80169CD0` spline/motion holders at `+0x3F0` and
/// `+0x430`, two `0x8016A5E0` effect controllers at `+0x47C` and `+0x4A8`, and
/// two `0x802DC9A0` arrays at `+0x59C` and `+0xD578`, plus two more small
/// arrays at `+0xD6E0` and `+0xD730`.
///
/// # Original
/// `FUN_807531D0`, `0x807531D0`, 420 bytes,
/// `work/ghidra/rel-d_basesNP/export/807531d0_FUN_807531d0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the C signature is `void`.
///
/// # Side effects
/// Allocates `0x1A4C8` bytes, calls the base constructor and several
/// container/effect constructors, and fills the actor through `+0xD818`.
/// The trailing `0x802DCDBC` register-restore thunk is omitted.
///
/// # Safety
/// The allocator and all called constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// `daWaterMove_c` state table that shares this vtable family.
pub unsafe fn fn_807531d0() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x1A4C8) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_2FB0));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        abi_call1!(0x8016_9CD0, actor + 0x430);
        platform::write_u32(actor + 0x470, 0x8032_95D8);
        platform::write_u32(actor + 0x474, 0);
        platform::write_u32(actor + 0x478, 0);
        abi_call1!(0x8016_A5E0, actor + 0x47C);
        platform::write_u32(actor + 0x470, 0x8032_9578);
        platform::write_u32(actor + 0x498, 0);
        platform::write_u32(actor + 0x49C, 0x8032_95D8);
        platform::write_u32(actor + 0x4A0, 0);
        platform::write_u32(actor + 0x4A4, 0);
        abi_call1!(0x8016_A5E0, actor + 0x4A8);
        platform::write_u32(actor + 0x49C, 0x8032_9578);
        platform::write_u32(actor + 0x4C4, 0);
        abi_call1!(0x8006_9020, actor + 0x514);
        abi_call1!(0x8006_9020, actor + 0x530);
        platform::write_u32(actor + 0x54C, 0);
        platform::write_u32(actor + 0x550, 0);
        abi_call1!(0x8016_A010, actor + 0x554);
        platform::write_u32(actor + 0x554, crate::platform::rel(0x807E_35A8));
        // unknown: 0x80601CD0 is the element constructor used by the array
        // builder 0x802DC9A0; the counts/sizes are explicit.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x59C,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x1130
        );
        platform::write_u32(actor + 0xD3DC, 0xFFFF_FFFF);
        platform::write_u32(actor + 0xD3E0, 0xFF);
        abi_call1!(0x8016_A010, actor + 0xD3F0);
        platform::write_u32(actor + 0xD3F0, crate::platform::rel(0x807E_35C8));
        abi_call5!(
            0x802D_C9A0,
            actor + 0xD578,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0x0C,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0xD6E0,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        abi_call5!(
            0x802D_C9A0,
            actor + 0xD730,
            crate::platform::rel(0x8064_6D50u32),
            crate::platform::rel(0x8064_6C90u32),
            4,
            0x14
        );
        platform::write_u32(actor + 0xD814, 0);
        platform::write_u32(actor + 0xD818, 0);
    }
    actor // r3: the new actor, or 0 (`mr r3,r28`)
}

/// Registers the three `daWaterXinfinitMove_c` states.
///
/// The names start `StateID_S`, `StateID_S` and `StateID_M`; all three share
/// the state vtable `0x808131F8`, the destructor `0x80753F60`, and the
/// parameter blocks at `0x80813110`, `0x80813134`, `0x80813158`.
///
/// # Original
/// `FUN_80753CE0`, `0x80753CE0`, 636 bytes,
/// `work/ghidra/rel-d_basesNP/export/80753ce0_FUN_80753ce0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds and links three state-name objects; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor and parameter address is explicit.
pub unsafe fn fn_80753ce0() {
    register_state_desc(
        crate::platform::rel(0x8083_1F90),
        crate::platform::rel(0x8081_317C),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3110),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_1F80),
    );
    register_state_desc(
        crate::platform::rel(0x8083_1FD0),
        crate::platform::rel(0x8081_31A8),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3134),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_1FC0),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2010),
        crate::platform::rel(0x8081_31D4),
        crate::platform::rel(0x8081_31F8),
        crate::platform::rel(0x8081_3158),
        crate::platform::rel(0x8075_3F60),
        crate::platform::rel(0x8083_2000),
    );
}

/// Destroys one registered `daWaterXinfinitMove_c` state object.
///
/// # Original
/// `FUN_80753F60`, `0x80753F60`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80753f60_FUN_80753f60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn fn_80753f60(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Refreshes the `+0x514` effect and re-binds the `+0x1A4B8` handle.
///
/// # Original
/// - Ghidra: `FUN_80753780` at `0x80753780` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753780_FUN_80753780.c`
///
/// # Arguments
/// * `this` - the actor; effect at `+0x514`, handle at `+0x1A4B8`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800EDEB0(this+0x514)` and `0x800EBB30([0x8042A100], handle)`.
///
/// # Safety
/// `this`, `this+0x514` and `[0x8042A100]` must be live.
///
/// # Confidence
/// medium - both calls and both offsets are literal; `0x800EDEB0` and
/// `0x800EBB30` are unclaimed and are named by address only.
pub unsafe fn fn_80753780(this: usize) -> u32 {
    abi_call1!(0x800E_DEB0, this + 0x514);
    abi_call2!(
        0x800E_BB30,
        platform::read_u32(0x8042_A100),
        platform::read_u32(this + 0x1A4B8)
    );
    1
}

/// Destroys a `daWaterMove_c` actor (`0x1A4C8` bytes) and optionally frees it.
///
/// Tears the object down in construction-reverse order: the three
/// `0x802DC9A0`-built arrays at `+0xD730`, `+0xD6E0` (four records of `4`
/// bytes) and `+0xD578` (twenty `0xC`-byte records), the two `0x8016A5E0`
/// sub-objects at `+0xD3F0` and `+0x554`, the `0x80069020` effect holders at
/// `+0x530`/`+0x514`, the motion holders at `+0x49C`/`+0x470`, the animation
/// holders at `+0x430`/`+0x3F0` and the resource accessor at `+0x3D0`, then runs
/// the base teardown `0x800671B0`.
///
/// # Original
/// - Ghidra: `FUN_80753b80` at `0x80753B80` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80753b80_FUN_80753b80.c`
///
/// # Arguments
/// * `this` - the actor, or `0`. The `0x802DCD74` `_savegpr_27` prologue leaves
///   `r3` = `this` and `r4` = `free`; Ghidra models it as a 64-bit return and
///   reads `this` from the high half.
/// * `free` - only a positive value releases `this` through `0x80162920`.
///
/// # Returns
/// `this` unchanged, matching the `r3` restore at the epilogue.
///
/// # Side effects
/// Runs the array destructor `0x802DCA98` three times, `0x8016A030` twice,
/// `0x80069060` three times, `0x801676A0`/`0x80169D20` twice each,
/// `0x800671B0` once and, when `free > 0`, `0x80162920(this)`.
///
/// # Safety
/// `this` must be zero or a fully constructed instance of the
/// `0x1A4C8`-byte water-move actor whose arrays and sub-objects are live.
///
/// # Confidence
/// high - all five call targets, the three array descriptors, the twelve
/// offsets and the `free > 0` guard are literal; the class name is
/// `// inferred:` from [`fn_807531d0`], the constructor of the same size that
/// fills exactly these fields.
pub unsafe fn fn_80753b80(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the `this + 0x514`, `this + 0xD3F0` and `this + 0x554`
        // `addic.` guards can only fail when `this` is negative, so they are
        // unconditional for a real object.
        abi_call4!(0x802D_CA98, this + 0xD730, crate::platform::rel(0x8064_6C90u32), 4, 0x14);
        abi_call4!(0x802D_CA98, this + 0xD6E0, crate::platform::rel(0x8064_6C90u32), 4, 0x14);
        abi_call4!(0x802D_CA98, this + 0xD578, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x14);
        abi_call2!(0x8016_A030, this + 0xD3F0, 0);

        abi_call4!(0x802D_CA98, this + 0x59C, crate::platform::rel(0x8060_1CD0u32), 0x0C, 0x1130);
        abi_call2!(0x8016_A030, this + 0x554, 0);

        abi_call2!(0x8006_9060, this + 0x530, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x514, 0xFFFF_FFFF);

        abi_call2!(0x8016_76A0, this + 0x49C, 0xFFFF_FFFF);
        abi_call2!(0x8016_76A0, this + 0x470, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, this + 0x430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, this + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, this + 0x3D0, 0xFFFF_FFFF);

        abi_call2!(0x8006_71B0, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Steps the `+0x1A4A8` window exactly like [`fn_80752ac0`] and latches the
/// matching `+0x1A490`/`+0x1A494` word into `+0x1A498`.
///
/// # Original
/// - Ghidra: `FUN_807537d0` at `0x807537D0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807537d0_FUN_807537d0.c`
///
/// # Arguments
/// * `x` - current coordinate.
/// * `this` - owner; direction byte `+0x348`, window `+0x1A4A8`/`+0x1A4AC`,
///   ceiling `+0x1A4B0`, latch pair `+0x1A490`/`+0x1A494` -> `+0x1A498`.
///
/// # Returns
/// The stepped coordinate, or the edge when it clamps.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the offsets (including the two `addis`-relative window bases), the
/// `0x807CE8A0 = 0.0625` / `0x807CE8A4 = 0.125` constants, the `+0x1A4B0`
/// clamp and the two latch writes are literal. `cmpli 1` restricts the
/// negation to the exact direction value `1`, unlike [`fn_80752ac0`]'s
/// `cmpli 1` on a plain byte.
pub unsafe fn fn_807537d0(x: f32, this: usize) -> f32 {
    let direction = platform::read_u8(this + 0x348);
    let (delta, edge_index) = if direction != 0 {
        (x - platform::read_f32(this + 0x1A4AC), 1usize)
    } else {
        (platform::read_f32(this + 0x1A4A8) - x, 0usize)
    };

    let mut step = delta * platform::read_f32(crate::platform::rel(0x807C_E8A0))
        + platform::read_f32(crate::platform::rel(0x807C_E8A4));
    let ceiling = platform::read_f32(this + 0x1A4B0);
    if step >= ceiling {
        step = ceiling;
    }
    if direction == 1 {
        step = -step;
    }
    let moved = x + step;

    if edge_index == 0 {
        let edge = platform::read_f32(this + 0x1A4A8);
        if moved < edge {
            return moved;
        }
        platform::write_u8(this + 0x348, 1);
        platform::write_u32(this + 0x1A498, platform::read_u32(this + 0x1A490));
        edge
    } else {
        let edge = platform::read_f32(this + 0x1A4A8 + edge_index * 4);
        if edge < moved {
            return moved;
        }
        platform::write_u8(this + 0x348, 0);
        platform::write_u32(this + 0x1A498, platform::read_u32(this + 0x1A494));
        edge
    }
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80754080` at `0x80754080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754080_FUN_80754080.c`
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
/// - Ghidra: `FUN_80754080` at `0x80754080` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80754080_FUN_80754080.c`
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
pub unsafe fn fn_80754080(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_807540b0` at `0x807540B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807540b0_FUN_807540b0.c`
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
/// - Ghidra: `FUN_807540b0` at `0x807540B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807540b0_FUN_807540b0.c`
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
pub unsafe fn fn_807540b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
