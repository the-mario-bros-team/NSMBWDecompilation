//! `daEnLw_c`: 10 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `daLiftWaterWheel_c` lift actor (`0x778` bytes).
///
/// Installs class vtable `0x807FCDF8` at `+0x60`, initialises the motion
/// holder at `+0x3D4`, clears `+0x3F0`, and builds four fixed arrays through
/// `0x802DC9A0`: an element array at `+0x434` (0x1C-byte elements, 4), the
/// word block at `+0x4B4` (0x40-byte elements, 4), the `0x80601E60` array at
/// `+0x5B4` (0xC-byte elements, 4), and the `0x800DB130` array at `+0x5F0`
/// (0x60-byte elements, 4). The three words at `+0x4A8..+0x4B0` are zeroed
/// before the second array is built.
///
/// # Original
/// `FUN_806E3970`, `0x806E3970`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e3970_FUN_806e3970.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or 0 when allocation fails.
///
/// # Side effects
/// Allocates memory, calls the base constructor `0x80066FC0` (Ghidra drops its
/// `this` argument), zeroes one small block, and builds four arrays.
///
/// # Safety
/// The allocator and every element constructor must be initialised.
///
/// # Confidence
/// medium - the body and both loops are explicit; the class name is
/// `// inferred:` from the adjacent state table.
pub unsafe fn da_en_lw_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x778) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u8(actor + 0x3D0, 0);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_CDF8));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        platform::write_u32(actor + 0x3F0, 0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + 0x3F4);

        // unknown: 0x8016A740/0x8016A780 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x434,
            0x8016_A740,
            0x8016_A780,
            0x1C,
            4
        );

        let mut cursor = actor + 0x4A8;
        platform::write_u32(actor + 0x4A4, 0);
        if cursor < actor + 0x4B4 {
            let mut count = ((actor + 0x4B7) - cursor) >> 2;
            while count != 0 {
                platform::write_u32(cursor, 0);
                cursor += 4;
                count -= 1;
            }
        }

        // unknown: 0x80169CD0/0x80169D20 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x4B4,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            4
        );
        // unknown: 0x80601E60/0x80601CD0 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x5B4,
            crate::platform::rel(0x8060_1E60u32),
            crate::platform::rel(0x8060_1CD0u32),
            0xC,
            4
        );
        // unknown: 0x800DB130/0x806691D0 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            actor + 0x5F0,
            0x800D_B130,
            crate::platform::rel(0x8066_91D0u32),
            0x60,
            4
        );
    }
    actor
}

// ---------------------------------------------------------------------------
// `lift_zen_hammer` actor (0x806E4330..0x806E44B0)
//
// Constructor and release helper of the `0x5E0`-byte lift actor whose model
// loader is the already translated [`load_lift_zen_hammer_model_806e4540`] (`g3d/lift_zen_hammer.brres`
// into `+0x3EC`/`+0x408`/`+0x40C`). The constructor's field block therefore
// lines up with that loader: accessor `+0x3EC`, resource `+0x408`, model
// `+0x40C`, four-controller array `+0x418`.
// ---------------------------------------------------------------------------

