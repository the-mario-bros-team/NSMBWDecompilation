//! `daDokanCannon_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaDokanCannon};


/// Counts down the `180`-frame burst timer while the actor is on screen.
///
/// At `3` the animation counters are reset through [`fn_80677110`]; at `0` the
/// timer reloads to `0xB4` and [`fn_80676f30`] spawns the burst.
///
/// # Original
/// - Ghidra: `FUN_80677390` at `0x80677390` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677390_FUN_80677390.c`
///
/// # Arguments
/// * `actor` - owner; timer at `+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x630`, may call [`fn_80677110`] and [`fn_80676f30`], and
/// reloads `+0x630` with `0xB4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the countdown and both thresholds are literal; the export calls
/// `FUN_80677090()` with no argument, and the owner is `r3` in the instruction
/// stream.
pub unsafe fn fn_80677390(actor: usize) {
    if fn_80677090(actor) != 0 {
        let mut timer = DaDokanCannon::at(actor).burst_timer();
        if timer != 0 {
            timer -= 1;
            DaDokanCannon::at(actor).set_burst_timer(timer);
        }
        if timer == 3 {
            fn_80677110(actor);
        }
        if timer == 0 {
            DaDokanCannon::at(actor).set_burst_timer(0xB4);
            crate::platform::in_frame(crate::platform::rel(0x8067_6F30u32), || fn_80676f30(actor));
        }
    }
}


/// Destroys one registered state object of this family.
///
/// # Original
/// - Ghidra: `FUN_806775b0` at `0x806775B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806775b0_FUN_806775b0.c`
///
/// # Arguments
/// * `state` - registered descriptor, or 0.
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
/// high - the standard registered-state destructor shape.
pub unsafe fn fn_806775b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806776d0` at `0x806776D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806776d0_FUN_806776d0.c`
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
/// - Ghidra: `FUN_806776d0` at `0x806776D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806776d0_FUN_806776d0.c`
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
pub unsafe fn fn_806776d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80677700` at `0x80677700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677700_FUN_80677700.c`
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
/// - Ghidra: `FUN_80677700` at `0x80677700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677700_FUN_80677700.c`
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
pub unsafe fn fn_80677700(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads the `houdai` BRRES and binds its mouth, body and root panes.
///
/// # Original
/// `FUN_80676E10`, `0x80676E10`, 288 bytes,
/// `work/ghidra/rel-d_basesNP/export/80676e10_FUN_80676e10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x3D8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_houdai_807eb21c` from `s_g3d_houdai_brres_807eb208` and binds
/// `s_houdai_mouth_807eb224`, `s_houdai_body_807eb234` and
/// `s_houdai_root_807eb240` at `+0x3F8`, `+0x438` and `+0x478`.
/// `0x8016A000` links the mouth model to the object at `+0x3D0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all four strings and every binding are explicit.
pub unsafe fn fn_80676e10(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaDokanCannon::OFFSET_RES_ACCESSOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_B21Cu32),
        crate::platform::rel(0x807E_B208u32)
    );
    DaDokanCannon::at(actor).set_houdai_brres(resource);

    let mouth = abi_call2!(0x8023_9E30, actor + DaDokanCannon::OFFSET_HOUDAI_BRRES, crate::platform::rel(0x807E_B224u32));
    let mut mouth_binding = crate::platform::GuestLocal::new( [mouth]);
    abi_call6!(
        0x8016_9D90,
        actor + DaDokanCannon::OFFSET_MOUTH_MODEL,
        mouth_binding.as_mut_ptr() as u32,
        actor + DaDokanCannon::OFFSET_RES_ACCESSOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaDokanCannon::OFFSET_MOUTH_MODEL);
    abi_call2!(0x8016_A000, actor + DaDokanCannon::OFFSET_MOUTH_MODEL, actor + 0x3D0);

    let body = abi_call2!(0x8023_9E30, actor + DaDokanCannon::OFFSET_HOUDAI_BRRES, crate::platform::rel(0x807E_B234u32));
    let mut body_binding = crate::platform::GuestLocal::new( [body]);
    abi_call6!(
        0x8016_9D90,
        actor + DaDokanCannon::OFFSET_BODY_MODEL,
        body_binding.as_mut_ptr() as u32,
        actor + DaDokanCannon::OFFSET_RES_ACCESSOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaDokanCannon::OFFSET_BODY_MODEL);

    let root = abi_call2!(0x8023_9E30, actor + DaDokanCannon::OFFSET_HOUDAI_BRRES, crate::platform::rel(0x807E_B240u32));
    let mut root_binding = crate::platform::GuestLocal::new( [root]);
    abi_call6!(
        0x8016_9D90,
        actor + DaDokanCannon::OFFSET_ROOT_MODEL,
        root_binding.as_mut_ptr() as u32,
        actor + DaDokanCannon::OFFSET_RES_ACCESSOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaDokanCannon::OFFSET_ROOT_MODEL);
    abi_call1!(0x8006_90E0, actor + DaDokanCannon::OFFSET_RES_ACCESSOR);
}

