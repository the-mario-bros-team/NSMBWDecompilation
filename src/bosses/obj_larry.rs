//! `daObjLarry_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80714290Current, RecDaObjLarryUnk6d0, RecResultOf8023b760ObjLarry};
use crate::game::layouts::{DBaseActor, DaObjLarry};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Normalised position of one unsigned halfword inside an interval.
///
/// Returns `0.0` when the probe is outside the interval, `1.0` when it is past
/// the end, and `(probe - start) / (end - start)` otherwise. The two intervals
/// (`start < end` and `end < start`) are handled by mirrored branches. The
/// `^0x80000000` / `0x43300000` construction in the export is the PowerPC signed
/// int-to-double conversion of the halfword difference.
///
/// # Original
/// - Ghidra: `FUN_80713690` at `0x80713690` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713690_FUN_80713690.c`
///
/// # Arguments
/// * `probe` - address of the halfword being located.
/// * `start` - address of the interval start.
/// * `target` - address of the interval end.
///
/// # Returns
/// The ratio as a double (`0.0`/`1.0` from `0x807CCB80`/`0x807CCB70`).
///
/// # Side effects
/// None; the three words are only read.
///
/// # Safety
/// All three addresses must be readable halfwords.
///
/// # Confidence
/// high - both interval branches and the ratio are literal.
pub unsafe fn normalise_u16_position_80713690(probe: usize, start: usize, target: usize) -> f64 {
    let b = platform::read_u16(start) as i32;
    let c = platform::read_u16(target) as i32;
    let zero = platform::read_f32(crate::platform::rel(0x807C_CB80)) as f64;
    let one = platform::read_f32(crate::platform::rel(0x807C_CB70)) as f64;

    if b == c {
        return zero;
    }
    let a = platform::read_u16(probe) as i32;
    if b < c {
        if b < a {
            if a < c {
                // observed: `fdivs`: the quotient is rounded to single.
                return ((a - b) as f64 / (c - b) as f64) as f32 as f64;
            }
            return one;
        }
        return zero;
    }
    if a < b {
        if c < a {
            // observed: `fdivs`: the quotient is rounded to single.
            return ((a - b) as f64 / (c - b) as f64) as f32 as f64;
        }
        return one;
    }
    zero
}

/// Normalised position of one signed halfword inside an interval.
///
/// Identical to [`normalise_u16_position_80713690`] except that the three halfwords are read as
/// signed values, which is what the sibling angle sampler needs.
///
/// # Original
/// - Ghidra: `FUN_807137a0` at `0x807137A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807137a0_FUN_807137a0.c`
///
/// # Arguments
/// * `probe` - address of the signed halfword being located.
/// * `start` - address of the interval start.
/// * `target` - address of the interval end.
///
/// # Returns
/// The ratio as a double.
///
/// # Side effects
/// None; the three words are only read.
///
/// # Safety
/// All three addresses must be readable signed halfwords.
///
/// # Confidence
/// high - both interval branches and the ratio are literal.
pub unsafe fn normalise_i16_position_807137a0(probe: usize, start: usize, target: usize) -> f64 {
    let b = platform::read_u16(start) as i16 as i32;
    let c = platform::read_u16(target) as i16 as i32;
    let zero = platform::read_f32(crate::platform::rel(0x807C_CB80)) as f64;
    let one = platform::read_f32(crate::platform::rel(0x807C_CB70)) as f64;

    if b == c {
        return zero;
    }
    let a = platform::read_u16(probe) as i16 as i32;
    if b < c {
        if b < a {
            if a < c {
                // observed: `fdivs`: the quotient is rounded to single.
                return ((a - b) as f64 / (c - b) as f64) as f32 as f64;
            }
            return one;
        }
        return zero;
    }
    if a < b {
        if c < a {
            // observed: `fdivs`: the quotient is rounded to single.
            return ((a - b) as f64 / (c - b) as f64) as f32 as f64;
        }
        return one;
    }
    zero
}