/// Releases an actor through `0x8015F800` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_806E4330` at `0x806E4330` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4330_FUN_806e4330.c`
///
/// # Arguments
/// * `object` - actor to release, or `0`.
/// * `mode` - `> 0` also frees the storage through `0x802B9280`.
///
/// # Returns
/// The `object` pointer.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` whenever `object != 0` (the C uses a comma
/// expression, so the release is unconditional) and frees when `mode > 0`.
///
/// # Safety
/// `object` must be a live actor and must not be used afterwards when
/// `mode > 0`.
///
/// # Confidence
/// high - the comma expression, the release and the conditional free are
/// literal.
pub unsafe fn s_f_state_virtual_id_da_en_lw_destruct(object: usize, mode: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if mode > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Installs the collision box of the four `0x60`-byte rail slots at `+0x5F0`.
///
/// # Original
/// - Ghidra: `FUN_806e3c50` at `0x806E3C50` (132 bytes; three zero words follow
///   at `0x806E3CD4..0x806E3CE0`)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3c50_FUN_806e3c50.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `addi r29,r3,0x5F0` right after it is the owner, and the epilogue
///   `bl` passes nothing (`void` routine).
/// - Corrected: the body previously stored here was a second copy of
///   `0x806E5370`'s translation (already present as [`construct_lift_zen_kaihei_806e5370`]) and did
///   not match the image at this address; it has been replaced with the actual
///   `FUN_806e3c50`.
///
/// # Arguments
/// - `owner`: the `test_lift`-style actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of the four slots at `+0x5F0..+0x770`: copies the global
/// `0x80429D28` byte to `+0x4A` and installs the collision box through
/// `0x800DB180` with the five floats `0x807CBC34`/`0x807CBC3C`/`0x807CBC40`/
/// `0x807CBC44` and the words `(slot base, owner, 0, 1, 0)`. (The slot base is
/// passed as-is, unlike [`setup_lift_water_wheel_planks_806e2460`], which passes `+0x6C`.)
///
/// # Safety
/// `owner` must be live and its four rail slots writable.
///
/// # Confidence
/// high - the loop bounds, the `0x60` stride, the five float operands and the
/// argument order are literal.
pub unsafe fn fn_806e3c50(owner: usize) {
    let mut plank = owner + 0x5F0;
    loop {
        let unit = platform::read_f32(crate::platform::rel(0x807C_BC34));
        platform::write_u8(plank + 0x4A, platform::read_u8(0x8042_9D28));
        call_f64x5_u32x5(
            0x800D_B180,
            unit as f64,
            unit as f64,
            platform::read_f32(crate::platform::rel(0x807C_BC3C)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BC40)) as f64,
            platform::read_f32(crate::platform::rel(0x807C_BC44)) as f64,
            plank as u32,
            owner as u32,
            0,
            1,
            0,
        );
        plank += 0x60;
        if plank >= owner + 0x770 {
            break;
        }
    }
}

/// Releases the four ride slots and the four rail blocks of the `test_lift`
/// family actor.
///
/// The four interface records live at `+0x4B4` with a `0x40`-byte stride; each
/// is released through vtable slot `+0x10` when its cached scene word at
/// `+0x448` (records at `0x1C` stride) no longer matches the current scene.
/// The four `0x60`-byte rail blocks at `+0x5F0..+0x770` are then destroyed with
/// `0x800DAED0`.
///
/// # Original
/// - Ghidra: `FUN_806e3ce0` at `0x806E3CE0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3ce0_FUN_806e3ce0.c`
///
/// # Arguments
/// * `this` - live actor of this family.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four virtual releases, four rail-block destructors, no stores.
///
/// # Safety
/// Every `+0x4B4` record must hold a live object at its first word; `0x8016A5D0`
/// must be callable with no arguments.
///
/// # Confidence
/// medium - the strides, guards and calls are literal; `0x8016A5D0` is printed
/// with no arguments, so its meaning is `// unknown:`.
pub unsafe fn fn_806e3ce0(this: usize) {
    let mut slot = this + 0x4B4;
    let mut owner = this;
    for _ in 0..4 {
        // unknown: 0x8016A5D0 takes no visible argument; the compare against the
        // record's cached +0x448 word is literal.
        let current = call0_ret(0x8016_A5D0);
        if platform::read_u32(owner + 0x448) != current {
            vmethod0(slot, 0x10);
        }
        slot += 0x40;
        owner += 0x1C;
    }

    let mut rail = this + 0x5F0;
    while rail < this + 0x770 {
        abi_call1!(0x800D_AED0, rail);
        rail += 0x60;
    }
}

