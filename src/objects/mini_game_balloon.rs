//! `daMiniGameBalloon_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};


/// Advances the mirror sub-object and raises one of two state events.
///
/// Steps the virtual `+0x1C` on the `+0x580` sub-object, then reads the global
/// manager state at `0x8082ED60`: when its `+0xE0` flag is set, the actor's
/// `+0xD4` virtual is dispatched with descriptor `0x8082EB30`.
///
/// # Original
/// - Ghidra: `FUN_806F68F0` at `0x806F68F0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f68f0_FUN_806f68f0.c`
///
/// # Arguments
/// * `actor` - actor with the `+0x580` mirror sub-object and vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, one possible state dispatch.
///
/// # Safety
/// `+0x580` and the vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - both calls and the flag test are literal; `0x8082ED60 + 0xE0` is
/// `// inferred:` to be the same mini-game flag that [`fn_806f9250`] sets and
/// [`fn_806f9410`] clears, because the two bodies use the identical offset.
pub unsafe fn fn_806f68f0(actor: usize) {
    vmethod0(actor + 0x580, 0x1C);
    let manager = platform::read_u32(crate::platform::rel(0x8082_ED60)) as usize;
    if manager != 0 && platform::read_u8(manager + 0xE0) != 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_EB30));
    }
}

/// Mirror counterpart of [`fn_806f68f0`] for the cleared flag.
///
/// # Original
/// - Ghidra: `FUN_806F6990` at `0x806F6990` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6990_FUN_806f6990.c`
///
/// # Arguments
/// * `actor` - actor with the `+0x580` mirror sub-object and vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sub-object virtual, and the `+0xD4` dispatch with `0x8082EB70` when the
/// `0x8082ED60 + 0xE0` flag is clear.
///
/// # Safety
/// `+0x580` and the vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - identical to [`fn_806f68f0`] except for the inverted flag test and
/// the event address.
pub unsafe fn fn_806f6990(actor: usize) {
    vmethod0(actor + 0x580, 0x1C);
    let manager = platform::read_u32(crate::platform::rel(0x8082_ED60)) as usize;
    if manager != 0 && platform::read_u8(manager + 0xE0) == 0 {
        actor_method1(actor, 0xD4, crate::platform::rel(0x8082_EB70));
    }
}


/// Resolves the `pole_position` animation marker on the mini-game balloon.
///
/// # Original
/// `FUN_806F6A50`, `0x806F6A50`, 112 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f6a50_FUN_806f6a50.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - balloon object; model `+0x580`, transform `+0x6E4`, output
///   `+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the named marker, tolerates a missing marker (`0`), samples the model
/// transform into `+0x6E4` and copies it to `+0x714`.
///
/// # Safety
/// `actor` must be live and the marker table initialised.
///
/// # Confidence
/// high - the lookup, null check and two calls are explicit.
pub unsafe fn fn_806f6a50(actor: usize) {
    let mut model = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x580)]);
    let entry = abi_call2!(0x8023_B200, model.as_mut_ptr() as u32, crate::platform::rel(0x8080_1BE0u32));
    let value = if entry == 0 {
        0
    } else {
        platform::read_u32(entry as usize + 0xC)
    };
    abi_call3!(0x8016_8180, actor + 0x580, value, actor + 0x6E4);
    abi_call2!(0x8016_F130, actor + 0x6E4, actor + 0x714);
}

