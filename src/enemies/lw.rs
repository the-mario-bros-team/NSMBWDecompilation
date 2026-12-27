//! Module: daEnLw_c, a lift actor whose model set is the test_lift archive.
//! Main class: daEnLw_c, built on dActor_c (its constructor calls 0x80066FC0, not dEn_c); own fields start at 0x394.
//! Constructor: da_en_lw_c_class_init allocates the actor and builds the accessor, model, scale and rail arrays.
//! Rails: four 0x60-byte rail segments whose ring positions lw_set_rail_ring_positions_806e3eb0 rewrites, and whose collision boxes lw_init_four_rails_for_owner_806e3c50 installs.
//! Models: lw_load_test_lift_models_806e3fc0 loads the test_lift set; lw_call_slot_vmethod_10_if_stale_then_rail_800daed0_806e3ce0 and lw_call_rail_vmethod_0c_806e3d80 release the slots and rails.
//! Start reading at da_en_lw_c_class_init, then lw_load_test_lift_models_806e3fc0.

#![allow(unused_imports)]

use crate::game::layouts::{DBase};
use crate::game::layouts::{DBaseActor, DaEnLw, LiftRail, ScaleEntry};
use crate::platform::GuestLocal;
use crate::game::bases::*;
use crate::platform::rel;


