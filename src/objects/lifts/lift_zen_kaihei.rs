//! `daLiftZenKaihei_c`: 13 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};


/// Per-frame composite for the `lift_zen_kaihei` actor.
///
/// # Original
/// - Ghidra: `FUN_806E5680` at `0x806E5680` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5680_FUN_806e5680.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; particle block `+0x428`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the state dispatcher (`0x806E4F10`), the particle update
/// (`0x800D7820`), the state body (`0x806E4F30`) and the position apply
/// [`fn_806e52d0`].
///
/// # Safety
/// `actor` must be live and its state byte `+0x588` valid for the dispatcher.
///
/// # Confidence
/// medium - the four calls are literal; `0x806E4F10` is the jump-table switch
/// whose targets Ghidra could not recover, so it and `0x806E4F30` stay as
/// address-only calls.
pub unsafe fn fn_806e5680(actor: usize) {
    // observed: the export prints `FUN_806e4f10()` and `FUN_806e4f30(param_1)`
    // with the actor dropped from the first call.
    abi_call1!(crate::platform::rel(0x806E_4F10), actor);
    abi_call1!(0x800D_7820, actor + 0x428);
    abi_call1!(crate::platform::rel(0x806E_4F30), actor);
    fn_806e52d0(actor);
}


/// Third `0x806511D0`-shape state destructor.
///
/// # Original
/// - Ghidra: `FUN_806e5940` at `0x806E5940` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5940_FUN_806e5940.c`
///
/// # Arguments
/// * `state` - state object, or null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - identical to [`fn_806e0720`] except the branch words
/// (`0x4BA79E99`, `0x4BBD3909`).
pub unsafe fn fn_806e5940(state: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_806e5a60` at `0x806E5A60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5a60_FUN_806e5a60.c`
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
/// - Ghidra: `FUN_806e5a60` at `0x806E5A60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5a60_FUN_806e5a60.c`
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
pub unsafe fn fn_806e5a60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e5a90` at `0x806E5A90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5a90_FUN_806e5a90.c`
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
/// - Ghidra: `FUN_806e5a90` at `0x806E5A90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5a90_FUN_806e5a90.c`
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
pub unsafe fn fn_806e5a90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/lift_zen_kaihei.brres`, its model and its clip.
///
/// # Original
/// `FUN_806E4DA0`, `0x806E4DA0`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e4da0_FUN_806e4da0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, clip `+0x3FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_zen_kaihei_807fd208` from
/// `s_g3d_lift_zen_kaihei_brres_807fd1ec`, binds the model with priority
/// `0x128`, then creates and binds the same-named clip at `+0x3FC`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the priority and the clip binding are explicit.
pub unsafe fn fn_806e4da0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_D208u32),
        crate::platform::rel(0x807F_D1ECu32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, crate::platform::rel(0x807F_D208u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let clip = abi_call2!(0x8023_A190, actor + 0x3EC, crate::platform::rel(0x807F_D208u32));
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [clip]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x3FC,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

// ---------------------------------------------------------------------------
// `lift_zen_kaihei` member tail (0x806E4E90..0x806E5680)
//
// The class whose model/clip loader is the already translated [`fn_806e4da0`]:
// accessor `+0x3D0`, resource `+0x3EC`, model `+0x3F0`, clip `+0x3FC`. The
// bodies below add the clip play call, the axis-flag save/restore used while
// riding, the state-event selector and the per-frame composite.
// ---------------------------------------------------------------------------

/// Binds the `lift_zen_kaihei` clip and plays it from `mode`.
///
/// # Original
/// - Ghidra: `FUN_806E4E90` at `0x806E4E90` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4e90_FUN_806e4e90.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; resource `+0x3EC`, model `+0x3F0`,
///   clip `+0x3FC`.
/// * `mode` - start mode handed to `0x80165FD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Looks up `s_lift_zen_kaihei_807fd208` on the resource, starts the clip
/// through `0x80165FD0`, and dispatches model virtual `+0x18` with the clip.
///
/// # Safety
/// `actor` must be live with a bound model and clip.
///
/// # Confidence
/// high - the string, the five arguments and the virtual call are literal.
pub unsafe fn fn_806e4e90(actor: usize, mode: u32) {
    let clip = abi_call2!(0x8023_A190, actor + 0x3EC, crate::platform::rel(0x807F_D208u32));
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    abi_call5!(
        0x8016_5FD0,
        actor + 0x3FC,
        actor + 0x3F0,
        clip_slot.as_mut_ptr() as u32,
        0,
        mode
    );
    vmethod1(actor + 0x3F0, 0x18, (actor + 0x3FC) as u32);
}

/// Saves the actor position into the `+0x584` slot, choosing the axis from the
/// rider flag.
///
/// # Original
/// - Ghidra: `FUN_806E52A0` at `0x806E52A0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e52a0_FUN_806e52a0.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; axis flag `+0x49D`, slot `+0x584`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0xAC` into `+0x584` when `+0x49D` is clear, otherwise `+0xB0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the one flag and the two word copies are literal.
pub unsafe fn fn_806e52a0(actor: usize) {
    if platform::read_u8(actor + 0x49D) == 0 {
        platform::write_u32(actor + 0x584, DBaseActor::at(actor).pos().x().to_bits());
    } else {
        platform::write_u32(actor + 0x584, DBaseActor::at(actor).pos().y().to_bits());
    }
}

/// Applies the saved `+0x584` slot plus the `+0x484` offset to the axis chosen
/// by the rider flag.
///
/// # Original
/// - Ghidra: `FUN_806E52D0` at `0x806E52D0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e52d0_FUN_806e52d0.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; axis flag `+0x49D`, slot `+0x584`,
///   offset `+0x484`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC` (flag clear) or `+0xB0` (flag set) with
/// `slot + offset`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch, the add and both stores are literal.
pub unsafe fn fn_806e52d0(actor: usize) {
    let position = platform::read_f32(actor + 0x584) + platform::read_f32(actor + 0x484);
    if platform::read_u8(actor + 0x49D) == 0 {
        DBaseActor::at(actor).pos().set_x(position);
    } else {
        DBaseActor::at(actor).pos().set_y(position);
    }
}

/// Selects the `lift_zen_kaihei` state event from a packed flag word.
///
/// # Original
/// - Ghidra: `FUN_806E5300` at `0x806E5300` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5300_FUN_806e5300.c`
///
/// # Arguments
/// * `actor` - live `lift_zen_kaihei` actor; state interface `+0x394`, particle
///   block `+0x428`.
/// * `flags` - packed parameter; bits `0xC..0xF` select the branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// With bits `0xC..0xF` zero, raises `0x8082E1D0` on `+0x394`; otherwise resets
/// `+0x428` through `0x800D7880` and raises `0x8082E210`.
///
/// # Safety
/// `actor` must be live with a valid interface at `+0x394`.
///
/// # Confidence
/// high - the mask, both event pointers and the reset are literal.
pub unsafe fn fn_806e5300(actor: usize, flags: u32) {
    if (flags >> 0xC) & 0xF == 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E1D0));
    } else {
        abi_call1!(0x800D_7880, actor + 0x428);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E210));
    }
}

