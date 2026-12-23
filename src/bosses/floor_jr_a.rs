//! `daFloorJrA_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DaFloorJrA};
use crate::game::bases::*;


/// Initialises the base crumbling-board actor in place.
///
/// # Original
/// - Ghidra: `FUN_80683750` at `0x80683750` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683750_FUN_80683750.c`
///
/// # Arguments
/// * `actor` - writable storage for the base object.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the actor base constructor `0x80094E80`, writes vtable `0x807ED3E8` at
/// `+0x60`, builds the resource accessor `+0x524`, clears `+0x540`, builds the
/// model holder `+0x544`, the animation block `+0x584`, and the two-entry
/// 0x114-byte effect array at `+0x678` (`0x80641E10`/`0x80641E50`).
///
/// # Safety
/// `actor` must point to a whole writable object and the listed builders must
/// be initialised.
///
/// # Confidence
/// high - the vtable, all five helpers and the array geometry are explicit.
pub unsafe fn fn_80683750(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaFloorJrA::OFFSET_VPTR, crate::platform::rel(0x807E_D3E8));
    abi_call1!(0x8006_9020, actor + DaFloorJrA::OFFSET_ALLOCATOR);
    DaFloorJrA::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaFloorJrA::OFFSET_MODEL);
    abi_call1!(0x8007_F7A0, actor + DaFloorJrA::OFFSET_BG_COLLISION);
    // unknown: 0x802DC9A0 builds an inline array; the arguments are
    // (dest, element constructor, element destructor, stride, count).
    abi_call5!(
        0x802D_C9A0,
        actor + DaFloorJrA::OFFSET_UNK_678,
        crate::platform::rel(0x8064_1E10u32),
        crate::platform::rel(0x8064_1E50u32),
        0x114,
        2,
    );
    actor
}


/// Allocates `0x8A8` bytes and runs the constructor at `0x80683750`.
///
/// # Original
/// - Ghidra: `FUN_80683720` at `0x80683720` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683720_FUN_80683720.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Calls `0x801628C0(0x8A8)` and, when the result is non-null, calls
/// `0x80683750` with the new object in `r3`.
///
/// # Safety
/// Must run on the target allocator, and `0x80683750` must accept the
/// `0x8A8`-byte layout.
///
/// # Confidence
/// high - the size literal, the allocator call, the null test and the
/// constructor call are literal; the constructor itself stays address-only.
pub unsafe fn fn_80683720() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x8A8) as usize;
    if object != 0 {
        abi_call1!(crate::platform::rel(0x8068_3750), object);
    }
    object // r3: the new actor (the constructor returns it), or 0
}



/// Loads the `boss_koopaJr_down_asiba` model.
///
/// # Original
/// `FUN_80683900`, `0x80683900`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80683900_FUN_80683900.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_koopaJr_down_asiba_807ed3b0` from
/// `s_g3d_boss_koopaJr_down_asiba_brre_807ed38c`, stores the container at
/// `+0x540`, binds the model at `+0x544` and finalises it.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings and every call are explicit.
pub unsafe fn fn_80683900(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaFloorJrA::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_D3B0u32),
        crate::platform::rel(0x807E_D38Cu32)
    );
    DaFloorJrA::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaFloorJrA::OFFSET_RES_FILE, crate::platform::rel(0x807E_D3B0u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaFloorJrA::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaFloorJrA::OFFSET_ALLOCATOR,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaFloorJrA::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaFloorJrA::OFFSET_ALLOCATOR);
}

/// Resets the model scale and registers the actor's animation probe.
///
/// # Original
/// - Ghidra: `FUN_80683a60` at `0x80683A60` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683a60_FUN_80683a60.c`
///
/// # Arguments
/// * `actor` - live board actor; scale `+0xDC..+0xE4`, animation `+0x584`,
///   language/variant byte `+0x38F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1.0` to the three scale words, passes a seven-word probe to
/// `0x8007FB10` for the animation block, and starts the animation through
/// `0x8007F900`.
///
/// # Safety
/// `actor` must be a fully constructed board actor.
///
/// # Confidence
/// medium - the scale stores and both calls are literal; the probe word layout
/// is `// inferred:` from the two other `0x8007FB10` call sites in this file.
pub unsafe fn fn_80683a60(actor: usize) {
    // observed: DAT_807c97c4 is 1.0f; it resets the model scale.
    let mut scale = crate::platform::GuestLocal::new( [1.0f32, 1.0f32, 1.0f32]);
    DBaseActor::at(actor).scale().set_x(scale[0]);
    DBaseActor::at(actor).scale().set_y(scale[0]);
    DBaseActor::at(actor).scale().set_z(scale[0]);

    // observed: the C copies -32, 8, 32, -8 and three zero words into the
    // block addressed by `local_2c`.
    let mut probe = crate::platform::GuestLocal::new( [
        (-32.0f32).to_bits(),
        8.0f32.to_bits(),
        32.0f32.to_bits(),
        (-8.0f32).to_bits(),
        0,
        0,
        0,
    ]);
    // unknown: 0x8007FB10 registers the probe; the export prints it as a call
    // with the animation block, the owner, the probe, a count of three, the
    // `+0x38F` byte and the scale triple.
    abi_call6!(
        0x8007_FB10,
        actor + DaFloorJrA::OFFSET_BG_COLLISION,
        actor,
        probe.as_mut_ptr() as u32,
        3,
        DActor::at(actor).layer() as u32,
        scale.as_mut_ptr() as u32
    );
    abi_call1!(0x8007_F900, actor + DaFloorJrA::OFFSET_BG_COLLISION);
}