/// Steps the `+0x6D6` angle by `0xB6` towards the `+0x6D4` interval and blends
/// the `+0x6D8` scalar into the actor height at `+0xB0`.
///
/// The halfword at `+0x6D6` is advanced by `0xB6` and then measured against the
/// interval anchored at `+0x6D4`: when the advanced value lies in the upper half
/// (`(value + 0x4000) <= 0x7FFF`) the signed sampler [`normalise_i16_position_807137a0`] is called
/// with the endpoints `0x8080_6D3E` (`0x4000`); otherwise the unsigned sampler
/// [`normalise_u16_position_80713690`] sees the two stack copies of the pair against `0x8080_6D40`
/// (`0xC000`). Crossing the interval sets the same flag in both arms. The body
/// then sets the `+0x584` clip's rate to the sampler's result (`0x801680E0`), dispatches slot `+0x1C` of
/// the `+0x544` interface, and writes
/// `state[0x8082_F8C4] + (y - 160.0) + (32.0 - |y|) * sin(angle / 256.0)` to
/// `+0xB0`, where `y` is `+0x6D8` and `angle` is the unsigned `+0x6D6`.
///
/// # Original
/// - Ghidra: `FUN_80713b00` at `0x80713B00` (376 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713b00_FUN_80713b00.c`
///
/// # Arguments
/// * `this` - actor: clip `+0x584`, `+0x544` interface, angle pair
///   `+0x6D4`/`+0x6D6`, scalar `+0x6D8`, height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6D6` (and `+0x6D4` through the sampler), `+0xB0`, advances the
/// clip and dispatches `+0x60` slot `+0xD4` with the `0x8082_F8DC` descriptor on
/// a crossing.
///
/// # Safety
/// `this`, the `+0x544` vtable, the `+0x60` vtable and the two halfwords at
/// `0x8080_6D3E`/`0x8080_6D40` must be readable.
///
/// # Confidence
/// high - every branch, endpoint and constant (`0x807C_CBF8` = `-160.0`,
/// `0x807C_CBFC` = `32.0`, `0x807C_CB74` = `0.00390625`, `0x807C_F38C` = `1.0`)
/// was read out of the REL; the `unaff_GQR3` switch is the `psq_l` of the
/// `+0x6D6` halfword through GQR3 (unsigned 16-bit). `0x8082_F8C4` is a `f32`
/// field of the REL's BSS workspace block at `0x8082_F8C0`; its runtime value is
/// not visible in this REL, so it is read rather than folded.
pub unsafe fn da_obj_larry_execute_state_brake(this: usize) {
    let old_angle = DaObjLarry::at(this).unk_6d4();
    let new_angle = DaObjLarry::at(this).unk_6d6().wrapping_add(0xB6);
    DaObjLarry::at(this).set_unk_6d6(new_angle);

    let mut crossed = false;
    // observed: either sampler leaves its result in `f1` for `0x801680E0`.
    let rate: f32;
    // observed: the first test is on the old `+0x6D4` value (`addi r0,r6,0x4000`).
    if old_angle.wrapping_add(0x4000) <= 0x7FFF {
        rate = call_u32x3_f32(
            platform::rel(0x8071_37A0),
            (this + DaObjLarry::OFFSET_UNK_6D6) as u32,
            platform::rel(0x8080_6D3E),
            (this + DaObjLarry::OFFSET_UNK_6D4) as u32,
        );
        if DaObjLarry::at(this).unk_6d6().wrapping_add(0x4000) > 0x7FFF {
            crossed = true;
        }
    } else {
        let pair = platform::GuestLocal::at_frame(0xA, [old_angle, new_angle]);
        let base = pair.as_ptr() as u32;
        rate = call_u32x3_f32(
            platform::rel(0x8071_3690),
            base + 2,
            platform::rel(0x8080_6D40),
            base,
        );
        if DaObjLarry::at(this).unk_6d6().wrapping_add(0x4000) <= 0x7FFF {
            crossed = true;
        }
    }

    call_f32_u32(
        0x8016_80E0,
        rate,
        (this + DaObjLarry::OFFSET_CHR_ANIM) as u32,
    );
    let update = ptr_at((DaObjLarry::at(this).model() as usize) + 0x1C);
    abi_call1!(update, (this + DaObjLarry::OFFSET_MODEL) as u32);

    let y = DaObjLarry::at(this).unk_6d8();
    let bias = y + platform::read_f32(crate::platform::rel(0x807C_CBF8)); // -160.0
    let span = platform::read_f32(crate::platform::rel(0x807C_CBFC)) - y.abs(); // 32.0
    let angle = DaObjLarry::at(this).unk_6d6() as f32;
    let wave = f32_of_f32(
        0x8023_7BD0,
        angle * platform::read_f32(crate::platform::rel(0x807C_CB74)), // 0.00390625
    );
    let base = platform::read_f32(crate::platform::rel(0x8082_F8C4));
    let center = platform::fadds(base as f64, bias as f64);
    let offset = platform::fmuls(span as f64, wave as f64);
    // fabs clears the sign in the span, while f31 still has the signed bias.
    // The last fadds uses the biased center as its first operand.
    let height = if center.is_nan() {
        center
    } else {
        platform::fadds(center as f64, offset as f64)
    };
    DBaseActor::at(this).pos().set_y(height);

    if crossed {
        let dispatch = actor_method(this, 0xD4);
        abi_call2!(dispatch, this as u32, crate::platform::rel(0x8082_F8DCu32));
    }
}