/// Refreshes one collision box and reports success.
///
/// # Original
/// - Ghidra: `FUN_80676d40` at `0x80676D40` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80676d40_FUN_80676d40.c`
///
/// # Arguments
/// * `actor` - owner; the box lives at `+0x4D4`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// `0x8007F950` recomputes the box at `actor + 0x4D4`.
///
/// # Safety
/// The box must be a live collision object.
///
/// # Confidence
/// high - one call and a constant return are literal.
pub unsafe fn fn_80676d40(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaDokanCannon::OFFSET_STAGE_BOX);
    1
}

/// Spawns the break effect for one of the actor's panes.
///
/// The pane index is `(+0x62C * 2) + +0x61C`; the two offset tables at
/// `0x807C92F8` and `0x807C9308` give its x/y displacement from the actor
/// position, `0x807C9318` gives the effect variant, and the record at
/// `+0x5B8`/`+0x5BC` plus the `5500.0` scale at `0x807C9328` feeds the effect
/// spawn. `+0x62C == 1` selects the large burst, everything else the small one.
///
/// # Original
/// - Ghidra: `FUN_80676f30` at `0x80676F30` (352 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80676f30_FUN_80676f30.c`
///
/// # Arguments
/// * `actor` - owner; index at `+0x62C`, sub-index at `+0x61C`, position at
///   `+0xAC`/`+0xB0`, params at `+0x5B8`/`+0x5BC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80064610` emits `0x15B` with the composed argument word, `0x8006A4B0`
/// converts the position, `0x80198C30` plays sound `0x2A3` or `0x2A2`, and
/// `0x8016C890` spawns `Wm_en_burst_m` or `Wm_en_burst_s`.
///
/// # Safety
/// `actor` must be live and writable at `+0x62C`; the effect manager must be
/// initialised.
///
/// # Confidence
/// medium - every load, the argument word and both strings are literal; the
/// element size of the two offset tables is `// inferred:` as 8 bytes because
/// that reading makes both tables a float pair and the variant table an int
/// pair, while Ghidra prints an ambiguous `&DAT_... + iVar1`.
pub unsafe fn fn_80676f30(actor: usize) {
    let count = DaDokanCannon::at(actor).grid_row();
    let index = (count as usize) * 2 + DaDokanCannon::at(actor).grid_column() as usize;

    // observed: the three tables are read with `lfsx`/`lwzx` at
    // `index * 4` (0x807C92F8, 0x807C9308, 0x807C9318), not `index * 8`.
    let x = DBaseActor::at(actor).pos().x() + platform::read_f32(crate::platform::rel(0x807C_92F8) + index * 4);
    let y = DBaseActor::at(actor).pos().y() + platform::read_f32(crate::platform::rel(0x807C_9308) + index * 4);
    // observed: third position word is DAT_807C92E4, which decodes to 0.0.
    // `addi r5,r1,0x24`: 0x80064610 keeps this slot's address in `0x80429D98`.
    let mut position = crate::platform::GuestLocal::at_frame(0x24, [x, y, 0.0f32]);

    let variant = (platform::read_i32(crate::platform::rel(0x807C_9318) + index * 4) << 4) as u32;
    let flags = (platform::read_u32(actor + 4) & 0x0030_0000) | 0x100 | count as u32;
    abi_call5!(
        0x8006_4610,
        0x15B,
        variant | flags,
        position.as_mut_ptr() as u32,
        0,
        0
    );

    // observed: +0x5B8 and +0x5BC are copied verbatim; the third word is the
    // 5500.0 at DAT_807C9328.
    let mut params = crate::platform::GuestLocal::new( [
        DaDokanCannon::at(actor).anchor().x().to_bits(),
        DaDokanCannon::at(actor).anchor().y().to_bits(),
        5500.0f32.to_bits(),
    ]);
    let mut vector = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(
        0x8006_A4B0,
        vector.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32
    );
    let (sound, effect) = if count == 1 {
        (0x2A3u32, crate::platform::rel(0x807E_B24Cu32))
    } else {
        (0x2A2u32, crate::platform::rel(0x807E_B25Cu32))
    };
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        sound,
        vector.as_mut_ptr() as u32,
        0
    );
    abi_call5!(
        0x8016_C890,
        effect,
        0,
        params.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Reports whether the actor stands inside the current camera's reach.
///
/// Four comparisons against the camera object at `0x80429E00` (x window
/// `+0x38 .. +0x38 + +0x40`, y window `+0x3C - +0x44 .. +0x3C`), each widened
/// by `4.0` (`DAT_807C92D4`).
///
/// # Original
/// - Ghidra: `FUN_80677090` at `0x80677090` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677090_FUN_80677090.c`
///
/// # Arguments
/// * `actor` - position at `+0xAC` (x) and `+0xB0` (y).
///
/// # Returns
/// `1` when inside, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// The camera pointer at `0x80429E00` must be live.
///
/// # Confidence
/// high - the four bounds, the `4.0` margin and the boolean return are literal;
/// time is the only field role that is `// inferred:` (`+0x38/+0x3C` are the
/// camera centre and `+0x40/+0x44` its half extents).
pub unsafe fn fn_80677090(actor: usize) -> u32 {
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let margin = platform::read_f32(crate::platform::rel(0x807C_92D4)); // 4.0
    let x = DBaseActor::at(actor).pos().x();
    let y = DBaseActor::at(actor).pos().y();
    let camera_x = platform::read_f32(camera + 0x38);
    let camera_y = platform::read_f32(camera + 0x3C);

    let inside = camera_x - margin <= x
        && x <= camera_x + platform::read_f32(camera + 0x40) + margin
        && y <= camera_y
        && camera_y - platform::read_f32(camera + 0x44) <= y;
    if inside {
        1
    } else {
        0
    }
}

/// Resets the animation counters and the four-entry scale ring.
///
/// # Original
/// - Ghidra: `FUN_80677110` at `0x80677110` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677110_FUN_80677110.c`
///
/// # Arguments
/// * `actor` - owner of the counters.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x624 = 1`, clears the bytes `+0x654`/`+0x634`, clears
/// `+0x628`, `+0x64C` and `+0x650`, and stores the `1.0` at `0x807C92C4` into
/// `+0x614`, `+0x618` and the four words `+0x63C..+0x648`.
///
/// # Safety
/// `actor` must be writable through `+0x654`.
///
/// # Confidence
/// high - every offset and the single constant are literal.
pub unsafe fn fn_80677110(actor: usize) {
    let one = platform::read_f32(crate::platform::rel(0x807C_92C4)); // 1.0
    DaDokanCannon::at(actor).set_mode(1);
    DaDokanCannon::at(actor).set_ring_cursor(0);
    DaDokanCannon::at(actor).set_half_cycles((0) as i32);
    DaDokanCannon::at(actor).set_direction(0);
    DaDokanCannon::at(actor).set_scale_track_a(one);
    DaDokanCannon::at(actor).set_scale_track_b(one);
    DaDokanCannon::at(actor).set_track_a_done(0);
    DaDokanCannon::at(actor).set_track_b_done(0);
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_RING, one);
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_RING + 4, one);
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_RING + 8, one);
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_RING + 12, one);
}