/// Tail-dispatches virtual slot `0x14` when the `+0x588` flag is non-zero.
///
/// # Original
/// - Ghidra: `FUN_806e4f10` at `0x806E4F10` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4f10_FUN_806e4f10.c`
///
/// # Arguments
/// * `this` - object: gate byte `+0x588`, sub-object `+0x3FC`.
///
/// # Returns
/// Nothing; the dispatch is a `bcctr` tail call and its value is not used by
/// this function.
///
/// # Side effects
/// May enter the slot without a new frame.
///
/// # Safety
/// `this` must be a live object; when the gate is set, `*(this+0x3FC)` must be
/// a valid vtable with a `0x14` entry.
///
/// # Confidence
/// high - `lbz` + `cmpi` + `beqlr` then `lwzu r12,0x3FC(r3)`; the receiver at
/// the dispatch is `this+0x3FC` because `lwzu` updates `r3`.
pub unsafe fn fn_806e4f10(this: usize) {
    // observed: `bclr 12,2` (beqlr) returns when the byte is zero.
    if platform::read_u8(this + 0x588) == 0 {
        return;
    }
    vmethod0(this + 0x3FC, 0x14);
}

/// Drives the four-state clip cross-fade of the `lift_zen_kaihei` lift actor.
///
/// Watches the actor's "target present" predicate (the animator object's slot
/// `+0x28` then slot `+0x14` with the zero type tag at `0x803717E0`) and the
/// approach counter at `+0x48C`, re-binding the idle clip (`mode 1`) or the open
/// clip (`mode 3`) and re-seating its time.
///
/// # Original
/// - Ghidra: `FUN_806e4f30` at `0x806E4F30` (880 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4f30_FUN_806e4f30.c`
///
/// # Arguments
/// * `this` - lift actor; model holder `+0x3F0`, clip `+0x3FC`, animator
///   `+0x428`, counter `+0x48C` (unsigned), direction `+0x49C`, state `+0x588`.
///
/// # Returns
/// Nothing; the last callee's `r3` survives, exactly as in the image.
///
/// # Side effects
/// Re-binds the clip through `0x806E4E90`, sets its time through `0x801662F0`
/// and rewrites the state byte.
///
/// # Safety
/// `this` must be live through `+0x588` and the animator sub-object must expose
/// valid slots `+0x28`/`+0x14`.
///
/// # Confidence
/// high - all 220 words decode; `unaff_GQR0`/`ldexpf` in the export are the four
/// `psq_st f28..f31,qr0,0` prologue spills and contain no arithmetic.
pub unsafe fn fn_806e4f30(this: usize) {
    let clip = this + 0x3FC;
    // observed: 0x80166380/0x80166360 return the clip start/end time in f1; the
    // export's `double` is the missing-prototype rendering.
    let start = call_u32x2_f32(0x8016_6380, clip as u32, 0u32);
    let end = call_u32x2_f32(0x8016_6360, clip as u32, 0u32);
    let span = end - start;
    // observed: the `2^52` ladder at 0x807CBCB0 converts `+0x48C` as unsigned.
    let counter = platform::read_u32(this + 0x48C) as f32;
    let state = platform::read_u8(this + 0x588);

    // observed: `(*(*(this+0x428)+0x28))(this+0x428)` and then slot `+0x14`
    // with the `main.dol` BSS type tag at 0x803717E0.
    let animator = this + 0x428;
    let motion =
        abi_call1!(ptr_at(platform::read_u32(animator) as usize + 0x28), animator) as usize;
    let has = abi_call2!(
        ptr_at(platform::read_u32(motion) as usize + 0x14),
        motion,
        0x8037_17E0u32
    ) != 0;

    let set_time = |value: f32| call_u32x2_f32_arg(0x8016_62F0, clip as u32, 0u32, value);

    if state == 1 {
        if has && platform::read_u8(this + 0x49C) == 0 && counter < span {
            abi_call2!(crate::platform::rel(0x806E_4E90), this, 3u32);
            set_time(start + counter);
            platform::write_u8(this + 0x588, 2);
        }
    } else if state == 2 {
        // observed: `counter <= 35.0` is the `fcmpo` + `cror 2,0,2` idiom.
        if has && platform::read_u8(this + 0x49C) == 1 && counter <= 35.0 {
            abi_call2!(crate::platform::rel(0x806E_4E90), this, 1u32);
            set_time((35.0 - counter) + start);
            platform::write_u8(this + 0x588, 1);
        }
    } else if has {
        if platform::read_u8(this + 0x49C) == 1 {
            if counter <= 35.0 {
                abi_call2!(crate::platform::rel(0x806E_4E90), this, 1u32);
                set_time((35.0 - counter) + start);
                platform::write_u8(this + 0x588, 1);
            } else {
                abi_call2!(crate::platform::rel(0x806E_4E90), this, 3u32);
                set_time(start);
                platform::write_u8(this + 0x588, 2);
            }
        } else if counter < span {
            abi_call2!(crate::platform::rel(0x806E_4E90), this, 3u32);
            set_time(counter + start);
            platform::write_u8(this + 0x588, 2);
        } else {
            abi_call2!(crate::platform::rel(0x806E_4E90), this, 1u32);
            set_time(end);
            platform::write_u8(this + 0x588, 1);
        }
    } else if platform::read_u8(this + 0x49C) == 1 {
        abi_call2!(crate::platform::rel(0x806E_4E90), this, 3u32);
        set_time(start);
        platform::write_u8(this + 0x588, 2);
    } else {
        abi_call2!(crate::platform::rel(0x806E_4E90), this, 1u32);
        set_time(end);
        platform::write_u8(this + 0x588, 1);
    }
}