/// Re-derives the swing scalar `+0x6D8` and height `+0xB0` from the `+0x6D4`
/// angle pair.
///
/// # Original
/// - Ghidra: `FUN_80713250` at `0x8071_3250` (244 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80713250_FUN_80713250.c`
///
/// # Arguments
/// * `this` - actor: angle source `[[+0x6D0]+0xC]`, pair `+0x6D4`/`+0x6D6`,
///   scalar `+0x6D8`, height `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6D4`, `+0x6D6`, `+0x6D8` and `+0xB0`.
///
/// # Safety
/// `this` and `[[+0x6D0]+0xC]` must be readable.
///
/// # Confidence
/// high - the two `u16/256` sine inputs, the `8.0 * (-16.0 - 32.0*sin)` swing
/// scalar and the `state[0x8082_F8C4] + (swing - 160.0) + (32.0 - |swing|)*sin`
/// height match the already translated sibling [`da_obj_larry_execute_state_brake`]; `0x8082_F8C4`
/// is the BSS `f32` at the `0x8082_F8C0` workspace and is read, not folded.
pub unsafe fn da_obj_larry_initialize_state_stop(this: usize) {
    let source = DaObjLarry::at(this).unk_6d0() as usize;
    let angle = RecDaObjLarryUnk6d0::at(source).unk_c() as i16;
    DaObjLarry::at(this).set_unk_6d4(angle as u16);
    DaObjLarry::at(this).set_unk_6d6(angle as u16);

    // observed: the psq_l/GQR3 switch is the unsigned 16-bit sample of `angle`.
    let first = f32_of_f32(
        0x8023_7BD0,
        (angle as u16 as f32) * platform::read_f32(crate::platform::rel(0x807C_CB74)),
    );
    let swing = platform::read_f32(crate::platform::rel(0x807C_CB78))
        * ((platform::read_f32(crate::platform::rel(0x807C_CBF4)) - platform::read_f32(crate::platform::rel(0x807C_CBF8)))
            - platform::read_f32(crate::platform::rel(0x807C_CBFC)) * first);
    DaObjLarry::at(this).set_unk_6d8(swing);

    let span = platform::read_f32(crate::platform::rel(0x807C_CBFC)) - swing.abs();
    let second_angle = DaObjLarry::at(this).unk_6d6() as i16;
    let second = f32_of_f32(
        0x8023_7BD0,
        (second_angle as u16 as f32) * platform::read_f32(crate::platform::rel(0x807C_CB74)),
    );
    DBaseActor::at(this as usize).pos().set_y((platform::read_f32(crate::platform::rel(0x8082_F8C4)) + (swing + platform::read_f32(crate::platform::rel(0x807C_CBF8))))
            + span * second);
}