/// Steps one scale value towards its limit and reports whether it arrived.
///
/// With the byte at `+0x634` clear the value grows by `step` and is clamped to
/// `limit`; otherwise it shrinks by `step` and is clamped to the `1.0` at
/// `0x807C92C4`.
///
/// # Original
/// - Ghidra: `FUN_80677160` at `0x80677160` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677160_FUN_80677160.c`
///
/// # Arguments
/// * `limit` - upper bound used while growing.
/// * `step` - per-call increment.
/// * `actor` - direction byte at `+0x634`.
/// * `value` - the scale word; `+0x618` or `+0x614` at the call sites.
///
/// # Returns
/// `1` when the clamp fired, `0` otherwise.
///
/// # Side effects
/// Always stores the new (possibly clamped) value.
///
/// # Safety
/// `value` must point at a writable `f32`.
///
/// # Confidence
/// medium - the two branches, both clamps and the `1.0` floor are literal; the
/// export promotes the two float arguments to `double`, and they are modelled
/// as single precision because the surrounding code stores `f32`.
pub unsafe fn fn_80677160(limit: f32, step: f32, actor: usize, value: *mut f32) -> u32 {
    let current = platform::read_f32(value as usize);
    if DaDokanCannon::at(actor).direction() == 0 {
        let next = current + step;
        if limit <= next {
            platform::write_f32(value as usize, limit);
            1
        } else {
            platform::write_f32(value as usize, next);
            0
        }
    } else {
        let floor = platform::read_f32(crate::platform::rel(0x807C_92C4)); // 1.0
        let next = current - step;
        if next <= floor {
            platform::write_f32(value as usize, floor);
            1
        } else {
            platform::write_f32(value as usize, next);
            0
        }
    }
}