/// Constructs the `lift_zen_kaihei` actor in place.
///
/// The packed parameter word `+0x4` selects the variant: nibble `0xC..0xF` is
/// the lane index, bit `0x18` the side latch (also `+2` in the `0x800D77D0`
/// argument), `0x10..0x13`/`0x14..0x17` the two further `0x800D77D0` selectors
/// and `0x8..0x9` the last one. The published transform is
/// `+0x318 = 48.0`, `+0x31C = 544.0 + 16.0*index`,
/// `+0x320 = 24.0`, `+0x324 = -16.0 - 8.0*index` (`+ 8.0*index` when the latch
/// is set), and `+0xD0/+0xD4/+0xD8 = 24.0/-16.0/0.0`. The NW4R animation at
/// `+0x4A0` is then built with `0.0/0.0/48.0/-32.0`, `0x806E4CC0`,
/// `0x806E4D10`, mode `3`, the two callbacks `0x806E4D60`/`0x806E4D80` and the
/// `+0x570` flag are set, the state event and the position are applied.
///
/// # Original
/// - Ghidra: `FUN_806e5370` at `0x806E_5370` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5370_FUN_806e5370.c`
///
/// # Arguments
/// * `this` - freshly allocated `lift_zen_kaihei` object; parameter word `+0x4`,
///   particle block `+0x428`, node `+0x318..+0x324`, position `+0xD0`, animation
///   `+0x4A0`, callbacks `+0x4EC`/`+0x4F0`, flag `+0x570`.
///
/// # Returns
/// `1` (the `li r3,1` before `_restgpr` survives).
///
/// # Side effects
/// Writes the particle setup, the transform, the animation owner and its two
/// callbacks, then runs `fn_806e52a0`, `0x806E4DA0`, `0x8007FA40`,
/// `0x8007F900`, `fn_806e5300` and `fn_806e52d0`.
///
/// # Safety
/// `this` must hold `0x4B0` writable bytes and a valid `+0x394` interface.
///
/// # Confidence
/// high - the six `rlwinm` selectors, the `0x800D77D0` argument order, every
/// constant at `0x807CBCA0..0x807CBCD0` (`-16.0`, `8.0`, `24.0`, `48.0`, `544.0`,
/// `16.0`, `-32.0`, `0.0`), the animation argument list and the two callback
/// addresses are literal. The `(double)CONCAT44(0x43300000, index) - 2^52`
/// idiom is `index as f32`: the `fsubs` pair subtracts exactly and rounds the
/// small result to single. This function carries the allocated object in the
/// incoming `r3`; Ghidra dropped it and bound `r3` to its `_savegpr` return.
pub unsafe fn fn_806e5370(this: usize) -> u32 {
    let flags = platform::read_u32(this + 4);
    let index = (flags >> 12) & 0xF;
    let latch = (flags >> 24) & 1;

    platform::call6(
        0x800D_77D0,
        (this + 0x428) as u32,
        index,
        latch + 2,
        (flags >> 16) & 0xF,
        (flags >> 20) & 0xF,
        (flags >> 8) & 3,
    );
    fn_806e52a0(this);

    // observed: both `fsubs` operands are `2^52 + index` and `2^52`, so the
    // difference is the exact single-precision value of `index`.
    let step = platform::read_f32(crate::platform::rel(0x807C_BCBC)) * index as f32; // 8.0 * index
    let base = platform::read_f32(crate::platform::rel(0x807C_BCB8)); // -16.0
    let height = if latch == 0 { base - step } else { base + step };

    DActor::at(this).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_BCC0))); // 24.0
    DActor::at(this).visible_offset().set_y(height);
    DActor::at(this).visible_size().set_x(platform::read_f32(crate::platform::rel(0x807C_BCC4))); // 48.0
    DActor::at(this).visible_size().set_y(platform::read_f32(crate::platform::rel(0x807C_BCC8)) + platform::read_f32(crate::platform::rel(0x807C_BCCC)) * index as f32);
    DBaseActor::at(this).center_offset().set_x(platform::read_f32(crate::platform::rel(0x807C_BCC0))); // 24.0
    DBaseActor::at(this).center_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_BCB8))); // -16.0
    DBaseActor::at(this).center_offset().set_z(platform::read_f32(crate::platform::rel(0x807C_BCA4))); // 0.0

    abi_call1!(crate::platform::rel(0x806E_4DA0), this);
    call_f32x4_u32x8(
        0x8007_FA40,
        platform::read_f32(crate::platform::rel(0x807C_BCA4)), // 0.0
        platform::read_f32(crate::platform::rel(0x807C_BCA4)), // 0.0 (the `fmr f2,f1` copy)
        platform::read_f32(crate::platform::rel(0x807C_BCC4)), // 48.0
        platform::read_f32(crate::platform::rel(0x807C_BCD0)), // -32.0
        (this + 0x4A0) as u32,
        this as u32,
        crate::platform::rel(0x806E_4CC0),
        crate::platform::rel(0x806E_4D10),
        0,
        3,
        0,
        0,
    );
    platform::write_u32(this + 0x4EC, crate::platform::rel(0x806E_4D60));
    platform::write_u32(this + 0x4F0, crate::platform::rel(0x806E_4D80));
    platform::write_u32(this + 0x4F4, 0);
    platform::write_u32(this + 0x570, 1);

    abi_call1!(0x8007_F900, this + 0x4A0);
    crate::platform::in_frame(crate::platform::rel(0x806E_5300u32), || fn_806e5300(this, flags));
    fn_806e52d0(this);
    1
}