/// Standard registered-state destructor (fourth copy).
///
/// # Original
/// - Ghidra: `FUN_806F7280` at `0x806F7280` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f7280_FUN_806f7280.c`
///
/// # Arguments
/// * `this` - state object, or `0`.
/// * `free` - when positive, the storage is released as well.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the owning class.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn fn_806f7280(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Loads the `MG_balloon` BRRES, its `wait`/`wait_2` clip and both animations.
///
/// # Original
/// - Ghidra: `FUN_806f64b0` at `0x806F_64B0` (492 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f64b0_FUN_806f64b0.c`
///
/// # Arguments
/// * `this` - the `MG_balloon` actor; flag word `+0x04`, resource accessor
///   `+0x560`, holder `+0x57C`, model `+0x580`, clip `+0x5C0`, animation
///   handle `+0x52C`, second animation `+0x530`, selector word `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Constructs the `+0x560` resource accessor, loads `g3d/MG_balloon.brres`,
/// builds the model adapters and the clip selected by bit `4` of `+0x04`
/// (`wait_2` when set, `wait` otherwise), starts it at `1.0`, then binds the
/// `MG_balloon` animation and sets its two blend values to the float value of
/// `+0x524` and `0.0`.
///
/// # Safety
/// `this` must be live and the arc/resource system initialised.
///
/// # Confidence
/// high - this is the same 492-byte shape as [`fn_807a3d00`] (`I_yoshi_egg`)
/// with every offset and string read from the raw words
/// `0x806F64B0..0x806F6698`: `0x80801BAC` = `g3d/MG_balloon.brres`,
/// `0x80801BC4` = `MG_balloon`, `0x80801BD0` = `wait`, `0x80801BD8` =
/// `wait_2`, `0x807CC228` = `1.0`, `0x807CC218` = `0.0`, and `0x807CC230` =
/// `4503601774854144.0 (2^52 + 2^31)` used with `xoris` on `+0x524`. The `r1`
/// slots `0x08..0x20` are one overlapping scratch block, so the callees see
/// adjacent words through the pointers, exactly as in the twin.
pub unsafe fn fn_806f64b0(this: usize) {
    // unknown: 0x800690C0 constructs a resource accessor; 0x80377C48 is the
    // main.dol arena handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        this + 0x560,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let holder = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_1BC4u32), // observed: "MG_balloon"
        crate::platform::rel(0x8080_1BACu32), // observed: "g3d/MG_balloon.brres"
    );
    platform::write_u32(this + 0x57C, holder);

    let model = abi_call2!(0x8023_9E30, this + 0x57C, crate::platform::rel(0x8080_1BC4u32));
    // observed: r1+0x08..r1+0x20 are adjacent words that the callees see
    // through overlapping pointers.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 7]); // 0x08, 0x0C, 0x10, 0x14, 0x18, 0x1C, 0x20
    scratch[6] = model;
    abi_call6!(
        0x8016_9D90,
        this + 0x580,
        scratch.elem_ptr(6),
        this + 0x560,
        0x23,
        1,
        0,
    );
    abi_call1!(0x8006_4BF0, this + 0x580);

    // observed: `rlwinm r0,r0,28,31,31` keeps bit 4 of the word at +0x04.
    let clip: u32 = if (platform::read_u32(this + 4) >> 4) & 1 == 1 {
        crate::platform::rel(0x8080_1BD8) // observed: "wait_2"
    } else {
        crate::platform::rel(0x8080_1BD0) // observed: "wait"
    };
    let animation = abi_call2!(0x8023_A0B0, this + 0x57C, clip);
    scratch[5] = model;
    scratch[4] = animation;
    abi_call5!(
        0x8016_50D0,
        this + 0x5C0,
        scratch.elem_ptr(5),
        scratch.elem_ptr(4),
        this + 0x560,
        0,
    );
    scratch[3] = animation;
    abi_call4!(
        0x8016_51F0,
        this + 0x5C0,
        this + 0x580,
        scratch.elem_ptr(3),
        0,
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_C228)),
        (this + 0x580) as u32,
        (this + 0x5C0) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_C228)),
        (this + 0x5C0) as u32,
    );

    let second = abi_call2!(0x8023_A200, this + 0x57C, crate::platform::rel(0x8080_1BC4u32));
    platform::write_u32(this + 0x52C, second);
    scratch[2] = model;
    scratch[1] = second;
    abi_call6!(
        0x8016_6830,
        this + 0x530,
        scratch.elem_ptr(2),
        scratch.elem_ptr(1),
        this + 0x560,
        0,
        1,
    );
    scratch[0] = platform::read_u32(this + 0x52C);
    abi_call5!(
        0x8016_6BD0,
        this + 0x530,
        this + 0x580,
        scratch.elem_ptr(0),
        0,
        1,
    );
    vmethod1(this + 0x580, 0x18, (this + 0x530) as u32);

    // observed: `lwz r4,0x524` + `xoris r0,r4,0x8000` + the magic at
    // 0x807CC230, so the signed word at +0x524 becomes the blend value.
    let raw = platform::read_i32(this + 0x524) as u32 ^ 0x8000_0000;
    let blend =
        (f64::from_bits(0x4330_0000_0000_0000 | raw as u64) - read_f64(crate::platform::rel(0x807C_C230))) as f32;
    call_f32_u32x2(0x8016_6EF0, blend, (this + 0x530) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_C218)),
        (this + 0x530) as u32,
        0,
    );
    abi_call1!(0x8006_90E0, this + 0x560);
}