/// Runs the two-phase grow/pulse scale animation over the four-entry ring.
///
/// Mode `1` grows `+0x618` towards `1.5` at `0.08` per frame and `+0x614`
/// towards `0.75` at `0.04`; when both arrive the direction byte `+0x634` flips
/// and, when it becomes zero, mode `2` starts. Mode `2` alternates between the
/// `1.15`/`1.075` and `1.0`/`1.0` pairs, counts three half-cycles in `+0x628`
/// and then stops at `+0x624 = 0`. Both modes end by publishing `+0x614` at
/// `+0x5D0`, pushing `+0x618` into the ring at `+0x63C` and reading back the
/// entry written two steps ago into `+0x5D4`.
///
/// # Original
/// - Ghidra: `FUN_806771c0` at `0x806771C0` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806771c0_FUN_806771c0.c`
///
/// # Arguments
/// * `actor` - owner; mode `+0x624`, flags `+0x64C`/`+0x650`, counter `+0x628`,
///   direction `+0x634`, ring `+0x63C`, cursor `+0x654`, outputs `+0x5D0`/`+0x5D4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to two [`fn_80677160`] steps plus the ring publication described above.
///
/// # Safety
/// `actor` must be writable through `+0x654`.
///
/// # Confidence
/// medium - the mode machine, the constants and the ring arithmetic are literal;
/// the meaning of the two scale tracks (`+0x614`/`+0x618`) is `// inferred:` from
/// their use as pane scale factors.
pub unsafe fn fn_806771c0(actor: usize) {
    let mode = DaDokanCannon::at(actor).mode();
    if mode == 0 {
        return;
    }
    if mode == 1 {
        let mut done = 0u32;
        if DaDokanCannon::at(actor).track_b_done() == 0 {
            if fn_80677160(1.5, 0.08, actor, (actor + DaDokanCannon::OFFSET_SCALE_TRACK_B) as *mut f32) != 0 {
                DaDokanCannon::at(actor).set_track_b_done(1);
                done = 1;
            }
        } else {
            done = 1;
        }
        if DaDokanCannon::at(actor).track_a_done() == 0 {
            if fn_80677160(0.75, 0.04, actor, (actor + DaDokanCannon::OFFSET_SCALE_TRACK_A) as *mut f32) != 0 {
                DaDokanCannon::at(actor).set_track_a_done(1);
                done += 1;
            }
        } else {
            done += 1;
        }
        if done == 2 {
            DaDokanCannon::at(actor).set_track_a_done(0);
            let direction = DaDokanCannon::at(actor).direction() ^ 1;
            DaDokanCannon::at(actor).set_track_b_done(0);
            DaDokanCannon::at(actor).set_direction(direction);
            if direction == 0 {
                DaDokanCannon::at(actor).set_mode(2);
            }
        }
    } else if mode == 2 {
        if DaDokanCannon::at(actor).direction() == 0 {
            DaDokanCannon::at(actor).set_scale_track_b(1.15);
            DaDokanCannon::at(actor).set_scale_track_a(1.075);
            DaDokanCannon::at(actor).set_direction(1);
        } else {
            let count = DaDokanCannon::at(actor).half_cycles() + 1;
            DaDokanCannon::at(actor).set_scale_track_b(1.0);
            DaDokanCannon::at(actor).set_scale_track_a(1.0);
            platform::write_u8(actor + DaDokanCannon::OFFSET_DIRECTION, DaDokanCannon::at(actor).direction() ^ 1);
            DaDokanCannon::at(actor).set_half_cycles(count);
            if count > 2 {
                DaDokanCannon::at(actor).set_mode(0);
                DaDokanCannon::at(actor).set_scale_out_a(1.0);
                DaDokanCannon::at(actor).set_scale_out_b(1.0);
                return;
            }
        }
    }

    // observed: `(idx - 2) * 4 & 0xC` is the cursor rotated by two.
    let index = DaDokanCannon::at(actor).ring_cursor() as usize;
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_OUT_A, DaDokanCannon::at(actor).scale_track_a());
    platform::write_f32(actor + DaDokanCannon::OFFSET_SCALE_RING + index * 4, DaDokanCannon::at(actor).scale_track_b());
    DaDokanCannon::at(actor).set_scale_out_b(platform::read_f32(actor + DaDokanCannon::OFFSET_SCALE_RING + ((index + 2) & 3) * 4));
    DaDokanCannon::at(actor).set_ring_cursor(((index + 1) & 3) as u8);
}