/// Destroys the four `0x60`-byte rail blocks of the `test_lift` family actor.
///
/// # Original
/// - Ghidra: `FUN_806e3d80` at `0x806E3D80` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3d80_FUN_806e3d80.c`
///
/// # Arguments
/// * `this` - live actor of this family.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four virtual destructor calls through vtable slot `+0xC`.
///
/// # Safety
/// Each `0x60`-byte block must start with a valid vtable.
///
/// # Confidence
/// high - the loop bounds and the slot are literal.
pub unsafe fn fn_806e3d80(this: usize) {
    let mut rail = this + 0x5F0;
    while rail < this + 0x770 {
        vmethod0(rail, 0x0C);
        rail += 0x60;
    }
}

/// Loads the four `test_lift` models of a `test_lift`-family lift actor.
///
/// One four-iteration loop. Iteration `i` writes the triple
/// `(3.0, 0.5, 1.0)` (read from `0x807CBC50`/`0x807CBC54`/`0x807CBC58`) into the
/// `0xC`-byte element at `+0x5B4 + 0xC*i`, opens the NW4R accessor at
/// `+0x434 + 0x1C*i`, loads `g3d/test_lift.brres` under the `test_lift` name
/// through the main.dol archive manager at `0x8042A038`, stores the resource
/// word in the `4`-byte slot `+0x4A4 + 4*i`, resolves the `test_lift` pane from
/// that word and binds it into the `0x40`-byte model block at `+0x4B4 + 0x40*i`
/// with priority `0x20`.
///
/// # Original
/// - Ghidra: `FUN_806e3fc0` at `0x806E3FC0` (316 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3fc0_FUN_806e3fc0.c`
///
/// # Arguments
/// * `this` - live actor of the `test_lift` family; accessor array at `+0x434`
///   (`0x1C` stride, four), resource words at `+0x4A4` (`4` stride, four),
///   model blocks at `+0x4B4` (`0x40` stride, four), float triples at `+0x5B4`
///   (`0xC` stride, four).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The four float triples, four resource words and four model blocks are
/// rewritten; each iteration opens and closes one accessor and binds one model
/// through `0x8016A7F0` / `0x80239E30` / `0x80169D90` / `0x80064BF0` /
/// `0x8016A8E0`.
///
/// # Safety
/// `this` must be the actor built by the sibling constructor, the loader heap
/// `0x80377C48` and archive manager `0x8042A038` must be initialised, and every
/// element of the four arrays must be writable.
///
/// # Confidence
/// high - every offset, stride, guard argument and both strings
/// (`0x807FCDEC` = `test_lift`, `0x807FCDD8` = `g3d/test_lift.brres`) are
/// read out of the image, and the three `psq_st`/`psq_l f29..f31` pairs are
/// GQR0 scalar `f32` spills of the `lfs`-loaded constants (no paired-single
/// arithmetic remains once the `ldexpf` guards are dropped); the `r3` owner is
/// modelled as an ordinary argument because `0x802DCD5C` is a `_savegpr_N`
/// prologue fragment and preserves `r3`.
pub unsafe fn fn_806e3fc0(this: usize) {
    // observed: 0x802DCD5C is a `_savegpr_N` fragment (never emitted); r3
    // survives it, so the actor is the plain first argument.
    let scale_x = platform::read_f32(crate::platform::rel(0x807C_BC50));
    let scale_y = platform::read_f32(crate::platform::rel(0x807C_BC54));
    let scale_z = platform::read_f32(crate::platform::rel(0x807C_BC58));

    let mut element = this + 0x5B4;
    let mut accessor = this + 0x434;
    let mut resource = this + 0x4A4;
    let mut model = this + 0x4B4;
    for _ in 0..4 {
        platform::write_f32(element, scale_x);
        platform::write_f32(element + 4, scale_y);
        platform::write_f32(element + 8, scale_z);

        // unknown: 0x8016A7F0 opens an NW4R resource accessor; the five guard
        // arguments are literal (`-1`, loader heap, 0, 0x20, 0).
        abi_call6!(
            0x8016_A7F0,
            accessor,
            0xFFFF_FFFF,
            platform::read_u32(0x8037_7C48),
            0,
            0x20,
            0
        );
        // unknown: 0x800DF180 is the main.dol BRRES loader shared by the
        // sibling `g3d/*.brres` bodies.
        let handle = abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x807F_CDECu32), // "test_lift"
            crate::platform::rel(0x807F_CDD8u32)  // "g3d/test_lift.brres"
        );
        platform::write_u32(resource, handle);

        // observed: the freshly stored resource word is the holder passed to
        // the pane lookup, which is keyed by the same `test_lift` name.
        let pane = abi_call2!(0x8023_9E30, resource, crate::platform::rel(0x807F_CDECu32));
        let mut pane_binding = crate::platform::GuestLocal::new( [pane]);
        abi_call6!(
            0x8016_9D90,
            model,
            pane_binding.as_mut_ptr() as u32,
            accessor,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, model);
        abi_call1!(0x8016_A8E0, accessor);

        element += 0xC;
        accessor += 0x1C;
        resource += 4;
        model += 0x40;
    }
}