/// Allocates the lift actor, runs its base constructor, installs the class vtable, clears the flag
/// and the handle block, and builds the accessor, model, scale and rail arrays. Returns the new
/// actor, or 0 if allocation fails.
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
    let lift = DaEnLw::at(actor);
    let fbase = DBase::at(actor);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        lift.set_unk_3d0(0);
        fbase.set_unk_60(rel(0x807F_CDF8));
        abi_call1!(0x8006_9020, actor + 0x3D4);
        lift.set_unk_3f0(0);
        // unknown: 0x80169CD0 initialises an embedded motion sub-object.
        abi_call1!(0x8016_9CD0, actor + 0x3F4);

        // unknown: 0x8016A740/0x8016A780 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            lift.unk_434_addr() as usize,
            0x8016_A740,
            0x8016_A780,
            0x1C,
            4
        );

        // observed: `cmpl`/`subf`/`rlwinm` on 32-bit addresses.
        let mut cursor = (actor as u32).wrapping_add(0x4A8);
        let end = lift.unk_4b4_addr();
        platform::write_u32(lift.unk_4a4_addr() as usize, 0);
        if cursor < end {
            let mut count = end.wrapping_add(3).wrapping_sub(cursor) >> 2;
            while count != 0 {
                platform::write_u32(cursor as usize, 0);
                cursor = cursor.wrapping_add(4);
                count -= 1;
            }
        }

        // unknown: 0x80169CD0/0x80169D20 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            lift.unk_4b4_addr() as usize,
            0x8016_9CD0,
            0x8016_9D20,
            0x40,
            4
        );
        // unknown: 0x80601E60/0x80601CD0 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            lift.scales_addr() as usize,
            rel(0x8060_1E60u32),
            rel(0x8060_1CD0u32),
            0xC,
            4
        );
        // unknown: 0x800DB130/0x806691D0 are the element constructor and
        // destructor passed to the array builder 0x802DC9A0.
        abi_call5!(
            0x802D_C9A0,
            lift.rails_addr() as usize,
            0x800D_B130,
            rel(0x8066_91D0u32),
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

/// Releases the actor when it is non-zero, and frees its storage as well when the mode is positive.
/// Returns the actor.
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

/// Installs the collision box for each of the four rail segments of the lift, attached to the
/// owner, after copying a shared flag byte into each segment.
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
///   `0x806E5370`'s translation (already present as [`create_lift_zen_kaihei_806e5370`]) and did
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
pub unsafe fn lw_init_four_rails_for_owner_806e3c50(owner: usize) {
    let lift = DaEnLw::at(owner);
    let mut plank = lift.rails_addr() as usize;
    loop {
        let unit = platform::read_f32(rel(0x807C_BC34));
        LiftRail::at(plank).set_unk_4a(platform::read_u8(0x8042_9D28));
        call_f64x5_u32x5(
            0x800D_B180,
            unit as f64,
            unit as f64,
            platform::read_f32(rel(0x807C_BC3C)) as f64,
            platform::read_f32(rel(0x807C_BC40)) as f64,
            platform::read_f32(rel(0x807C_BC44)) as f64,
            plank as u32,
            owner as u32,
            0,
            1,
            0,
        );
        plank += 0x60;
        if plank >= lift.unk_770_addr() as usize {
            break;
        }
    }
}

/// Releases the lift's model slots, each only when its cached scene word no longer matches the
/// current scene, and then destroys the four rail segments.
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
pub unsafe fn lw_call_slot_vmethod_10_if_stale_then_rail_800daed0_806e3ce0(this: usize) {
    let lift = DaEnLw::at(this);
    let mut slot = lift.unk_4b4_addr() as usize;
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

    let mut rail = lift.rails_addr() as usize;
    while rail < lift.unk_770_addr() as usize {
        abi_call1!(0x800D_AED0, rail);
        rail += 0x60;
    }
}

/// Calls the virtual destructor of each of the four rail segments.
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
pub unsafe fn lw_call_rail_vmethod_0c_806e3d80(this: usize) {
    let lift = DaEnLw::at(this);
    let mut rail = lift.rails_addr() as usize;
    while rail < lift.unk_770_addr() as usize {
        vmethod0(rail, 0x0C);
        rail += 0x60;
    }
}

/// Loads the test_lift model set. For each of the four entries it sets the scale triple, opens an
/// accessor, loads the test_lift archive, stores the resource handle, looks up the test_lift pane,
/// binds it to the model with priority, and then finishes the model and the accessor.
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
pub unsafe fn lw_load_test_lift_models_806e3fc0(this: usize) {
    let lift = DaEnLw::at(this);
    // observed: 0x802DCD5C is a `_savegpr_N` fragment (never emitted); r3
    // survives it, so the actor is the plain first argument.
    let scale_x = platform::read_f32(rel(0x807C_BC50));
    let scale_y = platform::read_f32(rel(0x807C_BC54));
    let scale_z = platform::read_f32(rel(0x807C_BC58));

    let mut element = lift.scales_addr() as usize;
    let mut accessor = lift.unk_434_addr() as usize;
    let mut resource = lift.unk_4a4_addr() as usize;
    let mut model = lift.unk_4b4_addr() as usize;
    for _ in 0..4 {
        ScaleEntry::at(element).set_scale_x(scale_x);
        ScaleEntry::at(element).set_scale_y(scale_y);
        ScaleEntry::at(element).set_scale_z(scale_z);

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
            rel(0x807F_CDECu32), // "test_lift"
            rel(0x807F_CDD8u32)  // "g3d/test_lift.brres"
        );
        platform::write_u32(resource, handle);

        // observed: the freshly stored resource word is the holder passed to
        // the pane lookup, which is keyed by the same `test_lift` name.
        let pane = abi_call2!(0x8023_9E30, resource, rel(0x807F_CDECu32));
        let mut pane_binding = GuestLocal::new([pane]);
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

/// Rewrites the ring positions of the four rail segments: each segment gets the cosine and sine of
/// an angle, scaled by 96. The angle starts from the lift's base angle and advances by a quarter
/// turn per segment.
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
pub unsafe fn lw_set_rail_ring_positions_806e3eb0(this: usize) {
    let lift = DaEnLw::at(this);
    let body = DBaseActor::at(this);
    let mut angle = (body.angle().z() as u16);
    let mut slot = lift.rails_addr() as usize;
    let end = lift.unk_770_addr() as usize;
    while slot < end {
        // observed: the same halfword is re-sampled for both components.
        let radians = angle as f32 * 0.00390625;
        // inferred: 0x80237C40 is the cosine helper and 0x80237BD0 the sine
        // helper, the convention already recorded for the `+0xE8`/`+0xEC`
        // pair elsewhere in this module.
        let cosine = f32_of_f32(0x8023_7C40, radians);
        let sine = f32_of_f32(0x8023_7BD0, radians);
        LiftRail::at(slot).set_ring_x(cosine * 96.0);
        LiftRail::at(slot).set_ring_y(sine * 96.0);
        angle = angle.wrapping_add(0x4000);
        slot += 0x60;
    }
}

/// Dispatches the interface embedded in the lift actor and returns 1.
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
pub unsafe fn da_en_lw_draw(this: usize) -> u32 {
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

/// Forwards the execute entry of the given state, with the given object as receiver.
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

/// Forwards the finalize entry of the given state, with the given object as receiver.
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

/// State `Move`, entry: clears the halfword `+0x104`, then tail calls
/// `0x806E3F70`.
///
/// # Original
/// - Address: `0x806E4100` (`d_basesNP`), 12 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn da_en_lw_initialize_state_move(this: usize) {
    crate::platform::write_u16(this + 0x104, 0);
    start_lw_records_806e3f70(this);
}

/// Calls `0x800DAE80` on each of the four `0x60`-byte records from `+0x5F0`.
///
/// # Original
/// - Address: `0x806E3F70` (`d_basesNP`), 72 bytes.
/// - Listing: `tools/disasm-ppc.js`, `0x30` below this address in the ELF.
///
/// # Safety
/// `this` must be a live actor of this class.
///
/// # Confidence
/// high - read from the listing; not proven by a run.
pub unsafe fn start_lw_records_806e3f70(this: usize) {
    for record in 0..4 {
        crate::platform::call1(0x800D_AE80, (this + 0x5F0 + record * 0x60) as u32);
    }
}