/// Releases a lift object's base state and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80714150` at `0x80714150` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714150_FUN_80714150.c`
///
/// # Arguments
/// * `state` - object base; null is accepted and returned unchanged.
/// * `free` - positive when the caller wants the storage released.
///
/// # Returns
/// `state`, matching the C's `return param_1`.
///
/// # Side effects
/// Runs the generic state destructor `0x8015F800(state, 0)` and then, when
/// `free > 0`, the allocator release `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object and `free` must describe its allocator.
///
/// # Confidence
/// high - the null/free guards and both calls are literal.
pub unsafe fn destroy_state_object_80714150(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Descends the `+0x30` child links and returns the deepest still-valid node.
///
/// # Original
/// - Ghidra: `FUN_80714290` at `0x80714290` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714290_FUN_80714290.c`
///
/// # Arguments
/// * `node` - first object in the chain; each object points at its child
///   through the word at `+0x30`.
///
/// # Returns
/// The object whose child answers non-zero to virtual `+0x0C`, or the child of
/// the fifth object (via one recursive call) when all five answer zero.
///
/// # Side effects
/// Five virtual `+0x0C` calls per level are performed through the child
/// objects; nothing is written.
///
/// # Safety
/// Every `+0x30` pointer must be null or a live object with a valid vtable.
///
/// # Confidence
/// high - the five unrolled tests and the recursion tail are literal; the
/// meaning of virtual `+0x0C` is `// unknown:`.
pub unsafe fn find_chain_node_80714290(node: usize) -> usize {
    let mut current = node;
    let mut level = 0;
    while level < 5 {
        let child = Rec80714290Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec80714290Current::at(current).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8071_4290u32), || find_chain_node_80714290(current))
}