/// Rewrites the four `0x60`-stride ring segments at `+0x5F0` from the `+0x104`
/// angle.
///
/// # Original
/// - Ghidra: `FUN_806e3eb0` at `0x806E3EB0` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3eb0_FUN_806e3eb0.c`
///
/// # Arguments
/// * `this` - owner; segment table at `+0x5F0` (four `0x60`-byte entries) and
///   the base angle halfword at `+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one `+0x4C`/`+0x50` float pair per segment and advances the angle by
/// `0x4000` per step.
///
/// # Safety
/// `this + 0x5F0 .. this + 0x770` must be writable.
///
/// # Confidence
/// high - the `0x770 - 0x5F0 = 0x180` / `0x60` trip count, the `psq_l ...,1,3`
/// unsigned-16 sample, `0x807CBC48 = 0.00390625` and `0x807CBC4C = 96.0` are
/// literal. `0x802DCD74` is a `_savegpr` helper (its `r3` survives), so the
/// `int` base Ghidra recovered from its return value is the incoming argument.
pub unsafe fn fn_806e3eb0(this: usize) {
    let mut angle = platform::read_u16(this + 0x104);
    let mut slot = this + 0x5F0;
    let end = this + 0x770;
    while slot < end {
        // observed: the same halfword is re-sampled for both components.
        let radians = angle as f32 * 0.00390625;
        // inferred: 0x80237C40 is the cosine helper and 0x80237BD0 the sine
        // helper, the convention already recorded for the `+0xE8`/`+0xEC`
        // pair elsewhere in this module.
        let cosine = f32_of_f32(0x8023_7C40, radians);
        let sine = f32_of_f32(0x8023_7BD0, radians);
        platform::write_f32(slot + 0x4C, cosine * 96.0);
        platform::write_f32(slot + 0x50, sine * 96.0);
        angle = angle.wrapping_add(0x4000);
        slot += 0x60;
    }
}

/// Dispatches the interface embedded at `this + 0x5E4` and returns 1.
///
/// # Original
/// - Ghidra: `FUN_806e3be0` at `0x806E3BE0` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e3be0_FUN_806e3be0.c`
///
/// # Arguments
/// * `this` - object carrying the `+0x5E4` descriptor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `this + 0x5E4` must hold a valid descriptor.
///
/// # Confidence
/// high - `addi r12,r3,0x5E4`, the `bl 0x802DCBFC`, and the `li r3,1`
/// override are literal.
pub unsafe fn fn_806e3be0(this: usize) -> u32 {
    interface_call(this, this as u32, 0x5E4);
    1
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e4450` at `0x806E4450` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4450_FUN_806e4450.c`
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
/// - Ghidra: `FUN_806e4450` at `0x806E4450` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4450_FUN_806e4450.c`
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
pub unsafe fn s_f_state_id_da_en_lw_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e4480` at `0x806E4480` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4480_FUN_806e4480.c`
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
/// - Ghidra: `FUN_806e4480` at `0x806E4480` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e4480_FUN_806e4480.c`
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
pub unsafe fn s_f_state_id_da_en_lw_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