/// Builds the three screen-space rectangles of the lift actor.
///
/// Each pass projects the actor's `+0x5C4..+0x5CC`, `+0x5F0..+0x5F8` and
/// `+0x608..+0x610` positions through `0x80064AF0` and `0x801C0BD0`, feeds the
/// three axis codes to `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, and installs the
/// result into the NW4R panes at `+0x3F8`, `+0x438` and `+0x478`. The first pane
/// also receives the `+0x5B8..+0x5C0` anchor taken from the projection output,
/// and its 48-byte projection is offset by the `+0x61C`-selected matrix.
///
/// # Original
/// - Ghidra: `FUN_80676a20` at `0x80676A20` (800 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80676a20_FUN_80676a20.c`
///
/// # Arguments
/// * `this` - lift actor; `+0x5C4`/`+0x5F0`/`+0x608` positions, `+0x5DC` axis
///   codes, `+0x5E4`/`+0x5FC` pane anchors, `+0x61C` matrix selector,
///   `+0x3F8`/`+0x438`/`+0x478` NW4R panes.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the three panes, their transforms and the `+0x5B8..+0x5C0` anchor.
///
/// # Safety
/// `this` must be live and the three panes must be initialised.
///
/// # Confidence
/// medium - all three passes and the projection outputs are literal; the
/// `0x8016A1xx`/`0x801C0BD0`/`0x80168180` routines are NW4R interfaces named by
/// their argument shape.
pub unsafe fn fn_80676a20(this: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [
        DaDokanCannon::at(this).proj_pos_a().x(),
        DaDokanCannon::at(this).proj_pos_a().y(),
        DaDokanCannon::at(this).proj_pos_a().z(),
    ]);
    let mut axes = crate::platform::GuestLocal::new( [
        DaDokanCannon::at(this).axis_codes().x() as u16,
        DaDokanCannon::at(this).axis_codes().y() as u16,
        DaDokanCannon::at(this).axis_codes().z() as u16,
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        axes.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(1) as u32);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr() as u32);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(2) as u32);
    abi_call2!(0x8016_A170, this + DaDokanCannon::OFFSET_MOUTH_MODEL, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaDokanCannon::OFFSET_MOUTH_MODEL, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + DaDokanCannon::OFFSET_MOUTH_MODEL, 0);
    let refresh = ptr_at(ptr_at(this + DaDokanCannon::OFFSET_MOUTH_MODEL) + 0x14);
    abi_call1!(refresh, this + DaDokanCannon::OFFSET_MOUTH_MODEL);

    let mut screen = crate::platform::GuestLocal::new( [0.0f32; 12]);
    abi_call3!(0x8016_8180, this + DaDokanCannon::OFFSET_MOUTH_MODEL, 1, screen.as_mut_ptr() as u32);
    let mut offset = crate::platform::GuestLocal::new( [0.0f32; 12]);
    let x = if DaDokanCannon::at(this).grid_column() == 0 {
        platform::read_f32(crate::platform::rel(0x807C_92F0))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_92F4))
    };
    call_f32x3_u32(
        0x801C_0BD0,
        x,
        platform::read_f32(crate::platform::rel(0x807C_92E4)),
        platform::read_f32(crate::platform::rel(0x807C_92E4)),
        offset.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        screen.as_mut_ptr() as u32,
        offset.as_ptr() as u32,
        screen.as_mut_ptr() as u32
    );
    DaDokanCannon::at(this).anchor().set_x(screen[3]);
    DaDokanCannon::at(this).anchor().set_y(screen[7]);
    DaDokanCannon::at(this).anchor().set_z(screen[11]);

    let mut position = crate::platform::GuestLocal::new( [
        DaDokanCannon::at(this).proj_pos_b().x(),
        DaDokanCannon::at(this).proj_pos_b().y(),
        DaDokanCannon::at(this).proj_pos_b().z(),
    ]);
    let mut axes = crate::platform::GuestLocal::new( [0u16; 3]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        axes.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(1) as u32);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr() as u32);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(2) as u32);
    abi_call2!(0x8016_A170, this + DaDokanCannon::OFFSET_BODY_MODEL, this + DBaseActor::OFFSET_MATRIX);
    // observed: r4 = r1+0x34, a stack copy of the actor scale (`+0xDC..+0xE4`)
    // whose x is replaced by `+0x5E4`.
    let scale = crate::platform::GuestLocal::at_frame(0x34, [
        DaDokanCannon::at(this).pane_b_scale_x(),
        DBaseActor::at(this).scale().y(),
        DBaseActor::at(this).scale().z(),
    ]);
    abi_call2!(0x8016_A150, this + DaDokanCannon::OFFSET_BODY_MODEL, scale.as_ptr() as u32);
    abi_call2!(0x8016_A1A0, this + DaDokanCannon::OFFSET_BODY_MODEL, 0);
    let refresh = ptr_at(ptr_at(this + DaDokanCannon::OFFSET_BODY_MODEL) + 0x14);
    abi_call1!(refresh, this + DaDokanCannon::OFFSET_BODY_MODEL);

    let mut position = crate::platform::GuestLocal::new( [
        DaDokanCannon::at(this).proj_pos_c().x(),
        DaDokanCannon::at(this).proj_pos_c().y(),
        DaDokanCannon::at(this).proj_pos_c().z(),
    ]);
    let mut axes = crate::platform::GuestLocal::new( [0u16; 3]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        axes.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(1) as u32);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr() as u32);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, axes.as_ptr().add(2) as u32);
    abi_call2!(0x8016_A170, this + DaDokanCannon::OFFSET_ROOT_MODEL, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + DaDokanCannon::OFFSET_ROOT_MODEL, this + DaDokanCannon::OFFSET_PANE_C_SCALE);
    abi_call2!(0x8016_A1A0, this + DaDokanCannon::OFFSET_ROOT_MODEL, 0);
    let refresh = ptr_at(ptr_at(this + DaDokanCannon::OFFSET_ROOT_MODEL) + 0x14);
    abi_call1!(refresh, this + DaDokanCannon::OFFSET_ROOT_MODEL);

    1
}