/// Starts the two `Wm_jr_crumble` effects owned by the actor.
///
/// # Original
/// - Ghidra: `FUN_80683b00` at `0x80683B00` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683b00_FUN_80683b00.c`
///
/// # Arguments
/// * `actor` - live board actor; effect objects at `+0x678` and `+0x78C`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls each effect's virtual `+0xA0` with
/// `(this, name, 0, position, 0, 0)`; the names are
/// `s_Wm_jr_crumble01_807ed3c8` and `s_Wm_jr_crumble02_807ed3d8`.
///
/// # Safety
/// Both `+0x678` and `+0x78C` must hold live effect objects with a valid
/// vtable.
///
/// # Confidence
/// high - both vtables, both slots, both strings and all six arguments are
/// explicit.
pub unsafe fn fn_80683b00(actor: usize) {
    let effect0 = actor + DaFloorJrA::OFFSET_UNK_678;
    let vtable0 = platform::read_u32(effect0) as usize;
    let start0 = platform::read_u32(vtable0 + 0xA0) as usize;
    abi_call6!(start0, effect0, crate::platform::rel(0x807E_D3C8u32), 0, actor + DBaseActor::OFFSET_POS, 0, 0);

    let effect1 = actor + DaFloorJrA::OFFSET_UNK_78C;
    let vtable1 = platform::read_u32(effect1) as usize;
    let start1 = platform::read_u32(vtable1 + 0xA0) as usize;
    abi_call6!(start1, effect1, crate::platform::rel(0x807E_D3D8u32), 0, actor + DBaseActor::OFFSET_POS, 0, 0);
}

/// Stops the two `Wm_jr_crumble` effects owned by the actor.
///
/// # Original
/// - Ghidra: `FUN_80683b80` at `0x80683B80` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683b80_FUN_80683b80.c`
///
/// # Arguments
/// * `actor` - live board actor; effect objects at `+0x678` and `+0x78C`,
///   position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls each effect's virtual `+0xB0` with `(this, position, 0, 0)`.
///
/// # Safety
/// Both effect objects must be live with a valid vtable.
///
/// # Confidence
/// high - both slots and all four arguments are literal.
pub unsafe fn fn_80683b80(actor: usize) {
    let effect0 = actor + DaFloorJrA::OFFSET_UNK_678;
    let vtable0 = platform::read_u32(effect0) as usize;
    let stop0 = platform::read_u32(vtable0 + 0xB0) as usize;
    abi_call4!(stop0, effect0, actor + DBaseActor::OFFSET_POS, 0, 0);

    let effect1 = actor + DaFloorJrA::OFFSET_UNK_78C;
    let vtable1 = platform::read_u32(effect1) as usize;
    let stop1 = platform::read_u32(vtable1 + 0xB0) as usize;
    abi_call4!(stop1, effect1, actor + DBaseActor::OFFSET_POS, 0, 0);
}

/// Dispatches virtual slot `0x14` on the `0x544` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_80683d40` at `0x80683D40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683d40_FUN_80683d40.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x544) + 0x14)(this + 0x544)`.
///
/// # Safety
/// `this + 0x544` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_80683d40(this: usize) -> u32 {
    vmethod0(this + DaFloorJrA::OFFSET_MODEL, 0x14);
    1
}

/// Stops the board actor's animation and reports success.
///
/// # Original
/// - Ghidra: `FUN_80683d70` at `0x80683D70` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80683d70_FUN_80683d70.c`
///
/// # Arguments
/// * `actor` - live board actor; animation block `+0x584`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8007F950(actor + 0x584)`.
///
/// # Safety
/// `actor` must be a fully constructed board actor.
///
/// # Confidence
/// high - one call and the literal return value.
pub unsafe fn fn_80683d70(actor: usize) -> u32 {
    abi_call1!(0x8007_F950, actor + DaFloorJrA::OFFSET_BG_COLLISION);
    1
}

/// Releases one crumbling-board variant and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80684150` at `0x80684150` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684150_FUN_80684150.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be a live board actor or zero.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn fn_80684150(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80684270` at `0x80684270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684270_FUN_80684270.c`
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
/// - Ghidra: `FUN_80684270` at `0x80684270` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684270_FUN_80684270.c`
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
pub unsafe fn fn_80684270(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806842a0` at `0x806842A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806842a0_FUN_806842a0.c`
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
/// - Ghidra: `FUN_806842a0` at `0x806842A0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806842a0_FUN_806842a0.c`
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
pub unsafe fn fn_806842a0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Fully tears down the base crumbling-board actor.
///
/// # Original
/// - Ghidra: `FUN_806837d0` at `0x806837D0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806837d0_FUN_806837d0.c`
///
/// # Arguments
/// * `actor` - object to tear down; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Releases the `+0x678` effect array through `0x802DCA98`, the animation block
/// `+0x584` through `0x8007F810`, the model holder `+0x544` through
/// `0x80169D20`, the accessor `+0x524` through `0x80069060`, then the base
/// through `0x80095130` and frees with `0x80162920` when `free > 0`.
///
/// # Safety
/// `actor` must be a live object built by [`fn_80683750`] or zero.
///
/// # Confidence
/// high - every release call, its offset and the free guard are explicit.
pub unsafe fn fn_806837d0(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call4!(0x802D_CA98, actor + DaFloorJrA::OFFSET_UNK_678, crate::platform::rel(0x8064_1E50u32), 0x114, 2);
        abi_call2!(0x8007_F810, actor + DaFloorJrA::OFFSET_BG_COLLISION, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, actor + DaFloorJrA::OFFSET_MODEL, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + DaFloorJrA::OFFSET_ALLOCATOR, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}