/// Constructs the `0x858`-byte lift actor whose `+0x580` node
/// [`fn_806f6700`] rebuilds.
///
/// # Original
/// - Ghidra: `FUN_806f6240` at `0x806F6240` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6240_FUN_806f6240.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Installs vtable `0x80801C58` at `+0x60`, builds the `+0x53C` controller
/// (intermediate table word `0x803295D8`, final `0x80329548`), the `+0x560`
/// accessor, the `+0x580` node, the `+0x5C0` sub-object with table
/// `0x807E3E98`, the `+0x5F8` animation object and the `+0x724` helper with
/// table `0x80329A20`.
///
/// # Safety
/// The allocator and every base constructor must be initialised.
///
/// # Confidence
/// high - the size, the vtable/table words, every field offset and the call
/// order are literal, and the two table overwrites are preserved. `0x80094E80`
/// is the actor base constructor, which the export prints without its `this`.
pub unsafe fn fn_806f6240() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x858) as usize;
    if object != 0 {
        abi_call1!(0x8009_4E80, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x8080_1C58));
        platform::write_u32(object + 0x52C, 0);
        platform::write_u32(object + 0x530, 0x8032_95D8);
        platform::write_u32(object + 0x534, 0);
        platform::write_u32(object + 0x538, 0);
        abi_call1!(0x8016_A5E0, object + 0x53C);
        platform::write_u32(object + 0x530, 0x8032_9548);
        platform::write_u32(object + 0x558, 0);
        abi_call1!(0x8006_9020, object + 0x560);
        platform::write_u32(object + 0x57C, 0);
        abi_call1!(0x8016_9CD0, object + 0x580);
        abi_call1!(0x8016_8D10, object + 0x5C0);
        platform::write_u32(object + 0x5C0, crate::platform::rel(0x807E_3E98));
        abi_call1!(0x800C_0D70, object + 0x5F8);
        abi_call1!(0x802D_7AA0, object + 0x724);
        platform::write_u32(object + 0x724, 0x8032_9A20);
    }
    object
}

/// Rebuilds the `+0x7C` transform from the actor position and the `+0x100`
/// angles and copies it into the `+0x580` lift node.
///
/// # Original
/// - Ghidra: `FUN_806f6700` at `0x806F6700` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f6700_FUN_806f6700.c`
///
/// # Arguments
/// * `this` - lift actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   transform `+0x7C`, node `+0x580`, scale vector `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Lets `0x80064AF0` adjust the position/angle pair, builds the transform with
/// `0x801C0BD0`, writes the three rotation halfwords and copies the transform
/// and the `+0xDC` scale into the `+0x580` node through `0x8016A170`/
/// `0x8016A150`/`0x8016A1A0`.
///
/// # Safety
/// `this` must be live and the `+0x580` node constructed.
///
/// # Confidence
/// high - every offset, the `0x80064AF0(position, angles, 1)` call and the
/// setter order match the already-translated `fn_806b1970` idiom; no branch.
pub unsafe fn fn_806f6700(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        DBaseActor::at(this).pos().y(),
        DBaseActor::at(this).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).angle().x() as u16,
        DBaseActor::at(this).angle().y() as u16,
        DBaseActor::at(this).angle().z() as u16,
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + DBaseActor::OFFSET_MATRIX) as u32,
    );

    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, this + DBaseActor::OFFSET_MATRIX, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, this + DBaseActor::OFFSET_MATRIX, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, this + DBaseActor::OFFSET_MATRIX, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, this + 0x580, this + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, this + 0x580, this + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, this + 0x580, 0);
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806f73a0` at `0x806F73A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f73a0_FUN_806f73a0.c`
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
/// - Ghidra: `FUN_806f73a0` at `0x806F73A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f73a0_FUN_806f73a0.c`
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
pub unsafe fn fn_806f73a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806f73d0` at `0x806F73D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f73d0_FUN_806f73d0.c`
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
/// - Ghidra: `FUN_806f73d0` at `0x806F73D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f73d0_FUN_806f73d0.c`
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
pub unsafe fn fn_806f73d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