/// Rebuilds the `+0x7C` matrix from the actor's world position and re-binds the
/// model.
///
/// The position comes out of `0x8006CED0`, the matrix is built at `+0x7C` with
/// `0x801C0BD0`, and the model object at `+0x3F0` receives the matrix and the
/// parent transform from `+0xDC` before its update slot `+0x14` runs.
///
/// # Original
/// - Ghidra: `FUN_806e5580` at `0x806E5580` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e5580_FUN_806e5580.c`
///
/// # Arguments
/// * `actor` - live lift actor; matrix `+0x7C`, model `+0x3F0`, parent
///   transform `+0xDC`.
///
/// # Returns
/// `1`, the constant `li r3,1` result.
///
/// # Side effects
/// Reads the world position (`0x8006CED0`), builds the transform at `+0x7C`
/// (`0x801C0BD0`), copies it into the model (`0x8016A170`), installs the parent
/// transform (`0x8016A150`) and calls model virtual `+0x14`.
///
/// # Safety
/// `actor` must be live and `+0x3F0` must hold an initialised model object.
///
/// # Confidence
/// high - every call, offset and the constant return are literal; the three
/// floats spilled to the frame before `0x801C0BD0` are that call's lost
/// position arguments, the same idiom as [`fn_806c9b70`] and [`fn_806e2d00`].
pub unsafe fn fn_806e5580(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);
    // observed: the C prints only the matrix argument; the three stack floats
    // loaded immediately before the call are its position arguments.
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3F0, 0x14);
    1
}