/// Forwards an object destructor through the interface at `param_1 + 0x18`.
///
/// Same literal sequence as [`call_interface_slot_18_806512f0`]: `mr r5,r3`, `mr r3,r4`,
/// `addi r12,r5,0x18`, `bl 0x802DCBFC`.
///
/// # Original
/// - Ghidra: `FUN_80714430` at `0x80714430` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714430_FUN_80714430.c`
///
/// # Arguments
/// * `param_1` - interface base; `param_1 + 0x18` holds the descriptor triple.
/// * `param_2` - receiver passed in `r4`, becoming `r3` at the dispatch.
///
/// # Returns
/// Nothing observable; the dispatcher's `r3` is a destructor result.
///
/// # Side effects
/// Runs the interface method selected by the `param_1 + 0x18` descriptor.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}` descriptor
/// whose resolved slot is a callable destructor for `param_2`.
///
/// # Confidence
/// high - the four setup instructions before the dispatch are literal, and the
/// displacement `0x18` matches the raw `addi r12,r5,24`.
pub unsafe fn call_interface_slot_18_80714430(param_1: u32, param_2: u32) {
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80714460` at `0x80714460` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714460_FUN_80714460.c`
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
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole body;
/// the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_24_80714460(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}

/// Compares the `:`-suffix of the virtual object name with the given name.
///
/// # Original
/// - Ghidra: `FUN_80714370` at `0x80714370` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80714370_FUN_80714370.c`
///
/// # Arguments
/// * `this` - object whose virtual slot `0x20` returns a C string.
/// * `name` - candidate C string.
///
/// # Returns
/// `1` when both strings agree after their first `:`, `0` otherwise.
///
/// # Side effects
/// Calls `strchr` (`0x802E1C40`) twice, virtual slot `0x20`, and `strcmp`
/// (`0x802E1AB4`).
///
/// # Safety
/// Both strings must be NUL-terminated and the vtable live.
///
/// # Confidence
/// high - the `+1` skips are literal (`addi ...,1` after each `strchr`) and the
/// `== 0` to `1`/`0` fold is the explicit `beq`/`li r3,1`/`li r3,0` sequence.
pub unsafe fn compare_name_suffix_80714370(this: usize, name: usize) -> u32 {
    let mut wanted = name;
    let split = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    if split != 0 {
        wanted = split + 1;
    }
    let text = vmethod0(this, 0x20) as usize;
    let other = abi_call2!(0x802E_1C40, text, 0x3A) as usize;
    let compared = abi_call2!(0x802E_1AB4, other + 1, wanted);
    (compared == 0) as u32
}


/// Loads `g3d/boss_larry_block.brres` and its `M`/`L` parts.
///
/// # Original
/// `FUN_80712B90`, `0x80712B90`, 796 bytes,
/// `work/ghidra/rel-d_basesNP/export/80712b90_FUN_80712b90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Larry block object; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`, clip `+0x584`, magic `+0x5BC`, size record `+0x6D0`, `mt` byte
///   `+0x6E0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Selects `boss_larry_block_M/L` from the first two words of the size record,
/// repeats the same selection for `magic_boss_larry_block_M/L` and
/// `mt_block_M/L`, binds the model, the clip, the magic pane and the `mt`
/// byte, then releases the accessor.
///
/// # Safety
/// `actor` and the size record at `+0x6D0` must be live.
///
/// # Confidence
/// high - every branch and all six pane names are explicit.
pub unsafe fn load_larry_block_model_80712b90(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjLarry::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_6C98u32),
        crate::platform::rel(0x8080_6C7Cu32)
    );
    DaObjLarry::at(actor).set_res_file(resource);

    let params = DaObjLarry::at(actor).unk_6d0() as usize;
    let first = platform::read_i32(params);
    let second = platform::read_i32(params + 4);
    let medium = first == 4 && second == 7;
    let large = first == 5 && second == 7;

    let pane = if medium {
        crate::platform::rel(0x8080_6CACu32)
    } else if large {
        crate::platform::rel(0x8080_6CC0u32)
    } else {
        crate::platform::rel(0x8080_6CD4u32)
    };
    let model = abi_call2!(0x8023_9E30, actor + DaObjLarry::OFFSET_RES_FILE, pane);
    let mut model_binding = crate::platform::GuestLocal::at_frame(0x18, [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaObjLarry::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjLarry::OFFSET_ALLOCATOR,
        0x324,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjLarry::OFFSET_MODEL);

    let clip = abi_call2!(0x8023_A0B0, actor + DaObjLarry::OFFSET_RES_FILE, pane);
    let mut clip_model = crate::platform::GuestLocal::at_frame(0x14, [model]);
    let mut clip_source = crate::platform::GuestLocal::at_frame(0x10, [clip]);
    abi_call5!(
        0x8016_50D0,
        actor + DaObjLarry::OFFSET_CHR_ANIM,
        clip_model.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + DaObjLarry::OFFSET_ALLOCATOR,
        0
    );
    let mut clip_slot = crate::platform::GuestLocal::at_frame(0x20, [clip]);
    call_f32x2_u32x4(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x807C_CB80)),
        platform::read_f32(crate::platform::rel(0x807C_CB80)),
        (actor + DaObjLarry::OFFSET_MODEL) as u32,
        (actor + DaObjLarry::OFFSET_CHR_ANIM) as u32,
        clip_slot.as_mut_ptr() as u32,
        0,
    );

    let magic_pane = if medium {
        crate::platform::rel(0x8080_6CD8u32)
    } else if large {
        crate::platform::rel(0x8080_6CF4u32)
    } else {
        crate::platform::rel(0x8080_6CD4u32)
    };
    let magic = abi_call2!(0x8023_A270, actor + DaObjLarry::OFFSET_RES_FILE, magic_pane);
    let magic_model = crate::platform::GuestLocal::at_frame(0xC, [model]);
    let mut magic_source = crate::platform::GuestLocal::at_frame(8, [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjLarry::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjLarry::OFFSET_ALLOCATOR,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::at_frame(0x1C, [magic]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjLarry::OFFSET_TEX_SRT_ANIM,
        actor + DaObjLarry::OFFSET_MODEL,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjLarry::OFFSET_MODEL, 0x18, (actor + DaObjLarry::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CB70)),
        (actor + DaObjLarry::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );

    let mt_pane = if medium {
        crate::platform::rel(0x8080_6D10u32)
    } else if large {
        crate::platform::rel(0x8080_6D1Cu32)
    } else {
        crate::platform::rel(0x8080_6CD4u32)
    };
    let model_slot = crate::platform::GuestLocal::at_frame(0x24, [model]);
    let entry = abi_call2!(0x8023_B760, model_slot.as_mut_ptr() as u32, mt_pane);
    DaObjLarry::at(actor).set_unk_6e0(RecResultOf8023b760ObjLarry::at(entry as usize).unk_c() as u8);
    abi_call1!(0x8006_90E0, actor + DaObjLarry::OFFSET_ALLOCATOR);
}

/// Returns the main.dol table pointer `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80712870` at `0x80712870` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712870_FUN_80712870.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`. The REL has no data there, so the target is a
/// main.dol pointer table; its contents are `// unknown:`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched; the caller decides whether the pointer is valid.
///
/// # Confidence
/// high - the body is a single literal return.
pub unsafe fn return_data_80377a04_80712870() -> u32 {
    0x8037_7A04
}

/// Second getter of the main.dol table pointer `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80712880` at `0x80712880` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712880_FUN_80712880.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`; see [`return_data_80377a04_80712870`].
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_80712870`].
pub unsafe fn return_data_80377a04_80712880() -> u32 {
    0x8037_7A04
}

/// Third getter of the main.dol table pointer `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_80712890` at `0x80712890` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712890_FUN_80712890.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`; see [`return_data_80377a04_80712870`].
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_80712870`].
pub unsafe fn return_data_80377a04_80712890() -> u32 {
    0x8037_7A04
}

/// Fourth getter of the main.dol table pointer `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_807128a0` at `0x807128A0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807128a0_FUN_807128a0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`; see [`return_data_80377a04_80712870`].
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - byte-identical to [`return_data_80377a04_80712870`].
pub unsafe fn return_data_80377a04_807128a0() -> u32 {
    0x8037_7A04
}

/// Scales, rotates and re-attaches the block's `+0x544` model, then forwards one
/// rounded scale byte to its animation slot.
///
/// # Original
/// - Ghidra: `FUN_80712ff0` at `0x80712FF0` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80712ff0_FUN_80712ff0.c`
///
/// # Arguments
/// * `actor` - live block actor; model at `+0x544`, angle triple at
///   `+0x100..+0x104`, scale byte source at `+0x6E0`, value at `+0x6DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Uniform scale `1.0` (`0x807CCB70`), position rotation by the angle triple
/// (`0x80064AF0`), matrix build and three angle writes, model re-attach, one
/// `0x8000D5B0` record read and one `0x80168880` write.
///
/// # Safety
/// `actor` and its model object must be live.
///
/// # Confidence
/// medium - every call, offset and the `128` rounding factor are literal; the
/// record layout behind `0x8000D5B0`/`0x80168880` is `// unknown:`.
pub unsafe fn rebuild_model_transform_80712ff0(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_CB70));
    call_f32x3_u32(0x8016_A130, scale, scale, scale, (actor + DaObjLarry::OFFSET_MODEL) as u32);

    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);
    let mut angle = crate::platform::GuestLocal::new( [
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angle.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut part = crate::platform::GuestLocal::new( [angle[1]]);
    abi_call2!(0x8016_EDD0, actor + DBaseActor::OFFSET_MATRIX, part.as_mut_ptr() as u32);
    let mut part = crate::platform::GuestLocal::new( [angle[0]]);
    abi_call2!(0x8016_ECB0, actor + DBaseActor::OFFSET_MATRIX, part.as_mut_ptr() as u32);
    let mut part = crate::platform::GuestLocal::new( [angle[2]]);
    abi_call2!(0x8016_EEF0, actor + DBaseActor::OFFSET_MATRIX, part.as_mut_ptr() as u32);
    abi_call2!(0x8016_A170, actor + DaObjLarry::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);

    let mut record = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call4!(
        0x8000_D5B0,
        (record.as_mut_ptr() as *mut u32) as u32,
        actor + DaObjLarry::OFFSET_MODEL,
        DaObjLarry::at(actor).unk_6e0() as u32,
        2
    );
    // observed: the C computes `(int)(f * (float)(4503599627370624.0 - DAT_807CCB98))`.
    // 4503599627370624 is 2^52 + 128 and the double at 0x807CCB98 is 2^52, so the
    // factor is exactly 128.0.
    let scaled = (DaObjLarry::at(actor).unk_6dc()
        * (4503599627370624.0f64 - read_f64(crate::platform::rel(0x807C_CB98))) as f32) as i32;
    // observed: `CONCAT31` keeps the upper three bytes and replaces the low one.
    *record = (*record & 0xFFFF_FF00) | (scaled as u8 as u32);
    abi_call5!(
        0x8016_8880,
        actor + DaObjLarry::OFFSET_MODEL,
        DaObjLarry::at(actor).unk_6e0() as u32,
        2,
        (record.as_ptr() as *const u32) as u32,
        0
    );
}