/// Places the `houdai` cannon from its 12-bit parameter word: decodes the three
/// nibbles, derives the grid offset, publishes two shifted position triples and
/// the count scales, then submits the stage record and re-binds the model.
///
/// `flags = *(u32*)(this+4)` splits into `f0 = flags & 0xF` (grid column),
/// `f1 = (flags >> 4) & 0xF` (grid row) and `f2 = (flags >> 8) & 0xF`
/// (count - 1). The Y placement is `+0xB0` plus the `f32` at
/// `0x807C92B0 + 4*(2*f1 + f0)`. `f1 == 1` uses the unit row (scale `1.0`,
/// pitch `16.0`) and `f1 != 1` the doubled row (scale `0.5`, pitch `8.0`).
///
/// # Original
/// - Ghidra: `FUN_806765b0` at `0x806765B0` (1,052 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806765b0_FUN_806765b0.c`
///
/// # Arguments
/// * `this` - the `houdai` actor; spawn word `+4`, position `+0xAC..+0xB4`,
///   velocity `+0xDC..+0xE4`, stage record `+0x4D4`, rect `+0x4B8`, scale block
///   `+0x5D0`, count `+0x620`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Writes the placement blocks `+0x5C4..+0x610` and `+0x4B8..+0x4C4`, submits
/// `0x8007FB10(this+0x4D4, this, this+0x4B8, 3, +0x38F, this+0x5D0)`, flushes
/// it with `0x8007F900`, re-runs `0x80676E10(this)` and the `+0x394` slot 6.
///
/// # Safety
/// `this` must be the live cannon actor; `+0x394` and `+0x4D4` must be valid
/// sub-objects.
///
/// # Confidence
/// medium - every offset, sign, count and call is literal. `0x807C92C0 + 2*f0`
/// is a signed-halfword read that overlaps the `f32` placement table at
/// `0x807C92B0`; the shipped image cannot be both, so the read is transcribed
/// verbatim as a `u16` and `+0x5E0` is never read back in this body. The
/// wave-143 prose called the site conditional for that reason; nothing here is
/// guessed.
pub unsafe fn fn_806765b0(this: usize) -> u32 {
    let flags = platform::read_u32(this + 4);
    let x = DBaseActor::at(this).pos().x();
    let z = DBaseActor::at(this).pos().z().to_bits();
    let f0 = flags & 0xF;
    let f1 = (flags >> 4) & 0xF;
    let y = DBaseActor::at(this).pos().y()
        + platform::read_f32(crate::platform::rel(0x807C_92B0) + ((2 * f1 + f0) as usize) * 4);
    // observed: halfword read at 0x807C92C0 + 2*f0 (see the confidence note).
    let poly = platform::read_u16(crate::platform::rel(0x807C_92C0) + (f0 as usize) * 2);
    let mut count = ((flags >> 8) & 0xF) as i32 + 1;

    DaDokanCannon::at(this).set_grid_column((f0) as i32);
    DaDokanCannon::at(this).set_grid_row((f1) as i32);
    DaDokanCannon::at(this).set_count(count);
    DaDokanCannon::at(this).proj_pos_a().set_x(x);
    DaDokanCannon::at(this).proj_pos_a().set_y(y);
    DaDokanCannon::at(this).proj_pos_a().set_z(f32::from_bits(z));
    DaDokanCannon::at(this).axis_codes().set_x((0) as i16);
    DaDokanCannon::at(this).axis_codes().set_y((0) as i16);
    DaDokanCannon::at(this).axis_codes().set_z((poly) as i16);
    DaDokanCannon::at(this).proj_pos_b().set_x(x);
    DaDokanCannon::at(this).proj_pos_b().set_y(y);
    DaDokanCannon::at(this).proj_pos_b().set_z(f32::from_bits(z));
    DaDokanCannon::at(this).proj_pos_c().set_x(x);
    DaDokanCannon::at(this).proj_pos_c().set_y(y);
    DaDokanCannon::at(this).proj_pos_c().set_z(f32::from_bits(z));

    let one = platform::read_f32(crate::platform::rel(0x807C_92C4)); // 1.0
    let pitch = platform::read_f32(crate::platform::rel(0x807C_92C8)); // 16.0
    let half = platform::read_f32(crate::platform::rel(0x807C_92CC)); // 0.5
    let eight = platform::read_f32(crate::platform::rel(0x807C_92D0)); // 8.0
    let four = platform::read_f32(crate::platform::rel(0x807C_92D4)); // 4.0

    if f1 == 1 {
        DBaseActor::at(this).scale().set_x(one);
        DBaseActor::at(this).scale().set_y(one);
        DBaseActor::at(this).scale().set_z(one);
        for offset in [0x5D0usize, 0x5D4, 0x5D8, 0x5FC, 0x600, 0x604, 0x5E8, 0x5EC] {
            platform::write_f32(this + offset, one);
        }
        DaDokanCannon::at(this).set_pane_b_scale_x(count as f32);
        if f0 == 0 {
            let shift = pitch * count as f32;
            DaDokanCannon::at(this).proj_pos_b().set_x((x - shift * half) - eight);
            DaDokanCannon::at(this).proj_pos_c().set_x(x - (shift - pitch));
        } else {
            let shift = pitch * count as f32;
            DaDokanCannon::at(this).proj_pos_b().set_x((x + shift * half) + eight);
            // observed 0x80676730: `fadds f1,f5,f1` with f5 = 16.0 (the pitch),
            // unlike the `eight` arm at `0x8067681C`.
            DaDokanCannon::at(this).proj_pos_c().set_x(x + (pitch + shift));
        }
    } else {
        count = count * 2 + 1;
        DBaseActor::at(this).scale().set_x(half);
        DBaseActor::at(this).scale().set_y(half);
        DBaseActor::at(this).scale().set_z(half);
        for offset in [0x5D0usize, 0x5D4, 0x5D8, 0x5FC, 0x600, 0x604, 0x5E8, 0x5EC] {
            platform::write_f32(this + offset, half);
        }
        DaDokanCannon::at(this).set_count(count);
        DaDokanCannon::at(this).set_pane_b_scale_x(half * count as f32);
        if f0 == 0 {
            let shift = eight * count as f32;
            DaDokanCannon::at(this).proj_pos_b().set_x((x - shift * half) - four);
            DaDokanCannon::at(this).proj_pos_c().set_x(x - (shift - eight));
        } else {
            let shift = eight * count as f32;
            DaDokanCannon::at(this).proj_pos_b().set_x((x + shift * half) + four);
            DaDokanCannon::at(this).proj_pos_c().set_x(x + (eight + shift));
        }
    }

    platform::write_u32(this + DaDokanCannon::OFFSET_SCALE_OUT_COPY, DaDokanCannon::at(this).scale_out_a().to_bits());
    DaDokanCannon::at(this).stage_offset().set_x(0.0);
    DaDokanCannon::at(this).stage_offset().set_y(0.0);
    DaDokanCannon::at(this).stage_offset().set_z(0.0);

    // observed: the rect handed to 0x8007FB10 depends on both nibbles.
    let offset = one + DaDokanCannon::at(this).count() as u32 as f32;
    if DaDokanCannon::at(this).grid_row() == 1 {
        if DaDokanCannon::at(this).grid_column() as u32 == 0 {
            platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 8, eight);
            platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT, -eight - pitch * offset);
        } else {
            platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT, -eight);
            platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 8, eight + pitch * offset);
        }
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 4, pitch);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 12, -pitch);
    } else if DaDokanCannon::at(this).grid_column() as u32 == 0 {
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 8, eight);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT, -(pitch * offset));
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 4, 32.0);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 12, 0.0);
    } else {
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT, -eight);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 8, pitch * offset);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 4, 32.0);
        platform::write_f32(this + DaDokanCannon::OFFSET_STAGE_RECT + 12, 0.0);
    }

    abi_call6!(
        0x8007_FB10,
        this + DaDokanCannon::OFFSET_STAGE_BOX,
        this,
        this + DaDokanCannon::OFFSET_STAGE_RECT,
        3u32,
        DActor::at(this).layer(),
        this + DaDokanCannon::OFFSET_SCALE_OUT_A
    );
    abi_call1!(0x8007_F900, this + DaDokanCannon::OFFSET_STAGE_BOX);
    abi_call1!(crate::platform::rel(0x8067_6E10), this);
    let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
    abi_call2!(ptr_at(vtable + 0x18), this + DActorState::OFFSET_STATE_MGR, crate::platform::rel(0x8082_9F98u32));
    1
}
